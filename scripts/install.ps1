# Numinous installer for Windows. One line to play, in PowerShell:
#
#   irm https://raw.githubusercontent.com/blisspixel/numinous/main/scripts/install.ps1 | iex
#
# What it does, in order: downloads the latest published release for this
# machine, verifies signed provenance, checksums and closed payload manifests, puts
# numinous, numinous-app, and numinous-mcp in ~\.numinous\bin, installs the
# built-in radio once, and adds that directory to the user PATH.
#
# Re-run it any time to update. Remove everything it installed with:
#
#   & ([scriptblock]::Create((irm https://raw.githubusercontent.com/blisspixel/numinous/main/scripts/install.ps1))) -Uninstall
#
# or, from a checkout: powershell -ExecutionPolicy Bypass -File scripts\install.ps1 -Uninstall
#
# Uninstalling never touches play history or settings: ~\.numinous-journey,
# ~\.numinous-scores, ~\.numinous-cairn, ~\.numinous-journal, and
# ~\.numinous-preferences stay yours.
#
# Options: -Uninstall, -NoModifyPath, -AdoptLegacy, -Source, -Archive,
# -AttestedSha256, -Soundtrack, -AttestedSoundtrackSha256, -SelfTest,
# -ProtectDirectory. Set NUMINOUS_HOME to install somewhere other than
# ~\.numinous. -ProtectDirectory applies this script's private-directory
# policy to one existing directory and exits. It is how a test workspace
# meets the ancestor check without weakening that check.
[CmdletBinding()]
param(
    [switch]$Uninstall,
    [switch]$NoModifyPath,
    [switch]$AdoptLegacy,
    [switch]$Source,
    [switch]$SelfTest,
    [string]$ProtectDirectory = '',
    [string]$Archive = '',
    [string]$AttestedSha256 = '',
    [string]$Soundtrack = '',
    [string]$AttestedSoundtrackSha256 = '',
    [string]$ReleaseArchive = '',
    [string]$ReleaseChecksum = '',
    [string]$SoundtrackArchive = '',
    [string]$SoundtrackChecksum = '',
    [string]$SoundtrackContentChecksum = '',
    [string]$ReleaseTag = '',
    [int]$WaitForProcessId = 0,
    [string]$DeleteInstaller = ''
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = `
    [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

$Repo = 'blisspixel/numinous'
$RepoUrl = "https://github.com/$Repo"
$RepoApiUrl = "https://api.github.com/repos/$Repo"
$SnapshotUrl = "https://codeload.github.com/$Repo/tar.gz/refs/heads/main"
$RequestedNuminousHome = if ($SelfTest) {
    Join-Path $HOME '.numinous'
} elseif ($env:NUMINOUS_HOME) {
    $env:NUMINOUS_HOME
} else {
    Join-Path $HOME '.numinous'
}
$Binaries = @('numinous.exe', 'numinous-app.exe', 'numinous-mcp.exe')
$InstallMarkerName = '.numinous-install-root'
$InstallMarkerText = 'Numinous install root v2'
$LegacyInstallMarkerText = 'Numinous install root'
$ShellShortcutName = 'Numinous.lnk'
$ShellShortcutDescription = 'Numinous game launcher managed by the Numinous installer'
$UninstallRegistryPath = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Numinous'
$UninstallRegistryOwnerName = 'NuminousInstallerManaged'

function Say([string]$Message) { Write-Host $Message }
function Fail([string]$Message) { throw $Message }
function Have([string]$Name) {
    return [bool](Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue)
}

function Assert-NoReparseAncestor([string]$Path) {
    $current = $Path
    while (-not [string]::IsNullOrEmpty($current)) {
        if (Test-Path -LiteralPath $current) {
            $item = Get-Item -LiteralPath $current -Force
            if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
                Fail "NUMINOUS_HOME must not pass through a reparse point: $current"
            }
        }
        $parent = Split-Path -Parent $current
        if ([string]::IsNullOrEmpty($parent) -or $parent -eq $current) { break }
        $current = $parent
    }
}

function Assert-PrivateInstallAncestors([string]$Path) {
    # DELETE on a directory and DELETE_CHILD on its parent can each replace it.
    # Ancestor ownership and permission-changing rights matter for the same reason.
    $trusted = @(
        [Security.Principal.WindowsIdentity]::GetCurrent().User.Value,
        'S-1-5-18',
        'S-1-5-32-544',
        'S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464'
    )
    $replacementRights = [Security.AccessControl.FileSystemRights]::Delete -bor `
        [Security.AccessControl.FileSystemRights]::DeleteSubdirectoriesAndFiles -bor `
        [Security.AccessControl.FileSystemRights]::ChangePermissions -bor `
        [Security.AccessControl.FileSystemRights]::TakeOwnership -bor 0x10000000
    $current = $Path
    while (-not [string]::IsNullOrEmpty($current)) {
        if (Test-Path -LiteralPath $current) {
            $acl = Get-Acl -LiteralPath $current
            if ($acl.GetOwner([Security.Principal.SecurityIdentifier]).Value -notin $trusted) {
                Fail "install path ancestors must have a trusted owner: $current"
            }
            $descriptor = New-Object Security.AccessControl.RawSecurityDescriptor(
                $acl.GetSecurityDescriptorBinaryForm(), 0)
            if ($null -eq $descriptor.DiscretionaryAcl) {
                Fail "install path ancestors must have an access control list: $current"
            }
            foreach ($rule in $acl.GetAccessRules(
                $true, $true, [Security.Principal.SecurityIdentifier])) {
                if ($rule.AccessControlType -eq [Security.AccessControl.AccessControlType]::Allow -and
                    -not ($rule.PropagationFlags -band [Security.AccessControl.PropagationFlags]::InheritOnly) -and
                    $rule.IdentityReference.Value -notin $trusted -and
                    ($rule.FileSystemRights -band $replacementRights)) {
                    Fail "install path permits replacement by another account: $current"
                }
            }
        }
        $parent = Split-Path -Parent $current
        if ([string]::IsNullOrEmpty($parent) -or $parent -eq $current) { break }
        $current = $parent
    }
}

function Set-DirectoryAccessControl(
    [string]$Path,
    [Security.AccessControl.DirectorySecurity]$Acl
) {
    # Persist only the sections changed on this descriptor. Set-Acl can also
    # request audit-policy access, which an ordinary account does not possess.
    if ($PSVersionTable.PSEdition -eq 'Core') {
        [IO.FileSystemAclExtensions]::SetAccessControl((Get-Item -LiteralPath $Path), $Acl)
    } else {
        [IO.Directory]::SetAccessControl($Path, $Acl)
    }
}

function Protect-InstallDirectory([string]$Path) {
    $currentUser = [Security.Principal.WindowsIdentity]::GetCurrent().User
    $system = New-Object Security.Principal.SecurityIdentifier('S-1-5-18')
    $existing = Get-Acl -LiteralPath $Path
    if ($existing.AreAccessRulesProtected -and
        $existing.GetOwner([Security.Principal.SecurityIdentifier]).Value -eq
            $currentUser.Value) {
        $explicitRules = @($existing.GetAccessRules(
            $true,
            $false,
            [Security.Principal.SecurityIdentifier]))
        $expectedIdentities = @($currentUser.Value, $system.Value)
        $safeRules = @($explicitRules | Where-Object {
            $_.AccessControlType -eq [Security.AccessControl.AccessControlType]::Allow -and
            ($_.FileSystemRights -band [Security.AccessControl.FileSystemRights]::FullControl) -eq
                [Security.AccessControl.FileSystemRights]::FullControl -and
            $_.IdentityReference.Value -in $expectedIdentities
        })
        if ($explicitRules.Count -eq 2 -and $safeRules.Count -eq 2 -and
            @($safeRules.IdentityReference.Value | Sort-Object -Unique).Count -eq 2) {
            return
        }
    }
    $acl = New-Object Security.AccessControl.DirectorySecurity
    $acl.SetAccessRuleProtection($true, $false)
    $inheritance = [Security.AccessControl.InheritanceFlags]::ContainerInherit -bor `
        [Security.AccessControl.InheritanceFlags]::ObjectInherit
    $propagation = [Security.AccessControl.PropagationFlags]::None
    $allow = [Security.AccessControl.AccessControlType]::Allow
    foreach ($identity in @($currentUser, $system)) {
        $rule = New-Object Security.AccessControl.FileSystemAccessRule(
            $identity,
            [Security.AccessControl.FileSystemRights]::FullControl,
            $inheritance,
            $propagation,
            $allow)
        [void]$acl.AddAccessRule($rule)
    }
    $acl.SetOwner($currentUser)
    Set-DirectoryAccessControl $Path $acl
}

if (-not [string]::IsNullOrWhiteSpace($ProtectDirectory)) {
    $conflicting = @()
    if ($Uninstall) { $conflicting += '-Uninstall' }
    if ($NoModifyPath) { $conflicting += '-NoModifyPath' }
    if ($AdoptLegacy) { $conflicting += '-AdoptLegacy' }
    if ($Source) { $conflicting += '-Source' }
    if ($SelfTest) { $conflicting += '-SelfTest' }
    if ($Archive) { $conflicting += '-Archive' }
    if ($AttestedSha256) { $conflicting += '-AttestedSha256' }
    if ($Soundtrack) { $conflicting += '-Soundtrack' }
    if ($AttestedSoundtrackSha256) { $conflicting += '-AttestedSoundtrackSha256' }
    if ($ReleaseArchive) { $conflicting += '-ReleaseArchive' }
    if ($ReleaseChecksum) { $conflicting += '-ReleaseChecksum' }
    if ($SoundtrackArchive) { $conflicting += '-SoundtrackArchive' }
    if ($SoundtrackChecksum) { $conflicting += '-SoundtrackChecksum' }
    if ($SoundtrackContentChecksum) { $conflicting += '-SoundtrackContentChecksum' }
    if ($ReleaseTag) { $conflicting += '-ReleaseTag' }
    if ($WaitForProcessId -ne 0) { $conflicting += '-WaitForProcessId' }
    if ($DeleteInstaller) { $conflicting += '-DeleteInstaller' }
    try {
        if ($conflicting.Count -gt 0) {
            Fail ("-ProtectDirectory prepares one ordinary directory and takes no other " +
                "installer action: " + ($conflicting -join ', '))
        }
        $protectFull = [IO.Path]::GetFullPath($ProtectDirectory)
        $protectItem = Get-Item -LiteralPath $protectFull -Force -ErrorAction Stop
        if (-not $protectItem.PSIsContainer -or
            ($protectItem.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            Fail '-ProtectDirectory requires an ordinary directory that already exists.'
        }
        Protect-InstallDirectory $protectItem.FullName
    } catch {
        Write-Host "numinous install: $($_.Exception.Message)" -ForegroundColor Red
        if ($PSCommandPath) { exit 1 }
        throw
    }
    if ($PSCommandPath) { exit 0 }
    return
}

function Resolve-InstallRoot([string]$Path, [string]$HomePath) {
    if ([string]::IsNullOrWhiteSpace($Path) -or $Path -match '[\x00-\x1f\x7f]') {
        Fail 'NUMINOUS_HOME must name a dedicated absolute directory.'
    }
    if (-not [IO.Path]::IsPathRooted($Path) -or $Path -match '^[A-Za-z]:[^\\/]') {
        Fail 'NUMINOUS_HOME must be an absolute path.'
    }
    if (@($Path -split '[\\/]' | Where-Object { $_ -eq '.' -or $_ -eq '..' }).Count -ne 0) {
        Fail 'NUMINOUS_HOME must not contain . or .. path components.'
    }

    $full = [IO.Path]::GetFullPath($Path)
    $volumeRoot = [IO.Path]::GetPathRoot($full)
    $trimChars = [char[]]@([IO.Path]::DirectorySeparatorChar, [IO.Path]::AltDirectorySeparatorChar)
    if ($full.Length -gt $volumeRoot.Length) { $full = $full.TrimEnd($trimChars) }
    $homeFull = [IO.Path]::GetFullPath($HomePath)
    $homeRoot = [IO.Path]::GetPathRoot($homeFull)
    if ($homeFull.Length -gt $homeRoot.Length) { $homeFull = $homeFull.TrimEnd($trimChars) }
    if ($full.Equals($volumeRoot, [StringComparison]::OrdinalIgnoreCase) -or
        $full.Equals($homeFull, [StringComparison]::OrdinalIgnoreCase)) {
        Fail 'NUMINOUS_HOME must name a dedicated directory, not HOME or a volume root.'
    }

    $parent = Split-Path -Parent $full
    if (-not (Test-Path -LiteralPath $parent -PathType Container)) {
        Fail 'the parent directory of NUMINOUS_HOME must already exist.'
    }
    Assert-NoReparseAncestor $full
    Assert-PrivateInstallAncestors $full
    if (Test-Path -LiteralPath $full) {
        $item = Get-Item -LiteralPath $full -Force
        if (-not $item.PSIsContainer) {
            Fail 'NUMINOUS_HOME exists but is not a directory.'
        }
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            Fail 'NUMINOUS_HOME must not be a reparse point.'
        }
    }
    return $full
}

$NuminousHome = Resolve-InstallRoot $RequestedNuminousHome $HOME
$SrcDir = Join-Path $NuminousHome 'src'
$BinDir = Join-Path $NuminousHome 'bin'
$SoundtrackDir = Join-Path $NuminousHome 'soundtrack'

# Run a native command and stop with a clear message if it fails.
function Invoke-Checked([string]$What, [scriptblock]$Action) {
    & $Action
    if ($LASTEXITCODE -ne 0) { Fail "$What failed; the output above says why." }
}

function Get-ReleaseTarget {
    $architecture = if ($env:PROCESSOR_ARCHITEW6432) {
        $env:PROCESSOR_ARCHITEW6432
    } else {
        $env:PROCESSOR_ARCHITECTURE
    }
    if ($architecture -ne 'AMD64') {
        Fail ("published Windows releases currently require x86-64, but this process is " +
            "'$architecture'. Re-run with -Source to build locally.")
    }
    return 'x86_64-pc-windows-msvc'
}

function Select-LatestReleaseTag([object]$Response) {
    $release = @($Response | Where-Object { -not $_.draft } | Select-Object -First 1)
    if ($release.Count -ne 1) {
        Fail "no published Numinous release is available yet; use -Source to build main."
    }
    $tag = [string]$release[0].tag_name
    if ($tag -notmatch '^v[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$') {
        Fail "the latest release returned an unsafe tag name."
    }
    return $tag
}

function Get-LatestReleaseTag {
    Say "Checking the latest published release at $RepoUrl"
    $headers = @{
        Accept = 'application/vnd.github+json'
        'User-Agent' = 'numinous-installer'
        'X-GitHub-Api-Version' = '2022-11-28'
    }
    $response = Invoke-RestMethod -UseBasicParsing -Headers $headers `
        -Uri "$RepoApiUrl/releases?per_page=20"
    return Select-LatestReleaseTag $response
}

function Read-ArchiveChecksum([string]$Path, [string]$ArchiveName) {
    $item = Get-Item -LiteralPath $Path -Force -ErrorAction Stop
    if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        $item.Length -gt 1024) {
        Fail 'the release checksum sidecar is not a small ordinary file.'
    }
    $text = [IO.File]::ReadAllText($item.FullName).TrimEnd("`r", "`n")
    $match = [regex]::Match($text, '^([0-9a-f]{64})  ([A-Za-z0-9._-]+)$')
    if (-not $match.Success -or $match.Groups[2].Value -cne $ArchiveName) {
        Fail 'the release checksum sidecar is malformed or names another archive.'
    }
    return $match.Groups[1].Value
}

function Read-SoundtrackContentChecksum([string]$Path) {
    $item = Get-Item -LiteralPath $Path -Force -ErrorAction Stop
    if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        $item.Length -gt 128) {
        Fail 'the soundtrack content checksum is not a small ordinary file.'
    }
    $text = [IO.File]::ReadAllText($item.FullName).TrimEnd("`r", "`n")
    $match = [regex]::Match($text, '^([0-9a-f]{64})  soundtrack-content-v1$')
    if (-not $match.Success) { Fail 'the soundtrack content checksum is malformed.' }
    return $match.Groups[1].Value
}

function Assert-ArchiveChecksum(
    [string]$ArchivePath,
    [string]$ChecksumPath,
    [string]$ArchiveName
) {
    $archive = Get-Item -LiteralPath $ArchivePath -Force -ErrorAction Stop
    if ($archive.PSIsContainer -or
        ($archive.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        Fail 'the release download is not an ordinary archive file.'
    }
    $expected = Read-ArchiveChecksum $ChecksumPath $ArchiveName
    $actual = (Get-FileHash -LiteralPath $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -cne $expected) {
        Fail "release archive checksum mismatch for $ArchiveName."
    }
    return $expected
}

function ConvertTo-NormalizedSha256([string]$Raw, [string]$Label) {
    $trimmed = $Raw.Trim()
    if ($trimmed.StartsWith('sha256:', [StringComparison]::OrdinalIgnoreCase)) {
        $trimmed = $trimmed.Substring(7)
    }
    $normalized = $trimmed.ToLowerInvariant()
    if ($normalized -cnotmatch '^[0-9a-f]{64}$') {
        Fail "$Label must be a 64-character SHA-256 hex digest."
    }
    return $normalized
}

function Format-NoGhGuidance([string]$Reason, [string]$Tag, [string]$Target) {
    $displayTag = if ([string]::IsNullOrEmpty($Tag)) { '<tag>' } else { $Tag }
    $payloadFile = "numinous-$displayTag-$Target.zip"
    $soundtrackFile = "numinous-$displayTag-soundtrack.tar.gz"
    return @(
        $Reason,
        'Or use the download-first path without GitHub CLI:',
        "  1. Download $payloadFile and $soundtrackFile from:",
        "     $RepoUrl/releases",
        '  2. Confirm both sha256 digests and the release-attest.yml signer at:',
        "     $RepoUrl/attestations",
        '  3. Run:',
        "     .\install.ps1 -Archive $payloadFile -AttestedSha256 <payload-sha256> -Soundtrack $soundtrackFile -AttestedSoundtrackSha256 <soundtrack-sha256>",
        'Nothing was installed.'
    ) -join "`n"
}

function Get-TagFromArchiveName([string]$Path, [string]$Target) {
    $archiveBase = [IO.Path]::GetFileName($Path)
    $suffix = "-$Target.zip"
    if (-not $archiveBase.StartsWith('numinous-', [StringComparison]::Ordinal) -or
        -not $archiveBase.EndsWith($suffix, [StringComparison]::Ordinal)) {
        Fail "archive filename must match numinous-<tag>-$Target.zip (got $archiveBase)."
    }
    $inferred = $archiveBase.Substring(9, $archiveBase.Length - 9 - $suffix.Length)
    if ($inferred -cnotmatch '^v[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$') {
        Fail "archive filename does not contain a valid release tag: $archiveBase"
    }
    return $inferred
}

function Assert-AttestedArchiveDigest(
    [string]$ArchivePath,
    [string]$ExpectedHex,
    [string]$ArchiveName
) {
    $archive = Get-Item -LiteralPath $ArchivePath -Force -ErrorAction Stop
    if ($archive.PSIsContainer -or
        ($archive.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        Fail "the supplied archive is not an ordinary file: $ArchivePath"
    }
    $actual = (Get-FileHash -LiteralPath $archive.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -cne $ExpectedHex) {
        Fail "attested SHA-256 mismatch for $ArchiveName (expected $ExpectedHex, got $actual); nothing was installed."
    }
    $sidecar = "$($archive.FullName).sha256"
    if (Test-Path -LiteralPath $sidecar) {
        $sidecarHex = Read-ArchiveChecksum $sidecar $ArchiveName
        if ($sidecarHex -cne $ExpectedHex) {
            Fail "published checksum sidecar does not match attested SHA-256 for $ArchiveName; nothing was installed."
        }
    }
    return $actual
}

function Write-ProvenanceReceipt(
    [string]$Tag,
    [string]$Verification,
    [string]$PayloadHash,
    [string]$SoundtrackHash
) {
    $content = @(
        "release=$Tag",
        "verification=$Verification",
        "payload_sha256=$PayloadHash",
        "soundtrack_sha256=$SoundtrackHash"
    ) -join "`n"
    $bytes = [Text.Encoding]::UTF8.GetBytes("$content`n")
    Publish-Bytes $bytes (Join-Path $NuminousHome '.provenance-receipt')
}

function Assert-PayloadManifest([string]$Root) {
    $rootItem = Get-Item -LiteralPath $Root -Force -ErrorAction Stop
    if (-not $rootItem.PSIsContainer -or
        ($rootItem.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        Fail 'the release payload root is not an ordinary directory.'
    }
    $manifestPath = Join-Path $Root 'MANIFEST.sha256'
    $manifestItem = Get-Item -LiteralPath $manifestPath -Force -ErrorAction Stop
    if ($manifestItem.PSIsContainer -or
        ($manifestItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        $manifestItem.Length -gt 1024 * 1024) {
        Fail 'the release payload manifest is not a bounded ordinary file.'
    }
    $rootFull = [IO.Path]::GetFullPath($Root).TrimEnd('\')
    $rootPrefix = "$rootFull\"
    $listed = @{}
    foreach ($line in [IO.File]::ReadAllLines($manifestPath)) {
        $match = [regex]::Match($line, '^([0-9a-f]{64})  ([A-Za-z0-9._/-]+)$')
        if (-not $match.Success) { Fail 'the release payload manifest is malformed.' }
        $relative = $match.Groups[2].Value
        if (@($relative -split '/' | Where-Object { $_ -in @('', '.', '..') }).Count -ne 0 -or
            $relative.Contains('\')) {
            Fail 'the release payload manifest contains an unsafe path.'
        }
        $candidate = [IO.Path]::GetFullPath((Join-Path $Root ($relative -replace '/', '\')))
        if (-not $candidate.StartsWith($rootPrefix, [StringComparison]::OrdinalIgnoreCase)) {
            Fail 'the release payload manifest escapes its root.'
        }
        if ($listed.ContainsKey($relative)) {
            Fail 'the release payload manifest contains a duplicate path.'
        }
        $item = Get-Item -LiteralPath $candidate -Force -ErrorAction Stop
        if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            Fail "release payload entry is not an ordinary file: $relative"
        }
        $actual = (Get-FileHash -LiteralPath $candidate -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($actual -cne $match.Groups[1].Value) {
            Fail "release payload checksum mismatch: $relative"
        }
        $listed[$relative] = $true
    }
    if ($listed.Count -eq 0) { Fail 'the release payload manifest is empty.' }
    $allItems = @(Get-ChildItem -LiteralPath $Root -Recurse -Force)
    if (@($allItems | Where-Object {
            $_.Attributes -band [IO.FileAttributes]::ReparsePoint
        }).Count -ne 0) {
        Fail 'the release payload contains a reparse point.'
    }
    $receiptPath = Join-Path $rootFull '.archive.sha256'
    $actualFiles = @($allItems | Where-Object {
        -not $_.PSIsContainer -and $_.FullName -cne $manifestItem.FullName -and
            $_.FullName -cne $receiptPath
    })
    foreach ($item in $actualFiles) {
        $relative = $item.FullName.Substring($rootPrefix.Length).Replace('\', '/')
        if (-not $listed.ContainsKey($relative)) {
            Fail "release payload contains an unlisted file: $relative"
        }
    }
    if ($actualFiles.Count -ne $listed.Count) {
        Fail 'the release payload inventory differs from its manifest.'
    }
}

function Get-SoundtrackContentHash([string]$Root) {
    $manifestPath = Join-Path $Root 'MANIFEST.sha256'
    $contentLines = New-Object 'Collections.Generic.List[string]'
    $hasLicense = $false
    $mp3Count = 0
    foreach ($line in [IO.File]::ReadAllLines($manifestPath)) {
        $match = [regex]::Match($line, '^([0-9a-f]{64})  ([A-Za-z0-9._/-]+)$')
        if (-not $match.Success) { Fail 'the release payload manifest is malformed.' }
        $relative = $match.Groups[2].Value
        if (-not $relative.StartsWith('radio/', [StringComparison]::Ordinal)) { continue }
        $contentLines.Add($line)
        if ($relative -ceq 'radio/ASSET-LICENSE.txt') { $hasLicense = $true }
        if ($relative.EndsWith('.mp3', [StringComparison]::Ordinal)) { $mp3Count++ }
    }
    if (-not $hasLicense -or $mp3Count -lt 1) {
        Fail 'the soundtrack manifest does not contain licensed audio content.'
    }
    $bytes = [Text.Encoding]::ASCII.GetBytes(
        ([string]::Join("`n", $contentLines) + "`n"))
    $hasher = [Security.Cryptography.SHA256]::Create()
    try {
        $digest = [BitConverter]::ToString($hasher.ComputeHash($bytes))
        return $digest.Replace('-', '').ToLowerInvariant()
    } finally {
        $hasher.Dispose()
    }
}

function Assert-SafeArchiveMembers([string]$ArchivePath, [string]$ExpectedRoot) {
    $verbose = @(& tar -tvzf $ArchivePath)
    if ($LASTEXITCODE -ne 0 -or $verbose.Count -eq 0) {
        Fail 'the release tar archive could not be inspected.'
    }
    foreach ($entry in $verbose) {
        if ($entry -notmatch '^[-d]' -or $entry.Contains(' -> ') -or $entry.Contains(' link to ')) {
            Fail 'the release tar archive contains a non-file or link member.'
        }
    }
    $members = @(& tar -tzf $ArchivePath)
    if ($LASTEXITCODE -ne 0 -or $members.Count -eq 0) {
        Fail 'the release tar archive could not be listed.'
    }
    foreach ($member in $members) {
        if ($member.Contains('\') -or $member.Contains('//') -or
            $member -notmatch '^[A-Za-z0-9._/-]+$' -or
            @($member -split '/' | Where-Object { $_ -in @('.', '..') }).Count -ne 0 -or
            -not ($member -ceq $ExpectedRoot -or $member.StartsWith("$ExpectedRoot/"))) {
            Fail 'the release tar archive contains an unsafe member path.'
        }
    }
}

function Assert-SafeZipMembers([string]$ArchivePath, [string]$ExpectedRoot) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive = [IO.Compression.ZipFile]::OpenRead($ArchivePath)
    try {
        if ($archive.Entries.Count -eq 0) { Fail 'the release ZIP archive is empty.' }
        $seen = New-Object 'Collections.Generic.HashSet[string]' `
            ([StringComparer]::OrdinalIgnoreCase)
        [long]$totalLength = 0
        foreach ($entry in $archive.Entries) {
            $name = $entry.FullName
            if ([string]::IsNullOrEmpty($name) -or $name.Contains('\') -or
                $name.Contains('//') -or $name -notmatch '^[A-Za-z0-9._/-]+$' -or
                @($name -split '/' | Where-Object { $_ -in @('.', '..') }).Count -ne 0 -or
                -not ($name -ceq $ExpectedRoot -or $name.StartsWith("$ExpectedRoot/"))) {
                Fail 'the release ZIP archive contains an unsafe member path.'
            }
            if (-not $seen.Add($name)) {
                Fail 'the release ZIP archive contains a duplicate member path.'
            }
            $unixKind = ($entry.ExternalAttributes -shr 16) -band 0xF000
            $isDirectory = $name.EndsWith('/')
            if (($isDirectory -and $unixKind -notin @(0, 0x4000)) -or
                (-not $isDirectory -and $unixKind -notin @(0, 0x8000))) {
                Fail 'the release ZIP archive contains a non-file member.'
            }
            $totalLength += $entry.Length
            if ($entry.Length -gt 512MB -or $totalLength -gt 1GB) {
                Fail 'the release ZIP archive expands beyond its size budget.'
            }
        }
    } finally {
        $archive.Dispose()
    }
}

function Install-ReleasePayload(
    [string]$ArchivePath,
    [string]$Destination,
    [string]$ExpectedRoot,
    [string]$ArchiveHash,
    [string]$ExpectedTag,
    [string]$ExpectedKind,
    [string]$ExpectedTarget,
    [string]$ExpectedContentHash = '',
    [string]$ExpectedRevision = ''
) {
    if (-not (Test-InstallMarker $NuminousHome)) {
        Fail 'release installation requires a marked install root.'
    }
    $stage = Join-Path $NuminousHome ('.release-stage-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $stage | Out-Null
    try {
        if ($ArchivePath.EndsWith('.zip', [StringComparison]::OrdinalIgnoreCase)) {
            Assert-SafeZipMembers $ArchivePath $ExpectedRoot
            Expand-Archive -LiteralPath $ArchivePath -DestinationPath $stage
        } elseif ($ArchivePath.EndsWith('.tar.gz', [StringComparison]::OrdinalIgnoreCase)) {
            Assert-SafeArchiveMembers $ArchivePath $ExpectedRoot
            Invoke-Checked 'extracting the release tar archive' {
                tar -xzf $ArchivePath -C $stage
            }
        } else {
            Fail 'the release archive has an unsupported extension.'
        }
        $newTree = Join-Path $stage $ExpectedRoot
        Assert-PayloadManifest $newTree
        $metadataPath = Join-Path $newTree 'RELEASE.json'
        $metadata = Get-Content -Raw -LiteralPath $metadataPath | ConvertFrom-Json
        if ($metadata.schema -cne 'numinous.release' -or $metadata.schemaVersion -ne 1 -or
            $metadata.tag -cne $ExpectedTag -or $metadata.kind -cne $ExpectedKind -or
            $metadata.target -cne $ExpectedTarget) {
            Fail 'the release metadata does not match the requested payload.'
        }
        if ($ExpectedRevision -and $metadata.commit -cne $ExpectedRevision) {
            Fail 'the release metadata does not match the authenticated revision.'
        }
        if ($ExpectedContentHash -and
            (Get-SoundtrackContentHash $newTree) -cne $ExpectedContentHash) {
            Fail 'the soundtrack content checksum does not match the verified payload.'
        }
        [IO.File]::WriteAllText(
            (Join-Path $newTree '.archive.sha256'),
            "$ArchiveHash`r`n",
            (New-Object Text.UTF8Encoding($false)))
        Remove-DirectoryOrJunction $Destination
        Move-Item -LiteralPath $newTree -Destination $Destination
    } finally {
        Remove-DirectoryOrJunction $stage
    }
}

# Remove a tree without following any reparse point found inside it.
function Remove-DirectoryOrJunction([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path)) { return }
    $item = Get-Item -LiteralPath $Path -Force
    if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
        if ($item.PSIsContainer) {
            [IO.Directory]::Delete($Path, $false)
        } else {
            [IO.File]::Delete($Path)
        }
        return
    }
    if (-not $item.PSIsContainer) {
        Remove-Item -LiteralPath $Path -Force
        return
    }
    foreach ($child in Get-ChildItem -LiteralPath $Path -Force) {
        Remove-DirectoryOrJunction $child.FullName
    }
    Remove-Item -LiteralPath $Path -Force
}

function Test-DirectoryEmpty([string]$Path) {
    return @(Get-ChildItem -LiteralPath $Path -Force).Count -eq 0
}

function New-RustupStage([string]$Parent) {
    $parentItem = Get-Item -LiteralPath $Parent -Force -ErrorAction Stop
    if (-not $parentItem.PSIsContainer -or
        ($parentItem.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        Fail 'rustup staging requires a private ordinary install directory.'
    }
    $parentAcl = Get-Acl -LiteralPath $Parent
    if (-not $parentAcl.AreAccessRulesProtected) {
        Fail 'rustup staging requires a protected install directory.'
    }

    for ($attempt = 0; $attempt -lt 8; $attempt++) {
        $stage = Join-Path $Parent ('.rustup-stage-' + [Guid]::NewGuid().ToString('N'))
        if (Test-Path -LiteralPath $stage) { continue }
        New-Item -ItemType Directory -Path $stage -ErrorAction Stop | Out-Null
        Protect-InstallDirectory $stage
        $item = Get-Item -LiteralPath $stage -Force
        $acl = Get-Acl -LiteralPath $stage
        if ($item.PSIsContainer -and
            -not ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -and
            $acl.AreAccessRulesProtected) {
            return $stage
        }
        Remove-DirectoryOrJunction $stage
        Fail 'rustup staging could not establish a private ordinary directory.'
    }
    Fail 'rustup staging could not allocate a unique directory.'
}

function Complete-StagedFile([string]$Stage, [string]$Destination) {
    $backup = Join-Path (Split-Path -Parent $Destination) `
        ('.numinous-' + [Guid]::NewGuid().ToString('N') + '.old')
    try {
        $item = Get-Item -LiteralPath $Destination -Force -ErrorAction SilentlyContinue
        if ($null -eq $item) {
            [IO.File]::Move($Stage, $Destination)
            return
        }
        if ($item.PSIsContainer -or
            ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            Fail "refusing an unsafe file destination: $Destination"
        }
        [IO.File]::Replace($Stage, $Destination, $backup, $true)
        Remove-Item -LiteralPath $backup -Force
    } finally {
        Remove-Item -LiteralPath $Stage -Force -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $backup -Force -ErrorAction SilentlyContinue
    }
}

function Publish-Bytes([byte[]]$Bytes, [string]$Destination) {
    $directory = Split-Path -Parent $Destination
    $stage = Join-Path $directory ('.numinous-' + [Guid]::NewGuid().ToString('N') + '.tmp')
    try {
        $stream = [IO.File]::Open(
            $stage,
            [IO.FileMode]::CreateNew,
            [IO.FileAccess]::Write,
            [IO.FileShare]::None)
        try {
            $stream.Write($Bytes, 0, $Bytes.Length)
            $stream.Flush($true)
        } finally {
            $stream.Dispose()
        }
        Complete-StagedFile $stage $Destination
    } finally {
        Remove-Item -LiteralPath $stage -Force -ErrorAction SilentlyContinue
    }
}

function Publish-File([string]$Source, [string]$Destination) {
    $directory = Split-Path -Parent $Destination
    $stage = Join-Path $directory ('.numinous-' + [Guid]::NewGuid().ToString('N') + '.tmp')
    try {
        $sourceStream = [IO.File]::Open(
            $Source,
            [IO.FileMode]::Open,
            [IO.FileAccess]::Read,
            [IO.FileShare]::Read)
        try {
            $destinationStream = [IO.File]::Open(
                $stage,
                [IO.FileMode]::CreateNew,
                [IO.FileAccess]::Write,
                [IO.FileShare]::None)
            try {
                $sourceStream.CopyTo($destinationStream)
                $destinationStream.Flush($true)
            } finally {
                $destinationStream.Dispose()
            }
        } finally {
            $sourceStream.Dispose()
        }
        Complete-StagedFile $stage $Destination
    } finally {
        Remove-Item -LiteralPath $stage -Force -ErrorAction SilentlyContinue
    }
}

function Test-FailedPublicationCleanup([string]$Directory) {
    $source = Join-Path $Directory 'cleanup-source.bin'
    $destination = Join-Path $Directory 'failed-publication.bin'
    [IO.File]::WriteAllText($source, 'source')
    New-Item -ItemType Directory -Path $destination | Out-Null
    $rejected = $false
    try { Publish-File $source $destination } catch { $rejected = $true }
    if (-not $rejected) {
        Fail 'publication self-test: an unsafe destination was unexpectedly published.'
    }
    if (-not (Test-Path -LiteralPath $destination -PathType Container) -or
        @(Get-ChildItem -LiteralPath $Directory -Filter '.numinous-*.tmp' -Force).Count -ne 0) {
        Fail 'publication self-test: failed publication left staged state.'
    }
}

function Protect-InstallMarkerPayload([string]$Root) {
    Add-Type -AssemblyName System.Security
    $encoding = New-Object Text.UTF8Encoding($false)
    $rootBytes = $encoding.GetBytes([IO.Path]::GetFullPath($Root))
    $entropy = $encoding.GetBytes($InstallMarkerText)
    $protected = [Security.Cryptography.ProtectedData]::Protect(
        $rootBytes,
        $entropy,
        [Security.Cryptography.DataProtectionScope]::CurrentUser)
    return [Convert]::ToBase64String($protected)
}

function Test-LegacyInstallMarker([string]$Root) {
    $marker = Join-Path $Root $InstallMarkerName
    if (-not (Test-Path -LiteralPath $marker -PathType Leaf)) { return $false }
    $item = Get-Item -LiteralPath $marker -Force
    if (($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or $item.Length -gt 64) {
        return $false
    }
    $content = [IO.File]::ReadAllText($marker)
    return $content -ceq $LegacyInstallMarkerText -or
        $content -ceq "$LegacyInstallMarkerText`n" -or
        $content -ceq "$LegacyInstallMarkerText`r`n"
}

function Test-InstallMarker([string]$Root) {
    $marker = Join-Path $Root $InstallMarkerName
    if (-not (Test-Path -LiteralPath $marker -PathType Leaf)) { return $false }
    $item = Get-Item -LiteralPath $marker -Force
    if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { return $false }
    if ($item.Length -gt 4096) { return $false }
    $lines = @([IO.File]::ReadAllLines($marker))
    if ($lines.Count -ne 2 -or $lines[0] -cne $InstallMarkerText) { return $false }
    try {
        Add-Type -AssemblyName System.Security
        $encoding = New-Object Text.UTF8Encoding($false)
        $protected = [Convert]::FromBase64String($lines[1])
        $entropy = $encoding.GetBytes($InstallMarkerText)
        $rootBytes = [Security.Cryptography.ProtectedData]::Unprotect(
            $protected,
            $entropy,
            [Security.Cryptography.DataProtectionScope]::CurrentUser)
        $claimedRoot = $encoding.GetString($rootBytes)
        return $claimedRoot -ieq [IO.Path]::GetFullPath($Root)
    } catch {
        return $false
    }
}

function Write-InstallMarker([string]$Root) {
    $marker = Join-Path $Root $InstallMarkerName
    if (Test-Path -LiteralPath $marker) {
        $item = Get-Item -LiteralPath $marker -Force
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            Fail 'the install-root marker must not be a reparse point.'
        }
    }
    $encoding = New-Object Text.UTF8Encoding($false)
    $payload = Protect-InstallMarkerPayload $Root
    Publish-Bytes ($encoding.GetBytes("$InstallMarkerText`r`n$payload`r`n")) $marker
}

function Test-LegacyInstallRoot([string]$Root) {
    if (-not (Test-Path -LiteralPath $Root -PathType Container)) {
        return $false
    }
    $children = @(Get-ChildItem -LiteralPath $Root -Force)
    if ($children.Count -lt 2 -or $children.Count -gt 3 -or
        @($children | Where-Object { $_.Name -notin @('src', 'bin', $InstallMarkerName) }).Count -ne 0 -or
        @($children | Where-Object {
            $_.Name -in @('src', 'bin') -and
                (-not $_.PSIsContainer -or ($_.Attributes -band [IO.FileAttributes]::ReparsePoint))
        }).Count -ne 0) {
        return $false
    }
    if ((Test-Path -LiteralPath (Join-Path $Root $InstallMarkerName)) -and
        -not (Test-LegacyInstallMarker $Root)) {
        return $false
    }
    $manifest = Get-Item -LiteralPath (Join-Path $Root 'src\Cargo.toml') -Force -ErrorAction SilentlyContinue
    if ($null -eq $manifest -or $manifest.PSIsContainer -or
        ($manifest.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        return $false
    }
    foreach ($binary in $Binaries) {
        $item = Get-Item -LiteralPath (Join-Path $Root "bin\$binary") -Force -ErrorAction SilentlyContinue
        if ($null -eq $item -or $item.PSIsContainer -or
            ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            return $false
        }
    }
    return $true
}

function Test-InstallRootClaimable(
    [string]$Root,
    [string]$DefaultRoot = (Join-Path $HOME '.numinous'),
    [bool]$AllowLegacy = $false
) {
    return (Test-InstallMarker $Root) -or
        (Test-DirectoryEmpty $Root) -or
        ($AllowLegacy -and
            [IO.Path]::GetFullPath($Root) -ieq [IO.Path]::GetFullPath($DefaultRoot) -and
            (Test-LegacyInstallRoot $Root))
}

function Initialize-InstallRoot(
    [string]$Root = $NuminousHome,
    [string]$DefaultRoot = (Join-Path $HOME '.numinous'),
    [bool]$AllowLegacy = [bool]$AdoptLegacy
) {
    $Root = Resolve-InstallRoot $Root $HOME
    if (Test-Path -LiteralPath $Root) {
        $isLegacy = [IO.Path]::GetFullPath($Root) -ieq [IO.Path]::GetFullPath($DefaultRoot) -and
            (Test-LegacyInstallRoot $Root)
        if ($isLegacy -and -not $AllowLegacy) {
            Fail 'a legacy default install needs explicit -AdoptLegacy consent before migration.'
        }
        if (-not (Test-InstallRootClaimable $Root $DefaultRoot $AllowLegacy)) {
            Fail 'NUMINOUS_HOME exists but is not a marked Numinous install root. Download a fresh release archive, or run the installer with NUMINOUS_HOME set to a separate empty directory. Keep the existing tree intact.'
        }
    } else {
        New-Item -ItemType Directory -Path $Root | Out-Null
    }
    $rechecked = Resolve-InstallRoot $Root $HOME
    if ($rechecked -ine $Root) {
        Fail 'NUMINOUS_HOME changed while the installer was starting.'
    }
    if (-not (Test-InstallRootClaimable $Root $DefaultRoot $AllowLegacy)) {
        Fail 'NUMINOUS_HOME contents changed while the installer was starting.'
    }
    Protect-InstallDirectory $Root
    Write-InstallMarker $Root
}

function Remove-ValidatedInstallRoot(
    [string]$Root,
    [string]$DefaultRoot = (Join-Path $HOME '.numinous'),
    [bool]$AllowLegacy = [bool]$AdoptLegacy
) {
    $resolved = Resolve-InstallRoot $Root $HOME
    if (-not (Test-Path -LiteralPath $resolved)) { return }
    $marked = Test-InstallMarker $resolved
    $isDefault = $resolved -ieq [IO.Path]::GetFullPath($DefaultRoot)
    $legacy = $isDefault -and (Test-LegacyInstallRoot $resolved)
    if ($legacy -and -not $AllowLegacy) {
        Fail 'a legacy default install needs explicit -AdoptLegacy consent before removal.'
    }
    if (-not $marked -and -not ($legacy -and $AllowLegacy)) {
        Fail "refusing to remove an unmarked install root: $resolved"
    }
    $rechecked = Resolve-InstallRoot $resolved $HOME
    if ($rechecked -ine $resolved -or
        ($marked -and -not (Test-InstallMarker $resolved)) -or
        ($legacy -and -not (Test-LegacyInstallRoot $resolved))) {
        Fail 'the install root changed during uninstall.'
    }
    if ($marked) {
        Remove-DirectoryOrJunction $resolved
        return
    }
    Remove-DirectoryOrJunction (Join-Path $resolved 'src')
    Remove-DirectoryOrJunction (Join-Path $resolved 'bin')
    Remove-Item -LiteralPath (Join-Path $resolved $InstallMarkerName) `
        -Force -ErrorAction SilentlyContinue
    if (-not (Test-DirectoryEmpty $resolved)) {
        Fail 'the legacy install root gained unexpected contents during uninstall.'
    }
    Remove-Item -LiteralPath $resolved -Force
}

# Read the user Path exactly as stored (no expansion), so editing it never
# hardcodes the expanded value of someone else's %VAR% entries.
function Get-UserPathRaw([Microsoft.Win32.RegistryKey]$Key) {
    return [string]$Key.GetValue(
        'Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
}

# Put one directory first while preserving every unrelated raw entry exactly as
# written. Expanding only for comparison avoids baking environment-variable
# values into the stored user Path.
function Promote-PathEntry([string]$Current, [string]$Dir) {
    $target = $Dir.TrimEnd('\')
    $kept = @()
    foreach ($part in ($Current -split ';')) {
        if ($part -eq '') { continue }
        $expanded = [Environment]::ExpandEnvironmentVariables($part).TrimEnd('\')
        if ($expanded -ine $target) { $kept += $part }
    }
    return (@($Dir) + $kept) -join ';'
}

# PowerShell can return every matching executable even without -All. Select the
# first PATH match explicitly so a valid promoted install is not mistaken for
# the stale fallback that follows it.
function Select-FirstCommandSource([object[]]$Commands) {
    if ($null -eq $Commands -or $Commands.Count -eq 0) {
        Fail 'PATH verification could not resolve the numinous command.'
    }
    return [string]$Commands[0].Source
}

function Add-UserPath([string]$Dir) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
    try {
        $current = Get-UserPathRaw $key
        $kind = [Microsoft.Win32.RegistryValueKind]::ExpandString
        if ($key.GetValueNames() -contains 'Path') { $kind = $key.GetValueKind('Path') }
        $promoted = Promote-PathEntry $current $Dir
        if ($promoted -ceq $current) { return $false }
        $key.SetValue('Path', $promoted, $kind)
        return $true
    } finally {
        $key.Close()
    }
}

function Get-ShellFolder([Environment+SpecialFolder]$Folder) {
    $directory = [Environment]::GetFolderPath($Folder)
    if ([string]::IsNullOrWhiteSpace($directory) -or
        -not (Test-Path -LiteralPath $directory -PathType Container)) {
        return ''
    }
    return [IO.Path]::GetFullPath($directory)
}

function Get-DesktopDirectory {
    return Get-ShellFolder ([Environment+SpecialFolder]::DesktopDirectory)
}

function Get-StartMenuDirectory {
    return Get-ShellFolder ([Environment+SpecialFolder]::Programs)
}

function Read-ShellShortcut([string]$Path) {
    $shell = New-Object -ComObject WScript.Shell
    return $shell.CreateShortcut($Path)
}

function Test-SameFilesystemPath([string]$Left, [string]$Right) {
    try {
        $leftPath = (Get-Item -LiteralPath $Left -Force -ErrorAction Stop).FullName
        $rightPath = (Get-Item -LiteralPath $Right -Force -ErrorAction Stop).FullName
        return $leftPath -ieq $rightPath
    } catch {
        if (-not [IO.Path]::IsPathRooted($Left) -or
            -not [IO.Path]::IsPathRooted($Right)) {
            return $false
        }
        try {
            return [IO.Path]::GetFullPath($Left) -ieq [IO.Path]::GetFullPath($Right)
        } catch {
            return $false
        }
    }
}

function Install-ShellShortcut(
    [string]$ShortcutDirectory,
    [string]$LocationName,
    [string]$TargetPath,
    [string]$WorkingDirectory
) {
    if ([string]::IsNullOrWhiteSpace($ShortcutDirectory)) {
        Say "$LocationName was skipped because Windows did not report its folder."
        return $false
    }
    if (-not (Test-Path -LiteralPath $TargetPath -PathType Leaf)) {
        Fail "the $LocationName target is not an installed app."
    }
    $shortcutPath = Join-Path $ShortcutDirectory $ShellShortcutName
    if (Test-Path -LiteralPath $shortcutPath) {
        $item = Get-Item -LiteralPath $shortcutPath -Force
        if ($item.PSIsContainer -or
            ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            Say "$LocationName was skipped because $shortcutPath is not an ordinary file."
            return $false
        }
        try {
            $existing = Read-ShellShortcut $shortcutPath
            $managed = $existing.Description -ceq $ShellShortcutDescription
            $sameTarget = Test-SameFilesystemPath $existing.TargetPath $TargetPath
        } catch {
            Say "$LocationName was skipped because the existing $shortcutPath could not be read."
            return $false
        }
        if (-not $managed -and -not $sameTarget) {
            Say "$LocationName was skipped because $shortcutPath belongs to something else."
            return $false
        }
    }

    $stage = Join-Path $ShortcutDirectory (
        '.Numinous-' + [Guid]::NewGuid().ToString('N') + '.lnk')
    try {
        $shortcut = Read-ShellShortcut $stage
        $shortcut.TargetPath = $TargetPath
        $shortcut.WorkingDirectory = $WorkingDirectory
        $shortcut.IconLocation = "$TargetPath,0"
        $shortcut.Description = $ShellShortcutDescription
        $shortcut.Save()
        $published = Read-ShellShortcut $stage
        if (-not (Test-SameFilesystemPath $published.TargetPath $TargetPath) -or
            -not (Test-SameFilesystemPath `
                $published.WorkingDirectory $WorkingDirectory) -or
            $published.Description -cne $ShellShortcutDescription) {
            Fail "the staged $LocationName did not preserve its launch contract."
        }
        Move-Item -LiteralPath $stage -Destination $shortcutPath -Force
    } finally {
        Remove-Item -LiteralPath $stage -Force -ErrorAction SilentlyContinue
    }
    Say "${LocationName}: $shortcutPath"
    return $true
}

function Remove-ShellShortcut(
    [string]$ShortcutDirectory,
    [string]$LocationName,
    [string]$TargetPath
) {
    if ([string]::IsNullOrWhiteSpace($ShortcutDirectory)) { return }
    $shortcutPath = Join-Path $ShortcutDirectory $ShellShortcutName
    if (-not (Test-Path -LiteralPath $shortcutPath)) { return }
    $item = Get-Item -LiteralPath $shortcutPath -Force
    if ($item.PSIsContainer -or
        ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        Say "Keeping ${LocationName}: $shortcutPath is not an ordinary installer shortcut."
        return
    }
    try {
        $shortcut = Read-ShellShortcut $shortcutPath
        $owned = $shortcut.Description -ceq $ShellShortcutDescription -and
            (Test-SameFilesystemPath $shortcut.TargetPath $TargetPath)
    } catch {
        $owned = $false
    }
    if ($owned) {
        Remove-Item -LiteralPath $shortcutPath -Force
    } else {
        Say "Keeping ${LocationName}: $shortcutPath is no longer installer-owned."
    }
}

function Install-WindowsLaunchers([string]$TargetPath, [string]$WorkingDirectory) {
    [void](Install-ShellShortcut (Get-DesktopDirectory) 'Desktop shortcut' `
        $TargetPath $WorkingDirectory)
    [void](Install-ShellShortcut (Get-StartMenuDirectory) 'Start menu shortcut' `
        $TargetPath $WorkingDirectory)
}

function Remove-WindowsLaunchers([string]$TargetPath) {
    Remove-ShellShortcut (Get-DesktopDirectory) 'Desktop shortcut' $TargetPath
    Remove-ShellShortcut (Get-StartMenuDirectory) 'Start menu shortcut' $TargetPath
}

function Install-UninstallRegistration(
    [string]$CliPath,
    [string]$RegistryPath = $UninstallRegistryPath,
    [string]$DisplayVersion = ''
) {
    if (-not (Test-Path -LiteralPath $CliPath -PathType Leaf)) {
        Fail 'the Windows uninstall registration target is not an installed CLI.'
    }
    if (Test-Path -LiteralPath $RegistryPath) {
        $existing = Get-ItemProperty -LiteralPath $RegistryPath
        $managed = $existing.$UninstallRegistryOwnerName -eq 1 -and
            $existing.DisplayName -ceq 'Numinous'
        $sameInstall = $managed -and
            (Test-SameFilesystemPath $existing.InstallLocation $NuminousHome)
        # A managed entry whose directory is gone is the remnant of an install
        # that no longer exists. Another install that is still on disk keeps
        # its registration.
        $location = [string]$existing.InstallLocation
        $deadManaged = $managed -and
            -not [string]::IsNullOrWhiteSpace($location) -and
            -not (Test-Path -LiteralPath $location)
        if (-not $sameInstall -and -not $deadManaged) {
            Say 'Windows Installed Apps registration belongs to something else and was preserved.'
            return $false
        }
    }
    if ([string]::IsNullOrWhiteSpace($DisplayVersion)) {
        $versionOutput = (& $CliPath --version | Out-String).Trim()
        $DisplayVersion = $versionOutput -replace '^numinous\s+', ''
    }
    if ($DisplayVersion -notmatch `
            '^[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$') {
        Fail 'the installed CLI returned an invalid version for Windows registration.'
    }
    $uninstallCommand = '"' + $CliPath + '" uninstall'
    $displayIcon = '"' + (Join-Path $BinDir 'numinous-app.exe') + '",0'
    [void](New-Item -Path $RegistryPath -Force)
    Set-ItemProperty -LiteralPath $RegistryPath -Name DisplayName -Value 'Numinous'
    Set-ItemProperty -LiteralPath $RegistryPath -Name DisplayVersion -Value $DisplayVersion
    Set-ItemProperty -LiteralPath $RegistryPath -Name DisplayIcon -Value $displayIcon
    Set-ItemProperty -LiteralPath $RegistryPath -Name InstallLocation -Value $NuminousHome
    Set-ItemProperty -LiteralPath $RegistryPath -Name Publisher -Value 'blisspixel'
    Set-ItemProperty -LiteralPath $RegistryPath -Name URLInfoAbout -Value $RepoUrl
    Set-ItemProperty -LiteralPath $RegistryPath -Name UninstallString -Value $uninstallCommand
    Set-ItemProperty -LiteralPath $RegistryPath -Name QuietUninstallString -Value $uninstallCommand
    [void](New-ItemProperty -LiteralPath $RegistryPath -Name NoModify `
        -Value 1 -PropertyType DWord -Force)
    [void](New-ItemProperty -LiteralPath $RegistryPath -Name NoRepair `
        -Value 1 -PropertyType DWord -Force)
    [void](New-ItemProperty -LiteralPath $RegistryPath -Name $UninstallRegistryOwnerName `
        -Value 1 -PropertyType DWord -Force)
    return $true
}

function Remove-UninstallRegistration(
    [string]$CliPath,
    [string]$RegistryPath = $UninstallRegistryPath
) {
    if (-not (Test-Path -LiteralPath $RegistryPath)) { return }
    $entry = Get-ItemProperty -LiteralPath $RegistryPath
    $expectedCommand = '"' + $CliPath + '" uninstall'
    $owned = $entry.$UninstallRegistryOwnerName -eq 1 -and
        $entry.DisplayName -ceq 'Numinous' -and
        $entry.UninstallString -ceq $expectedCommand -and
        (Test-SameFilesystemPath $entry.InstallLocation $NuminousHome)
    if ($owned) {
        Remove-Item -LiteralPath $RegistryPath -Force
    } else {
        Say 'Keeping the Windows Installed Apps entry because it is no longer installer-owned.'
    }
}

function Test-WindowsLaunchers {
    param([string]$Root)
    $desktop = Join-Path $Root 'desktop'
    $startMenu = Join-Path $Root 'start-menu'
    $firstBin = Join-Path $Root 'first-bin'
    $secondBin = Join-Path $Root 'second-bin'
    New-Item -ItemType Directory `
        -Path $desktop, $startMenu, $firstBin, $secondBin | Out-Null
    $firstTarget = Join-Path $firstBin 'numinous-app.exe'
    $secondTarget = Join-Path $secondBin 'numinous-app.exe'
    [IO.File]::WriteAllText($firstTarget, 'first')
    [IO.File]::WriteAllText($secondTarget, 'second')

    [void](Install-ShellShortcut $desktop 'Desktop shortcut' $firstTarget $firstBin)
    [void](Install-ShellShortcut $startMenu 'Start menu shortcut' $firstTarget $firstBin)
    $path = Join-Path $desktop $ShellShortcutName
    $startPath = Join-Path $startMenu $ShellShortcutName
    $created = Read-ShellShortcut $path
    if (-not (Test-SameFilesystemPath $created.TargetPath $firstTarget) -or
        -not (Test-SameFilesystemPath $created.WorkingDirectory $firstBin) -or
        $created.Description -cne $ShellShortcutDescription) {
        Fail 'Windows launcher self-test: the shortcut launch contract is incomplete.'
    }
    $startCreated = Read-ShellShortcut $startPath
    if (-not (Test-SameFilesystemPath $startCreated.TargetPath $firstTarget)) {
        Fail 'Windows launcher self-test: the Start menu shortcut is incomplete.'
    }
    [void](Install-ShellShortcut $desktop 'Desktop shortcut' $secondTarget $secondBin)
    [void](Install-ShellShortcut $startMenu 'Start menu shortcut' $secondTarget $secondBin)
    $updated = Read-ShellShortcut $path
    if (-not (Test-SameFilesystemPath $updated.TargetPath $secondTarget)) {
        Fail 'Windows launcher self-test: an installer-owned shortcut did not update.'
    }
    Remove-Item -LiteralPath $secondTarget -Force
    Remove-ShellShortcut $desktop 'Desktop shortcut' $secondTarget
    Remove-ShellShortcut $startMenu 'Start menu shortcut' $secondTarget
    if ((Test-Path -LiteralPath $path) -or (Test-Path -LiteralPath $startPath)) {
        Fail 'Windows launcher self-test: uninstall kept an installer-owned shortcut.'
    }

    $personal = Read-ShellShortcut $path
    $personal.TargetPath = $firstTarget
    $personal.Description = 'personal shortcut'
    $personal.Save()
    [IO.File]::WriteAllText($secondTarget, 'second')
    if (Install-ShellShortcut $desktop 'Desktop shortcut' $secondTarget $secondBin) {
        Fail 'Windows launcher self-test: an unrelated shortcut was replaced.'
    }
    Remove-ShellShortcut $desktop 'Desktop shortcut' $secondTarget
    $preserved = Read-ShellShortcut $path
    if (-not (Test-SameFilesystemPath $preserved.TargetPath $firstTarget) -or
        $preserved.Description -cne 'personal shortcut') {
        Fail 'Windows launcher self-test: an unrelated shortcut changed.'
    }
    Say 'Windows desktop and Start menu launcher lifecycle: pass.'
}

function Test-UninstallRegistration {
    param([string]$Root)
    $registryPath = 'HKCU:\Software\NuminousInstallerTest-' + `
        [Guid]::NewGuid().ToString('N')
    $cli = Join-Path $Root 'registration-bin\numinous.exe'
    New-Item -ItemType Directory -Path (Split-Path -Parent $cli) | Out-Null
    [IO.File]::WriteAllText($cli, 'binary')
    $oldHome = $script:NuminousHome
    $oldBin = $script:BinDir
    $script:NuminousHome = $Root
    $script:BinDir = Split-Path -Parent $cli
    try {
        [void](Install-UninstallRegistration $cli $registryPath '1.2.3-alpha.4+win.1')
        $command = '"' + $cli + '" uninstall'
        $displayIcon = '"' + (Join-Path $script:BinDir 'numinous-app.exe') + '",0'
        $entry = Get-ItemProperty -LiteralPath $registryPath
        if ($entry.DisplayName -cne 'Numinous' -or
            $entry.DisplayVersion -cne '1.2.3-alpha.4+win.1' -or
            $entry.DisplayIcon -cne $displayIcon -or
            $entry.UninstallString -cne $command -or
            $entry.$UninstallRegistryOwnerName -ne 1 -or
            -not (Test-SameFilesystemPath $entry.InstallLocation $Root)) {
            Fail 'uninstall registration self-test: the Installed Apps contract is incomplete.'
        }
        Remove-UninstallRegistration $cli $registryPath
        if (Test-Path -LiteralPath $registryPath) {
            Fail 'uninstall registration self-test: an owned entry was retained.'
        }
        [void](New-Item -Path $registryPath -Force)
        Set-ItemProperty -LiteralPath $registryPath -Name DisplayName -Value 'Numinous'
        Set-ItemProperty -LiteralPath $registryPath -Name InstallLocation -Value $Root
        Set-ItemProperty -LiteralPath $registryPath -Name UninstallString -Value 'personal'
        if (Install-UninstallRegistration $cli $registryPath '1.2.3') {
            Fail 'uninstall registration self-test: an unmarked collision was replaced.'
        }
        Remove-UninstallRegistration $cli $registryPath
        $collision = Get-ItemProperty -LiteralPath $registryPath
        if ($collision.UninstallString -cne 'personal') {
            Fail 'uninstall registration self-test: an unmarked collision changed.'
        }
        Remove-Item -LiteralPath $registryPath -Force
        $gone = Join-Path $Root 'gone-install'
        [void](New-Item -Path $registryPath -Force)
        Set-ItemProperty -LiteralPath $registryPath -Name DisplayName -Value 'Numinous'
        Set-ItemProperty -LiteralPath $registryPath -Name InstallLocation -Value $gone
        Set-ItemProperty -LiteralPath $registryPath -Name UninstallString -Value 'stale'
        [void](New-ItemProperty -LiteralPath $registryPath -Name $UninstallRegistryOwnerName `
            -Value 1 -PropertyType DWord -Force)
        if (-not (Install-UninstallRegistration $cli $registryPath '1.2.3')) {
            Fail 'uninstall registration self-test: a managed entry whose install is gone was kept.'
        }
        $replaced = Get-ItemProperty -LiteralPath $registryPath
        if ($replaced.UninstallString -cne $command -or
            -not (Test-SameFilesystemPath $replaced.InstallLocation $Root)) {
            Fail 'uninstall registration self-test: a dead managed entry was not claimed.'
        }
        $other = Join-Path $Root 'other-install'
        New-Item -ItemType Directory -Path $other | Out-Null
        Set-ItemProperty -LiteralPath $registryPath -Name InstallLocation -Value $other
        Set-ItemProperty -LiteralPath $registryPath -Name UninstallString -Value 'other-install'
        if (Install-UninstallRegistration $cli $registryPath '1.2.3') {
            Fail 'uninstall registration self-test: another existing install was replaced.'
        }
        $preservedOther = Get-ItemProperty -LiteralPath $registryPath
        if ($preservedOther.UninstallString -cne 'other-install') {
            Fail 'uninstall registration self-test: another existing install changed.'
        }
        Say 'Windows Installed Apps registration and cleanup: pass.'
    } finally {
        $script:NuminousHome = $oldHome
        $script:BinDir = $oldBin
        Remove-Item -LiteralPath $registryPath -Force -ErrorAction SilentlyContinue
    }
}

function Test-PathPromotion {
    $target = 'C:\Users\Player\.numinous\bin'
    $stale = 'C:\Users\Player\.cargo\bin'
    $other = '%LOCALAPPDATA%\Programs\Tools'
    $actual = Promote-PathEntry "$stale;$target\;$other;$TARGET" $target
    $parts = @($actual -split ';')
    if ($parts[0] -cne $target) { Fail 'PATH self-test: install directory was not promoted.' }
    if (@($parts | Where-Object { $_.TrimEnd('\') -ieq $target }).Count -ne 1) {
        Fail 'PATH self-test: duplicate install entries remain.'
    }
    if ($parts[1] -cne $stale -or $parts[2] -cne $other) {
        Fail 'PATH self-test: unrelated entries changed order or spelling.'
    }
    $commands = @(
        [pscustomobject]@{ Source = "$target\numinous.exe" },
        [pscustomobject]@{ Source = "$stale\numinous.exe" }
    )
    $resolved = Select-FirstCommandSource $commands
    if ($resolved -cne "$target\numinous.exe") {
        Fail 'PATH self-test: resolver did not select the first executable.'
    }
    Say 'Windows installer PATH promotion: pass.'
}

function Test-ReleaseProvenance {
    function Have([string]$Name) { return $Name -ceq 'gh' }
    function gh {
        if ($args.Count -ge 3 -and $args[0] -ceq 'attestation' -and $args[1] -ceq 'verify' -and
            $args[2] -ceq '--help') {
            $global:LASTEXITCODE = 0
            Write-Output '--source-digest --signer-digest --deny-self-hosted-runners'
            return
        }
        $expected = @('attestation', 'verify', 'fixture.zip', '--bundle', 'provenance.jsonl',
            '--hostname', 'github.com', '--repo', 'blisspixel/numinous',
            '--predicate-type', 'https://slsa.dev/provenance/v1',
            '--source-ref', 'refs/tags/v1.2.3', '--source-digest',
            '0123456789012345678901234567890123456789', '--signer-workflow',
            'blisspixel/numinous/.github/workflows/release-attest.yml', '--signer-digest',
            '0123456789012345678901234567890123456789', '--deny-self-hosted-runners')
        $global:LASTEXITCODE = 1
        if ($args.Count -ne $expected.Count) { return }
        for ($i = 0; $i -lt $expected.Count; $i++) {
            if ($args[$i] -cne $expected[$i]) { return }
        }
        $global:LASTEXITCODE = 0
    }
    $revision = '0123456789012345678901234567890123456789'
    Assert-ReleaseProvenance 'fixture.zip' 'provenance.jsonl' 'v1.2.3' $revision
    foreach ($case in @(
        @('fixture.zip', 'missing.jsonl', 'v1.2.3', $revision),
        @('fixture.zip', 'provenance.jsonl', 'v9.9.9', $revision),
        @('fixture.zip', 'provenance.jsonl', 'v1.2.3', ('9' * 40)))) {
        $rejected = $false
        try { Assert-ReleaseProvenance @case } catch { $rejected = $true }
        if (-not $rejected) { Fail 'provenance self-test: invalid evidence was accepted.' }
    }
    function gh {
        $global:LASTEXITCODE = 1
        Write-Output 'USAGE'
        Write-Output 'gh <command> <subcommand> [flags]'
    }
    $outdated = $false
    $outdatedMessage = ''
    try { Assert-ReleaseProvenance 'fixture.zip' 'provenance.jsonl' 'v1.2.3' $revision }
    catch {
        $outdated = $true
        $outdatedMessage = "$_"
    }
    if (-not $outdated) { Fail 'provenance self-test: an outdated gh was accepted.' }
    if ($outdatedMessage -notmatch 'too old') {
        Fail "provenance self-test: outdated gh was not named: $outdatedMessage"
    }
    if ($outdatedMessage -match 'USAGE') {
        Fail 'provenance self-test: outdated gh dumped its help.'
    }
    if ($outdatedMessage -match 'release provenance verification failed') {
        Fail 'provenance self-test: outdated gh was reported as bad provenance.'
    }
    $global:LASTEXITCODE = 0
    # Drive the download branch through a checksum-accepted payload and a
    # rejected soundtrack. Publication must wait for both authentication checks.
    $NuminousHome = Join-Path $HOME ('.numinous-provenance-test-' + [Guid]::NewGuid().ToString('N'))
    $BinDir = Join-Path $NuminousHome 'bin'
    $SrcDir = Join-Path $NuminousHome 'src'
    $SoundtrackDir = Join-Path $NuminousHome 'soundtrack'
    $ReleaseTag = 'v1.2.3'
    $ReleaseArchive = $ReleaseChecksum = ''
    $SoundtrackArchive = $SoundtrackChecksum = $SoundtrackContentChecksum = ''
    function Get-ReleaseTarget { return 'x86_64-pc-windows-msvc' }
    function Get-ReleaseRevision { return '0123456789012345678901234567890123456789' }
    function Copy-ReleaseFile([string]$ProvidedPath, [string]$Url, [string]$Destination) {
        $content = if ($Destination.EndsWith('.content.sha256')) {
            ('0' * 64) + "  soundtrack-content-v1`n"
        } elseif ($Destination.EndsWith('.sha256')) {
            $archiveName = [IO.Path]::GetFileName($Destination).Replace('.sha256', '')
            "$fixtureHash  $archiveName`n"
        } else { 'payload' }
        [IO.File]::WriteAllText($Destination, $content, (New-Object Text.UTF8Encoding($false)))
    }
    function Test-InstalledSoundtrack { return $false }
    function Assert-ReleaseProvenance([string]$Archive) {
        if ($Archive.EndsWith('-soundtrack.tar.gz')) { throw 'fixture provenance rejection' }
    }
    function Install-ReleasePayload { throw 'publication preceded authentication' }
    New-Item -ItemType Directory -Path $NuminousHome | Out-Null
    try {
        $radio = Join-Path $BinDir 'radio'
        New-Item -ItemType Directory -Path $radio, $SrcDir | Out-Null
        $radioSentinel = Join-Path $radio 'keep'
        $sourceSentinel = Join-Path $SrcDir 'keep'
        [IO.File]::WriteAllText($radioSentinel, 'existing-radio')
        [IO.File]::WriteAllText($sourceSentinel, 'existing-payload')
        $fixture = Join-Path $NuminousHome 'payload'
        [IO.File]::WriteAllText($fixture, 'payload', (New-Object Text.UTF8Encoding($false)))
        $fixtureHash = (Get-FileHash -LiteralPath $fixture -Algorithm SHA256).Hash.ToLowerInvariant()
        $rejected = $false
        try { Install-LatestRelease } catch {
            if ($_.Exception.Message -cne 'fixture provenance rejection') { throw }
            $rejected = $true
        }
        if (-not $rejected) { Fail 'provenance self-test: unauthenticated soundtrack was accepted.' }
        if ([IO.File]::ReadAllText($radioSentinel) -cne 'existing-radio' -or
            [IO.File]::ReadAllText($sourceSentinel) -cne 'existing-payload') {
            Fail 'provenance self-test: rejection changed the existing installation.'
        }
    } finally {
        Remove-DirectoryOrJunction $NuminousHome
    }
    Say 'Windows installer provenance policy: pass.'
}

function Test-ProtectedWorkspaceMeetsTheAncestorCheck {
    # A new directory under a profile can inherit replacement rights that the
    # profile itself exposes only as inherit-only rules. The ancestor check
    # ignores inherit-only rules and refuses the child. Protecting that child
    # with this script's own policy must make the same check accept it.
    $workspace = Join-Path $HOME ('.numinous-protect-test-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $workspace | Out-Null
    try {
        $install = Join-Path $workspace 'install'
        $everyone = New-Object Security.Principal.SecurityIdentifier('S-1-1-0')
        $acl = Get-Acl -LiteralPath $workspace
        $rule = New-Object Security.AccessControl.FileSystemAccessRule(
            $everyone,
            [Security.AccessControl.FileSystemRights]::Delete,
            [Security.AccessControl.AccessControlType]::Allow)
        $acl.AddAccessRule($rule)
        Set-DirectoryAccessControl $workspace $acl
        $rejected = $false
        try { [void](Resolve-InstallRoot $install $HOME) } catch {
            $rejected = $_.Exception.Message -like '*replacement by another account*'
        }
        if (-not $rejected) {
            Fail 'protect self-test: an explicit replacement grant was accepted.'
        }
        Protect-InstallDirectory $workspace
        [void](Resolve-InstallRoot $install $HOME)
    } finally {
        Remove-DirectoryOrJunction $workspace
    }
}

function Test-DownloadFirstProvenance {
    $dfBase = Join-Path $HOME ('.numinous-df-test-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $dfBase | Out-Null
    Protect-InstallDirectory $dfBase
    try {
        function Get-ReleaseTarget { return 'x86_64-pc-windows-msvc' }
        function Have([string]$Name) { return $false }

        # 1. No gh and no -Archive stops with download-first instructions and creates nothing.
        $noGhHome = Join-Path $dfBase 'no-gh-home'
        $NuminousHome = $noGhHome
        $SrcDir = Join-Path $noGhHome 'src'
        $BinDir = Join-Path $noGhHome 'bin'
        $SoundtrackDir = Join-Path $noGhHome 'soundtrack'
        $Archive = $AttestedSha256 = $Soundtrack = $AttestedSoundtrackSha256 = ''
        $ReleaseArchive = $ReleaseChecksum = ''
        $SoundtrackArchive = $SoundtrackChecksum = $SoundtrackContentChecksum = ''
        $ReleaseTag = 'v1.2.3'
        $noGhError = ''
        try { Prepare-ReleaseMetadata } catch { $noGhError = "$_" }
        if ([string]::IsNullOrEmpty($noGhError) -or
            -not $noGhError.Contains('numinous-v1.2.3-x86_64-pc-windows-msvc.zip') -or
            -not $noGhError.Contains("$RepoUrl/releases") -or
            -not $noGhError.Contains("$RepoUrl/attestations") -or
            -not $noGhError.Contains('-Archive') -or
            (Test-Path -LiteralPath $noGhHome)) {
            Fail "download-first self-test: missing gh message lacked instructions or created files: $noGhError"
        }

        # Build a valid payload zip and soundtrack tar.gz.
        $pkgDir = Join-Path $dfBase 'pkg'
        $payloadRoot = 'numinous-v1.2.3-x86_64-pc-windows-msvc'
        $soundtrackRoot = 'numinous-v1.2.3-soundtrack'
        New-Item -ItemType Directory -Path (Join-Path $pkgDir "$payloadRoot\bin"),
            (Join-Path $pkgDir "$soundtrackRoot\radio") | Out-Null
        $utf8NoBom = New-Object Text.UTF8Encoding($false)
        $binFile = Join-Path $pkgDir "$payloadRoot\bin\numinous.exe"
        $playFile = Join-Path $pkgDir "$payloadRoot\PLAY.md"
        $relFile = Join-Path $pkgDir "$payloadRoot\RELEASE.json"
        [IO.File]::WriteAllText($binFile, 'binbytes', $utf8NoBom)
        [IO.File]::WriteAllText($playFile, "play`n", $utf8NoBom)
        [IO.File]::WriteAllText($relFile, (@(
            '{',
            '  "schema": "numinous.release",',
            '  "schemaVersion": 1,',
            '  "tag": "v1.2.3",',
            '  "kind": "binaries",',
            '  "target": "x86_64-pc-windows-msvc",',
            '  "commit": "0123456789012345678901234567890123456789"',
            '}'
        ) -join "`n") + "`n", $utf8NoBom)
        $hPlay = (Get-FileHash -LiteralPath $playFile -Algorithm SHA256).Hash.ToLowerInvariant()
        $hRel = (Get-FileHash -LiteralPath $relFile -Algorithm SHA256).Hash.ToLowerInvariant()
        $hBin = (Get-FileHash -LiteralPath $binFile -Algorithm SHA256).Hash.ToLowerInvariant()
        $manifestFile = Join-Path $pkgDir "$payloadRoot\MANIFEST.sha256"
        [IO.File]::WriteAllText($manifestFile,
            "$hPlay  PLAY.md`n$hRel  RELEASE.json`n$hBin  bin/numinous.exe`n", $utf8NoBom)
        $fixturePayloadPath = Join-Path $dfBase "$payloadRoot.zip"
        Add-Type -AssemblyName System.IO.Compression
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $zip = [IO.Compression.ZipFile]::Open(
            $fixturePayloadPath, [IO.Compression.ZipArchiveMode]::Create)
        try {
            foreach ($entry in @(
                @{ File = $playFile; Name = "$payloadRoot/PLAY.md" },
                @{ File = $relFile; Name = "$payloadRoot/RELEASE.json" },
                @{ File = $manifestFile; Name = "$payloadRoot/MANIFEST.sha256" },
                @{ File = $binFile; Name = "$payloadRoot/bin/numinous.exe" }
            )) {
                [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                    $zip, $entry.File, $entry.Name)
            }
        } finally {
            $zip.Dispose()
        }
        $payloadSha = (Get-FileHash -LiteralPath $fixturePayloadPath -Algorithm SHA256).Hash.ToLowerInvariant()
        [IO.File]::WriteAllText("$fixturePayloadPath.sha256", "$payloadSha  $payloadRoot.zip`n", $utf8NoBom)

        $licFile = Join-Path $pkgDir "$soundtrackRoot\radio\ASSET-LICENSE.txt"
        $mp3File = Join-Path $pkgDir "$soundtrackRoot\radio\track.mp3"
        $sRelFile = Join-Path $pkgDir "$soundtrackRoot\RELEASE.json"
        [IO.File]::WriteAllText($licFile, "license`n", $utf8NoBom)
        [IO.File]::WriteAllText($mp3File, 'mp3bytes', $utf8NoBom)
        [IO.File]::WriteAllText($sRelFile, (@(
            '{',
            '  "schema": "numinous.release",',
            '  "schemaVersion": 1,',
            '  "tag": "v1.2.3",',
            '  "kind": "soundtrack",',
            '  "target": "all",',
            '  "commit": "0123456789012345678901234567890123456789"',
            '}'
        ) -join "`n") + "`n", $utf8NoBom)
        $hSRel = (Get-FileHash -LiteralPath $sRelFile -Algorithm SHA256).Hash.ToLowerInvariant()
        $hLic = (Get-FileHash -LiteralPath $licFile -Algorithm SHA256).Hash.ToLowerInvariant()
        $hMp3 = (Get-FileHash -LiteralPath $mp3File -Algorithm SHA256).Hash.ToLowerInvariant()
        [IO.File]::WriteAllText((Join-Path $pkgDir "$soundtrackRoot\MANIFEST.sha256"),
            "$hSRel  RELEASE.json`n$hLic  radio/ASSET-LICENSE.txt`n$hMp3  radio/track.mp3`n", $utf8NoBom)
        $fixtureSoundtrackPath = Join-Path $dfBase "$soundtrackRoot.tar.gz"
        Push-Location $pkgDir
        try { & tar -czf $fixtureSoundtrackPath $soundtrackRoot } finally { Pop-Location }
        $soundtrackSha = (Get-FileHash -LiteralPath $fixtureSoundtrackPath -Algorithm SHA256).Hash.ToLowerInvariant()
        [IO.File]::WriteAllText("$fixtureSoundtrackPath.sha256", "$soundtrackSha  $soundtrackRoot.tar.gz`n", $utf8NoBom)

        # 2. -Archive without -AttestedSha256 refuses and creates nothing.
        $noDigestHome = Join-Path $dfBase 'no-digest-home'
        $NuminousHome = $noDigestHome
        $Archive = $fixturePayloadPath
        $AttestedSha256 = ''
        $Soundtrack = $fixtureSoundtrackPath
        $AttestedSoundtrackSha256 = $soundtrackSha
        $ReleaseTag = ''
        $rejected = $false
        try { Prepare-ReleaseMetadata } catch { $rejected = $true }
        if (-not $rejected -or (Test-Path -LiteralPath $noDigestHome)) {
            Fail 'download-first self-test: -Archive without -AttestedSha256 was accepted or created files.'
        }

        # 3. -Archive with mismatched -AttestedSha256 refuses and creates nothing.
        $badDigestHome = Join-Path $dfBase 'bad-digest-home'
        $NuminousHome = $badDigestHome
        $wrongSha = if ($payloadSha -ceq ('0' * 64)) { '1' * 64 } else { '0' * 64 }
        $AttestedSha256 = $wrongSha
        $badErr = ''
        try { Prepare-ReleaseMetadata } catch {
            $badErr = $_.Exception.Message
        }
        if ($badErr -notlike '*attested SHA-256 mismatch*' -or (Test-Path -LiteralPath $badDigestHome)) {
            Fail "download-first self-test: mismatched -AttestedSha256 was accepted or wrong error: $badErr"
        }

        # 4. -Archive with matching digest (with sha256: prefix) and NO gh installs and writes receipt.
        $okHome = Join-Path $dfBase 'ok-home'
        $NuminousHome = $okHome
        $SrcDir = Join-Path $okHome 'src'
        $BinDir = Join-Path $okHome 'bin'
        $SoundtrackDir = Join-Path $okHome 'soundtrack'
        $Archive = $fixturePayloadPath
        $AttestedSha256 = "sha256:$payloadSha"
        $Soundtrack = $fixtureSoundtrackPath
        $AttestedSoundtrackSha256 = $soundtrackSha
        $ReleaseTag = ''
        Prepare-ReleaseMetadata
        if ($script:ProvenanceVerification -cne 'user-confirmed attested digest') {
            Fail "download-first self-test: unexpected verification mode: $script:ProvenanceVerification"
        }
        Initialize-InstallRoot
        Install-LatestRelease
        $receiptPath = Join-Path $okHome '.provenance-receipt'
        if (-not (Test-Path -LiteralPath $receiptPath)) {
            Fail 'download-first self-test: .provenance-receipt was not written.'
        }
        $receiptText = [IO.File]::ReadAllText($receiptPath)
        if (-not $receiptText.Contains("verification=user-confirmed attested digest`n") -or
            -not $receiptText.Contains("payload_sha256=$payloadSha`n") -or
            -not $receiptText.Contains("soundtrack_sha256=$soundtrackSha`n") -or
            -not (Test-Path -LiteralPath (Join-Path $SrcDir 'bin\numinous.exe')) -or
            -not (Test-Path -LiteralPath (Join-Path $SoundtrackDir 'radio\track.mp3'))) {
            Fail "download-first self-test: receipt or installed payload was incomplete: $receiptText"
        }

        # 5. Mismatched sibling .sha256 sidecar is rejected.
        [IO.File]::WriteAllText("$fixturePayloadPath.sha256", "$wrongSha  $payloadRoot.zip`n", $utf8NoBom)
        $NuminousHome = Join-Path $dfBase 'sidecar-home'
        $AttestedSha256 = $payloadSha
        $rejected = $false
        try { Prepare-ReleaseMetadata } catch {
            $rejected = $_.Exception.Message -like '*sidecar does not match attested SHA-256*'
        }
        if (-not $rejected) {
            Fail 'download-first self-test: mismatched sibling sidecar was accepted.'
        }
    } finally {
        Remove-DirectoryOrJunction $dfBase
    }
    Say 'Windows download-first attested archive checks: pass.'
}

function Test-InstallerSafety {
    Test-ProtectedWorkspaceMeetsTheAncestorCheck
    Test-ReleaseProvenance
    Test-DownloadFirstProvenance
    if (-not (Have 'tar')) { Fail 'installer safety self-test requires tar.exe.' }
    $releaseFixture = @(
        [pscustomobject]@{ draft = $true; tag_name = 'v9.9.9' },
        [pscustomobject]@{ draft = $false; tag_name = 'v0.2.0-alpha.3' },
        [pscustomobject]@{ draft = $false; tag_name = 'v0.2.0-alpha.2' }
    )
    if ((Select-LatestReleaseTag $releaseFixture) -cne 'v0.2.0-alpha.3') {
        Fail 'release discovery self-test: the first published release was not selected.'
    }

    $testBase = Join-Path $HOME ('.numinous-installer-test-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $testBase | Out-Null
    Protect-InstallDirectory $testBase
    Protect-InstallDirectory $testBase
    try {
        $contentA = Join-Path $testBase 'content-a'
        $contentB = Join-Path $testBase 'content-b'
        New-Item -ItemType Directory -Path $contentA, $contentB | Out-Null
        $radioLines = @(
            "$('1' * 64)  radio/ASSET-LICENSE.txt",
            "$('2' * 64)  radio/test-001.mp3"
        )
        [IO.File]::WriteAllLines(
            (Join-Path $contentA 'MANIFEST.sha256'),
            @("$('3' * 64)  RELEASE.json") + $radioLines)
        [IO.File]::WriteAllLines(
            (Join-Path $contentB 'MANIFEST.sha256'),
            @("$('4' * 64)  RELEASE.json") + $radioLines)
        $contentHash = Get-SoundtrackContentHash $contentA
        if ((Get-SoundtrackContentHash $contentB) -cne $contentHash) {
            Fail 'soundtrack self-test: release metadata changed the content identity.'
        }
        $contentSidecar = Join-Path $testBase 'soundtrack.content.sha256'
        [IO.File]::WriteAllText(
            $contentSidecar,
            "$contentHash  soundtrack-content-v1`r`n")
        if ((Read-SoundtrackContentChecksum $contentSidecar) -cne $contentHash) {
            Fail 'soundtrack self-test: the content checksum did not round-trip.'
        }

        $firstRustupStage = New-RustupStage $testBase
        $secondRustupStage = New-RustupStage $testBase
        if ($firstRustupStage -eq $secondRustupStage -or
            -not (Test-Path -LiteralPath $firstRustupStage -PathType Container) -or
            -not (Test-Path -LiteralPath $secondRustupStage -PathType Container)) {
            Fail 'rustup staging self-test: unique private directories were not created.'
        }
        Remove-DirectoryOrJunction $firstRustupStage
        Remove-DirectoryOrJunction $secondRustupStage

        $hadFailureProbe = Test-Path Env:NUMINOUS_INSTALLER_TEST_FAILURE
        $previousFailureProbe = $env:NUMINOUS_INSTALLER_TEST_FAILURE
        $previousErrorActionPreference = $ErrorActionPreference
        $env:NUMINOUS_INSTALLER_TEST_FAILURE = '1'
        $ErrorActionPreference = 'Continue'
        try {
            Get-Content -Raw -LiteralPath $PSCommandPath |
                powershell -NoProfile -ExecutionPolicy Bypass -Command - 2>$null | Out-Null
            $failureStatus = $LASTEXITCODE
        } finally {
            $ErrorActionPreference = $previousErrorActionPreference
            if ($hadFailureProbe) {
                $env:NUMINOUS_INSTALLER_TEST_FAILURE = $previousFailureProbe
            } else {
                Remove-Item Env:NUMINOUS_INSTALLER_TEST_FAILURE
            }
        }
        if ($failureStatus -eq 0) {
            Fail 'failure-status self-test: in-memory invocation swallowed a terminating error.'
        }

        $rejectedHome = $false
        try { [void](Resolve-InstallRoot $HOME $HOME) } catch { $rejectedHome = $true }
        if (-not $rejectedHome) { Fail 'root self-test: HOME was accepted as an install root.' }

        $unmarked = Join-Path $testBase 'unmarked'
        New-Item -ItemType Directory -Path $unmarked | Out-Null
        Set-Content -LiteralPath (Join-Path $unmarked 'keep.txt') -Value 'keep'
        Set-Content -LiteralPath (Join-Path $unmarked $InstallMarkerName) -Value 'not a marker'
        $rejectedUnmarked = $false
        try { Remove-ValidatedInstallRoot $unmarked } catch { $rejectedUnmarked = $true }
        if (-not $rejectedUnmarked -or -not (Test-Path -LiteralPath $unmarked)) {
            Fail 'uninstall self-test: an unmarked root was removed.'
        }

        $legacy = Join-Path $testBase 'legacy-default'
        New-Item -ItemType Directory -Path (Join-Path $legacy 'src') -Force | Out-Null
        New-Item -ItemType Directory -Path (Join-Path $legacy 'bin') -Force | Out-Null
        Set-Content -LiteralPath (Join-Path $legacy 'src\Cargo.toml') -Value '[workspace]'
        foreach ($binary in $Binaries) {
            Set-Content -LiteralPath (Join-Path $legacy "bin\$binary") -Value 'binary'
        }
        [IO.File]::WriteAllText(
            (Join-Path $legacy $InstallMarkerName),
            "$LegacyInstallMarkerText`r`n")
        if (Test-InstallRootClaimable $legacy) {
            Fail 'root self-test: a custom legacy install was accepted without user-bound identity.'
        }
        if (Test-InstallRootClaimable $legacy $legacy) {
            Fail 'root self-test: a legacy default install migrated without explicit consent.'
        }
        if (-not (Test-InstallRootClaimable $legacy $legacy $true)) {
            Fail 'root self-test: the exact default legacy install shape could not migrate.'
        }
        Set-Content -LiteralPath (Join-Path $legacy 'unexpected.txt') -Value 'keep'
        if (Test-InstallRootClaimable $legacy $legacy $true) {
            Fail 'root self-test: a legacy root with unexpected contents was accepted.'
        }
        Remove-Item -LiteralPath (Join-Path $legacy 'unexpected.txt') -Force
        $rejectedArbitrary = $false
        try { Initialize-InstallRoot $unmarked } catch {
            $rejectedArbitrary = $true
            if ($_.Exception.Message -notmatch 'separate empty directory') {
                Fail 'root self-test: the unmarked-root refusal omitted recovery.'
            }
        }
        if (-not $rejectedArbitrary) {
            Fail 'root self-test: arbitrary nonempty contents were accepted.'
        }
        Initialize-InstallRoot $legacy $legacy $true
        if (-not (Test-InstallMarker $legacy)) {
            Fail 'root self-test: the legacy install was not marked during migration.'
        }

        $legacyUninstall = Join-Path $testBase 'legacy-uninstall'
        New-Item -ItemType Directory -Path (Join-Path $legacyUninstall 'src') -Force | Out-Null
        New-Item -ItemType Directory -Path (Join-Path $legacyUninstall 'bin') -Force | Out-Null
        Set-Content -LiteralPath (Join-Path $legacyUninstall 'src\Cargo.toml') -Value '[workspace]'
        foreach ($binary in $Binaries) {
            Set-Content -LiteralPath (Join-Path $legacyUninstall "bin\$binary") -Value 'binary'
        }
        [IO.File]::WriteAllText(
            (Join-Path $legacyUninstall $InstallMarkerName),
            "$LegacyInstallMarkerText`r`n")
        $rejectedLegacyWithoutConsent = $false
        try {
            Remove-ValidatedInstallRoot $legacyUninstall $legacyUninstall
        } catch {
            $rejectedLegacyWithoutConsent = $true
        }
        if (-not $rejectedLegacyWithoutConsent -or -not (Test-Path -LiteralPath $legacyUninstall)) {
            Fail 'uninstall self-test: a legacy default install was removed without explicit consent.'
        }
        Remove-ValidatedInstallRoot $legacyUninstall $legacyUninstall $true
        if (Test-Path -LiteralPath $legacyUninstall) {
            Fail 'uninstall self-test: the exact legacy install was retained.'
        }

        $forged = Join-Path $testBase 'forged-marker'
        New-Item -ItemType Directory -Path $forged | Out-Null
        [IO.File]::WriteAllText(
            (Join-Path $forged $InstallMarkerName),
            "$LegacyInstallMarkerText`r`n")
        Set-Content -LiteralPath (Join-Path $forged 'keep.txt') -Value 'keep'
        $rejectedForged = $false
        try { Remove-ValidatedInstallRoot $forged $forged } catch { $rejectedForged = $true }
        if (-not $rejectedForged -or -not (Test-Path -LiteralPath $forged)) {
            Fail 'uninstall self-test: a forged public marker authorized default-root removal.'
        }

        $ancestorTarget = Join-Path $testBase 'ancestor-target'
        New-Item -ItemType Directory -Path (Join-Path $ancestorTarget 'parent') -Force | Out-Null
        $ancestorLink = Join-Path $testBase 'ancestor-link'
        New-Item -ItemType Junction -Path $ancestorLink -Target $ancestorTarget | Out-Null
        $rejectedAncestor = $false
        try {
            [void](Resolve-InstallRoot (Join-Path $ancestorLink 'parent\root') $HOME)
        } catch {
            $rejectedAncestor = $true
        }
        if (-not $rejectedAncestor) {
            Fail 'root self-test: an older ancestor junction was accepted.'
        }

        $publication = Join-Path $testBase 'publication'
        New-Item -ItemType Directory -Path $publication | Out-Null
        $victim = Join-Path $publication 'victim.bin'
        $destination = Join-Path $publication 'numinous.exe'
        $replacement = Join-Path $publication 'replacement.bin'
        [IO.File]::WriteAllText($victim, 'victim-before')
        New-Item -ItemType HardLink -Path $destination -Target $victim | Out-Null
        [IO.File]::WriteAllText($replacement, 'replacement-binary')
        Publish-File $replacement $destination
        if ([IO.File]::ReadAllText($victim) -cne 'victim-before' -or
            [IO.File]::ReadAllText($destination) -cne 'replacement-binary') {
            Fail 'publication self-test: binary replacement wrote through an existing hardlink.'
        }
        Test-FailedPublicationCleanup $publication

        $marked = Join-Path $testBase 'marked'
        New-Item -ItemType Directory -Path $marked | Out-Null
        Write-InstallMarker $marked
        $adjacent = Join-Path $testBase 'adjacent.txt'
        Set-Content -LiteralPath $adjacent -Value 'keep'
        $outside = Join-Path $testBase 'outside'
        New-Item -ItemType Directory -Path (Join-Path $outside 'radio') -Force | Out-Null
        Set-Content -LiteralPath (Join-Path $outside 'radio\keep.txt') -Value 'keep'
        New-Item -ItemType Junction -Path (Join-Path $marked 'bin') -Target $outside | Out-Null
        Remove-ValidatedInstallRoot $marked
        if ((Test-Path -LiteralPath $marked) -or
            -not (Test-Path -LiteralPath $adjacent) -or
            -not (Test-Path -LiteralPath (Join-Path $outside 'radio\keep.txt'))) {
            Fail 'uninstall self-test: marked-root removal crossed its boundary.'
        }

        $authorityBase = Join-Path $testBase 'authority'
        $authorityParent = Join-Path $authorityBase 'parent'
        $authorityRoot = Join-Path $authorityParent 'root'
        New-Item -ItemType Directory -Path $authorityRoot -Force | Out-Null
        Protect-InstallDirectory $authorityRoot
        Write-InstallMarker $authorityRoot
        $authorityKeep = Join-Path $authorityRoot 'keep.txt'
        [IO.File]::WriteAllText($authorityKeep, 'keep')
        $everyone = New-Object Security.Principal.SecurityIdentifier('S-1-1-0')
        foreach ($mutable in @($authorityRoot, $authorityParent, $authorityBase)) {
            foreach ($right in @(
                [Security.AccessControl.FileSystemRights]::Delete,
                [Security.AccessControl.FileSystemRights]::DeleteSubdirectoriesAndFiles,
                [Security.AccessControl.FileSystemRights]::ChangePermissions,
                [Security.AccessControl.FileSystemRights]::TakeOwnership
            )) {
                Protect-InstallDirectory $mutable
                $originalAcl = Get-Acl -LiteralPath $mutable
                $changedAcl = New-Object Security.AccessControl.DirectorySecurity
                $changedAcl.SetAccessRuleProtection($true, $false)
                $changedAcl.SetOwner([Security.Principal.WindowsIdentity]::GetCurrent().User)
                foreach ($existingRule in $originalAcl.GetAccessRules(
                    $true, $false, [Security.Principal.SecurityIdentifier])) {
                    [void]$changedAcl.AddAccessRule($existingRule)
                }
                $rule = New-Object Security.AccessControl.FileSystemAccessRule(
                    $everyone, $right, [Security.AccessControl.AccessControlType]::Allow)
                [void]$changedAcl.AddAccessRule($rule)
                try {
                    Set-DirectoryAccessControl $mutable $changedAcl
                } catch {
                    Fail "uninstall self-test: could not set $right on ${mutable}: $($_.Exception.Message)"
                }
                try {
                    $rejectedAuthority = $false
                    try { Remove-ValidatedInstallRoot $authorityRoot } catch {
                        $rejectedAuthority = $_.Exception.Message -like '*replacement by another account*'
                    }
                    if (-not $rejectedAuthority -or
                        -not (Test-Path -LiteralPath $authorityKeep) -or
                        -not (Test-Path -LiteralPath $adjacent)) {
                        Fail 'uninstall self-test: a replaceable ancestor was accepted or data was removed.'
                    }
                } finally {
                    Protect-InstallDirectory $mutable
                }
            }
        }
        # Creating a new child does not itself authorize replacing an existing
        # private child. This is a normal permission on Windows volume roots.
        $parentAcl = New-Object Security.AccessControl.DirectorySecurity
        $parentAcl.SetAccessRuleProtection($true, $false)
        $parentAcl.SetOwner([Security.Principal.WindowsIdentity]::GetCurrent().User)
        foreach ($existingRule in (Get-Acl -LiteralPath $authorityParent).GetAccessRules(
            $true, $false, [Security.Principal.SecurityIdentifier])) {
            [void]$parentAcl.AddAccessRule($existingRule)
        }
        $createRule = New-Object Security.AccessControl.FileSystemAccessRule(
            $everyone,
            [Security.AccessControl.FileSystemRights]::CreateDirectories,
            [Security.AccessControl.AccessControlType]::Allow)
        [void]$parentAcl.AddAccessRule($createRule)
        Set-DirectoryAccessControl $authorityParent $parentAcl
        Remove-ValidatedInstallRoot $authorityRoot
        if (Test-Path -LiteralPath $authorityRoot) {
            Fail 'uninstall self-test: create-only parent rights prevented normal removal.'
        }

        $sourceRoot = Join-Path $testBase 'source-root'
        New-Item -ItemType Directory -Path $sourceRoot | Out-Null
        Write-InstallMarker $sourceRoot
        $sourceDir = Join-Path $sourceRoot 'src'
        $binaryDir = Join-Path $sourceRoot 'bin'
        New-Item -ItemType Directory -Path (Join-Path $sourceDir '.git') -Force | Out-Null
        New-Item -ItemType Directory -Path (Join-Path $sourceDir 'target') -Force | Out-Null
        Set-Content -LiteralPath (Join-Path $sourceDir '.git\config') -Value 'alternate origin'
        Set-Content -LiteralPath (Join-Path $sourceDir 'untrusted.txt') -Value 'untrusted'
        Set-Content -LiteralPath (Join-Path $sourceDir 'target\cached.txt') -Value 'untrusted cache'
        $sourceOutside = Join-Path $testBase 'source-outside'
        New-Item -ItemType Directory -Path (Join-Path $sourceOutside 'radio') -Force | Out-Null
        Set-Content -LiteralPath (Join-Path $sourceOutside 'radio\keep.txt') -Value 'keep'
        New-Item -ItemType Junction -Path $binaryDir -Target $sourceOutside | Out-Null

        $package = Join-Path $testBase 'package'
        $trustedTree = Join-Path $package 'numinous-main'
        New-Item -ItemType Directory -Path $trustedTree -Force | Out-Null
        Set-Content -LiteralPath (Join-Path $trustedTree 'trusted.txt') -Value 'trusted'
        $archive = Join-Path $testBase 'trusted.tar.gz'
        Push-Location $package
        try {
            Invoke-Checked 'creating the installer self-test archive' {
                tar -czf $archive numinous-main
            }
        } finally {
            Pop-Location
        }
        Get-Source -ArchivePath $archive -InstallRoot $sourceRoot `
            -SourceDir $sourceDir -BinaryDir $binaryDir
        if (-not (Test-Path -LiteralPath (Join-Path $sourceDir 'trusted.txt')) -or
            (Test-Path -LiteralPath (Join-Path $sourceDir 'untrusted.txt')) -or
            (Test-Path -LiteralPath (Join-Path $sourceDir 'target\cached.txt')) -or
            -not (Test-Path -LiteralPath (Join-Path $sourceOutside 'radio\keep.txt'))) {
            Fail 'provenance self-test: pre-existing source or build cache influenced the update.'
        }
        Test-WindowsLaunchers $testBase
        Test-UninstallRegistration $testBase
        Say 'Windows installer root, uninstall, and provenance checks: pass.'
    } finally {
        Remove-DirectoryOrJunction $testBase
    }
}

function Remove-UserPath([string]$Dir) {
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
    try {
        $current = Get-UserPathRaw $key
        if (-not $current) { return }
        $kept = @()
        foreach ($part in ($current -split ';')) {
            $expanded = [Environment]::ExpandEnvironmentVariables($part).TrimEnd('\')
            if ($part -ne '' -and $expanded -ine $Dir.TrimEnd('\')) { $kept += $part }
        }
        $kind = [Microsoft.Win32.RegistryValueKind]::ExpandString
        if ($key.GetValueNames() -contains 'Path') { $kind = $key.GetValueKind('Path') }
        $key.SetValue('Path', ($kept -join ';'), $kind)
    } finally {
        $key.Close()
    }
}

# Tell running shells the environment changed, so the next terminal a user
# opens from Explorer or the Start menu sees the new PATH without a sign-out.
function Send-EnvironmentChange {
    try {
        Add-Type -Namespace NuminousInstall -Name NativeMethods -MemberDefinition @'
[System.Runtime.InteropServices.DllImport("user32.dll", SetLastError = true, CharSet = System.Runtime.InteropServices.CharSet.Unicode)]
public static extern System.IntPtr SendMessageTimeout(
    System.IntPtr hWnd, uint Msg, System.UIntPtr wParam, string lParam,
    uint fuFlags, uint uTimeout, out System.UIntPtr lpdwResult);
'@
        $result = [UIntPtr]::Zero
        [void][NuminousInstall.NativeMethods]::SendMessageTimeout(
            [IntPtr]0xffff, 0x001A, [UIntPtr]::Zero, 'Environment', 2, 5000, [ref]$result)
    } catch {
        # Best effort only; a fresh sign-in always picks the change up.
    }
}

function Uninstall-Numinous {
    $installedCli = Join-Path $BinDir 'numinous.exe'
    Remove-UninstallRegistration $installedCli
    Remove-WindowsLaunchers (Join-Path $BinDir 'numinous-app.exe')
    Remove-ValidatedInstallRoot $NuminousHome
    Remove-UserPath $BinDir
    Send-EnvironmentChange
    Say "Numinous is uninstalled: $NuminousHome is gone and the PATH entry is removed."
    Say 'Your play history and settings stay: ~\.numinous-journey, ~\.numinous-scores, ~\.numinous-cairn, ~\.numinous-journal, ~\.numinous-preferences.'
}

function Install-Rust {
    $cargoBin = Join-Path $HOME '.cargo\bin'
    if (Test-Path (Join-Path $cargoBin 'cargo.exe')) { $env:Path = "$cargoBin;$env:Path" }
    if (Have 'cargo') { return }
    Say 'Rust is not installed yet. Installing it with rustup (https://rustup.rs).'
    $arch = switch ($env:PROCESSOR_ARCHITECTURE) {
        'AMD64' { 'x86_64' }
        'ARM64' { 'aarch64' }
        default { Fail "unsupported processor architecture '$($env:PROCESSOR_ARCHITECTURE)'." }
    }
    $stage = New-RustupStage $NuminousHome
    try {
        $rustupInit = Join-Path $stage 'rustup-init.exe'
        Invoke-WebRequest -UseBasicParsing -Uri "https://win.rustup.rs/$arch" -OutFile $rustupInit
        $download = Get-Item -LiteralPath $rustupInit -Force
        if ($download.PSIsContainer -or
            ($download.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            Fail 'rustup download did not produce an ordinary file.'
        }
        $rustupArgs = @('-y', '--default-toolchain', 'none')
        if ($NoModifyPath) { $rustupArgs += '--no-modify-path' }
        Invoke-Checked 'rustup' { & $rustupInit @rustupArgs }
    } finally {
        Remove-DirectoryOrJunction $stage
    }
    $env:Path = "$cargoBin;$env:Path"
    if (-not (Have 'cargo')) {
        Fail 'rustup finished but cargo is still missing; open a new terminal and re-run.'
    }
}

function Test-BuildTools {
    if ($env:NUMINOUS_SKIP_MSVC_CHECK) { return }
    $vsRoot = ${env:ProgramFiles(x86)}
    if ($vsRoot) {
        $vswhere = Join-Path $vsRoot 'Microsoft Visual Studio\Installer\vswhere.exe'
        if (Test-Path $vswhere) {
            $found = & $vswhere -products * -latest -property installationPath `
                -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64
            if (-not [string]::IsNullOrWhiteSpace(($found | Out-String))) { return }
        }
    }
    Fail ('Rust on Windows links with the Microsoft C++ Build Tools, which are not installed. ' +
        'Get them from https://visualstudio.microsoft.com/visual-cpp-build-tools/ and check ' +
        '"Desktop development with C++" during setup, then re-run this installer. ' +
        '(If you know your linker is fine, set NUMINOUS_SKIP_MSVC_CHECK=1 to skip this check.)')
}

function Get-Source(
    [string]$ArchivePath = '',
    [string]$InstallRoot = $NuminousHome,
    [string]$SourceDir = $SrcDir,
    [string]$BinaryDir = $BinDir
) {
    if (-not (Test-InstallMarker $InstallRoot)) {
        Fail 'source installation requires a marked install root.'
    }
    if (-not (Have 'tar')) {
        Fail 'tar.exe is required to extract the trusted source snapshot.'
    }
    $stage = Join-Path $InstallRoot ('.staging-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $stage | Out-Null
    try {
        $archive = Join-Path $stage 'numinous.tar.gz'
        if ($ArchivePath) {
            Copy-Item -LiteralPath $ArchivePath -Destination $archive
        } else {
            Say "Downloading the trusted source snapshot from $RepoUrl"
            Invoke-WebRequest -UseBasicParsing -Uri $SnapshotUrl -OutFile $archive
        }
        Invoke-Checked 'extracting the trusted source snapshot' {
            tar -xzf $archive -C $stage
        }
        $newTree = Join-Path $stage 'numinous-main'
        if (-not (Test-Path -LiteralPath $newTree -PathType Container)) {
            Fail 'unexpected source snapshot layout.'
        }
        if (Test-Path -LiteralPath $BinaryDir) {
            $binaryItem = Get-Item -LiteralPath $BinaryDir -Force
            if ($binaryItem.Attributes -band [IO.FileAttributes]::ReparsePoint) {
                Remove-DirectoryOrJunction $BinaryDir
            } else {
                Remove-DirectoryOrJunction (Join-Path $BinaryDir 'radio')
            }
        }
        Remove-DirectoryOrJunction $SourceDir
        Move-Item -LiteralPath $newTree -Destination $SourceDir
    } finally {
        Remove-DirectoryOrJunction $stage
    }
}

function Build-Numinous {
    if (Have 'rustup') {
        # Install the pinned toolchain up front so the build step is only a
        # build. Older rustup releases need the toolchain named; current ones
        # install it on demand anyway, so a failure here is not fatal.
        Push-Location $SrcDir
        try { rustup toolchain install } catch {} finally { Pop-Location }
    } else {
        # A standalone cargo cannot honor the pinned toolchain file, so accept
        # it only if it meets the compiler floor in Cargo.toml.
        $version = (cargo --version) -replace '^cargo (\d+\.\d+).*', '$1'
        $parsed = [version]'0.0'
        if (-not [version]::TryParse($version, [ref]$parsed) -or $parsed -lt [version]'1.100') {
            Fail ('this cargo is older than the minimum supported Rust (1.100) and rustup is ' +
                'absent. Install rustup from https://rustup.rs and re-run this installer.')
        }
        Say 'note: using cargo without rustup; the pinned toolchain file is ignored.'
    }
    Say 'Building the release binaries (the first build takes several minutes).'
    Push-Location $SrcDir
    try {
        Invoke-Checked 'the build' {
            cargo build --release --locked --bin numinous --bin numinous-app --bin numinous-mcp
        }
    } finally {
        Pop-Location
    }
}

function Copy-ReleaseFile(
    [string]$ProvidedPath,
    [string]$Url,
    [string]$Destination,
    [string]$Description
) {
    if ($ProvidedPath) {
        $provided = Get-Item -LiteralPath $ProvidedPath -Force -ErrorAction Stop
        if ($provided.PSIsContainer -or
            ($provided.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            Fail "$Description fixture is not an ordinary file."
        }
        Copy-Item -LiteralPath $provided.FullName -Destination $Destination
    } else {
        Say "Downloading $Description"
        Invoke-WebRequest -UseBasicParsing -Headers @{ 'User-Agent' = 'numinous-installer' } `
            -Uri $Url -OutFile $Destination
    }
}

function Get-ReleaseRevision([string]$Tag) {
    $url = "$RepoApiUrl/git/ref/tags/$Tag"
    for ($depth = 0; $depth -lt 8; $depth++) {
        $response = Invoke-RestMethod -UseBasicParsing -Headers @{ 'User-Agent' = 'numinous-installer' } -Uri $url
        $revision = $response.object.sha
        if ($revision -cnotmatch '^[0-9a-f]{40}$') {
            Fail 'the release tag has an invalid Git object.'
        }
        if ($response.object.type -ceq 'commit') { return $revision }
        if ($response.object.type -cne 'tag') {
            Fail 'the release tag does not resolve to a commit.'
        }
        $url = "$RepoApiUrl/git/tags/$revision"
    }
    Fail 'the release tag has too many annotated tag layers.'
}

function Test-GhAttestationCanVerify {
    $help = & gh attestation verify --help 2>&1 | Out-String
    if ($LASTEXITCODE -ne 0) { return $false }
    return ($help.Contains('--source-digest') -and $help.Contains('--signer-digest') -and
        $help.Contains('--deny-self-hosted-runners'))
}

function Assert-ReleaseProvenance(
    [string]$ArchivePath, [string]$Bundle, [string]$Tag, [string]$Revision
) {
    $target = if ($script:PreparedReleaseTarget) {
        $script:PreparedReleaseTarget
    } else {
        'x86_64-pc-windows-msvc'
    }
    if (-not (Have 'gh')) {
        Fail (Format-NoGhGuidance 'install GitHub CLI (gh) to verify release provenance, then retry.' $Tag $target)
    }
    if (-not (Test-GhAttestationCanVerify)) {
        Fail (Format-NoGhGuidance 'your GitHub CLI is too old to verify release provenance; update gh (needs gh attestation verify with --source-digest, --signer-digest, and --deny-self-hosted-runners) and retry.' $Tag $target)
    }
    & gh attestation verify $ArchivePath --bundle $Bundle `
        --hostname github.com --repo $Repo `
        --predicate-type https://slsa.dev/provenance/v1 `
        --source-ref "refs/tags/$Tag" --source-digest $Revision `
        --signer-workflow "$Repo/.github/workflows/release-attest.yml" `
        --signer-digest $Revision --deny-self-hosted-runners
    if ($LASTEXITCODE -ne 0) {
        Fail 'release provenance verification failed; nothing from this archive was installed.'
    }
}

function Test-InstalledSoundtrackVerified {
    if (-not (Test-Path -LiteralPath $SoundtrackDir -PathType Container)) { return $false }
    $receipt = Join-Path $SoundtrackDir '.archive.sha256'
    $receiptItem = Get-Item -LiteralPath $receipt -Force -ErrorAction SilentlyContinue
    if ($null -eq $receiptItem -or $receiptItem.PSIsContainer -or
        ($receiptItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        $receiptItem.Length -gt 128) {
        return $false
    }
    if ([IO.File]::ReadAllText($receipt).Trim() -notmatch '^[0-9a-f]{64}$') { return $false }
    try {
        Assert-PayloadManifest $SoundtrackDir
        [void](Get-SoundtrackContentHash $SoundtrackDir)
        return $true
    } catch {
        return $false
    }
}

function Prepare-ReleaseMetadata {
    $script:PreparedReleaseTarget = Get-ReleaseTarget
    $script:PreparedReleaseTag = ''
    $script:PreparedLocalArchive = ''
    $script:PreparedAttestedSha256 = ''
    $script:PreparedLocalSoundtrack = ''
    $script:PreparedAttestedSoundtrackSha256 = ''
    $script:ProvenanceVerification = 'gh attestation'

    if ($Archive -or $AttestedSha256 -or $Soundtrack -or $AttestedSoundtrackSha256) {
        if ($ReleaseArchive -or $ReleaseChecksum -or $SoundtrackArchive -or
            $SoundtrackChecksum -or $SoundtrackContentChecksum) {
            Fail '-Archive options cannot be combined with internal release fixture options.'
        }
        if (-not $Archive) {
            Fail '-AttestedSha256 and -Soundtrack require -Archive <file>; nothing was installed.'
        }
        if (-not $AttestedSha256) {
            Fail "-Archive requires -AttestedSha256 <hex> confirmed against $RepoUrl/attestations; nothing was installed."
        }
        if ([bool]$Soundtrack -ne [bool]$AttestedSoundtrackSha256) {
            Fail '-Soundtrack and -AttestedSoundtrackSha256 must be supplied together; nothing was installed.'
        }
        $archiveItem = Get-Item -LiteralPath $Archive -Force -ErrorAction Stop
        if ($archiveItem.PSIsContainer -or
            ($archiveItem.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            Fail "-Archive is not an ordinary file: $Archive"
        }
        $script:PreparedLocalArchive = $archiveItem.FullName
        $script:PreparedAttestedSha256 = ConvertTo-NormalizedSha256 $AttestedSha256 '-AttestedSha256'
        $tag = if ($ReleaseTag) {
            $ReleaseTag
        } else {
            Get-TagFromArchiveName $script:PreparedLocalArchive $script:PreparedReleaseTarget
        }
        if ($tag -notmatch '^v[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$') {
            Fail 'the requested release tag is unsafe.'
        }
        $script:PreparedReleaseTag = $tag
        $payloadName = "numinous-$tag-$($script:PreparedReleaseTarget).zip"
        [void](Assert-AttestedArchiveDigest `
            $script:PreparedLocalArchive $script:PreparedAttestedSha256 $payloadName)
        if ($Soundtrack) {
            $soundtrackItem = Get-Item -LiteralPath $Soundtrack -Force -ErrorAction Stop
            if ($soundtrackItem.PSIsContainer -or
                ($soundtrackItem.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                Fail "-Soundtrack is not an ordinary file: $Soundtrack"
            }
            $script:PreparedLocalSoundtrack = $soundtrackItem.FullName
            $script:PreparedAttestedSoundtrackSha256 = ConvertTo-NormalizedSha256 `
                $AttestedSoundtrackSha256 '-AttestedSoundtrackSha256'
            $soundtrackName = "numinous-$tag-soundtrack.tar.gz"
            [void](Assert-AttestedArchiveDigest `
                $script:PreparedLocalSoundtrack $script:PreparedAttestedSoundtrackSha256 $soundtrackName)
        } elseif (-not (Test-InstalledSoundtrackVerified)) {
            Fail ("no verified built-in soundtrack is installed yet; pass " +
                "-Soundtrack numinous-$tag-soundtrack.tar.gz -AttestedSoundtrackSha256 <hex>; nothing was installed.")
        }
        $script:ProvenanceVerification = 'user-confirmed attested digest'
        return
    }

    if ([bool]$ReleaseArchive -ne [bool]$ReleaseChecksum -or
        (($SoundtrackArchive -or $SoundtrackChecksum -or $SoundtrackContentChecksum) -and
            (-not $SoundtrackArchive -or -not $SoundtrackChecksum -or
                -not $SoundtrackContentChecksum))) {
        Fail 'local release fixtures require matching archive and checksum paths.'
    }
    if (-not $ReleaseArchive -or -not $SoundtrackArchive) {
        $displayTag = if ($ReleaseTag) { $ReleaseTag } else { '<tag>' }
        if (-not (Have 'gh')) {
            Fail (Format-NoGhGuidance 'install GitHub CLI (gh) to verify release provenance, then retry.' $displayTag $script:PreparedReleaseTarget)
        }
        if (-not (Test-GhAttestationCanVerify)) {
            Fail (Format-NoGhGuidance 'your GitHub CLI is too old to verify release provenance; update gh (needs gh attestation verify with --source-digest, --signer-digest, and --deny-self-hosted-runners) and retry.' $displayTag $script:PreparedReleaseTarget)
        }
    } else {
        $script:ProvenanceVerification = 'caller-supplied fixture'
    }
    $tag = if ($ReleaseTag) { $ReleaseTag } else { Get-LatestReleaseTag }
    if ($tag -notmatch '^v[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$') {
        Fail 'the requested release tag is unsafe.'
    }
    $script:PreparedReleaseTag = $tag
}

function Test-InstalledSoundtrack([string]$ExpectedContentHash) {
    if (-not (Test-Path -LiteralPath $SoundtrackDir -PathType Container)) { return $false }
    $receipt = Join-Path $SoundtrackDir '.archive.sha256'
    $receiptItem = Get-Item -LiteralPath $receipt -Force -ErrorAction SilentlyContinue
    if ($null -eq $receiptItem -or $receiptItem.PSIsContainer -or
        ($receiptItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        $receiptItem.Length -gt 128) {
        return $false
    }
    if ([IO.File]::ReadAllText($receipt).Trim() -notmatch '^[0-9a-f]{64}$') { return $false }
    try {
        Assert-PayloadManifest $SoundtrackDir
        return (Get-SoundtrackContentHash $SoundtrackDir) -ceq $ExpectedContentHash
    } catch {
        return $false
    }
}

function Install-LatestRelease {
    $tag = if ($script:PreparedReleaseTag) {
        $script:PreparedReleaseTag
    } elseif ($ReleaseTag) {
        $ReleaseTag
    } else {
        Get-LatestReleaseTag
    }
    if ($tag -notmatch '^v[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z.-]+)?$') {
        Fail 'the requested release tag is unsafe.'
    }
    $target = if ($script:PreparedReleaseTarget) {
        $script:PreparedReleaseTarget
    } else {
        Get-ReleaseTarget
    }
    $payloadRoot = "numinous-$tag-$target"
    $payloadName = "$payloadRoot.zip"
    $soundtrackRoot = "numinous-$tag-soundtrack"
    $soundtrackName = "$soundtrackRoot.tar.gz"
    $soundtrackContentName = "$soundtrackName.content.sha256"
    $downloadStage = Join-Path $NuminousHome ('.download-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $downloadStage | Out-Null
    try {
        if ($script:PreparedLocalArchive) {
            $payloadPath = Join-Path $downloadStage $payloadName
            Copy-Item -LiteralPath $script:PreparedLocalArchive -Destination $payloadPath
            $payloadHash = Assert-AttestedArchiveDigest `
                $payloadPath $script:PreparedAttestedSha256 $payloadName
            Say "Verified $payloadName against user-confirmed attested digest ($payloadHash)."
            $soundtrackCurrent = $false
            if ($script:PreparedLocalSoundtrack) {
                $soundtrackPath = Join-Path $downloadStage $soundtrackName
                Copy-Item -LiteralPath $script:PreparedLocalSoundtrack -Destination $soundtrackPath
                $soundtrackHash = Assert-AttestedArchiveDigest `
                    $soundtrackPath $script:PreparedAttestedSoundtrackSha256 $soundtrackName
                Say "Verified $soundtrackName against user-confirmed attested digest ($soundtrackHash)."
            } else {
                $soundtrackCurrent = $true
                $soundtrackHash = [IO.File]::ReadAllText((Join-Path $SoundtrackDir '.archive.sha256')).Trim()
                Say 'Keeping the verified built-in soundtrack already installed.'
            }
            Remove-DirectoryOrJunction (Join-Path $BinDir 'radio')
            Install-ReleasePayload $payloadPath $SrcDir $payloadRoot $payloadHash `
                $tag 'binaries' $target '' ''
            if (-not $soundtrackCurrent) {
                Install-ReleasePayload $soundtrackPath $SoundtrackDir $soundtrackRoot `
                    $soundtrackHash $tag 'soundtrack' 'all' '' ''
            }
            Write-ProvenanceReceipt $tag $script:ProvenanceVerification $payloadHash $soundtrackHash
            $script:InstalledReleaseTag = $tag
            return
        }

        if ([bool]$ReleaseArchive -ne [bool]$ReleaseChecksum -or
            (($SoundtrackArchive -or $SoundtrackChecksum -or $SoundtrackContentChecksum) -and
                (-not $SoundtrackArchive -or -not $SoundtrackChecksum -or
                    -not $SoundtrackContentChecksum))) {
            Fail 'local release fixtures require matching archive and checksum paths.'
        }
        $payloadPath = Join-Path $downloadStage $payloadName
        $payloadChecksumPath = Join-Path $downloadStage "$payloadName.sha256"
        $releaseBase = "$RepoUrl/releases/download/$tag"
        $revision = ''
        $bundle = Join-Path $downloadStage 'provenance.jsonl'
        if (-not $ReleaseArchive -or -not $SoundtrackArchive) {
            if (-not (Have 'gh')) {
                Fail (Format-NoGhGuidance 'install GitHub CLI (gh) to verify release provenance, then retry.' $tag $target)
            }
            $revision = Get-ReleaseRevision $tag
            Copy-ReleaseFile '' "$releaseBase/numinous-$tag-provenance.jsonl" `
                $bundle 'the release provenance'
        }
        Copy-ReleaseFile $ReleaseArchive "$releaseBase/$payloadName" `
            $payloadPath 'the Windows release payload'
        Copy-ReleaseFile $ReleaseChecksum "$releaseBase/$payloadName.sha256" `
            $payloadChecksumPath 'the Windows payload checksum'
        $payloadHash = Assert-ArchiveChecksum `
            $payloadPath $payloadChecksumPath $payloadName
        $payloadRevision = ''
        if (-not $ReleaseArchive) {
            Assert-ReleaseProvenance $payloadPath $bundle $tag $revision
            $payloadRevision = $revision
        } else {
            Say "Using an explicitly supplied local payload; its provenance is the caller's responsibility."
        }

        $soundtrackChecksumPath = Join-Path $downloadStage "$soundtrackName.sha256"
        Copy-ReleaseFile $SoundtrackChecksum "$releaseBase/$soundtrackName.sha256" `
            $soundtrackChecksumPath 'the soundtrack checksum'
        $soundtrackHash = Read-ArchiveChecksum $soundtrackChecksumPath $soundtrackName
        $soundtrackContentPath = Join-Path $downloadStage $soundtrackContentName
        Copy-ReleaseFile $SoundtrackContentChecksum `
            "$releaseBase/$soundtrackContentName" $soundtrackContentPath `
            'the soundtrack content checksum'
        $soundtrackContentHash = Read-SoundtrackContentChecksum $soundtrackContentPath

        $soundtrackCurrent = Test-InstalledSoundtrack $soundtrackContentHash
        if ($soundtrackCurrent) {
            Say 'The verified built-in soundtrack is already current.'
        } else {
            $soundtrackPath = Join-Path $downloadStage $soundtrackName
            Copy-ReleaseFile $SoundtrackArchive "$releaseBase/$soundtrackName" `
                $soundtrackPath 'the built-in soundtrack'
            [void](Assert-ArchiveChecksum `
                $soundtrackPath $soundtrackChecksumPath $soundtrackName)
            $soundtrackRevision = ''
            if (-not $SoundtrackArchive) {
                Assert-ReleaseProvenance $soundtrackPath $bundle $tag $revision
                $soundtrackRevision = $revision
            } else {
                Say "Using an explicitly supplied local soundtrack; its provenance is the caller's responsibility."
            }
        }
        Remove-DirectoryOrJunction (Join-Path $BinDir 'radio')
        Install-ReleasePayload $payloadPath $SrcDir $payloadRoot $payloadHash `
            $tag 'binaries' $target '' $payloadRevision
        if (-not $soundtrackCurrent) {
            Install-ReleasePayload $soundtrackPath $SoundtrackDir $soundtrackRoot `
                $soundtrackHash $tag 'soundtrack' 'all' $soundtrackContentHash $soundtrackRevision
        }
        $verificationMode = if ($script:ProvenanceVerification) {
            $script:ProvenanceVerification
        } elseif ($ReleaseArchive -and $SoundtrackArchive) {
            'caller-supplied fixture'
        } else {
            'gh attestation'
        }
        Write-ProvenanceReceipt $tag $verificationMode $payloadHash $soundtrackHash
    } finally {
        Remove-DirectoryOrJunction $downloadStage
    }
    $script:InstalledReleaseTag = $tag
}

function Assert-BinaryDestinationsReplaceable {
    foreach ($binary in $Binaries) {
        $destination = Join-Path $BinDir $binary
        if (-not (Test-Path -LiteralPath $destination)) { continue }
        try {
            $stream = [IO.File]::Open(
                $destination,
                [IO.FileMode]::Open,
                [IO.FileAccess]::ReadWrite,
                [IO.FileShare]::None)
            $stream.Dispose()
        } catch {
            Fail "cannot update $binary while it is running; close Numinous and try again."
        }
    }
}

function Install-Binaries(
    [string]$BinarySourceDir = (Join-Path $SrcDir 'target\release'),
    [string]$RadioSource = (Join-Path $SrcDir 'assets\radio')
) {
    if (Test-Path -LiteralPath $BinDir) {
        $binItem = Get-Item -LiteralPath $BinDir -Force
        if (($binItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {
            Fail 'the bin directory inside NUMINOUS_HOME is a reparse point; refusing to write through it.'
        }
    }
    New-Item -ItemType Directory -Force -Path $BinDir | Out-Null
    Protect-InstallDirectory $BinDir
    Assert-BinaryDestinationsReplaceable
    foreach ($binary in $Binaries) {
        $from = Join-Path $BinarySourceDir $binary
        try {
            Publish-File $from (Join-Path $BinDir $binary)
        } catch {
            Fail "could not replace $binary; close any running Numinous windows and re-run."
        }
    }
    # The app finds the built-in radio next to its executable. A junction
    # avoids duplicating the tracks; fall back to a copy if it is refused.
    $radioLink = Join-Path $BinDir 'radio'
    Remove-DirectoryOrJunction $radioLink
    try {
        New-Item -ItemType Junction -Path $radioLink -Target $RadioSource | Out-Null
    } catch {
        Copy-Item $RadioSource $radioLink -Recurse
    }
}

function Install-Numinous {
    if ($PSVersionTable.PSVersion.Major -lt 5) {
        Fail 'this installer needs Windows PowerShell 5.1 or newer.'
    }
    if (-not $Source) {
        Prepare-ReleaseMetadata
    }
    Initialize-InstallRoot
    if ($Source) {
        Test-BuildTools
        Install-Rust
        Get-Source
        Build-Numinous
        Install-Binaries
    } else {
        if (Test-Path -LiteralPath $BinDir) {
            $binItem = Get-Item -LiteralPath $BinDir -Force
            if (($binItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {
                Fail 'the bin directory inside NUMINOUS_HOME is a reparse point; refusing to update through it.'
            }
            Assert-BinaryDestinationsReplaceable
        }
        Install-LatestRelease
        Install-Binaries (Join-Path $SrcDir 'bin') (Join-Path $SoundtrackDir 'radio')
    }
    Install-WindowsLaunchers (Join-Path $BinDir 'numinous-app.exe') $BinDir
    $pathChanged = $false
    if (-not $NoModifyPath) {
        $pathChanged = Add-UserPath $BinDir
        if ($pathChanged) { Send-EnvironmentChange }
        $env:Path = Promote-PathEntry $env:Path $BinDir
    }
    Say ''
    Say 'Numinous is installed.'
    Say ''
    Say '  numinous-app     the window: rooms, sound, games, the radio'
    Say '  numinous         the same world, live in the terminal'
    Say ''
    Say 'Digital minds connect over MCP. Point your client at:'
    Say "  $BinDir\numinous-mcp.exe"
    Say ''
    if ($NoModifyPath) {
        Say "PATH was not modified. Run the binaries by full path from $BinDir,"
        Say 'or add that directory to PATH yourself.'
    } elseif ($pathChanged) {
        Say "Open a new terminal so PATH picks up $BinDir, then type: numinous-app"
    } else {
        Say 'Type numinous-app to begin.'
    }
    Say ''
    Say 'Installed commands:'
    foreach ($binary in $Binaries) {
        Say "  $(Join-Path $BinDir $binary)"
    }
    $installedCli = Join-Path $BinDir 'numinous.exe'
    $resolvedCli = if ($NoModifyPath) {
        $installedCli
    } else {
        Select-FirstCommandSource @(
            Get-Command numinous -CommandType Application -ErrorAction Stop
        )
    }
    if (-not $NoModifyPath -and $resolvedCli -ine $installedCli) {
        Fail "PATH still resolves numinous to $resolvedCli instead of the new install."
    }
    Invoke-Checked 'installed CLI version check' { & $resolvedCli --version }
    [void](Install-UninstallRegistration $installedCli)
    Say ''
    Say "Read PLAY.md first if you read anything: $SrcDir\PLAY.md"
    if ($Source) {
        Say 'This source build follows main. Re-run with -Source to update it.'
    } else {
        Say "Installed release: $script:InstalledReleaseTag"
        Say "Provenance verification: $script:ProvenanceVerification"
        Say 'Update any time with: numinous update'
    }
    Say 'Uninstall any time with: numinous uninstall'
}

try {
    if ($env:NUMINOUS_INSTALLER_TEST_FAILURE) {
        Fail 'intentional installer failure-status probe.'
    } elseif ($SelfTest) {
        Test-PathPromotion
        Test-InstallerSafety
    } else {
        if ($Uninstall -and ($Source -or $Archive -or $AttestedSha256 -or
                $Soundtrack -or $AttestedSoundtrackSha256 -or $ReleaseArchive -or
                $ReleaseChecksum -or $SoundtrackArchive -or $SoundtrackChecksum -or
                $SoundtrackContentChecksum -or $ReleaseTag)) {
            Fail '-Uninstall cannot be combined with install or release options.'
        }
        if ($Source -and ($Archive -or $AttestedSha256 -or $Soundtrack -or
                $AttestedSoundtrackSha256 -or $ReleaseArchive -or $ReleaseChecksum -or
                $SoundtrackArchive -or $SoundtrackChecksum -or
                $SoundtrackContentChecksum -or $ReleaseTag)) {
            Fail '-Source cannot be combined with release archive or fixture options.'
        }
        if ($WaitForProcessId -lt 0 -or $WaitForProcessId -eq $PID) {
            Fail 'the update helper received an invalid parent process id.'
        }
        if ($WaitForProcessId -gt 0) {
            $action = if ($Uninstall) { 'uninstalling' } else { 'updating' }
            Say "Waiting for the running Numinous command to close before $action."
            Wait-Process -Id $WaitForProcessId -ErrorAction SilentlyContinue
        }
        if ($Uninstall) {
            Uninstall-Numinous
        } else {
            Install-Numinous
        }
    }
} catch {
    Write-Host "numinous install: $($_.Exception.Message)" -ForegroundColor Red
    if ($PSCommandPath) { exit 1 }
    throw
} finally {
    if ($DeleteInstaller) {
        try {
            $candidate = [IO.Path]::GetFullPath($DeleteInstaller)
            $parentDir = [IO.Path]::GetDirectoryName($candidate)
            $temporaryRoot = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\')
            $name = [IO.Path]::GetFileName($candidate)
            if ($parentDir -and
                [string]::Equals($parentDir.TrimEnd('\'), $temporaryRoot, [StringComparison]::OrdinalIgnoreCase) -and
                $name -match '^numinous-update-[0-9a-f]{32}\.ps1$' -and
                (Test-Path -LiteralPath $candidate -PathType Leaf)) {
                $item = Get-Item -LiteralPath $candidate -Force -ErrorAction SilentlyContinue
                if ($item -and -not $item.PSIsContainer -and
                    -not ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                    Remove-Item -LiteralPath $candidate -Force -ErrorAction SilentlyContinue
                }
            }
        } catch {}
    }
}

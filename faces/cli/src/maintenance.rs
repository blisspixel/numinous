//! Self-update and managed uninstall mechanics for installed CLI builds.
//!
//! Verifies release provenance via `gh attestation verify` and the published
//! release feed before spawning a temporary platform installer script.

use std::fs::OpenOptions;
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command as ProcessCommand, ExitCode, Stdio};
use std::time::Duration;

#[cfg(windows)]
pub(super) const UPDATE_INSTALLER: &str = include_str!("../../../scripts/install.ps1");
#[cfg(not(windows))]
pub(super) const UPDATE_INSTALLER: &str = include_str!("../../../scripts/install.sh");

pub(super) fn managed_install_root(executable: &Path) -> Result<PathBuf, String> {
    let expected_name = if cfg!(windows) {
        "numinous.exe"
    } else {
        "numinous"
    };
    if executable.file_name() != Some(std::ffi::OsStr::new(expected_name)) {
        return Err("The running command is not the managed Numinous CLI.".to_string());
    }
    let Some(binary_dir) = executable.parent() else {
        return Err("The running command has no installation directory.".to_string());
    };
    if binary_dir.file_name() != Some(std::ffi::OsStr::new("bin")) {
        return Err("The running command is outside a managed Numinous bin directory.".to_string());
    }
    let Some(root) = binary_dir.parent() else {
        return Err("The running command has no managed installation root.".to_string());
    };
    let marker = root.join(".numinous-install-root");
    let file = numinous_core::open_regular_file_nofollow(&marker)
        .map_err(|_| "The installation marker is missing or not a regular file.".to_string())?;
    let mut marker_bytes = Vec::new();
    file.take(4097)
        .read_to_end(&mut marker_bytes)
        .map_err(|_| "The installation marker could not be read.".to_string())?;
    if marker_bytes.len() > 4096 {
        return Err("The installation marker is not a bounded ordinary file.".to_string());
    }
    let marker_text = String::from_utf8(marker_bytes)
        .map_err(|_| "The installation marker could not be read.".to_string())?;
    if marker_text.lines().next() != Some("Numinous install root v2") {
        return Err("The installation marker is not current.".to_string());
    }
    Ok(root.to_path_buf())
}

pub(super) fn write_update_installer() -> Result<PathBuf, String> {
    let mut nonce = [0_u8; 16];
    getrandom::fill(&mut nonce)
        .map_err(|error| format!("Could not choose a private updater name: {error}"))?;
    let id = nonce
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let extension = if cfg!(windows) { "ps1" } else { "sh" };
    let path = std::env::temp_dir().join(format!("numinous-update-{id}.{extension}"));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o700);
    }
    let mut file = options
        .open(&path)
        .map_err(|error| format!("Could not stage the update helper: {error}"))?;
    if let Err(error) = file
        .write_all(UPDATE_INSTALLER.as_bytes())
        .and_then(|()| file.sync_all())
    {
        let _ = std::fs::remove_file(&path);
        return Err(format!("Could not write the update helper: {error}"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permissions = std::fs::Permissions::from_mode(0o700);
        if let Err(error) = file.set_permissions(permissions) {
            let _ = std::fs::remove_file(&path);
            return Err(format!("Could not protect the update helper: {error}"));
        }
    }
    Ok(path)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MaintenanceAction {
    Update,
    Uninstall,
}

pub(super) fn maintenance_process(
    installer: &Path,
    pid: &str,
    action: MaintenanceAction,
) -> ProcessCommand {
    #[cfg(windows)]
    let mut command = {
        let windows = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let mut command =
            ProcessCommand::new(windows.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
        command
            .arg("-NoProfile")
            .arg("-ExecutionPolicy")
            .arg("Bypass")
            .arg("-File")
            .arg(installer)
            .arg("-NoModifyPath")
            .arg("-WaitForProcessId")
            .arg(pid)
            .arg("-DeleteInstaller")
            .arg(installer);
        if action == MaintenanceAction::Uninstall {
            command.arg("-Uninstall");
        }
        command
    };
    #[cfg(not(windows))]
    let mut command = {
        let mut command = ProcessCommand::new("/bin/sh");
        command
            .arg(installer)
            .arg("--no-modify-path")
            .arg("--wait-for-pid")
            .arg(pid)
            .arg("--delete-installer")
            .arg(installer);
        if action == MaintenanceAction::Uninstall {
            command.arg("--uninstall");
        }
        command
    };
    if let Some(parent) = installer
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        command.current_dir(parent);
    }
    command
}

/// What `numinous update` can tell the caller before it closes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum UpdateOutcome {
    /// A newer published tag will be installed by the helper.
    Installed { tag: String },
    /// The managed root already has the published tag.
    Current { tag: String },
    /// Provenance cannot be checked, so nothing is replaced.
    Refused { reason: String },
}

fn attestation_help_can_verify(help: &str) -> bool {
    help.contains("--source-digest")
        && help.contains("--signer-digest")
        && help.contains("--deny-self-hosted-runners")
}

fn release_tag_is_safe(tag: &str) -> bool {
    let Some(rest) = tag.strip_prefix('v') else {
        return false;
    };
    let (numbers, pre) = match rest.split_once('-') {
        Some((numbers, pre)) => (numbers, Some(pre)),
        None => (rest, None),
    };
    let mut parts = numbers.split('.');
    let numeric = |part: Option<&str>| {
        part.is_some_and(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
    };
    numeric(parts.next())
        && numeric(parts.next())
        && numeric(parts.next())
        && parts.next().is_none()
        && pre.is_none_or(|pre| {
            !pre.is_empty()
                && pre
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-')
        })
}

pub(super) fn classify_managed_update(
    attestation_help: Option<&str>,
    installed_tag: Option<&str>,
    latest_tag: Option<&str>,
) -> UpdateOutcome {
    let Some(help) = attestation_help else {
        return UpdateOutcome::Refused {
            reason: "install GitHub CLI (gh) to verify release provenance, then retry, or update via the download-first path using https://github.com/blisspixel/numinous/releases and https://github.com/blisspixel/numinous/attestations with install --archive and --attested-sha256. Nothing was installed.".to_string(),
        };
    };
    if !attestation_help_can_verify(help) {
        return UpdateOutcome::Refused {
            reason: "your GitHub CLI is too old to verify release provenance; update gh (needs gh attestation verify with --source-digest, --signer-digest, and --deny-self-hosted-runners) and retry, or update via the download-first path using https://github.com/blisspixel/numinous/releases and https://github.com/blisspixel/numinous/attestations with install --archive and --attested-sha256. Nothing was installed.".to_string(),
        };
    }
    let Some(latest) = latest_tag.filter(|tag| release_tag_is_safe(tag)) else {
        return UpdateOutcome::Refused {
            reason: "could not read the published release tag, so provenance was not verified. Nothing was installed.".to_string(),
        };
    };
    if installed_tag == Some(latest) {
        UpdateOutcome::Current {
            tag: latest.to_string(),
        }
    } else {
        UpdateOutcome::Installed {
            tag: latest.to_string(),
        }
    }
}

/// Text from a `gh` process that actually started.
///
/// A missing binary never reaches this function. A help command that exits
/// nonzero is still evidence: an old `gh` prints its failure instead of the
/// provenance flags, and that must be classified as outdated rather than as
/// an absent install.
pub(super) fn attestation_help_from_output(stdout: &[u8], stderr: &[u8]) -> String {
    let mut text = String::from_utf8_lossy(stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(stderr));
    text
}

fn gh_attestation_help() -> Option<String> {
    let output = ProcessCommand::new("gh")
        .args(["attestation", "verify", "--help"])
        .output()
        .ok()?;
    Some(attestation_help_from_output(&output.stdout, &output.stderr))
}

pub(super) fn installed_release_tag(root: &Path) -> Option<String> {
    let path = root.join("src").join("RELEASE.json");
    let file = numinous_core::open_regular_file_nofollow(&path).ok()?;
    let mut bytes = Vec::new();
    file.take(8193).read_to_end(&mut bytes).ok()?;
    if bytes.len() > 8192 {
        return None;
    }
    let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    if value.get("schema").and_then(serde_json::Value::as_str) != Some("numinous.release") {
        return None;
    }
    if value
        .get("schemaVersion")
        .and_then(serde_json::Value::as_u64)
        != Some(1)
    {
        return None;
    }
    let tag = value.get("tag").and_then(serde_json::Value::as_str)?;
    release_tag_is_safe(tag).then(|| tag.to_string())
}

fn latest_published_release_tag() -> Option<String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .into();
    let response = agent
        .get("https://api.github.com/repos/blisspixel/numinous/releases?per_page=20")
        .header("User-Agent", "numinous-installer")
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .call()
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let bytes = super::read_bounded(response.into_body().into_reader(), 1_048_576).ok()??;
    let releases: Vec<serde_json::Value> = serde_json::from_slice(&bytes).ok()?;
    for release in releases {
        if release.get("draft").and_then(serde_json::Value::as_bool) == Some(true) {
            continue;
        }
        let tag = release
            .get("tag_name")
            .and_then(serde_json::Value::as_str)?;
        return release_tag_is_safe(tag).then(|| tag.to_string());
    }
    None
}

pub(super) fn maintain_installation(action: MaintenanceAction) -> ExitCode {
    let root = match std::env::current_exe()
        .map_err(|error| format!("Could not locate the running command: {error}"))
        .and_then(|executable| managed_install_root(&executable))
    {
        Ok(root) => root,
        Err(error) => {
            eprintln!("{error}");
            eprintln!(
                "Install a managed release first with the one-line installer in https://github.com/blisspixel/numinous/blob/main/PLAY.md"
            );
            return ExitCode::FAILURE;
        }
    };
    let replacing = if action == MaintenanceAction::Update {
        let outcome = classify_managed_update(
            gh_attestation_help().as_deref(),
            installed_release_tag(&root).as_deref(),
            latest_published_release_tag().as_deref(),
        );
        match outcome {
            UpdateOutcome::Refused { reason } => {
                eprintln!("update=refused");
                eprintln!("reason={reason}");
                return ExitCode::FAILURE;
            }
            UpdateOutcome::Current { tag } => {
                println!("update=current");
                println!("tag={tag}");
                return ExitCode::SUCCESS;
            }
            UpdateOutcome::Installed { tag } => Some(tag),
        }
    } else {
        None
    };
    let result = (|| {
        let installer = write_update_installer()?;
        let pid = std::process::id().to_string();
        let mut process = maintenance_process(&installer, &pid, action);
        process.env("NUMINOUS_HOME", &root).stdin(Stdio::null());
        // Null handles keep the helper off this process's terminal. On
        // Windows, spawn still copies every inheritable handle, so a
        // capturing parent's pipes stay open until the helper exits. This
        // process has returned when it exits. End of stdout arrives only
        // when the helper exits.
        if std::io::stdout().is_terminal() {
            process.stdout(Stdio::inherit());
        } else {
            process.stdout(Stdio::null());
        }
        if std::io::stderr().is_terminal() {
            process.stderr(Stdio::inherit());
        } else {
            process.stderr(Stdio::null());
        }
        if let Err(error) = process.spawn() {
            let _ = std::fs::remove_file(&installer);
            return Err(format!("Could not start the maintenance helper: {error}"));
        }
        Ok(())
    })();
    match result {
        Ok(()) => {
            if let Some(tag) = replacing {
                println!("update=installed");
                println!("tag={tag}");
            }
            let verb = match action {
                MaintenanceAction::Update => "Updating",
                MaintenanceAction::Uninstall => "Uninstalling",
            };
            println!(
                "{verb} the managed installation at {}. The helper will continue after this command closes.",
                super::terminal_safe_path(&root),
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            if action == MaintenanceAction::Update {
                eprintln!("update=refused");
                eprintln!("reason={error}");
            } else {
                eprintln!("{error}");
            }
            ExitCode::FAILURE
        }
    }
}

#!/bin/sh
# Numinous installer for macOS and Linux. One line to play:
#
#   curl -fsSL https://raw.githubusercontent.com/blisspixel/numinous/main/scripts/install.sh | sh
#
# What it does, in order: downloads the latest published release for this
# machine, verifies signed provenance, checksums and closed payload manifests, puts
# numinous, numinous-app, and numinous-mcp in ~/.numinous/bin, installs the
# built-in radio once, and adds that directory to PATH.
#
# Re-run it any time to update. Remove everything it installed with:
#
#   curl -fsSL https://raw.githubusercontent.com/blisspixel/numinous/main/scripts/install.sh | sh -s -- --uninstall
#
# Uninstalling never touches play history or settings: ~/.numinous-journey,
# ~/.numinous-scores, ~/.numinous-cairn, ~/.numinous-journal, and
# ~/.numinous-preferences stay yours.
#
# Options: --uninstall, --no-modify-path, --adopt-legacy, --source,
# --archive, --attested-sha256, --soundtrack, --attested-soundtrack-sha256,
# --self-test, --help.
# Set NUMINOUS_HOME to install somewhere other than ~/.numinous.
set -eu

REPO="blisspixel/numinous"
REPO_URL="https://github.com/${REPO}"
REPO_API_URL="https://api.github.com/repos/${REPO}"
SNAPSHOT_URL="https://codeload.github.com/${REPO}/tar.gz/refs/heads/main"
INSTALL_SH_URL="https://raw.githubusercontent.com/${REPO}/main/scripts/install.sh"
INSTALL_PS1_URL="https://raw.githubusercontent.com/${REPO}/main/scripts/install.ps1"
NUMINOUS_HOME="${NUMINOUS_HOME:-$HOME/.numinous}"
INSTALL_MARKER_TEXT='Numinous install root v2'
LEGACY_INSTALL_MARKER_TEXT='Numinous install root'
INSTALLER_NOTE='added by the Numinous installer'
DESKTOP_ENTRY_MARKER='X-Numinous-Managed=true'
DESKTOP_APP_ID='com.blisspixel.numinous'
MAC_APP_MARKER='Numinous app bundle v1'

say() { printf '%s\n' "$1"; }
fail() {
    printf 'numinous install: %s\n' "$1" >&2
    exit 1
}
have() { command -v "$1" >/dev/null 2>&1; }
INVOCATION_DIR="$(pwd -P)" || fail "could not resolve the starting directory"

posix_quote() {
    printf "'"
    printf '%s' "$1" | sed "s/'/'\\\\''/g"
    printf "'"
}

fish_quote() {
    printf "'"
    printf '%s' "$1" | sed "s/\\\\/\\\\\\\\/g; s/'/\\\\'/g"
    printf "'"
}

directory_is_empty() {
    for entry in "$1"/.[!.]* "$1"/..?* "$1"/*; do
        if [ -e "$entry" ] || [ -L "$entry" ]; then
            return 1
        fi
    done
    return 0
}

legacy_install_marker_is_valid() {
    [ -f "$1/.numinous-install-root" ] || return 1
    [ ! -L "$1/.numinous-install-root" ] || return 1
    marker_size="$(wc -c <"$1/.numinous-install-root" | tr -d '[:space:]')"
    [ "$marker_size" = 22 ] || return 1
    [ "$(cat "$1/.numinous-install-root")" = "$LEGACY_INSTALL_MARKER_TEXT" ]
}

stat_owner_mode_identity() {
    case "$(uname -s)" in
        Darwin) stat -f '%u %Lp %d:%i' "$1" ;;
        *) stat -c '%u %a %d:%i' "$1" ;;
    esac
}

self_test_without_posix_modes() {
    [ "${SELF_TEST:-0}" -eq 1 ] || return 1
    case "$(uname -s)" in
        MINGW* | MSYS* | CYGWIN*) return 0 ;;
        *) return 1 ;;
    esac
}

mode_is() {
    [ "$1" = "$2" ] || self_test_without_posix_modes
}

install_receipt_dir() {
    printf '%s' "$HOME/.config/numinous/install-roots"
}

install_marker_token() {
    marker="$1/.numinous-install-root"
    [ -f "$marker" ] && [ ! -L "$marker" ] || return 1
    [ "$(wc -l <"$marker" | tr -d '[:space:]')" = 2 ] || return 1
    [ "$(sed -n '1p' "$marker")" = "$INSTALL_MARKER_TEXT" ] || return 1
    token="$(sed -n '2p' "$marker")"
    case "$token" in
        root.[A-Za-z0-9][A-Za-z0-9][A-Za-z0-9][A-Za-z0-9][A-Za-z0-9][A-Za-z0-9])
            printf '%s' "$token"
            ;;
        *) return 1 ;;
    esac
}

install_root_identity() {
    root="$1"
    root_physical="$(CDPATH= cd -P "$root" 2>/dev/null && pwd)" || return 1
    set -- $(stat_owner_mode_identity "$root_physical")
    [ "$#" = 3 ] || return 1
    owner="$1"
    mode="$2"
    identity="$3"
    if self_test_without_posix_modes; then
        mode=700
    fi
    printf '%s\n%s\n%s\n' "$owner" "$mode" "$identity" "$root_physical"
}

install_marker_is_valid() {
    root="$1"
    token="$(install_marker_token "$root")" || return 1
    set -- $(stat_owner_mode_identity "$root/.numinous-install-root")
    [ "$#" = 3 ] && [ "$1" = "$(id -u)" ] && mode_is "$2" 600 || return 1
    receipt_dir="$(install_receipt_dir)"
    receipt="$receipt_dir/$token"
    [ -d "$receipt_dir" ] && [ ! -L "$receipt_dir" ] \
        && [ -f "$receipt" ] && [ ! -L "$receipt" ] || return 1
    set -- $(stat_owner_mode_identity "$receipt_dir")
    [ "$#" = 3 ] && [ "$1" = "$(id -u)" ] && mode_is "$2" 700 || return 1
    set -- $(stat_owner_mode_identity "$receipt")
    [ "$#" = 3 ] && [ "$1" = "$(id -u)" ] && mode_is "$2" 600 || return 1
    expected="$(install_root_identity "$root")" || return 1
    [ "$(cat "$receipt")" = "$expected" ]
}

claim_install_root() (
    root="$1"
    [ -d "$root" ] && [ ! -L "$root" ] || fail "cannot claim a non-directory install root"
    marker_path="$root/.numinous-install-root"
    if [ -e "$marker_path" ] || [ -L "$marker_path" ]; then
        [ -f "$marker_path" ] && [ ! -L "$marker_path" ] \
            || fail "the install marker destination is not a regular file"
    fi
    owner="$(stat_owner_mode_identity "$root")" || fail "cannot inspect the install root"
    set -- $owner
    [ "$#" = 3 ] && [ "$1" = "$(id -u)" ] \
        || fail "NUMINOUS_HOME must be owned by the current user"
    chmod 700 "$root" 2>/dev/null \
        || self_test_without_posix_modes \
        || fail "could not make NUMINOUS_HOME private"

    receipt_dir="$(install_receipt_dir)"
    old_umask="$(umask)"
    receipt=''
    marker_stage=''
    published_marker=0
    trap '
        [ -z "$receipt" ] || rm -f -- "$receipt" || true
        [ -z "$marker_stage" ] || rm -f -- "$marker_stage" || true
        [ "$published_marker" -eq 0 ] \
            || rm -f -- "$marker_path" \
            || true
        umask "$old_umask"
    ' EXIT HUP INT TERM
    umask 077
    mkdir -p "$receipt_dir" || fail "could not create the private install receipt directory"
    [ ! -L "$receipt_dir" ] || fail "the install receipt directory must not be a symbolic link"
    chmod 700 "$receipt_dir" 2>/dev/null \
        || self_test_without_posix_modes \
        || fail "could not protect the install receipt directory"
    receipt="$(mktemp "$receipt_dir/root.XXXXXX")" \
        || fail "could not create a private install receipt"
    token="${receipt##*/}"
    install_root_identity "$root" >"$receipt" \
        || fail "could not record the physical install root identity"
    chmod 600 "$receipt" 2>/dev/null \
        || self_test_without_posix_modes \
        || fail "could not protect the install receipt"

    marker_stage="$(mktemp "$root/.numinous-marker.XXXXXX")" \
        || fail "could not create the install marker"
    printf '%s\n%s\n' "$INSTALL_MARKER_TEXT" "$token" >"$marker_stage"
    chmod 600 "$marker_stage" 2>/dev/null \
        || self_test_without_posix_modes \
        || fail "could not protect the install marker"
    mv -f -- "$marker_stage" "$marker_path"
    marker_stage=''
    published_marker=1
    install_marker_is_valid "$root" || fail "the install-root identity could not be verified"
    receipt=''
    published_marker=0
    umask "$old_umask"
    trap - EXIT HUP INT TERM
)

legacy_install_is_valid() (
    root="$1"
    [ -d "$root/src" ] && [ ! -L "$root/src" ] \
        && [ -d "$root/bin" ] && [ ! -L "$root/bin" ] \
        && [ -f "$root/src/Cargo.toml" ] && [ ! -L "$root/src/Cargo.toml" ] \
        || return 1
    for binary in numinous numinous-app numinous-mcp; do
        [ -f "$root/bin/$binary" ] && [ ! -L "$root/bin/$binary" ] || return 1
    done
    for entry in "$root"/.[!.]* "$root"/..?* "$root"/*; do
        if [ ! -e "$entry" ] && [ ! -L "$entry" ]; then
            continue
        fi
        case "$entry" in
            "$root/src" | "$root/bin") ;;
            "$root/.numinous-install-root")
                legacy_install_marker_is_valid "$root" || return 1
                ;;
            *) return 1 ;;
        esac
    done
)

mac_acl_has_no_replacement_allow() {
    # Darwin ACLs can grant replacement rights independently of mode bits.
    # Conservatively refuse such allow entries, including inherited entries.
    awk '
        /^[[:space:]]*[0-9]+:/ && / allow / {
            sub(/^.* allow /, "")
            count = split($0, rights, ",")
            for (i = 1; i <= count; i++) {
                if (rights[i] ~ /^(delete|delete_child|writesecurity|chown)$/) exit 1
            }
        }
    '
}

assert_private_install_ancestors() (
    # A private root can still be renamed through a writable parent. Check the
    # whole physical chain; sticky shared ancestors protect trusted-owned children.
    self_test_without_posix_modes && exit 0
    current="$1"
    install_root="$1"
    current_uid="$(id -u)"
    [ -e "$current" ] || current="$(dirname "$current")"
    while :; do
        [ -d "$current" ] && [ ! -L "$current" ] \
            || fail "the install path changed while inspecting its ancestors"
        identity="$(stat_owner_mode_identity "$current")" \
            || fail "cannot inspect install path permissions: $current"
        set -- $identity
        [ "$#" = 3 ] && { [ "$1" = "$current_uid" ] || [ "$1" = 0 ]; } \
            || fail "install path ancestors must be owned by the current user or root: $current"
        case "$2" in
            '' | *[!0-7]*) fail "cannot inspect install path permissions: $current" ;;
        esac
        permissions=$((0$2))
        if [ "$(uname -s)" = Darwin ]; then
            acl="$(LC_ALL=C ls -lde "$current")" \
                || fail "cannot inspect install path access controls: $current"
            printf '%s\n' "$acl" | mac_acl_has_no_replacement_allow \
                || fail "install path ACL permits replacement: $current"
        fi
        if [ $((permissions & 0022)) -ne 0 ]; then
            # BSD stat's low permission field omits special bits.
            [ "$current" != "$install_root" ] && [ -k "$current" ] \
                || fail "install path permits replacement by another account: $current"
        fi
        [ "$current" != / ] || break
        current="$(dirname "$current")"
    done
)

validate_install_root() {
    case "$NUMINOUS_HOME" in
        "" | / | "$HOME") fail "NUMINOUS_HOME must name a dedicated absolute directory" ;;
        /*) ;;
        *) fail "NUMINOUS_HOME must be an absolute path" ;;
    esac
    newline='
'
    case "$NUMINOUS_HOME" in
        *"$newline"*) fail "NUMINOUS_HOME must not contain control characters" ;;
    esac
    if printf '%s' "$NUMINOUS_HOME" | LC_ALL=C grep -q '[[:cntrl:]]'; then
        fail "NUMINOUS_HOME must not contain control characters"
    fi
    while [ "${NUMINOUS_HOME%/}" != "$NUMINOUS_HOME" ]; do
        NUMINOUS_HOME="${NUMINOUS_HOME%/}"
    done
    case "$NUMINOUS_HOME" in
        "" | /) fail "NUMINOUS_HOME must name a dedicated absolute directory" ;;
    esac
    while [ "${NUMINOUS_HOME#//}" != "$NUMINOUS_HOME" ]; do
        NUMINOUS_HOME="${NUMINOUS_HOME#/}"
    done
    case "$NUMINOUS_HOME/" in
        */./* | */../*) fail "NUMINOUS_HOME must not contain . or .. path components" ;;
    esac
    home_physical="$(CDPATH= cd -P "$HOME" 2>/dev/null && pwd)" \
        || fail "HOME is not an accessible directory"
    install_parent="$(dirname "$NUMINOUS_HOME")"
    install_name="$(basename "$NUMINOUS_HOME")"
    install_parent="$(CDPATH= cd -P "$install_parent" 2>/dev/null && pwd)" \
        || fail "the parent directory of NUMINOUS_HOME must already exist"
    NUMINOUS_HOME="$install_parent/$install_name"
    if [ "$NUMINOUS_HOME" = "$home_physical" ] || [ -L "$NUMINOUS_HOME" ]; then
        fail "NUMINOUS_HOME must name a dedicated directory, not HOME or a symbolic link"
    fi
    SOURCE_PATH="$NUMINOUS_HOME/src"
    BINARY_PATH="$NUMINOUS_HOME/bin"
    SOUNDTRACK_PATH="$NUMINOUS_HOME/soundtrack"
    INSTALL_MARKER="$NUMINOUS_HOME/.numinous-install-root"
    DEFAULT_HOME="$home_physical/.numinous"
    if [ -e "$NUMINOUS_HOME" ] && [ ! -d "$NUMINOUS_HOME" ]; then
        fail "NUMINOUS_HOME exists but is not a directory"
    fi
    # Preserve rejection even when a caller uses this function as a condition.
    assert_private_install_ancestors "$NUMINOUS_HOME" \
        || fail "the install path is not protected from replacement"
    if [ -d "$NUMINOUS_HOME" ] \
        && ! install_marker_is_valid "$NUMINOUS_HOME" \
        && ! directory_is_empty "$NUMINOUS_HOME"; then
        if [ "$NUMINOUS_HOME" = "$DEFAULT_HOME" ] \
            && legacy_install_is_valid "$NUMINOUS_HOME"; then
            [ "${ADOPT_LEGACY:-0}" -eq 1 ] \
                || fail "a legacy default install needs explicit --adopt-legacy consent"
        else
            fail "NUMINOUS_HOME exists but is not a marked Numinous install root. Download a fresh release archive, or run the installer with NUMINOUS_HOME set to a separate empty directory. Keep the existing tree intact."
        fi
    fi
}

remove_install_root() (
    NUMINOUS_HOME="$1"
    validate_install_root || fail "the install root could not be validated"
    [ -e "$NUMINOUS_HOME" ] || exit 0
    if install_marker_is_valid "$NUMINOUS_HOME"; then
        root_kind=marked
        receipt_token="$(install_marker_token "$NUMINOUS_HOME")"
    elif [ "$NUMINOUS_HOME" = "$DEFAULT_HOME" ] \
        && [ "${ADOPT_LEGACY:-0}" -eq 1 ] \
        && legacy_install_is_valid "$NUMINOUS_HOME"; then
        root_kind=legacy
    else
        fail "refusing to remove an unmarked install root: $NUMINOUS_HOME"
    fi
    cd "$install_parent" || fail "the install parent is no longer accessible"
    assert_private_install_ancestors "$NUMINOUS_HOME" \
        || fail "the install path is not protected from replacement"
    [ ! -L "$install_name" ] \
        || fail "refusing to remove a symbolic-link install root: $NUMINOUS_HOME"
    if [ "$root_kind" = marked ]; then
        install_marker_is_valid "$install_name" \
            || fail "the install root changed during uninstall"
        rm -rf -- "$install_name"
        receipt_dir="$(install_receipt_dir)"
        rm -f -- "$receipt_dir/$receipt_token"
        rmdir -- "$receipt_dir" 2>/dev/null || true
    else
        legacy_install_is_valid "$install_name" \
            || fail "the install root changed during uninstall"
        rm -rf -- "$install_name/src" "$install_name/bin"
        rm -f -- "$install_name/.numinous-install-root"
        rmdir -- "$install_name" \
            || fail "the legacy install root gained unexpected contents during uninstall"
    fi
)

install_source_archive() (
    install_root="$1"
    source_dir="$2"
    binary_dir="$3"
    source_archive="$4"
    install_marker_is_valid "$install_root" \
        || fail "source installation requires a marked install root"
    stage="$(mktemp -d "$install_root/.staging.XXXXXX")" \
        || fail "could not create a source staging directory"
    trap 'rm -rf -- "$stage"' EXIT HUP INT TERM
    tar -xzf "$source_archive" -C "$stage"
    new_tree="$stage/numinous-main"
    [ -d "$new_tree" ] || fail "unexpected source snapshot layout"
    if [ -L "$binary_dir" ]; then
        rm -f -- "$binary_dir"
    elif [ -d "$binary_dir" ]; then
        rm -rf -- "$binary_dir/radio"
    fi
    rm -rf -- "$source_dir"
    mv "$new_tree" "$source_dir"
)

sha256_file() {
    if have sha256sum; then
        sha256sum "$1" | awk '{print $1}'
    elif have shasum; then
        shasum -a 256 "$1" | awk '{print $1}'
    elif have openssl; then
        openssl dgst -sha256 "$1" | awk '{print $NF}'
    else
        fail "SHA-256 verification needs sha256sum, shasum, or openssl"
    fi
}

read_archive_checksum() (
    checksum_path="$1"
    archive_name="$2"
    [ -f "$checksum_path" ] && [ ! -L "$checksum_path" ] \
        || fail "the release checksum sidecar is not an ordinary file"
    [ "$(wc -c <"$checksum_path" | tr -d '[:space:]')" -le 1024 ] \
        || fail "the release checksum sidecar is too large"
    line="$(tr -d '\r\n' <"$checksum_path")"
    hash="${line%%  *}"
    name="${line#*  }"
    [ "$line" = "$hash  $name" ] && [ "$name" = "$archive_name" ] \
        && [ "${#hash}" -eq 64 ] \
        || fail "the release checksum sidecar is malformed or names another archive"
    case "$hash" in *[!0-9a-f]*) fail "the release checksum is not lowercase hexadecimal" ;; esac
    printf '%s' "$hash"
)

read_soundtrack_content_checksum() (
    checksum_path="$1"
    [ -f "$checksum_path" ] && [ ! -L "$checksum_path" ] \
        || fail "the soundtrack content checksum is not an ordinary file"
    [ "$(wc -c <"$checksum_path" | tr -d '[:space:]')" -le 128 ] \
        || fail "the soundtrack content checksum is too large"
    line="$(tr -d '\r\n' <"$checksum_path")"
    hash="${line%%  *}"
    label="${line#*  }"
    [ "$line" = "$hash  $label" ] && [ "$label" = soundtrack-content-v1 ] \
        && [ "${#hash}" -eq 64 ] \
        || fail "the soundtrack content checksum is malformed"
    case "$hash" in *[!0-9a-f]*) fail "the soundtrack content checksum is malformed" ;; esac
    printf '%s' "$hash"
)

assert_archive_checksum() (
    archive_path="$1"
    checksum_path="$2"
    archive_name="$3"
    [ -f "$archive_path" ] && [ ! -L "$archive_path" ] \
        || fail "the release download is not an ordinary archive file"
    expected="$(read_archive_checksum "$checksum_path" "$archive_name")"
    actual="$(sha256_file "$archive_path")"
    [ "$actual" = "$expected" ] \
        || fail "release archive checksum mismatch for $archive_name"
    printf '%s' "$expected"
)

normalize_sha256_digest() {
    raw="$1"
    label="$2"
    raw="${raw#sha256:}"
    raw="${raw#SHA256:}"
    normalized="$(printf '%s' "$raw" | tr 'A-F' 'a-f')"
    [ "${#normalized}" -eq 64 ] || fail "$label must be a 64-character SHA-256 hex digest"
    case "$normalized" in
        *[!0-9a-f]*) fail "$label must be a 64-character SHA-256 hex digest" ;;
    esac
    printf '%s' "$normalized"
}

resolve_input_path() {
    provided="$1"
    label="$2"
    case "$provided" in
        /*) resolved="$provided" ;;
        *) resolved="$INVOCATION_DIR/$provided" ;;
    esac
    [ -f "$resolved" ] && [ ! -L "$resolved" ] \
        || fail "$label is not an ordinary file: $provided"
    printf '%s' "$resolved"
}

no_gh_guidance_message() {
    reason="$1"
    tag="${2:-<tag>}"
    target="$3"
    payload_file="numinous-$tag-$target.tar.gz"
    soundtrack_file="numinous-$tag-soundtrack.tar.gz"
    printf '%s\n' \
        "$reason" \
        "Or use the download-first path without GitHub CLI:" \
        "  1. Download $payload_file and $soundtrack_file from:" \
        "     $REPO_URL/releases" \
        "  2. Confirm both sha256 digests and the release-attest.yml signer at:" \
        "     $REPO_URL/attestations" \
        "  3. Run:" \
        "     sh install.sh --archive $payload_file --attested-sha256 <payload-sha256> --soundtrack $soundtrack_file --attested-soundtrack-sha256 <soundtrack-sha256>" \
        "Nothing was installed."
}

infer_tag_from_archive_name() {
    archive_base="$(basename "$1")"
    target="$2"
    suffix="-$target.tar.gz"
    case "$archive_base" in
        numinous-*"$suffix")
            inferred="${archive_base#numinous-}"
            inferred="${inferred%"$suffix"}"
            printf '%s' "$inferred" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$' \
                || fail "archive filename does not contain a valid release tag: $archive_base"
            printf '%s' "$inferred"
            ;;
        *)
            fail "archive filename must match numinous-<tag>-$target.tar.gz (got $archive_base)"
            ;;
    esac
}

assert_attested_archive_digest() (
    archive_path="$1"
    expected_hex="$2"
    archive_name="$3"
    [ -f "$archive_path" ] && [ ! -L "$archive_path" ] \
        || fail "the supplied archive is not an ordinary file: $archive_path"
    actual="$(sha256_file "$archive_path")"
    [ "$actual" = "$expected_hex" ] \
        || fail "attested SHA-256 mismatch for $archive_name (expected $expected_hex, got $actual); nothing was installed"
    sidecar="$archive_path.sha256"
    if [ -e "$sidecar" ] || [ -L "$sidecar" ]; then
        sidecar_hex="$(read_archive_checksum "$sidecar" "$archive_name")"
        [ "$sidecar_hex" = "$expected_hex" ] \
            || fail "published checksum sidecar does not match attested SHA-256 for $archive_name; nothing was installed"
    fi
    printf '%s' "$actual"
)

write_provenance_receipt() (
    tag="$1"
    verification="$2"
    payload_hash="$3"
    soundtrack_hash="$4"
    receipt_stage="$(mktemp "$NUMINOUS_HOME/.provenance-receipt.XXXXXX")" \
        || fail "could not stage the provenance receipt"
    trap 'rm -f -- "$receipt_stage"' EXIT HUP INT TERM
    {
        printf 'release=%s\n' "$tag"
        printf 'verification=%s\n' "$verification"
        printf 'payload_sha256=%s\n' "$payload_hash"
        printf 'soundtrack_sha256=%s\n' "$soundtrack_hash"
    } >"$receipt_stage"
    mv -f -- "$receipt_stage" "$NUMINOUS_HOME/.provenance-receipt"
    receipt_stage=''
    trap - EXIT HUP INT TERM
)

assert_payload_manifest() (
    root="$1"
    [ -d "$root" ] && [ ! -L "$root" ] \
        || fail "the release payload root is not an ordinary directory"
    manifest="$root/MANIFEST.sha256"
    [ -f "$manifest" ] && [ ! -L "$manifest" ] \
        || fail "the release payload manifest is not an ordinary file"
    [ "$(wc -c <"$manifest" | tr -d '[:space:]')" -le 1048576 ] \
        || fail "the release payload manifest is too large"
    linked="$(find "$root" -type l -print -quit)"
    [ -z "$linked" ] || fail "the release payload contains a symbolic link"
    special="$(find "$root" ! -type d ! -type f ! -type l -print -quit)"
    [ -z "$special" ] || fail "the release payload contains a special file"
    listed_count=0
    while IFS= read -r line || [ -n "$line" ]; do
        hash="${line%%  *}"
        relative="${line#*  }"
        [ "$line" = "$hash  $relative" ] && [ "${#hash}" -eq 64 ] \
            || fail "the release payload manifest is malformed"
        case "$hash" in *[!0-9a-f]*) fail "the payload checksum is malformed" ;; esac
        case "$relative" in
            "" | /* | *\\* | *//* | . | .. | ./* | ../* | */. | */.. | */./* | */../*)
                fail "the release payload manifest contains an unsafe path"
                ;;
            *[!A-Za-z0-9._/-]*) fail "the release payload path contains an unsafe byte" ;;
        esac
        candidate="$root/$relative"
        [ -f "$candidate" ] && [ ! -L "$candidate" ] \
            || fail "release payload entry is not an ordinary file: $relative"
        actual="$(sha256_file "$candidate")"
        [ "$actual" = "$hash" ] \
            || fail "release payload checksum mismatch: $relative"
        listed_count=$((listed_count + 1))
    done <"$manifest"
    [ "$listed_count" -gt 0 ] || fail "the release payload manifest is empty"
    inventory="$(mktemp "${TMPDIR:-/tmp}/numinous-inventory.XXXXXX")" \
        || fail "could not stage the release payload inventory"
    trap 'rm -f -- "$inventory" "$inventory.raw"' EXIT HUP INT TERM
    raw_inventory="$inventory.raw"
    find "$root" -type f -print >"$raw_inventory"
    while IFS= read -r candidate || [ -n "$candidate" ]; do
        case "$candidate" in
            "$manifest" | "$root/.archive.sha256") continue ;;
        esac
        printf '%s\n' "$candidate" >>"$inventory"
    done <"$raw_inventory"
    rm -f -- "$raw_inventory"
    while IFS= read -r candidate || [ -n "$candidate" ]; do
        relative="${candidate#"$root"/}"
        grep -Fqx "$(sha256_file "$candidate")  $relative" "$manifest" \
            || fail "release payload contains an unlisted or changed file: $relative"
    done <"$inventory"
    actual_count="$(wc -l <"$inventory" | tr -d '[:space:]')"
    [ "$actual_count" -eq "$listed_count" ] \
        || fail "the release payload inventory differs from its manifest"
    rm -f -- "$inventory"
    trap - EXIT HUP INT TERM
)

soundtrack_content_hash() (
    root="$1"
    manifest="$root/MANIFEST.sha256"
    content="$(mktemp "${TMPDIR:-/tmp}/numinous-soundtrack-content.XXXXXX")" \
        || fail "could not stage the soundtrack content identity"
    trap 'rm -f -- "$content"' EXIT HUP INT TERM
    has_license=0
    mp3_count=0
    while IFS= read -r line || [ -n "$line" ]; do
        hash="${line%%  *}"
        relative="${line#*  }"
        case "$relative" in
            radio/*)
                printf '%s\n' "$line" >>"$content"
                [ "$relative" = radio/ASSET-LICENSE.txt ] && has_license=1
                case "$relative" in *.mp3) mp3_count=$((mp3_count + 1)) ;; esac
                ;;
        esac
    done <"$manifest"
    [ "$has_license" -eq 1 ] && [ "$mp3_count" -gt 0 ] \
        || fail "the soundtrack manifest does not contain licensed audio content"
    sha256_file "$content"
    rm -f -- "$content"
    trap - EXIT HUP INT TERM
)

assert_safe_tar_members() (
    archive_path="$1"
    expected_root="$2"
    members="$(mktemp "${TMPDIR:-/tmp}/numinous-members.XXXXXX")" \
        || fail "could not stage the release archive inventory"
    verbose="$(mktemp "${TMPDIR:-/tmp}/numinous-verbose.XXXXXX")" \
        || { rm -f -- "$members"; fail "could not stage the release archive inventory"; }
    trap 'rm -f -- "$members" "$verbose"' EXIT HUP INT TERM
    tar -tvzf "$archive_path" >"$verbose" \
        || fail "the release tar archive could not be inspected"
    [ -s "$verbose" ] || fail "the release tar archive is empty"
    while IFS= read -r entry || [ -n "$entry" ]; do
        case "$entry" in
            -* | d*) ;;
            *) fail "the release tar archive contains a non-file member" ;;
        esac
        case "$entry" in
            *" -> "* | *" link to "*)
                fail "the release tar archive contains a link member"
                ;;
        esac
    done <"$verbose"
    tar -tzf "$archive_path" >"$members" \
        || fail "the release tar archive could not be listed"
    [ -s "$members" ] || fail "the release tar archive is empty"
    while IFS= read -r member || [ -n "$member" ]; do
        case "$member" in
            "$expected_root" | "$expected_root/" | "$expected_root/"*) ;;
            *) fail "the release tar archive escapes its expected root" ;;
        esac
        case "$member" in
            /* | *\\* | *//* | */../* | ../* | */.. | .. | */./* | ./* | */.)
                fail "the release tar archive contains an unsafe member path"
                ;;
            *[!A-Za-z0-9._/-]*)
                fail "the release tar archive member contains an unsafe byte"
                ;;
        esac
    done <"$members"
    rm -f -- "$members" "$verbose"
    trap - EXIT HUP INT TERM
)

install_release_payload() (
    archive_path="$1"
    destination="$2"
    expected_root="$3"
    archive_hash="$4"
    expected_tag="$5"
    expected_kind="$6"
    expected_target="$7"
    expected_content_hash="${8:-}"
    expected_revision="${9:-}"
    install_marker_is_valid "$NUMINOUS_HOME" \
        || fail "release installation requires a marked install root"
    stage="$(mktemp -d "$NUMINOUS_HOME/.release-stage.XXXXXX")" \
        || fail "could not create a release staging directory"
    trap 'rm -rf -- "$stage"' EXIT HUP INT TERM
    assert_safe_tar_members "$archive_path" "$expected_root"
    tar -xzf "$archive_path" -C "$stage" \
        || fail "could not extract the release archive"
    new_tree="$stage/$expected_root"
    assert_payload_manifest "$new_tree"
    metadata="$new_tree/RELEASE.json"
    grep -Fqx '  "schema": "numinous.release",' "$metadata" \
        && grep -Fqx '  "schemaVersion": 1,' "$metadata" \
        && grep -Fqx "  \"tag\": \"$expected_tag\"," "$metadata" \
        && grep -Fqx "  \"kind\": \"$expected_kind\"," "$metadata" \
        && grep -Fqx "  \"target\": \"$expected_target\"," "$metadata" \
        || fail "the release metadata does not match the requested payload"
    if [ -n "$expected_revision" ]; then
        grep -Fqx "  \"commit\": \"$expected_revision\"," "$metadata" \
            || fail "the release metadata does not match the authenticated revision"
    fi
    if [ -n "$expected_content_hash" ]; then
        [ "$(soundtrack_content_hash "$new_tree")" = "$expected_content_hash" ] \
            || fail "the soundtrack content checksum does not match the verified payload"
    fi
    printf '%s\n' "$archive_hash" >"$new_tree/.archive.sha256"
    rm -rf -- "$destination"
    mv "$new_tree" "$destination"
)

# GitHub may send headers for proxies and redirects before the API response.
# Only the final response can describe when this lookup may be retried.
fetch_release_metadata() (
    headers="$(mktemp "${TMPDIR:-/tmp}/numinous-headers.XXXXXX")" \
        || fail "could not stage release response headers"
    trap 'rm -f -- "$headers"' EXIT HUP INT TERM
    if fetch_with_headers "$1" "$2" "$headers"; then exit 0; fi
    fields="$(LC_ALL=C awk '
        { sub(/^[ \t]+/, ""); sub(/[ \t\r]+$/, "") }
        /^HTTP\/[0-9.]+[ \t]+[0-9][0-9][0-9]([ \t]|$)/ {
            status = $2; retry = reset = remaining = ""; reading = 1; next
        }
        /^$/ { reading = 0 }
        reading {
            name = tolower($0)
            sub(/:.*/, "", name)
            sub(/^[^:]+:[ \t]*/, "")
            if (name == "retry-after") retry = $0
            if (name == "x-ratelimit-reset") reset = $0
            if (name == "x-ratelimit-remaining") remaining = $0
        }
        END {
            digits = "^[0-9]+$"
            weekday = "(Mon|Tue|Wed|Thu|Fri|Sat|Sun)"
            month = "(Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec)"
            clock = "([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]"
            date = "^" weekday ", (0[1-9]|[12][0-9]|3[01]) " month " [0-9][0-9][0-9][0-9] " clock " GMT$"
            if (!(retry ~ digits && length(retry) <= 10) && retry !~ date) retry = ""
            if (remaining !~ /^0$/ || reset !~ digits || length(reset) > 10) reset = ""
            print status "|" retry "|" reset
        }
    ' "$headers")"
    IFS='|' read -r status retry reset <<EOF
$fields
EOF
    case "$status" in
        403|429) ;;
        *) fail "Could not retrieve release information from GitHub. Check your connection and try again, or visit $REPO_URL/releases." ;;
    esac
    case "$retry" in
        *GMT) advice="Try again after $retry." ;;
        ?*) advice="Wait $retry seconds before trying again." ;;
        '')
            if [ -n "$reset" ]; then
                case "$os" in
                    macos) set -- -r "$reset" ;;
                    linux) set -- -d "@$reset" ;;
                esac
                reset_time="$(date -u "$@" '+%Y-%m-%d %H:%M:%S UTC' 2>/dev/null \
                    || printf 'Unix time %s' "$reset")"
                advice="Try again after $reset_time."
            elif [ "$status" = 429 ]; then
                advice="Wait at least one minute before trying again."
            else
                advice="Try again later."
            fi
            ;;
    esac
    fail "GitHub refused the release lookup (HTTP $status). Shared networks can reach GitHub's request limit. Nothing was installed. $advice Releases: $REPO_URL/releases"
)

latest_release_tag() (
    metadata="$(mktemp "${TMPDIR:-/tmp}/numinous-releases.XXXXXX")" \
        || fail "could not stage release metadata"
    trap 'rm -f -- "$metadata"' EXIT HUP INT TERM
    fetch_release_metadata "$REPO_API_URL/releases?per_page=20" "$metadata" || exit 1
    tag="$(sed -n 's/^[[:space:]]*"tag_name": "\(v[0-9][0-9A-Za-z.-]*\)",$/\1/p' "$metadata" | sed -n '1p')"
    printf '%s' "$tag" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$' \
        || fail "no safe published Numinous release is available; use --source to build main"
    printf '%s' "$tag"
)

# Resolve the tag through repository Git objects, independently of release assets.
release_revision() (
    tag="$1"
    object="$(mktemp "${TMPDIR:-/tmp}/numinous-tag.XXXXXX")" \
        || fail "could not stage the release tag"
    trap 'rm -f -- "$object"' EXIT HUP INT TERM
    url="$REPO_API_URL/git/ref/tags/$tag"
    depth=0
    while [ "$depth" -lt 8 ]; do
        fetch_release_metadata "$url" "$object" || exit 1
        revision="$(sed -n '/"object": {/,/^[[:space:]]*}/s/^[[:space:]]*"sha": "\([0-9a-f]*\)",*$/\1/p' "$object")"
        kind="$(sed -n '/"object": {/,/^[[:space:]]*}/s/^[[:space:]]*"type": "\([a-z]*\)",*$/\1/p' "$object")"
        [ "${#revision}" -eq 40 ] && printf '%s' "$revision" | grep -Eq '^[0-9a-f]{40}$' \
            || fail "the release tag has an invalid Git object"
        case "$kind" in
            commit) printf '%s' "$revision"; exit 0 ;;
            tag) url="$REPO_API_URL/git/tags/$revision" ;;
            *) fail "the release tag does not resolve to a commit" ;;
        esac
        depth=$((depth + 1))
    done
    fail "the release tag has too many annotated tag layers"
)

gh_attestation_can_verify() {
    help="$(gh attestation verify --help 2>&1)" || return 1
    printf '%s\n' "$help" | grep -Fq -- '--source-digest' || return 1
    printf '%s\n' "$help" | grep -Fq -- '--signer-digest' || return 1
    printf '%s\n' "$help" | grep -Fq -- '--deny-self-hosted-runners'
}

assert_release_provenance() (
    archive="$1"
    bundle="$2"
    tag="$3"
    revision="$4"
    target="${RELEASE_TARGET:-<target>}"
    have gh || fail "$(no_gh_guidance_message \
        "install GitHub CLI (gh) to verify release provenance, then retry." \
        "$tag" "$target")"
    gh_attestation_can_verify \
        || fail "$(no_gh_guidance_message \
            "your GitHub CLI is too old to verify release provenance; update gh (needs gh attestation verify with --source-digest, --signer-digest, and --deny-self-hosted-runners) and retry." \
            "$tag" "$target")"
    gh attestation verify "$archive" --bundle "$bundle" \
        --hostname github.com --repo "$REPO" \
        --predicate-type https://slsa.dev/provenance/v1 \
        --source-ref "refs/tags/$tag" --source-digest "$revision" \
        --signer-workflow "$REPO/.github/workflows/release-attest.yml" \
        --signer-digest "$revision" --deny-self-hosted-runners \
        || fail "release provenance verification failed; nothing from this archive was installed"
)

release_target() {
    machine="$(uname -m)"
    case "$os:$machine" in
        linux:x86_64 | linux:amd64) printf '%s' x86_64-unknown-linux-gnu ;;
        macos:arm64 | macos:aarch64) printf '%s' aarch64-apple-darwin ;;
        macos:x86_64) fail "Intel macOS is not a published package; use Apple silicon or build from source" ;;
        *) fail "no published release supports $os $machine; re-run with --source" ;;
    esac
}

copy_release_file() {
    provided_path="$1"
    url="$2"
    destination="$3"
    description="$4"
    if [ -n "$provided_path" ]; then
        case "$provided_path" in
            /*) source_path="$provided_path" ;;
            *) source_path="$INVOCATION_DIR/$provided_path" ;;
        esac
        [ -f "$source_path" ] && [ ! -L "$source_path" ] \
            || fail "$description fixture is not an ordinary file"
        cp "$source_path" "$destination"
    else
        say "Downloading $description"
        fetch "$url" "$destination"
    fi
}

installed_soundtrack_is_current() (
    expected_content_hash="$1"
    [ -d "$SOUNDTRACK_PATH" ] && [ ! -L "$SOUNDTRACK_PATH" ] || return 1
    receipt="$SOUNDTRACK_PATH/.archive.sha256"
    [ -f "$receipt" ] && [ ! -L "$receipt" ] || return 1
    receipt_hash="$(tr -d '\r\n' <"$receipt")"
    [ "${#receipt_hash}" -eq 64 ] || return 1
    case "$receipt_hash" in *[!0-9a-f]*) return 1 ;; esac
    assert_payload_manifest "$SOUNDTRACK_PATH" >/dev/null 2>&1 || return 1
    [ "$(soundtrack_content_hash "$SOUNDTRACK_PATH")" = "$expected_content_hash" ]
)

installed_soundtrack_is_verified() (
    [ -d "$SOUNDTRACK_PATH" ] && [ ! -L "$SOUNDTRACK_PATH" ] || return 1
    receipt="$SOUNDTRACK_PATH/.archive.sha256"
    [ -f "$receipt" ] && [ ! -L "$receipt" ] || return 1
    receipt_hash="$(tr -d '\r\n' <"$receipt")"
    [ "${#receipt_hash}" -eq 64 ] || return 1
    case "$receipt_hash" in *[!0-9a-f]*) return 1 ;; esac
    assert_payload_manifest "$SOUNDTRACK_PATH" >/dev/null 2>&1 || return 1
    soundtrack_content_hash "$SOUNDTRACK_PATH" >/dev/null 2>&1
)

prepare_release_metadata() {
    RELEASE_TARGET="$(release_target)"
    RELEASE_REVISION=''
    LOCAL_ARCHIVE_PATH=''
    LOCAL_SOUNDTRACK_PATH=''
    PROVENANCE_VERIFICATION='gh attestation'

    if [ -n "$LOCAL_ARCHIVE" ] || [ -n "$ATTESTED_SHA256" ] \
        || [ -n "$LOCAL_SOUNDTRACK" ] || [ -n "$ATTESTED_SOUNDTRACK_SHA256" ]; then
        if [ -n "$RELEASE_ARCHIVE" ] || [ -n "$RELEASE_CHECKSUM" ] \
            || [ -n "$SOUNDTRACK_ARCHIVE" ] || [ -n "$SOUNDTRACK_CHECKSUM" ] \
            || [ -n "$SOUNDTRACK_CONTENT_CHECKSUM" ]; then
            fail "--archive options cannot be combined with internal release fixture options"
        fi
        [ -n "$LOCAL_ARCHIVE" ] \
            || fail "--attested-sha256 and --soundtrack require --archive <file>; nothing was installed"
        [ -n "$ATTESTED_SHA256" ] \
            || fail "--archive requires --attested-sha256 <hex> confirmed against $REPO_URL/attestations; nothing was installed"
        if { [ -n "$LOCAL_SOUNDTRACK" ] && [ -z "$ATTESTED_SOUNDTRACK_SHA256" ]; } \
            || { [ -z "$LOCAL_SOUNDTRACK" ] && [ -n "$ATTESTED_SOUNDTRACK_SHA256" ]; }; then
            fail "--soundtrack and --attested-soundtrack-sha256 must be supplied together; nothing was installed"
        fi
        ATTESTED_SHA256="$(normalize_sha256_digest "$ATTESTED_SHA256" "--attested-sha256")" \
            || return 1
        LOCAL_ARCHIVE_PATH="$(resolve_input_path "$LOCAL_ARCHIVE" "--archive")" \
            || return 1
        if [ -z "$RELEASE_TAG" ]; then
            RELEASE_TAG="$(infer_tag_from_archive_name "$LOCAL_ARCHIVE_PATH" "$RELEASE_TARGET")" \
                || return 1
        fi
        printf '%s' "$RELEASE_TAG" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$' \
            || fail "the requested release tag is unsafe"
        payload_name="numinous-$RELEASE_TAG-$RELEASE_TARGET.tar.gz"
        assert_attested_archive_digest "$LOCAL_ARCHIVE_PATH" "$ATTESTED_SHA256" "$payload_name" >/dev/null \
            || return 1
        if [ -n "$LOCAL_SOUNDTRACK" ]; then
            ATTESTED_SOUNDTRACK_SHA256="$(normalize_sha256_digest "$ATTESTED_SOUNDTRACK_SHA256" "--attested-soundtrack-sha256")" \
                || return 1
            LOCAL_SOUNDTRACK_PATH="$(resolve_input_path "$LOCAL_SOUNDTRACK" "--soundtrack")" \
                || return 1
            soundtrack_name="numinous-$RELEASE_TAG-soundtrack.tar.gz"
            assert_attested_archive_digest "$LOCAL_SOUNDTRACK_PATH" "$ATTESTED_SOUNDTRACK_SHA256" "$soundtrack_name" >/dev/null \
                || return 1
        elif ! installed_soundtrack_is_verified; then
            fail "no verified built-in soundtrack is installed yet; pass --soundtrack numinous-$RELEASE_TAG-soundtrack.tar.gz --attested-soundtrack-sha256 <hex>; nothing was installed"
        fi
        PROVENANCE_VERIFICATION='user-confirmed attested digest'
        return 0
    fi

    if { [ -n "$RELEASE_ARCHIVE" ] && [ -z "$RELEASE_CHECKSUM" ]; } \
        || { [ -z "$RELEASE_ARCHIVE" ] && [ -n "$RELEASE_CHECKSUM" ]; }; then
        fail "local release fixtures require matching archive and checksum paths"
    fi
    if { [ -n "$SOUNDTRACK_ARCHIVE" ] || [ -n "$SOUNDTRACK_CHECKSUM" ] \
        || [ -n "$SOUNDTRACK_CONTENT_CHECKSUM" ]; } \
        && { [ -z "$SOUNDTRACK_ARCHIVE" ] || [ -z "$SOUNDTRACK_CHECKSUM" ] \
        || [ -z "$SOUNDTRACK_CONTENT_CHECKSUM" ]; }; then
        fail "local soundtrack fixtures require matching archive and checksum paths"
    fi
    if [ -z "$RELEASE_TAG" ]; then RELEASE_TAG="$(latest_release_tag)"; fi
    printf '%s' "$RELEASE_TAG" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$' \
        || fail "the requested release tag is unsafe"
    if [ -z "$RELEASE_ARCHIVE" ] || [ -z "$SOUNDTRACK_ARCHIVE" ]; then
        have gh || fail "$(no_gh_guidance_message \
            "install GitHub CLI (gh) to verify release provenance, then retry." \
            "$RELEASE_TAG" "$RELEASE_TARGET")"
        RELEASE_REVISION="$(release_revision "$RELEASE_TAG")"
        gh_attestation_can_verify \
            || fail "$(no_gh_guidance_message \
                "your GitHub CLI is too old to verify release provenance; update gh (needs gh attestation verify with --source-digest, --signer-digest, and --deny-self-hosted-runners) and retry." \
                "$RELEASE_TAG" "$RELEASE_TARGET")"
    else
        PROVENANCE_VERIFICATION='caller-supplied fixture'
    fi
}

install_latest_release() (
    tag="$RELEASE_TAG"
    target="$RELEASE_TARGET"
    revision="$RELEASE_REVISION"
    payload_root="numinous-$tag-$target"
    payload_name="$payload_root.tar.gz"
    soundtrack_root="numinous-$tag-soundtrack"
    soundtrack_name="$soundtrack_root.tar.gz"
    soundtrack_content_name="$soundtrack_name.content.sha256"
    stage="$(mktemp -d "$NUMINOUS_HOME/.download.XXXXXX")" \
        || fail "could not create a release download directory"
    trap 'rm -rf -- "$stage"' EXIT HUP INT TERM

    if [ -n "$LOCAL_ARCHIVE_PATH" ]; then
        payload_path="$stage/$payload_name"
        cp "$LOCAL_ARCHIVE_PATH" "$payload_path"
        payload_hash="$(assert_attested_archive_digest "$payload_path" "$ATTESTED_SHA256" "$payload_name")"
        say "Verified $payload_name against user-confirmed attested digest ($payload_hash)."
        soundtrack_current=0
        if [ -n "$LOCAL_SOUNDTRACK_PATH" ]; then
            soundtrack_path="$stage/$soundtrack_name"
            cp "$LOCAL_SOUNDTRACK_PATH" "$soundtrack_path"
            soundtrack_hash="$(assert_attested_archive_digest "$soundtrack_path" "$ATTESTED_SOUNDTRACK_SHA256" "$soundtrack_name")"
            say "Verified $soundtrack_name against user-confirmed attested digest ($soundtrack_hash)."
        else
            soundtrack_current=1
            soundtrack_hash="$(tr -d '\r\n' <"$SOUNDTRACK_PATH/.archive.sha256")"
            say "Keeping the verified built-in soundtrack already installed."
        fi
        if [ -L "$BINARY_PATH" ]; then
            fail "the bin directory inside NUMINOUS_HOME is a symlink; refusing to write through it"
        fi
        if [ -e "$BINARY_PATH" ] && [ ! -d "$BINARY_PATH" ]; then
            fail "refusing non-directory bin path $BINARY_PATH"
        fi
        rm -rf -- "$BINARY_PATH/radio"
        install_release_payload "$payload_path" "$SOURCE_PATH" "$payload_root" \
            "$payload_hash" "$tag" binaries "$target" '' ''
        if [ "$soundtrack_current" -eq 0 ]; then
            install_release_payload "$soundtrack_path" "$SOUNDTRACK_PATH" \
                "$soundtrack_root" "$soundtrack_hash" "$tag" soundtrack all '' ''
        fi
        printf '%s\n' "$tag" >"$NUMINOUS_HOME/.installed-release"
        write_provenance_receipt "$tag" "$PROVENANCE_VERIFICATION" "$payload_hash" "$soundtrack_hash"
        exit 0
    fi

    release_base="$REPO_URL/releases/download/$tag"
    bundle="$stage/provenance.jsonl"
    if [ -n "$revision" ]; then
        fetch "$release_base/numinous-$tag-provenance.jsonl" "$bundle"
    fi
    payload_path="$stage/$payload_name"
    payload_checksum_path="$stage/$payload_name.sha256"
    copy_release_file "$RELEASE_ARCHIVE" "$release_base/$payload_name" \
        "$payload_path" "the $os release payload"
    copy_release_file "$RELEASE_CHECKSUM" "$release_base/$payload_name.sha256" \
        "$payload_checksum_path" "the $os payload checksum"
    payload_hash="$(assert_archive_checksum "$payload_path" "$payload_checksum_path" "$payload_name")"
    payload_revision=''
    if [ -z "$RELEASE_ARCHIVE" ]; then
        assert_release_provenance "$payload_path" "$bundle" "$tag" "$revision"
        payload_revision="$revision"
    else
        say "Using an explicitly supplied local payload; its provenance is the caller's responsibility."
    fi

    soundtrack_checksum_path="$stage/$soundtrack_name.sha256"
    copy_release_file "$SOUNDTRACK_CHECKSUM" "$release_base/$soundtrack_name.sha256" \
        "$soundtrack_checksum_path" "the soundtrack checksum"
    soundtrack_hash="$(read_archive_checksum "$soundtrack_checksum_path" "$soundtrack_name")"
    soundtrack_content_path="$stage/$soundtrack_content_name"
    copy_release_file "$SOUNDTRACK_CONTENT_CHECKSUM" \
        "$release_base/$soundtrack_content_name" "$soundtrack_content_path" \
        "the soundtrack content checksum"
    soundtrack_content_hash="$(read_soundtrack_content_checksum "$soundtrack_content_path")"

    soundtrack_current=0
    if installed_soundtrack_is_current "$soundtrack_content_hash"; then
        soundtrack_current=1
        say "The verified built-in soundtrack is already current."
    else
        soundtrack_path="$stage/$soundtrack_name"
        copy_release_file "$SOUNDTRACK_ARCHIVE" "$release_base/$soundtrack_name" \
            "$soundtrack_path" "the built-in soundtrack"
        assert_archive_checksum "$soundtrack_path" "$soundtrack_checksum_path" \
            "$soundtrack_name" >/dev/null
        soundtrack_revision=''
        if [ -z "$SOUNDTRACK_ARCHIVE" ]; then
            assert_release_provenance "$soundtrack_path" "$bundle" "$tag" "$revision"
            soundtrack_revision="$revision"
        else
            say "Using an explicitly supplied local soundtrack; its provenance is the caller's responsibility."
        fi
    fi
    if [ -L "$BINARY_PATH" ]; then
        fail "refusing symlinked bin directory $BINARY_PATH"
    fi
    if [ -e "$BINARY_PATH" ] && [ ! -d "$BINARY_PATH" ]; then
        fail "refusing non-directory bin path $BINARY_PATH"
    fi
    rm -rf -- "$BINARY_PATH/radio"
    install_release_payload "$payload_path" "$SOURCE_PATH" "$payload_root" \
        "$payload_hash" "$tag" binaries "$target" '' "$payload_revision"
    if [ "$soundtrack_current" -eq 0 ]; then
        install_release_payload "$soundtrack_path" "$SOUNDTRACK_PATH" \
            "$soundtrack_root" "$soundtrack_hash" "$tag" soundtrack all \
            "$soundtrack_content_hash" "$soundtrack_revision"
    fi
    printf '%s\n' "$tag" >"$NUMINOUS_HOME/.installed-release"
    write_provenance_receipt "$tag" "$PROVENANCE_VERIFICATION" "$payload_hash" "$soundtrack_hash"
)

verify_installed_cli() (
    binary_dir="$1"
    previous_path="$2"
    PATH="$binary_dir:$previous_path"
    export PATH
    resolved_cli="$(command -v numinous 2>/dev/null || true)"
    installed_cli="$binary_dir/numinous"
    [ "$resolved_cli" = "$installed_cli" ] \
        || fail "PATH verification resolved numinous to $resolved_cli instead of $installed_cli"
    "$installed_cli" --version \
        || fail "the installed CLI did not pass its absolute-path version check"
)

strip_path_line() (
    profile="$1"
    [ -f "$profile" ] || return 0
    if grep -Fq "$INSTALLER_NOTE" "$profile"; then
        :
    else
        status="$?"
        [ "$status" -eq 1 ] && return 0
        fail "could not read the shell profile"
    fi
    tmp="$(mktemp "${TMPDIR:-/tmp}/numinous-profile.XXXXXX")" \
        || fail "could not stage the shell profile update"
    trap 'rm -f -- "$tmp"' EXIT HUP INT TERM
    if grep -Fv "$INSTALLER_NOTE" "$profile" >"$tmp"; then
        :
    else
        status="$?"
        [ "$status" -eq 1 ] || fail "could not read the shell profile"
    fi
    cat "$tmp" >"$profile" || fail "could not update the shell profile"
    rm -f -- "$tmp"
    trap - EXIT HUP INT TERM
)

add_path_line() {
    profile="$1"
    line="$2"
    strip_path_line "$profile"
    printf '\n%s\n' "$line" >>"$profile"
}

# Login bash reads .bash_profile instead of .profile, and that file usually
# sources .bashrc. Writing the line into all three duplicates PATH. Record it
# in .bashrc, and in .profile only when .bash_profile is absent. Never write
# .bash_profile.
install_bash_path_lines() {
    line="$1"
    add_path_line "$HOME/.bashrc" "$line"
    if [ ! -e "$HOME/.bash_profile" ]; then
        add_path_line "$HOME/.profile" "$line"
    fi
}

zsh_profile_is_relevant() {
    [ -f "$HOME/.zshrc" ] \
        || { [ -n "${SHELL:-}" ] && [ "${SHELL##*/}" = "zsh" ]; }
}

desktop_exec_quote() {
    printf '"'
    printf '%s' "$1" \
        | sed 's/\\/\\\\/g; s/"/\\"/g; s/`/\\`/g; s/\$/\\$/g; s/%/%%/g'
    printf '"'
}

desktop_value_escape() {
    printf '%s' "$1" | sed 's/\\/\\\\/g; s/ /\\s/g'
}

desktop_entry_is_managed() {
    entry="$1"
    target="$2"
    target_value="$(desktop_value_escape "$target")"
    [ -f "$entry" ] && [ ! -L "$entry" ] \
        && grep -Fqx "$DESKTOP_ENTRY_MARKER" "$entry" \
        && grep -Fqx "X-Numinous-Target=$target_value" "$entry"
}

write_desktop_entry() (
    destination="$1"
    target="$2"
    icon="$3"
    mode="$4"
    parent="$(dirname "$destination")"
    mkdir -p "$parent" || fail "could not create the launcher directory"
    if [ -e "$destination" ] || [ -L "$destination" ]; then
        if [ -L "$destination" ] || [ ! -f "$destination" ] \
            || ! grep -Fqx "$DESKTOP_ENTRY_MARKER" "$destination"; then
            return 2
        fi
    fi
    exec_value="$(desktop_exec_quote "$target")"
    icon_value="$(desktop_value_escape "$icon")"
    target_value="$(desktop_value_escape "$target")"
    stage="$(mktemp "$parent/.numinous.desktop.XXXXXX")" \
        || fail "could not stage the Numinous launcher"
    trap 'rm -f -- "$stage"' EXIT HUP INT TERM
    {
        printf '%s\n' '[Desktop Entry]'
        printf '%s\n' 'Type=Application'
        printf '%s\n' 'Version=1.0'
        printf '%s\n' 'Name=Numinous'
        printf '%s\n' 'Comment=Mathematics as a shared language, made playable'
        printf 'Exec=%s\n' "$exec_value"
        printf 'Icon=%s\n' "$icon_value"
        printf '%s\n' 'Terminal=false'
        printf '%s\n' 'Categories=Game;Education;'
        printf '%s\n' 'Keywords=math;science;puzzle;simulation;'
        printf '%s\n' 'StartupNotify=true'
        printf 'StartupWMClass=%s\n' "$DESKTOP_APP_ID"
        printf '%s\n' "$DESKTOP_ENTRY_MARKER"
        printf 'X-Numinous-Target=%s\n' "$target_value"
    } >"$stage"
    chmod "$mode" "$stage" || fail "could not protect the Numinous launcher"
    mv -f -- "$stage" "$destination"
    stage=''
    desktop_entry_is_managed "$destination" "$target" \
        || fail "the Numinous launcher did not preserve its launch contract"
    trap - EXIT HUP INT TERM
)

linux_data_home() {
    case "${XDG_DATA_HOME:-}" in
        /*) printf '%s' "$XDG_DATA_HOME" ;;
        *) printf '%s' "$HOME/.local/share" ;;
    esac
}

linux_desktop_dir() {
    desktop=''
    if have xdg-user-dir; then
        desktop="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
    fi
    [ -n "$desktop" ] || desktop="$HOME/Desktop"
    case "$desktop" in /*) ;; *) return 1 ;; esac
    [ -d "$desktop" ] || return 1
    desktop_physical="$(CDPATH= cd -P "$desktop" 2>/dev/null && pwd)" || return 1
    home_physical="$(CDPATH= cd -P "$HOME" 2>/dev/null && pwd)" || return 1
    [ "$desktop_physical" != "$home_physical" ] || return 1
    printf '%s' "$desktop"
}

install_linux_launchers() {
    target="$1"
    icon="$2"
    data_home="$(linux_data_home)"
    menu_entry="$data_home/applications/numinous.desktop"
    if write_desktop_entry "$menu_entry" "$target" "$icon" 644; then
        say "Application launcher: $menu_entry"
    else
        status="$?"
        [ "$status" -eq 2 ] \
            || fail "could not create the Linux application launcher"
        say "Application launcher was skipped because $menu_entry belongs to something else."
    fi

    desktop="$(linux_desktop_dir 2>/dev/null || true)"
    [ -n "$desktop" ] || return 0
    desktop_entry="$desktop/Numinous.desktop"
    if write_desktop_entry "$desktop_entry" "$target" "$icon" 755; then
        if have gio; then
            gio set "$desktop_entry" metadata::trusted true >/dev/null 2>&1 || true
        fi
        say "Desktop shortcut: $desktop_entry"
    else
        status="$?"
        [ "$status" -eq 2 ] \
            || fail "could not create the Linux desktop shortcut"
        say "Desktop shortcut was skipped because $desktop_entry belongs to something else."
    fi
}

remove_desktop_entry() {
    destination="$1"
    target="$2"
    [ -e "$destination" ] || [ -L "$destination" ] || return 0
    if desktop_entry_is_managed "$destination" "$target"; then
        rm -f -- "$destination"
    else
        say "Keeping $destination because it is no longer the installer-owned launcher."
    fi
}

remove_linux_launchers() {
    target="$1"
    data_home="$(linux_data_home)"
    remove_desktop_entry "$data_home/applications/numinous.desktop" "$target"
    desktop="$(linux_desktop_dir 2>/dev/null || true)"
    [ -z "$desktop" ] \
        || remove_desktop_entry "$desktop/Numinous.desktop" "$target"
}

mac_bundle_is_managed() (
    managed_bundle="$1"
    managed_target="$2"
    managed_marker="$managed_bundle/Contents/Resources/.numinous-managed"
    managed_executable="$managed_bundle/Contents/MacOS/Numinous"
    [ -d "$managed_bundle" ] && [ ! -L "$managed_bundle" ] \
        && [ -f "$managed_marker" ] && [ ! -L "$managed_marker" ] \
        && [ "$(sed -n '1p' "$managed_marker")" = "$MAC_APP_MARKER" ] \
        && [ "$(sed -n '2p' "$managed_marker")" = "$managed_target" ] \
        && [ -L "$managed_executable" ] \
        && [ "$(readlink "$managed_executable")" = "$managed_target" ]
)

install_macos_launcher() (
    target="$1"
    icon="$2"
    applications="$HOME/Applications"
    bundle="$applications/Numinous.app"
    mkdir -p "$applications" || fail "could not create the user Applications directory"
    if [ -e "$bundle" ] || [ -L "$bundle" ]; then
        if ! mac_bundle_is_managed "$bundle" "$target"; then
            say "Application bundle was skipped because $bundle belongs to something else."
            exit 0
        fi
        rm -rf -- "$bundle"
    fi
    stage="$(mktemp -d "$applications/.Numinous.app.XXXXXX")" \
        || fail "could not stage the Numinous application bundle"
    trap 'rm -rf -- "$stage"' EXIT HUP INT TERM
    mkdir -p "$stage/Contents/MacOS" "$stage/Contents/Resources"
    ln -s "$target" "$stage/Contents/MacOS/Numinous"
    cp "$icon" "$stage/Contents/Resources/Numinous.icns"
    cat >"$stage/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDisplayName</key>
    <string>Numinous</string>
    <key>CFBundleExecutable</key>
    <string>Numinous</string>
    <key>CFBundleIconFile</key>
    <string>Numinous.icns</string>
    <key>CFBundleIdentifier</key>
    <string>org.blisspixel.numinous</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Numinous</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.education</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST
    printf 'APPL????' >"$stage/Contents/PkgInfo"
    printf '%s\n%s\n' "$MAC_APP_MARKER" "$target" \
        >"$stage/Contents/Resources/.numinous-managed"
    mac_bundle_is_managed "$stage" "$target" \
        || fail "the staged Numinous application bundle is incomplete"
    mv "$stage" "$bundle"
    stage=''
    trap - EXIT HUP INT TERM
    say "Application bundle: $bundle"

    desktop="$HOME/Desktop"
    [ -d "$desktop" ] || exit 0
    desktop_bundle="$desktop/Numinous.app"
    if [ -e "$desktop_bundle" ] || [ -L "$desktop_bundle" ]; then
        if [ -L "$desktop_bundle" ] \
            && [ "$(readlink "$desktop_bundle")" = "$bundle" ]; then
            rm -f -- "$desktop_bundle"
        else
            say "Desktop shortcut was skipped because $desktop_bundle belongs to something else."
            exit 0
        fi
    fi
    ln -s "$bundle" "$desktop_bundle"
    say "Desktop shortcut: $desktop_bundle"
)

remove_macos_launcher() {
    target="$1"
    bundle="$HOME/Applications/Numinous.app"
    desktop_bundle="$HOME/Desktop/Numinous.app"
    if [ -L "$desktop_bundle" ] && [ "$(readlink "$desktop_bundle")" = "$bundle" ]; then
        rm -f -- "$desktop_bundle"
    elif [ -e "$desktop_bundle" ] || [ -L "$desktop_bundle" ]; then
        say "Keeping $desktop_bundle because it is no longer the installer-owned shortcut."
    fi
    if mac_bundle_is_managed "$bundle" "$target"; then
        rm -rf -- "$bundle"
    elif [ -e "$bundle" ] || [ -L "$bundle" ]; then
        say "Keeping $bundle because it is no longer the installer-owned application bundle."
    fi
}

install_platform_launchers() {
    target="$BINARY_PATH/numinous-app"
    png_icon="$SOURCE_PATH/assets/logo.png"
    icns_icon="$SOURCE_PATH/assets/logo.icns"
    case "$1" in
        macos)
            [ -f "$icns_icon" ] && [ ! -L "$icns_icon" ] \
                || fail "the installed release is missing its macOS launcher icon"
            install_macos_launcher "$target" "$icns_icon"
            ;;
        linux)
            [ -f "$png_icon" ] && [ ! -L "$png_icon" ] \
                || fail "the installed release is missing its Linux launcher icon"
            install_linux_launchers "$target" "$png_icon"
            ;;
    esac
}

remove_platform_launchers() {
    target="$BINARY_PATH/numinous-app"
    case "$1" in
        macos) remove_macos_launcher "$target" ;;
        linux) remove_linux_launchers "$target" ;;
    esac
}

test_platform_launchers() {
    root="$1/launchers"
    home="$root/home"
    target="$root/install/bin/numinous-app"
    second_target="$root/second install/bin/numinous-app"
    icon="$root/install/src/assets/logo.png"
    mkdir -p "$home/Desktop" "$(dirname "$target")" \
        "$(dirname "$second_target")" "$(dirname "$icon")"
    printf '%s\n' app >"$target"
    printf '%s\n' second >"$second_target"
    printf '%s\n' icon >"$icon"
    chmod 755 "$target" "$second_target"

    (
        HOME="$home"
        XDG_DATA_HOME="$home/data"
        XDG_CONFIG_HOME="$home/config"
        export HOME XDG_DATA_HOME XDG_CONFIG_HOME
        mkdir -p "$XDG_CONFIG_HOME"
        printf '%s\n' 'XDG_DESKTOP_DIR="$HOME/Desktop"' >"$XDG_CONFIG_HOME/user-dirs.dirs"
        install_linux_launchers "$target" "$icon"
        desktop_entry_is_managed "$home/data/applications/numinous.desktop" "$target" \
            || fail "launcher self-test: the Linux application launcher is incomplete"
        grep -Fqx "StartupWMClass=$DESKTOP_APP_ID" \
            "$home/data/applications/numinous.desktop" \
            || fail "launcher self-test: the Linux launcher has no StartupWMClass"
        desktop_entry_is_managed "$home/Desktop/Numinous.desktop" "$target" \
            || fail "launcher self-test: the Linux desktop shortcut is incomplete"
        install_linux_launchers "$second_target" "$icon"
        desktop_entry_is_managed "$home/data/applications/numinous.desktop" \
            "$second_target" \
            || fail "launcher self-test: the Linux application launcher did not update"
        remove_linux_launchers "$second_target"
        [ ! -e "$home/data/applications/numinous.desktop" ] \
            && [ ! -e "$home/Desktop/Numinous.desktop" ] \
            || fail "launcher self-test: Linux uninstall retained a managed launcher"

        printf '%s\n' personal >"$home/data/applications/numinous.desktop"
        printf '%s\n' personal >"$home/Desktop/Numinous.desktop"
        install_linux_launchers "$target" "$icon"
        [ "$(cat "$home/data/applications/numinous.desktop")" = personal ] \
            && [ "$(cat "$home/Desktop/Numinous.desktop")" = personal ] \
            || fail "launcher self-test: Linux replaced a user-owned launcher"
        remove_linux_launchers "$target"
        [ -f "$home/data/applications/numinous.desktop" ] \
            && [ -f "$home/Desktop/Numinous.desktop" ] \
            || fail "launcher self-test: Linux removed a user-owned launcher"
        rm -f -- "$home/data/applications/numinous.desktop" \
            "$home/Desktop/Numinous.desktop"

        mkdir -p "$home/working"
        (
            cd "$home/working"
            XDG_DATA_HOME=relative-data
            export XDG_DATA_HOME
            install_linux_launchers "$target" "$icon"
            desktop_entry_is_managed \
                "$home/.local/share/applications/numinous.desktop" "$target" \
                || fail "launcher self-test: relative XDG_DATA_HOME did not use the default"
            [ ! -e "$home/working/relative-data" ] \
                || fail "launcher self-test: relative XDG_DATA_HOME escaped into the working tree"
            remove_linux_launchers "$target"
        )
        [ ! -e "$home/.local/share/applications/numinous.desktop" ] \
            && [ ! -e "$home/Desktop/Numinous.desktop" ] \
            || fail "launcher self-test: fallback Linux launcher cleanup was incomplete"
    )
    case "$(uname -s)" in
        MINGW* | MSYS* | CYGWIN*) ;;
        *)
            (
                HOME="$home"
                export HOME
                install_macos_launcher "$target" "$icon"
                mac_bundle_is_managed "$home/Applications/Numinous.app" "$target" \
                    || fail "launcher self-test: the macOS application bundle is incomplete"
                [ -L "$home/Desktop/Numinous.app" ] \
                    || fail "launcher self-test: the macOS desktop shortcut is missing"
                install_macos_launcher "$target" "$icon"
                mac_bundle_is_managed "$home/Applications/Numinous.app" "$target" \
                    || fail "launcher self-test: the macOS application bundle did not update"
                remove_macos_launcher "$target"
                [ ! -e "$home/Applications/Numinous.app" ] \
                    && [ ! -L "$home/Desktop/Numinous.app" ] \
                    || fail "launcher self-test: macOS uninstall retained a managed launcher"

                mkdir -p "$home/Applications/Numinous.app"
                printf '%s\n' personal >"$home/Applications/Numinous.app/personal"
                printf '%s\n' personal >"$home/Desktop/Numinous.app"
                install_macos_launcher "$target" "$icon"
                [ -f "$home/Applications/Numinous.app/personal" ] \
                    && [ "$(cat "$home/Desktop/Numinous.app")" = personal ] \
                    || fail "launcher self-test: macOS replaced a user-owned launcher"
                remove_macos_launcher "$target"
                [ -f "$home/Applications/Numinous.app/personal" ] \
                    && [ -f "$home/Desktop/Numinous.app" ] \
                    || fail "launcher self-test: macOS removed a user-owned launcher"
            )
            ;;
    esac
    say "POSIX application launcher creation and cleanup: pass."
}

uninstall_options_are_clear() {
    [ "$SOURCE_MODE" -eq 0 ] \
        && [ -z "$LOCAL_ARCHIVE" ] \
        && [ -z "$ATTESTED_SHA256" ] \
        && [ -z "$LOCAL_SOUNDTRACK" ] \
        && [ -z "$ATTESTED_SOUNDTRACK_SHA256" ] \
        && [ -z "$RELEASE_ARCHIVE" ] \
        && [ -z "$RELEASE_CHECKSUM" ] \
        && [ -z "$SOUNDTRACK_ARCHIVE" ] \
        && [ -z "$SOUNDTRACK_CHECKSUM" ] \
        && [ -z "$SOUNDTRACK_CONTENT_CHECKSUM" ] \
        && [ -z "$RELEASE_TAG" ]
}

test_update_helper_signal_cleanup() (
    [ -f "$0" ] || return 0
    nonce="$(printf '%032x' "$$")"
    helper="${TMPDIR:-/tmp}/numinous-update-$nonce.sh"
    output="$1/helper-signal-output"
    [ ! -e "$helper" ] && [ ! -L "$helper" ] \
        || fail "helper self-test: private helper path already exists"
    sleeper=''
    helper_pid=''
    trap '
        [ -z "$helper_pid" ] || kill "$helper_pid" 2>/dev/null || true
        [ -z "$sleeper" ] || kill "$sleeper" 2>/dev/null || true
        rm -f -- "$helper" "$output"
    ' EXIT HUP INT TERM
    cp "$0" "$helper"
    sleep 30 &
    sleeper="$!"
    HOME="$1/home" NUMINOUS_HOME="$1/helper-install" \
        sh "$helper" --no-modify-path --uninstall \
            --wait-for-pid "$sleeper" --delete-installer "$helper" \
            >"$output" 2>&1 &
    helper_pid="$!"
    sleep 1
    grep -Fq 'before uninstalling.' "$output" \
        || fail "helper self-test: the uninstall helper did not enter its wait"
    kill -TERM "$helper_pid"
    wait "$helper_pid" 2>/dev/null || true
    helper_pid=''
    [ ! -e "$helper" ] && [ ! -L "$helper" ] \
        || fail "helper self-test: a terminated updater retained its private script"
    kill "$sleeper" 2>/dev/null || true
    wait "$sleeper" 2>/dev/null || true
    sleeper=''
    trap - EXIT HUP INT TERM
    rm -f -- "$output"
)

test_release_provenance() (
    have() { [ "$1" = gh ]; }
    gh() {
        if [ "$1" = attestation ] && [ "$2" = verify ] && [ "$3" = --help ]; then
            printf '%s\n' '--source-digest' '--signer-digest' '--deny-self-hosted-runners'
            return 0
        fi
        [ "$#" -eq 20 ] || return 1
        [ "$1" = attestation ] && [ "$2" = verify ] \
            && [ "$3" = fixture.tar.gz ] && [ "$4" = --bundle ] \
            && [ "$5" = provenance.jsonl ] && [ "$6" = --hostname ] \
            && [ "$7" = github.com ] && [ "$8" = --repo ] \
            && [ "$9" = blisspixel/numinous ] || return 1
        shift 9
        [ "$1" = --predicate-type ] && [ "$2" = https://slsa.dev/provenance/v1 ] \
            && [ "$3" = --source-ref ] && [ "$4" = refs/tags/v1.2.3 ] \
            && [ "$5" = --source-digest ] && [ "$6" = 0123456789012345678901234567890123456789 ] \
            && [ "$7" = --signer-workflow ] \
            && [ "$8" = blisspixel/numinous/.github/workflows/release-attest.yml ] \
            && [ "$9" = --signer-digest ] || return 1
        shift 9
        [ "$1" = 0123456789012345678901234567890123456789 ] \
            && [ "$2" = --deny-self-hosted-runners ]
    }
    assert_release_provenance fixture.tar.gz provenance.jsonl v1.2.3 \
        0123456789012345678901234567890123456789
    if (assert_release_provenance fixture.tar.gz missing.jsonl v1.2.3 \
        0123456789012345678901234567890123456789) >/dev/null 2>&1; then
        fail "provenance self-test: missing evidence was accepted"
    fi
    if (assert_release_provenance fixture.tar.gz provenance.jsonl v9.9.9 \
        0123456789012345678901234567890123456789) >/dev/null 2>&1; then
        fail "provenance self-test: mismatched tag was accepted"
    fi
    if (assert_release_provenance fixture.tar.gz provenance.jsonl v1.2.3 \
        9999999999999999999999999999999999999999) >/dev/null 2>&1; then
        fail "provenance self-test: mismatched revision was accepted"
    fi
    (
        gh() {
            printf '%s\n' 'USAGE' 'gh <command> <subcommand> [flags]'
            return 1
        }
        output="${TMPDIR:-/tmp}/numinous-outdated-gh.$$"
        if assert_release_provenance fixture.tar.gz provenance.jsonl v1.2.3 \
            0123456789012345678901234567890123456789 >"$output" 2>&1; then
            fail "provenance self-test: an outdated gh was accepted"
        fi
        grep -Fq 'too old' "$output" \
            || fail "provenance self-test: outdated gh was not named"
        if grep -Fq 'USAGE' "$output"; then
            fail "provenance self-test: outdated gh dumped its help"
        fi
        if grep -Fq 'release provenance verification failed' "$output"; then
            fail "provenance self-test: outdated gh was reported as bad provenance"
        fi
        rm -f -- "$output"
    )
    # Exercise the download path with matching checksums but rejected soundtrack
    # evidence. No payload may be published before every download is authenticated.
    test_root="$(mktemp -d "${TMPDIR:-/tmp}/numinous-provenance-test.XXXXXX")"
    trap 'rm -rf -- "$test_root"' EXIT HUP INT TERM
    NUMINOUS_HOME="$test_root"
    BINARY_PATH="$test_root/bin"
    SOURCE_PATH="$test_root/src"
    SOUNDTRACK_PATH="$test_root/soundtrack"
    mkdir -p "$BINARY_PATH/radio" "$SOURCE_PATH"
    printf '%s' existing-radio >"$BINARY_PATH/radio/keep"
    printf '%s' existing-payload >"$SOURCE_PATH/keep"
    RELEASE_TAG=v1.2.3
    RELEASE_ARCHIVE='' RELEASE_CHECKSUM=''
    SOUNDTRACK_ARCHIVE='' SOUNDTRACK_CHECKSUM='' SOUNDTRACK_CONTENT_CHECKSUM=''
    os=linux
    release_target() { printf '%s' x86_64-unknown-linux-gnu; }
    release_revision() { printf '%s' 0123456789012345678901234567890123456789; }
    fetch() { printf '%s' evidence >"$2"; }
    printf '%s' payload >"$test_root/payload"
    copy_release_file() {
        case "$3" in
            *.content.sha256) printf '%064d  soundtrack-content-v1\n' 0 >"$3" ;;
            *.sha256)
                printf '%s  %s\n' "$(sha256_file "$test_root/payload")" "$(basename "${3%.sha256}")" >"$3"
                ;;
            *) printf '%s' payload >"$3" ;;
        esac
    }
    installed_soundtrack_is_current() { return 1; }
    assert_release_provenance() {
        case "$1" in *-soundtrack.tar.gz) fail "fixture provenance rejection" ;; esac
    }
    install_release_payload() { printf '%s' published >"$test_root/published"; }
    prepare_release_metadata
    if (install_latest_release) >"$test_root/result" 2>&1; then
        fail "provenance self-test: unauthenticated soundtrack was accepted"
    fi
    grep -Fq 'fixture provenance rejection' "$test_root/result" \
        && [ ! -e "$test_root/published" ] \
        && [ "$(cat "$BINARY_PATH/radio/keep")" = existing-radio ] \
        && [ "$(cat "$SOURCE_PATH/keep")" = existing-payload ] \
        || fail "provenance self-test: publication preceded authentication"
    say "POSIX installer provenance policy: pass."
)

test_download_first_provenance() (
    df_base="$(mktemp -d "${TMPDIR:-/tmp}/numinous-df-test.XXXXXX")" \
        || fail "download-first self-test: could not create temp dir"
    trap 'rm -rf -- "$df_base"' EXIT HUP INT TERM
    os=linux
    release_target() { printf '%s' x86_64-unknown-linux-gnu; }

    # 1. No gh and no archive stops with download-first instructions and creates nothing.
    no_gh_home="$df_base/no-gh-home"
    if (
        NUMINOUS_HOME="$no_gh_home"
        SOURCE_PATH="$no_gh_home/src"
        BINARY_PATH="$no_gh_home/bin"
        SOUNDTRACK_PATH="$no_gh_home/soundtrack"
        LOCAL_ARCHIVE='' ATTESTED_SHA256='' LOCAL_SOUNDTRACK='' ATTESTED_SOUNDTRACK_SHA256=''
        RELEASE_ARCHIVE='' RELEASE_CHECKSUM='' SOUNDTRACK_ARCHIVE='' SOUNDTRACK_CHECKSUM='' SOUNDTRACK_CONTENT_CHECKSUM=''
        RELEASE_TAG='v1.2.3'
        have() { return 1; }
        prepare_release_metadata
    ) >"$df_base/no-gh-out" 2>&1; then
        fail "download-first self-test: missing gh without --archive was accepted"
    fi
    grep -Fq 'numinous-v1.2.3-x86_64-unknown-linux-gnu.tar.gz' "$df_base/no-gh-out" \
        && grep -Fq "$REPO_URL/releases" "$df_base/no-gh-out" \
        && grep -Fq "$REPO_URL/attestations" "$df_base/no-gh-out" \
        && grep -Fq -- '--archive' "$df_base/no-gh-out" \
        && [ ! -e "$no_gh_home" ] \
        || fail "download-first self-test: missing gh message lacked instructions or created files"

    # Build a valid payload archive and soundtrack archive for local-archive tests.
    pkg_dir="$df_base/pkg"
    payload_root="numinous-v1.2.3-x86_64-unknown-linux-gnu"
    soundtrack_root="numinous-v1.2.3-soundtrack"
    mkdir -p "$pkg_dir/$payload_root/bin" "$pkg_dir/$soundtrack_root/radio"
    printf '%s\n' '#!/bin/sh' 'echo numinous 1.2.3' >"$pkg_dir/$payload_root/bin/numinous"
    printf '%s\n' 'play' >"$pkg_dir/$payload_root/PLAY.md"
    cat >"$pkg_dir/$payload_root/RELEASE.json" <<'EOF'
{
  "schema": "numinous.release",
  "schemaVersion": 1,
  "tag": "v1.2.3",
  "kind": "binaries",
  "target": "x86_64-unknown-linux-gnu",
  "commit": "0123456789012345678901234567890123456789"
}
EOF
    {
        printf '%s  PLAY.md\n' "$(sha256_file "$pkg_dir/$payload_root/PLAY.md")"
        printf '%s  RELEASE.json\n' "$(sha256_file "$pkg_dir/$payload_root/RELEASE.json")"
        printf '%s  bin/numinous\n' "$(sha256_file "$pkg_dir/$payload_root/bin/numinous")"
    } >"$pkg_dir/$payload_root/MANIFEST.sha256"
    payload_archive="$df_base/$payload_root.tar.gz"
    (cd "$pkg_dir" && tar -czf "$payload_archive" "$payload_root")
    payload_sha="$(sha256_file "$payload_archive")"
    printf '%s  %s.tar.gz\n' "$payload_sha" "$payload_root" >"$payload_archive.sha256"

    printf '%s\n' 'license' >"$pkg_dir/$soundtrack_root/radio/ASSET-LICENSE.txt"
    printf '%s\n' 'mp3bytes' >"$pkg_dir/$soundtrack_root/radio/track.mp3"
    cat >"$pkg_dir/$soundtrack_root/RELEASE.json" <<'EOF'
{
  "schema": "numinous.release",
  "schemaVersion": 1,
  "tag": "v1.2.3",
  "kind": "soundtrack",
  "target": "all",
  "commit": "0123456789012345678901234567890123456789"
}
EOF
    {
        printf '%s  RELEASE.json\n' "$(sha256_file "$pkg_dir/$soundtrack_root/RELEASE.json")"
        printf '%s  radio/ASSET-LICENSE.txt\n' "$(sha256_file "$pkg_dir/$soundtrack_root/radio/ASSET-LICENSE.txt")"
        printf '%s  radio/track.mp3\n' "$(sha256_file "$pkg_dir/$soundtrack_root/radio/track.mp3")"
    } >"$pkg_dir/$soundtrack_root/MANIFEST.sha256"
    soundtrack_archive="$df_base/$soundtrack_root.tar.gz"
    (cd "$pkg_dir" && tar -czf "$soundtrack_archive" "$soundtrack_root")
    soundtrack_sha="$(sha256_file "$soundtrack_archive")"
    printf '%s  %s.tar.gz\n' "$soundtrack_sha" "$soundtrack_root" >"$soundtrack_archive.sha256"

    # 2. --archive without --attested-sha256 refuses and installs nothing.
    no_digest_home="$df_base/no-digest-home"
    if (
        NUMINOUS_HOME="$no_digest_home"
        SOURCE_PATH="$no_digest_home/src"
        BINARY_PATH="$no_digest_home/bin"
        SOUNDTRACK_PATH="$no_digest_home/soundtrack"
        LOCAL_ARCHIVE="$payload_archive" ATTESTED_SHA256=''
        LOCAL_SOUNDTRACK="$soundtrack_archive" ATTESTED_SOUNDTRACK_SHA256="$soundtrack_sha"
        RELEASE_ARCHIVE='' RELEASE_CHECKSUM='' SOUNDTRACK_ARCHIVE='' SOUNDTRACK_CHECKSUM='' SOUNDTRACK_CONTENT_CHECKSUM=''
        RELEASE_TAG=''
        have() { [ "$1" != gh ] && command -v "$1" >/dev/null 2>&1; }
        prepare_release_metadata
    ) >/dev/null 2>&1; then
        fail "download-first self-test: --archive without --attested-sha256 was accepted"
    fi
    [ ! -e "$no_digest_home" ] || fail "download-first self-test: missing digest created files"

    # 3. --archive with mismatched --attested-sha256 refuses and installs nothing.
    bad_digest_home="$df_base/bad-digest-home"
    wrong_sha="$(printf '%064d' 0)"
    [ "$wrong_sha" != "$payload_sha" ] || wrong_sha="$(printf '%064d' 1)"
    if (
        NUMINOUS_HOME="$bad_digest_home"
        SOURCE_PATH="$bad_digest_home/src"
        BINARY_PATH="$bad_digest_home/bin"
        SOUNDTRACK_PATH="$bad_digest_home/soundtrack"
        LOCAL_ARCHIVE="$payload_archive" ATTESTED_SHA256="$wrong_sha"
        LOCAL_SOUNDTRACK="$soundtrack_archive" ATTESTED_SOUNDTRACK_SHA256="$soundtrack_sha"
        RELEASE_ARCHIVE='' RELEASE_CHECKSUM='' SOUNDTRACK_ARCHIVE='' SOUNDTRACK_CHECKSUM='' SOUNDTRACK_CONTENT_CHECKSUM=''
        RELEASE_TAG=''
        have() { [ "$1" != gh ] && command -v "$1" >/dev/null 2>&1; }
        prepare_release_metadata
    ) >"$df_base/bad-digest-out" 2>&1; then
        fail "download-first self-test: mismatched --attested-sha256 was accepted"
    fi
    grep -Fq 'attested SHA-256 mismatch' "$df_base/bad-digest-out" \
        || fail "download-first self-test: mismatched digest did not report mismatch"
    [ ! -e "$bad_digest_home" ] || fail "download-first self-test: mismatched digest created files"

    # 4. --archive with matching digest (and sha256: prefix) and NO gh installs and writes receipt.
    ok_home="$df_base/ok-home"
    (
        HOME="$df_base/df-home"
        export HOME
        mkdir -p "$HOME" "$ok_home"
        chmod 700 "$HOME" "$ok_home" 2>/dev/null || self_test_without_posix_modes
        claim_install_root "$ok_home"
        NUMINOUS_HOME="$ok_home"
        SOURCE_PATH="$ok_home/src"
        BINARY_PATH="$ok_home/bin"
        SOUNDTRACK_PATH="$ok_home/soundtrack"
        LOCAL_ARCHIVE="$payload_archive" ATTESTED_SHA256="sha256:$payload_sha"
        LOCAL_SOUNDTRACK="$soundtrack_archive" ATTESTED_SOUNDTRACK_SHA256="$soundtrack_sha"
        RELEASE_ARCHIVE='' RELEASE_CHECKSUM='' SOUNDTRACK_ARCHIVE='' SOUNDTRACK_CHECKSUM='' SOUNDTRACK_CONTENT_CHECKSUM=''
        RELEASE_TAG=''
        have() { [ "$1" != gh ] && command -v "$1" >/dev/null 2>&1; }
        prepare_release_metadata
        [ "$PROVENANCE_VERIFICATION" = 'user-confirmed attested digest' ] \
            || fail "download-first self-test: wrong verification mode: $PROVENANCE_VERIFICATION"
        install_latest_release
    ) >"$df_base/ok-output" 2>&1 || {
        cat "$df_base/ok-output" >&2
        fail "download-first self-test: matching attested archive was rejected"
    }
    grep -Fq 'user-confirmed attested digest' "$df_base/ok-output" \
        && grep -Fqx 'verification=user-confirmed attested digest' "$ok_home/.provenance-receipt" \
        && grep -Fqx "payload_sha256=$payload_sha" "$ok_home/.provenance-receipt" \
        && grep -Fqx "soundtrack_sha256=$soundtrack_sha" "$ok_home/.provenance-receipt" \
        && [ -f "$ok_home/src/bin/numinous" ] \
        && [ -f "$ok_home/soundtrack/radio/track.mp3" ] \
        || fail "download-first self-test: install output or receipt was incomplete"

    # 5. Mismatched sibling .sha256 sidecar is rejected even if archive matches attested digest.
    printf '%s  %s.tar.gz\n' "$wrong_sha" "$payload_root" >"$payload_archive.sha256"
    if (
        NUMINOUS_HOME="$df_base/sidecar-home"
        SOURCE_PATH="$df_base/sidecar-home/src"
        BINARY_PATH="$df_base/sidecar-home/bin"
        SOUNDTRACK_PATH="$df_base/sidecar-home/soundtrack"
        LOCAL_ARCHIVE="$payload_archive" ATTESTED_SHA256="$payload_sha"
        LOCAL_SOUNDTRACK="$soundtrack_archive" ATTESTED_SOUNDTRACK_SHA256="$soundtrack_sha"
        RELEASE_ARCHIVE='' RELEASE_CHECKSUM='' SOUNDTRACK_ARCHIVE='' SOUNDTRACK_CHECKSUM='' SOUNDTRACK_CONTENT_CHECKSUM=''
        RELEASE_TAG=''
        have() { [ "$1" != gh ] && command -v "$1" >/dev/null 2>&1; }
        prepare_release_metadata
    ) >"$df_base/sidecar-out" 2>&1; then
        fail "download-first self-test: mismatched sibling sidecar was accepted"
    fi
    grep -Fq 'sidecar does not match attested SHA-256' "$df_base/sidecar-out" \
        || fail "download-first self-test: mismatched sidecar gave wrong error"
    say "POSIX download-first attested archive checks: pass."
)

run_self_test() {
    test_release_provenance
    test_download_first_provenance
    have tar || fail "installer self-test requires tar"
    test_base="$(mktemp -d "${TMPDIR:-/tmp}/numinous-installer-test.XXXXXX")" \
        || fail "could not create the installer self-test directory"
    trap 'rm -rf -- "$test_base"' EXIT HUP INT TERM
    HOME="$test_base/home"
    export HOME
    mkdir "$HOME"
    chmod 700 "$HOME" 2>/dev/null || self_test_without_posix_modes

    if (unset SHELL; zsh_profile_is_relevant); then
        fail "profile self-test: an unset SHELL selected a missing zsh profile"
    fi
    : >"$HOME/.zshrc"
    (unset SHELL; zsh_profile_is_relevant) \
        || fail "profile self-test: an existing zsh profile was not selected"
    rm -f -- "$HOME/.zshrc"
    (SHELL=/bin/zsh; export SHELL; zsh_profile_is_relevant) \
        || fail "profile self-test: an active zsh shell was not selected"
    if (SHELL=/bin/bash; export SHELL; zsh_profile_is_relevant); then
        fail "profile self-test: bash selected a missing zsh profile"
    fi

    content_a="$test_base/content-a"
    content_b="$test_base/content-b"
    mkdir "$content_a" "$content_b"
    radio_license_hash="$(printf '%064d' 1)"
    radio_track_hash="$(printf '%064d' 2)"
    release_hash_a="$(printf '%064d' 3)"
    release_hash_b="$(printf '%064d' 4)"
    {
        printf '%s  RELEASE.json\n' "$release_hash_a"
        printf '%s  radio/ASSET-LICENSE.txt\n' "$radio_license_hash"
        printf '%s  radio/test-001.mp3\n' "$radio_track_hash"
    } >"$content_a/MANIFEST.sha256"
    {
        printf '%s  RELEASE.json\n' "$release_hash_b"
        printf '%s  radio/ASSET-LICENSE.txt\n' "$radio_license_hash"
        printf '%s  radio/test-001.mp3\n' "$radio_track_hash"
    } >"$content_b/MANIFEST.sha256"
    content_hash="$(soundtrack_content_hash "$content_a")"
    [ "$(soundtrack_content_hash "$content_b")" = "$content_hash" ] \
        || fail "soundtrack self-test: release metadata changed the content identity"
    printf '%s  soundtrack-content-v1\n' "$content_hash" \
        >"$test_base/soundtrack.content.sha256"
    [ "$(read_soundtrack_content_checksum "$test_base/soundtrack.content.sha256")" \
        = "$content_hash" ] \
        || fail "soundtrack self-test: the content checksum did not round-trip"

    printf '%s\n' fixture >"$test_base/relative-fixture"
    mkdir "$test_base/fixture-work"
    (
        INVOCATION_DIR="$test_base"
        cd "$test_base/fixture-work"
        copy_release_file relative-fixture ignored-url copied-fixture \
            "the relative release payload"
        cmp copied-fixture "$test_base/relative-fixture"
    ) || fail "fixture self-test: a relative path stopped resolving after a directory change"

    if (NUMINOUS_HOME="$HOME"; validate_install_root) >/dev/null 2>&1; then
        fail "root self-test: HOME was accepted as an install root"
    fi

    unmarked="$test_base/unmarked"
    mkdir "$unmarked"
    printf '%s\n' keep >"$unmarked/keep.txt"
    printf '%s\n' 'not a marker' >"$unmarked/.numinous-install-root"
    if root_refusal=$( (NUMINOUS_HOME="$unmarked"; validate_install_root) 2>&1); then
        fail "root self-test: an unmarked root was accepted"
    fi
    case "$root_refusal" in
        *"separate empty directory"*) ;;
        *) fail "root self-test: the unmarked-root refusal omitted recovery" ;;
    esac
    [ "$(cat "$unmarked/keep.txt")" = keep ] \
        || fail "root self-test: the rejected update changed existing files"
    if remove_install_root "$unmarked" >/dev/null 2>&1; then
        fail "uninstall self-test: an unmarked root was accepted"
    fi
    [ -d "$unmarked" ] || fail "uninstall self-test: an unmarked root was removed"

    legacy_update="$HOME/.numinous"
    mkdir -p "$legacy_update/src" "$legacy_update/bin"
    printf '%s\n' '[workspace]' >"$legacy_update/src/Cargo.toml"
    for binary in numinous numinous-app numinous-mcp; do
        printf '%s\n' binary >"$legacy_update/bin/$binary"
    done
    if (NUMINOUS_HOME="$legacy_update"; validate_install_root) >/dev/null 2>&1; then
        fail "root self-test: a legacy default install migrated without explicit consent"
    fi
    (ADOPT_LEGACY=1; NUMINOUS_HOME="$legacy_update"; validate_install_root) \
        || fail "root self-test: the exact legacy install shape could not migrate"
    printf '%s\n' keep >"$legacy_update/unexpected.txt"
    if (ADOPT_LEGACY=1; NUMINOUS_HOME="$legacy_update"; validate_install_root) \
        >/dev/null 2>&1; then
        fail "root self-test: a legacy root with unexpected contents was accepted"
    fi
    rm -f -- "$legacy_update/unexpected.txt"
    rm -rf -- "$legacy_update"

    legacy_uninstall="$HOME/.numinous"
    mkdir -p "$legacy_uninstall/src" "$legacy_uninstall/bin"
    printf '%s\n' '[workspace]' >"$legacy_uninstall/src/Cargo.toml"
    for binary in numinous numinous-app numinous-mcp; do
        printf '%s\n' binary >"$legacy_uninstall/bin/$binary"
    done
    printf '%s\n' "$LEGACY_INSTALL_MARKER_TEXT" \
        >"$legacy_uninstall/.numinous-install-root"
    if remove_install_root "$legacy_uninstall" >/dev/null 2>&1; then
        fail "uninstall self-test: a legacy default install was removed without explicit consent"
    fi
    [ -d "$legacy_uninstall" ] \
        || fail "uninstall self-test: rejected legacy removal changed the root"
    (ADOPT_LEGACY=1; remove_install_root "$legacy_uninstall")
    [ ! -e "$legacy_uninstall" ] \
        || fail "uninstall self-test: the exact legacy install was retained"

    forged="$HOME/.numinous"
    mkdir "$forged"
    printf '%s\n' "$LEGACY_INSTALL_MARKER_TEXT" >"$forged/.numinous-install-root"
    printf '%s\n' keep >"$forged/keep.txt"
    if remove_install_root "$forged" >/dev/null 2>&1; then
        fail "uninstall self-test: a forged public marker was accepted"
    fi
    [ -f "$forged/keep.txt" ] \
        || fail "uninstall self-test: a forged public marker removed unrelated data"

    marked="$test_base/marked"
    mkdir "$marked"
    claim_install_root "$marked"
    printf '%s\n' keep >"$test_base/adjacent.txt"
    remove_install_root "$marked"
    [ ! -e "$marked" ] && [ -f "$test_base/adjacent.txt" ] \
        || fail "uninstall self-test: marked-root removal crossed its boundary"

    if ! self_test_without_posix_modes; then
        authority_base="$test_base/authority"
        authority_parent="$authority_base/parent"
        authority_root="$authority_parent/root"
        mkdir -p "$authority_root"
        chmod 700 "$authority_base" "$authority_parent"
        claim_install_root "$authority_root"
        printf '%s\n' keep >"$authority_root/keep.txt"
        for mutable in "$authority_parent" "$authority_base"; do
            chmod 777 "$mutable"
            if remove_install_root "$authority_root" >/dev/null 2>&1; then
                fail "uninstall self-test: a replaceable ancestor was accepted"
            fi
            [ -f "$authority_root/keep.txt" ] && [ -f "$test_base/adjacent.txt" ] \
                || fail "uninstall self-test: rejecting a replaceable ancestor removed data"
            chmod 700 "$mutable"
        done
        if [ "$(uname -s)" = Darwin ]; then
            for acl_right in delete delete_child writesecurity chown; do
                chmod +a "everyone allow $acl_right" "$authority_parent"
                if remove_install_root "$authority_root" >/dev/null 2>&1; then
                    fail "uninstall self-test: a replacement-granting ACL was accepted"
                fi
                [ -f "$authority_root/keep.txt" ] \
                    || fail "uninstall self-test: rejecting an ACL removed data"
                chmod -a "everyone allow $acl_right" "$authority_parent"
            done
        fi
        # A sticky parent owned by this user preserves the root's name against
        # other accounts, like a normal per-user directory beneath /tmp.
        chmod 1777 "$authority_parent"
        remove_install_root "$authority_root"
        [ ! -e "$authority_root" ] \
            || fail "uninstall self-test: a trusted sticky parent was rejected"
    fi

    for acl_right in delete delete_child writesecurity chown; do
        if printf ' 0: user:other allow list,%s,readsecurity\n' "$acl_right" \
            | mac_acl_has_no_replacement_allow; then
            fail "uninstall self-test: the macOS ACL policy accepted replacement rights"
        fi
    done
    printf '%s\n' ' 0: group:everyone deny delete' \
        ' 1: user:other allow list,search,readsecurity' \
        | mac_acl_has_no_replacement_allow \
        || fail "uninstall self-test: harmless macOS ACL entries were refused"

    source_root="$test_base/source-root"
    source_dir="$source_root/src"
    binary_dir="$source_root/bin"
    mkdir "$source_root"
    claim_install_root "$source_root"
    mkdir -p "$source_dir/.git" "$source_dir/target"
    printf '%s\n' 'alternate origin' >"$source_dir/.git/config"
    printf '%s\n' untrusted >"$source_dir/untrusted.txt"
    printf '%s\n' 'untrusted cache' >"$source_dir/target/cached.txt"
    mkdir -p "$test_base/source-outside/radio"
    printf '%s\n' keep >"$test_base/source-outside/radio/keep.txt"
    ln -s "$test_base/source-outside" "$binary_dir"
    mkdir -p "$test_base/package/numinous-main"
    printf '%s\n' trusted >"$test_base/package/numinous-main/trusted.txt"
    (cd "$test_base/package" && tar -czf "$test_base/trusted.tar.gz" numinous-main)
    install_source_archive "$source_root" "$source_dir" "$binary_dir" \
        "$test_base/trusted.tar.gz"
    [ -f "$source_dir/trusted.txt" ] \
        && [ ! -e "$source_dir/untrusted.txt" ] \
        && [ ! -e "$source_dir/target/cached.txt" ] \
        && [ -f "$test_base/source-outside/radio/keep.txt" ] \
        || fail "provenance self-test: old source or build cache influenced the update"

    mkdir "$test_base/installed-bin" "$test_base/stale-bin"
    printf '%s\n' '#!/bin/sh' 'exit 0' >"$test_base/installed-bin/numinous"
    printf '%s\n' '#!/bin/sh' 'exit 99' >"$test_base/stale-bin/numinous"
    chmod +x "$test_base/installed-bin/numinous" "$test_base/stale-bin/numinous"
    profile="$HOME/.profile"
    printf '%s\n' \
        "export PATH=\"$test_base/stale-bin:\$PATH\" # $INSTALLER_NOTE" \
        "export PATH=\"$test_base/stale-bin:\$PATH\"" >"$profile"
    chmod 600 "$profile" 2>/dev/null || self_test_without_posix_modes
    quoted_test_bin="$(posix_quote "$test_base/installed-bin")"
    test_path_line="export PATH=$quoted_test_bin:\$PATH # $INSTALLER_NOTE"
    add_path_line "$profile" "$test_path_line"
    [ "$(grep -Fc "$INSTALLER_NOTE" "$profile")" = 1 ] \
        || fail "PATH self-test: the installer-owned line was duplicated"
    set -- $(stat_owner_mode_identity "$profile")
    [ "$#" = 3 ] && mode_is "$2" 600 \
        || fail "PATH self-test: profile refresh changed its access mode"
    resolved_from_profile="$(. "$profile"; command -v numinous)"
    [ "$resolved_from_profile" = "$test_base/installed-bin/numinous" ] \
        || fail "PATH self-test: the refreshed profile retained stale precedence"
    linked_profile="$HOME/.bashrc"
    linked_target="$HOME/managed-profile"
    cp "$profile" "$linked_target"
    if ln -s "$linked_target" "$linked_profile" 2>/dev/null \
        && [ -L "$linked_profile" ]; then
        add_path_line "$linked_profile" "$test_path_line"
        [ -L "$linked_profile" ] \
            || fail "PATH self-test: profile refresh replaced a symbolic link"
        [ "$(grep -Fc "$INSTALLER_NOTE" "$linked_target")" = 1 ] \
            || fail "PATH self-test: profile refresh missed the symbolic-link target"
    else
        rm -f -- "$linked_profile"
    fi
    verify_installed_cli "$test_base/installed-bin" "$test_base/stale-bin:$PATH" \
        || fail "PATH self-test: a stale earlier command defeated verified precedence"

    bash_home="$test_base/bash-path-home"
    mkdir "$bash_home"
    (
        HOME="$bash_home"
        export HOME
        : >"$HOME/.bash_profile"
        install_bash_path_lines "$test_path_line"
        grep -Fq "$INSTALLER_NOTE" "$HOME/.bashrc" \
            || fail "PATH self-test: bashrc did not receive the installer line"
        if [ -e "$HOME/.profile" ] && grep -Fq "$INSTALLER_NOTE" "$HOME/.profile"; then
            fail "PATH self-test: profile duplicated a login bash that has bash_profile"
        fi
        if grep -Fq "$INSTALLER_NOTE" "$HOME/.bash_profile"; then
            fail "PATH self-test: bash_profile received a duplicate installer line"
        fi
        rm -f -- "$HOME/.bash_profile" "$HOME/.bashrc"
        install_bash_path_lines "$test_path_line"
        grep -Fq "$INSTALLER_NOTE" "$HOME/.bashrc" \
            && grep -Fq "$INSTALLER_NOTE" "$HOME/.profile" \
            || fail "PATH self-test: a bash without bash_profile missed profile or bashrc"
        [ "$(grep -Fc "$INSTALLER_NOTE" "$HOME/.bashrc")" = 1 ] \
            && [ "$(grep -Fc "$INSTALLER_NOTE" "$HOME/.profile")" = 1 ] \
            || fail "PATH self-test: bash path lines were duplicated inside one file"
    )

    test_platform_launchers "$test_base"
    if (UNINSTALL=1; SOURCE_MODE=1; uninstall_options_are_clear); then
        fail "option self-test: uninstall accepted source-install options"
    fi
    if (UNINSTALL=1; RELEASE_TAG=v1.2.3; uninstall_options_are_clear); then
        fail "option self-test: uninstall accepted release-install options"
    fi
    test_update_helper_signal_cleanup "$test_base"

    rm -rf -- "$test_base"
    trap - EXIT HUP INT TERM
    say "POSIX installer root, uninstall, and provenance checks: pass."
}

usage() {
    say "Numinous installer (macOS and Linux)."
    say ""
    say "  install.sh                  install or update Numinous (verifies with gh)"
    say "  install.sh --archive <file> --attested-sha256 <hex>"
    say "             --soundtrack <file> --attested-soundtrack-sha256 <hex>"
    say "                              install downloaded release archives after confirming"
    say "                              their digests at $REPO_URL/attestations"
    say "  install.sh --uninstall      remove ~/.numinous and the PATH lines it added"
    say "  install.sh --no-modify-path install without editing any shell profile"
    say "  install.sh --adopt-legacy   explicitly migrate an older default-root install"
    say "  install.sh --source         build the current main branch from source"
    say ""
    say "NUMINOUS_HOME overrides the install root (default ~/.numinous)."
    say "Downloaded archives require GitHub CLI (gh) or user-confirmed attested digests."
    say "Play history in ~/.numinous-journey and friends is never touched."
}

UNINSTALL=0
MODIFY_PATH=1
ADOPT_LEGACY=0
SOURCE_MODE=0
SELF_TEST=0
LOCAL_ARCHIVE=''
ATTESTED_SHA256=''
LOCAL_SOUNDTRACK=''
ATTESTED_SOUNDTRACK_SHA256=''
PROVENANCE_VERIFICATION='gh attestation'
RELEASE_ARCHIVE=''
RELEASE_CHECKSUM=''
SOUNDTRACK_ARCHIVE=''
SOUNDTRACK_CHECKSUM=''
SOUNDTRACK_CONTENT_CHECKSUM=''
RELEASE_TAG=''
WAIT_FOR_PID=0
DELETE_INSTALLER=''
while [ $# -gt 0 ]; do
    case "$1" in
        --uninstall) UNINSTALL=1 ;;
        --no-modify-path) MODIFY_PATH=0 ;;
        --adopt-legacy) ADOPT_LEGACY=1 ;;
        --source) SOURCE_MODE=1 ;;
        --self-test) SELF_TEST=1 ;;
        --archive | --attested-sha256 | --soundtrack | --attested-soundtrack-sha256 | \
            --release-archive | --release-checksum | --soundtrack-archive | \
            --soundtrack-checksum | --soundtrack-content-checksum | \
            --release-tag | --wait-for-pid | \
            --delete-installer)
            option="$1"
            shift
            [ $# -gt 0 ] || fail "$option needs a value"
            case "$option" in
                --archive) LOCAL_ARCHIVE="$1" ;;
                --attested-sha256) ATTESTED_SHA256="$1" ;;
                --soundtrack) LOCAL_SOUNDTRACK="$1" ;;
                --attested-soundtrack-sha256) ATTESTED_SOUNDTRACK_SHA256="$1" ;;
                --release-archive) RELEASE_ARCHIVE="$1" ;;
                --release-checksum) RELEASE_CHECKSUM="$1" ;;
                --soundtrack-archive) SOUNDTRACK_ARCHIVE="$1" ;;
                --soundtrack-checksum) SOUNDTRACK_CHECKSUM="$1" ;;
                --soundtrack-content-checksum) SOUNDTRACK_CONTENT_CHECKSUM="$1" ;;
                --release-tag) RELEASE_TAG="$1" ;;
                --wait-for-pid) WAIT_FOR_PID="$1" ;;
                --delete-installer) DELETE_INSTALLER="$1" ;;
            esac
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        *) fail "unknown option '$1' (try --help)" ;;
    esac
    shift
done

if [ "$SELF_TEST" -eq 1 ]; then
    run_self_test
    exit 0
fi

if [ "$SOURCE_MODE" -eq 1 ] \
    && { [ -n "$LOCAL_ARCHIVE" ] || [ -n "$ATTESTED_SHA256" ] \
        || [ -n "$LOCAL_SOUNDTRACK" ] || [ -n "$ATTESTED_SOUNDTRACK_SHA256" ] \
        || [ -n "$RELEASE_ARCHIVE" ] || [ -n "$RELEASE_CHECKSUM" ] \
        || [ -n "$SOUNDTRACK_ARCHIVE" ] || [ -n "$SOUNDTRACK_CHECKSUM" ] \
        || [ -n "$SOUNDTRACK_CONTENT_CHECKSUM" ] \
        || [ -n "$RELEASE_TAG" ]; }; then
    fail "--source cannot be combined with release archive or fixture options"
fi
if [ "$UNINSTALL" -eq 1 ] && ! uninstall_options_are_clear; then
    fail "--uninstall cannot be combined with install or release options"
fi

cleanup_update_installer() {
    [ -n "$DELETE_INSTALLER" ] || return 0
    case "$DELETE_INSTALLER" in /*) ;; *) return 0 ;; esac
    [ -f "$DELETE_INSTALLER" ] && [ ! -L "$DELETE_INSTALLER" ] || return 0
    delete_parent="$(CDPATH= cd -P "$(dirname "$DELETE_INSTALLER")" 2>/dev/null && pwd)" \
        || return 0
    temp_parent="$(CDPATH= cd -P "${TMPDIR:-/tmp}" 2>/dev/null && pwd)" || return 0
    [ "$delete_parent" = "$temp_parent" ] || return 0
    delete_name="$(basename "$DELETE_INSTALLER")"
    printf '%s' "$delete_name" \
        | grep -Eq '^numinous-update-[0-9a-f]{32}\.sh$' || return 0
    rm -f -- "$DELETE_INSTALLER"
}
trap cleanup_update_installer EXIT
trap 'cleanup_update_installer; exit 129' HUP
trap 'cleanup_update_installer; exit 130' INT
trap 'cleanup_update_installer; exit 143' TERM

case "$WAIT_FOR_PID" in
    '' | *[!0-9]*) fail "--wait-for-pid needs a non-negative process id" ;;
esac
[ "$WAIT_FOR_PID" != "$$" ] || fail "the update helper cannot wait for itself"
if [ "$WAIT_FOR_PID" -gt 0 ]; then
    if [ "$UNINSTALL" -eq 1 ]; then
        wait_action=uninstalling
    else
        wait_action=updating
    fi
    say "Waiting for the running Numinous command to close before $wait_action."
    while kill -0 "$WAIT_FOR_PID" 2>/dev/null; do sleep 1; done
fi

validate_install_root

case "$(uname -s)" in
    Darwin) os=macos ;;
    Linux) os=linux ;;
    MINGW* | MSYS* | CYGWIN*)
        fail "this looks like Windows. Use the PowerShell installer instead:
  irm ${INSTALL_PS1_URL} | iex"
        ;;
    *) fail "unsupported system '$(uname -s)'; Numinous builds on macOS, Linux, and Windows" ;;
esac

# The line this installer appends to shell profiles. The note at its end is
# the removal key: --uninstall deletes exactly the lines carrying the note,
# never a user's own PATH edits. Re-runs replace that owned line so changing
# NUMINOUS_HOME cannot leave a stale Numinous binary ahead of this install.
if [ "$NUMINOUS_HOME" = "$DEFAULT_HOME" ]; then
    path_line="export PATH=\"\$HOME/.numinous/bin:\$PATH\" # $INSTALLER_NOTE"
else
    quoted_bin_dir="$(posix_quote "$BINARY_PATH")"
    path_line="export PATH=$quoted_bin_dir:\$PATH # $INSTALLER_NOTE"
fi

if [ "$UNINSTALL" -eq 1 ]; then
    remove_platform_launchers "$os"
    remove_install_root "$NUMINOUS_HOME"
    for profile in "$HOME/.profile" "$HOME/.bash_profile" "$HOME/.bashrc" \
        "$HOME/.zprofile" "$HOME/.zshrc"; do
        strip_path_line "$profile"
    done
    rm -f "$HOME/.config/fish/conf.d/numinous.fish"
    say "Numinous is uninstalled: $NUMINOUS_HOME is gone and the PATH lines are removed."
    say "Your play history and settings stay: ~/.numinous-journey, ~/.numinous-scores, ~/.numinous-cairn, ~/.numinous-journal, ~/.numinous-preferences."
    exit 0
fi

# A downloader is needed for online installs, rustup, and the source fallback.
if have curl; then
    fetch_with_headers() { curl --proto '=https' --tlsv1.2 -fsSL -D "$3" "$1" -o "$2"; }
    fetch() { curl --proto '=https' --tlsv1.2 -fsSL "$1" -o "$2"; }
elif have wget; then
    fetch_with_headers() { wget --https-only --secure-protocol=TLSv1_2 -S -O "$2" "$1" 2>"$3"; }
    fetch() { wget --https-only --secure-protocol=TLSv1_2 -qO "$2" "$1"; }
elif [ "$SOURCE_MODE" -eq 1 ] || [ -z "$LOCAL_ARCHIVE" ]; then
    fail "neither curl nor wget is installed; install one and re-run"
fi

if [ "$SOURCE_MODE" -eq 0 ]; then
    prepare_release_metadata
    # The network lookup may take time. Check the destination again before claiming it.
    validate_install_root
fi

cd "$install_parent"
if [ ! -e "$install_name" ]; then
    mkdir -m 700 -- "$install_name"
fi
if [ ! -d "$install_name" ] || [ -L "$install_name" ]; then
    fail "NUMINOUS_HOME changed while the installer was starting"
fi
cd -P "$install_name"
if [ "$(pwd -P)" != "$NUMINOUS_HOME" ]; then
    fail "NUMINOUS_HOME changed while the installer was starting"
fi
if ! install_marker_is_valid "$NUMINOUS_HOME"; then
    claim_install_root "$NUMINOUS_HOME"
fi
SRC_DIR=src
BIN_DIR=bin

# Building main from source remains available as an explicit fallback.
if [ "$SOURCE_MODE" -eq 1 ]; then
    # A C toolchain is needed to link the Rust build. On macOS the cc on PATH is
    # a shim, so ask xcode-select whether the real tools are installed.
    if [ "$os" = macos ]; then
        if ! xcode-select -p >/dev/null 2>&1; then
            fail "the Xcode command line tools are not installed. Install them first:
  xcode-select --install
then re-run this installer"
        fi
    elif ! have cc && ! have gcc && ! have clang; then
        fail "no C compiler found. Install one first, then re-run this installer.
  Debian/Ubuntu: sudo apt-get install -y build-essential
  Fedora:        sudo dnf install -y gcc
  Arch:          sudo pacman -S --needed base-devel"
    fi

    # The audio, window, and controller builds need ALSA, xkbcommon, and libudev
    # headers on Linux (the same packages CI installs).
    if [ "$os" = linux ]; then
        if ! have pkg-config || ! pkg-config --exists alsa xkbcommon libudev 2>/dev/null; then
            fail "the build needs pkg-config plus the ALSA, xkbcommon, and libudev headers. Install them, then re-run.
  Debian/Ubuntu: sudo apt-get install -y pkg-config libasound2-dev libxkbcommon-dev libudev-dev
  Fedora:        sudo dnf install -y pkgconf-pkg-config alsa-lib-devel libxkbcommon-devel systemd-devel
  Arch:          sudo pacman -S --needed pkgconf alsa-lib libxkbcommon systemd-libs
  openSUSE:      sudo zypper install pkg-config alsa-devel libxkbcommon-devel libudev-devel"
        fi
    fi

    # Rust. Prefer rustup, which honors the exact toolchain pinned in
    # rust-toolchain.toml. Reuse an existing ~/.cargo install when present.
    if [ -d "$HOME/.cargo/bin" ]; then
        PATH="$HOME/.cargo/bin:$PATH"
    fi
    if ! have cargo; then
        say "Rust is not installed yet. Installing it with rustup (https://rustup.rs)."
        rustup_init="$(mktemp)"
        fetch "https://sh.rustup.rs" "$rustup_init"
        if [ "$MODIFY_PATH" -eq 1 ]; then
            sh "$rustup_init" -y --default-toolchain none </dev/null
        else
            sh "$rustup_init" -y --default-toolchain none --no-modify-path </dev/null
        fi
        rm -f "$rustup_init"
        PATH="$HOME/.cargo/bin:$PATH"
        have cargo || fail "rustup finished but cargo is still missing; open a new shell and re-run"
    fi
    if ! have rustup; then
        # A distro cargo without rustup cannot honor the pinned toolchain file,
        # so accept it only if it meets the compiler floor in Cargo.toml.
        cargo_minor="$(cargo --version 2>/dev/null | sed -n 's/^cargo 1\.\([0-9][0-9]*\).*/\1/p')"
        if [ -z "$cargo_minor" ] || [ "$cargo_minor" -lt 101 ]; then
            fail "this cargo is older than the minimum supported Rust (1.101) and rustup is absent.
Install rustup from https://rustup.rs and re-run this installer"
        fi
        say "note: using the system cargo without rustup; the pinned toolchain file is ignored."
    fi

    # Replace the source from the fixed snapshot on every run. Existing
    # repository configuration, untracked files, and build caches cannot
    # influence an update.
    have tar || fail "tar is required to extract the trusted source snapshot"
    source_archive="$(mktemp "$NUMINOUS_HOME/.source.XXXXXX")" \
        || fail "could not create a source download file"
    say "Downloading the trusted source snapshot from $REPO_URL"
    fetch "$SNAPSHOT_URL" "$source_archive"
    install_source_archive "$NUMINOUS_HOME" "$SOURCE_PATH" "$BINARY_PATH" "$source_archive"
    rm -f -- "$source_archive"

    if have rustup; then
        # Install the pinned toolchain up front so the build step is only a
        # build. Older rustup releases need the toolchain named; current cargo
        # installs it on demand anyway, so a failure here is not fatal.
        (cd "$SRC_DIR" && rustup toolchain install) || true
    fi

    say "Building the release binaries (the first build takes several minutes)."
    (cd "$SRC_DIR" && cargo build --release --locked \
        --bin numinous --bin numinous-app --bin numinous-mcp)
    BINARY_SOURCE="$SRC_DIR/target/release"
    RADIO_SOURCE="$SOURCE_PATH/assets/radio"
else
    have tar || fail "tar is required to extract verified release archives"
    install_latest_release
    BINARY_SOURCE="$SRC_DIR/bin"
    RADIO_SOURCE="$SOUNDTRACK_PATH/radio"
fi

if [ -L "$BIN_DIR" ]; then
    fail "refusing symlinked bin directory $BIN_DIR"
fi
if [ -e "$BIN_DIR" ] && [ ! -d "$BIN_DIR" ]; then
    fail "refusing non-directory bin path $BIN_DIR"
fi
mkdir -p "$BIN_DIR"
for binary in numinous numinous-app numinous-mcp; do
    binary_stage="$(mktemp "$BIN_DIR/.numinous-$binary.XXXXXX")" \
        || fail "could not create a binary staging file"
    if install -m 755 "$BINARY_SOURCE/$binary" "$binary_stage" \
        && mv -f -- "$binary_stage" "$BIN_DIR/$binary"; then
        :
    else
        rm -f -- "$binary_stage"
        fail "could not publish $binary"
    fi
done
# The app finds the built-in radio next to its executable.
ln -sfn "$RADIO_SOURCE" "$BIN_DIR/radio"

install_platform_launchers "$os"

if [ "$MODIFY_PATH" -eq 1 ]; then
    install_bash_path_lines "$path_line"
    if zsh_profile_is_relevant; then
        add_path_line "$HOME/.zshrc" "$path_line"
    fi
    if [ -d "$HOME/.config/fish" ]; then
        mkdir -p "$HOME/.config/fish/conf.d"
        quoted_fish_bin="$(fish_quote "$BINARY_PATH")"
        printf '%s\n' \
            "# added by the Numinous installer" \
            "if test -d $quoted_fish_bin" \
            "    fish_add_path --prepend $quoted_fish_bin" \
            "end" >"$HOME/.config/fish/conf.d/numinous.fish"
    fi
fi

verify_installed_cli "$BINARY_PATH" "$PATH"
PATH="$BINARY_PATH:$PATH"
export PATH

say ""
say "Numinous is installed."
say ""
say "  numinous-app     the window: rooms, sound, games, the radio"
say "  numinous         the same world, live in the terminal"
say ""
say "Digital minds connect over MCP. Point your client at:"
say "  $BINARY_PATH/numinous-mcp"
say ""
if [ "$MODIFY_PATH" -eq 1 ]; then
    say "PATH was updated. Open a new terminal, then launch the verified app path:"
    say "  $BINARY_PATH/numinous-app"
else
    say "PATH was not modified. Add this yourself, or run the binaries by full path:"
    say "  $path_line"
fi
say ""
say "Read PLAY.md first if you read anything: $SOURCE_PATH/PLAY.md"
if [ "$SOURCE_MODE" -eq 1 ]; then
    say "This source build follows main. Re-run with --source to update it."
else
    installed_release="$(cat "$NUMINOUS_HOME/.installed-release")"
    say "Installed release: $installed_release"
    say "Provenance verification: $PROVENANCE_VERIFICATION"
    say "Update any time with: numinous update"
fi
say "Uninstall any time with: numinous uninstall"

cleanup_update_installer
trap - EXIT HUP INT TERM

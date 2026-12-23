//! Local persistence helpers shared by the App, CLI, and MCP faces.
//!
//! The domain types stay pure: [`Journey`] and [`Scoreboard`] still parse and
//! serialize text without owning file I/O. This module owns the defensive local
//! file behavior every face needs: one lock file per state file,
//! merge-before-write semantics, and same-directory temp writes before commit.

pub mod radio_tracks;

use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::project::{
    MAX_PROJECT_FILE_BYTES, ProjectChain, ProjectDocument, ProjectDraft, ProjectError, ProjectStore,
};
use crate::{
    AppPreferences, AppPreferencesSnapshot, Journal, JournalRecord, Journey, PreferencesSource,
    Scoreboard,
};

const LOCK_RETRIES: usize = 2500;
const LOCK_SLEEP: Duration = Duration::from_millis(2);
const LOCK_STALE_AFTER_SECS: u64 = 30 * 60;
/// A much shorter grace for a lock whose holder process is confidently gone. A
/// real writer holds the lock for milliseconds, so a lock older than this from a
/// dead PID is certainly abandoned; recovering it here (instead of waiting the
/// full staleness window) means a hard crash blocks other writers for seconds,
/// not half an hour.
const LOCK_DEAD_PID_GRACE_SECS: u64 = 10;
const MAX_JOURNEY_FILE_BYTES: u64 = 64 * 1024;
const MAX_LOCK_FILE_BYTES: u64 = 4 * 1024;
const MAX_JOURNAL_FILE_BYTES: u64 = 1024 * 1024;
const MAX_SCOREBOARD_FILE_BYTES: u64 = 1024 * 1024;
const MAX_PREFERENCES_FILE_BYTES: u64 = 4 * 1024;
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);
const MAX_MANAGED_CACHE_ENTRIES: usize = 4096;
const MAX_MANAGED_SIDECARS: usize = 4096;

/// Resolved locations for every Numinous-managed local state store and the
/// user-selected radio source protected from managed cache erasure.
///
/// User-selected exports and the installed application tree are deliberately
/// outside this set because their locations and ownership have separate
/// lifecycles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalStatePaths {
    /// Journey progress text file.
    pub journey: PathBuf,
    /// Shared high-score text file.
    pub scores: PathBuf,
    /// Player-owned local Cairn draft text file.
    pub cairn: PathBuf,
    /// Player-owned opt-in MCP experience journal.
    pub journal: PathBuf,
    /// Explicit project chain. This is not the journal.
    pub project: PathBuf,
    /// Versioned App preferences file.
    pub preferences: PathBuf,
    /// Flat directory of generated radio WAV files.
    pub radio_cache: PathBuf,
    /// User-selected soundtrack source, if configured. This path is never
    /// inventoried or erased; it exists here only to reject cache overlap.
    pub protected_radio_source: Option<PathBuf>,
    /// App crash diagnostic text file.
    pub crash_log: PathBuf,
}

/// Resolve every Numinous-managed local state location through one shared
/// environment precedence rule.
///
/// `NUMINOUS_JOURNEY`, `NUMINOUS_SCORES`, `NUMINOUS_CAIRN`,
/// `NUMINOUS_JOURNAL`, `NUMINOUS_PROJECT`, and `NUMINOUS_PREFERENCES` override their individual
/// stores. Other paths are rooted at `HOME`, then `USERPROFILE`, then the
/// current directory when neither home variable exists. `NUMINOUS_RADIO`
/// selects a playable soundtrack pack. It is carried only as a protected path
/// so it can never silently become a managed cache erasure target.
#[must_use]
pub fn resolve_local_state_paths() -> LocalStatePaths {
    resolve_local_state_paths_with(|name| std::env::var_os(name))
}

fn resolve_local_state_paths_with(
    mut read_environment: impl FnMut(&str) -> Option<OsString>,
) -> LocalStatePaths {
    let home = read_environment("HOME")
        .or_else(|| read_environment("USERPROFILE"))
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    let protected_radio_source = read_environment("NUMINOUS_RADIO").map(PathBuf::from);
    let mut managed_file = |variable: &str, fallback: &str| {
        read_environment(variable).map_or_else(|| home.join(fallback), PathBuf::from)
    };
    LocalStatePaths {
        journey: managed_file("NUMINOUS_JOURNEY", ".numinous-journey"),
        scores: managed_file("NUMINOUS_SCORES", ".numinous-scores"),
        cairn: managed_file("NUMINOUS_CAIRN", ".numinous-cairn"),
        journal: managed_file("NUMINOUS_JOURNAL", ".numinous-journal"),
        project: managed_file("NUMINOUS_PROJECT", ".numinous-project"),
        preferences: managed_file("NUMINOUS_PREFERENCES", ".numinous-preferences"),
        radio_cache: home.join(".numinous-radio"),
        protected_radio_source,
        crash_log: home.join(".numinous-crash.log"),
    }
}

/// Metadata for one expected regular state file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalFileInventory {
    /// Resolved selected path.
    pub path: PathBuf,
    /// Whether any filesystem object exists at the path.
    pub exists: bool,
    /// Regular-file length, or zero for a missing or unexpected object.
    pub bytes: u64,
    /// False when the selected path is a directory, link, or other unexpected
    /// object. Erasure rejects such an object instead of following it.
    pub managed_file: bool,
    /// Adjacent lock, recovery, or orphan temporary files owned by this store.
    pub sidecar_files: usize,
    /// Bytes in recognized adjacent sidecar files.
    pub sidecar_bytes: u64,
    /// Whether sidecar inspection stopped at its bounded directory-entry cap.
    pub sidecar_scan_capped: bool,
}

/// Journey facts useful for a transparent local-state preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalJourneyInventory {
    /// Journey file metadata.
    pub file: LocalFileInventory,
    /// Unique catalog rooms recorded in the Journey.
    pub rooms_entered: usize,
    /// Recorded Journey wins.
    pub wins: u32,
    /// Recorded Journey plays.
    pub plays: u32,
    /// Recorded hidden discoveries.
    pub secrets_heard: u32,
}

/// Score-table facts useful for a transparent local-state preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalScoresInventory {
    /// Score file metadata.
    pub file: LocalFileInventory,
    /// Valid bounded score entries.
    pub entries: usize,
}

/// Local Cairn facts. Bundled founding stones are application content and do
/// not contribute to this player-owned draft count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalCairnInventory {
    /// Local Cairn file metadata.
    pub file: LocalFileInventory,
    /// Valid player-owned draft lines, excluding bundled founding stones.
    pub local_drafts: usize,
}

/// Metadata for the flat generated-radio cache.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalCacheInventory {
    /// Resolved generated-radio directory path.
    pub path: PathBuf,
    /// Whether any filesystem object exists at the path.
    pub exists: bool,
    /// Total bytes across recognized direct WAV files.
    pub bytes: u64,
    /// Recognized direct WAV files.
    pub files: usize,
    /// Direct entries that are not regular WAV files.
    pub unexpected_entries: usize,
    /// Whether inspection stopped at the bounded entry cap.
    pub truncated: bool,
    /// Adjacent transaction lock or recovery marker files.
    pub sidecar_files: usize,
    /// Bytes in adjacent transaction lock or recovery marker files.
    pub sidecar_bytes: u64,
    /// Whether adjacent temporary-file inspection reached its cap.
    pub sidecar_scan_capped: bool,
}

/// Truthful point-in-time inventory of Numinous-managed local state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalStateInventory {
    /// Journey inventory and bounded progress counts.
    pub journey: LocalJourneyInventory,
    /// Score inventory and bounded entry count.
    pub scores: LocalScoresInventory,
    /// Local Cairn inventory and valid draft count.
    pub cairn: LocalCairnInventory,
    /// Opt-in experience journal inventory.
    pub journal: LocalFileInventory,
    /// Explicit project chain inventory.
    pub project: LocalFileInventory,
    /// Versioned App preferences inventory.
    pub preferences: LocalFileInventory,
    /// Generated-radio cache inventory.
    pub radio_cache: LocalCacheInventory,
    /// App crash-log inventory.
    pub crash_log: LocalFileInventory,
}

impl LocalStateInventory {
    /// Bytes in regular managed files and recognized cached WAV files.
    #[must_use]
    pub fn total_managed_bytes(&self) -> u64 {
        self.journey
            .file
            .bytes
            .saturating_add(self.journey.file.sidecar_bytes)
            .saturating_add(self.scores.file.bytes)
            .saturating_add(self.scores.file.sidecar_bytes)
            .saturating_add(self.cairn.file.bytes)
            .saturating_add(self.cairn.file.sidecar_bytes)
            .saturating_add(self.journal.bytes)
            .saturating_add(self.journal.sidecar_bytes)
            .saturating_add(self.project.bytes)
            .saturating_add(self.project.sidecar_bytes)
            .saturating_add(self.preferences.bytes)
            .saturating_add(self.preferences.sidecar_bytes)
            .saturating_add(self.radio_cache.bytes)
            .saturating_add(self.radio_cache.sidecar_bytes)
            .saturating_add(self.crash_log.bytes)
            .saturating_add(self.crash_log.sidecar_bytes)
    }

    /// Number of managed stores that still exist, including an unexpected
    /// object at one of the managed paths.
    #[must_use]
    pub fn managed_residue_count(&self) -> usize {
        [
            self.journey.file.exists || self.journey.file.sidecar_files != 0,
            self.scores.file.exists || self.scores.file.sidecar_files != 0,
            self.cairn.file.exists || self.cairn.file.sidecar_files != 0,
            self.journal.exists || self.journal.sidecar_files != 0,
            self.project.exists || self.project.sidecar_files != 0,
            self.preferences.exists || self.preferences.sidecar_files != 0,
            self.radio_cache.exists || self.radio_cache.sidecar_files != 0,
            self.crash_log.exists || self.crash_log.sidecar_files != 0,
        ]
        .into_iter()
        .filter(|exists| *exists)
        .count()
    }
}

/// Exact stores selected for one confirmed erasure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalStateEraseSelection {
    /// Erase Journey progress.
    pub journey: bool,
    /// Erase shared scores.
    pub scores: bool,
    /// Erase player-owned local Cairn drafts.
    pub cairn: bool,
    /// Erase the opt-in experience journal.
    pub journal: bool,
    /// Erase the explicit project chain.
    pub project: bool,
    /// Erase versioned App preferences.
    pub preferences: bool,
    /// Erase recognized generated radio tracks.
    pub radio_cache: bool,
    /// Erase the App crash diagnostic.
    pub crash_log: bool,
}

impl LocalStateEraseSelection {
    /// Select every Numinous-managed local store.
    #[must_use]
    pub const fn complete() -> Self {
        Self {
            journey: true,
            scores: true,
            cairn: true,
            journal: true,
            project: true,
            preferences: true,
            radio_cache: true,
            crash_log: true,
        }
    }
}

/// A confirmed erasure stopped at one named store. Earlier stores in the
/// fixed deletion order may already be absent, so callers should inspect again
/// before reporting residue.
#[derive(Debug)]
pub struct LocalStateEraseError {
    target: &'static str,
    source: io::Error,
}

/// Exclusive process-local persistence guard for one managed state root.
///
/// A producer that writes the generated-radio cache holds this same guard as
/// complete erasure, preventing publication and deletion from overlapping.
pub struct LocalStateLock {
    inner: PersistLock,
}

/// Acquire the shared lock for one managed state path or directory.
pub fn lock_local_state(path: &Path) -> io::Result<LocalStateLock> {
    PersistLock::acquire(path).map(|inner| LocalStateLock { inner })
}

impl LocalStateLock {
    fn release(self) -> io::Result<()> {
        self.inner.release()
    }
}

impl LocalStateEraseError {
    /// Human-readable name of the store whose erasure failed.
    #[must_use]
    pub const fn target(&self) -> &'static str {
        self.target
    }
}

impl std::fmt::Display for LocalStateEraseError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "could not erase {}: {}",
            self.target, self.source
        )
    }
}

impl std::error::Error for LocalStateEraseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

fn state_parent(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

// Only the numeric fields and the extension use an ASCII encoding.
fn temp_fields(candidate: &OsStr) -> Option<(u32, u64)> {
    let mut parts = candidate
        .as_encoded_bytes()
        .rsplitn(4, |byte| *byte == b'.');
    if !parts.next()?.eq_ignore_ascii_case(b"tmp") {
        return None;
    }
    let counter = std::str::from_utf8(parts.next()?)
        .ok()?
        .parse::<u64>()
        .ok()?;
    let pid = std::str::from_utf8(parts.next()?)
        .ok()?
        .parse::<u32>()
        .ok()?;
    (pid != 0 && parts.next().is_some()).then_some((pid, counter))
}

fn expected_temp_name(path: &Path, candidate: &OsStr) -> Option<OsString> {
    let (pid, counter) = temp_fields(candidate)?;
    Some(temp_name(path, pid, counter))
}

#[derive(Default)]
struct TempSpellings {
    exact: bool,
    literal_suffix: bool,
    other_suffix: bool,
}

fn visit_store_temps(
    path: &Path,
    mut visit: impl FnMut(PathBuf, fs::Metadata) -> io::Result<()>,
) -> io::Result<bool> {
    let entries = match fs::read_dir(state_parent(path)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    let mut spellings = std::collections::BTreeMap::<_, TempSpellings>::new();
    let mut capped = false;
    for (index, entry) in entries.enumerate() {
        if index == MAX_MANAGED_SIDECARS {
            capped = true;
            break;
        }
        let name = entry?.file_name();
        let Some((pid, counter)) = temp_fields(&name) else {
            continue;
        };
        let suffix = temp_suffix(pid, counter);
        let raw = name.as_encoded_bytes();
        if !raw.starts_with(b".")
            || raw.len() <= suffix.len() + 1
            || !raw[raw.len() - suffix.len()..].eq_ignore_ascii_case(suffix.as_bytes())
        {
            continue;
        }
        let group = spellings.entry((pid, counter)).or_default();
        if raw.ends_with(b".tmp") {
            group.literal_suffix = true;
            group.exact |= name == temp_name(path, pid, counter);
        } else {
            group.other_suffix = true;
        }
    }
    for ((pid, counter), group) in spellings {
        if !group.literal_suffix || (capped && !group.exact) {
            continue;
        }
        // The volume resolves the owner's spelling. Act only on that name,
        // even if other directory entries are hard links to the same inode.
        let candidate = path.with_file_name(temp_name(path, pid, counter));
        match fs::symlink_metadata(&candidate) {
            Ok(_) if !group.exact && group.other_suffix => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "could not verify temporary-file spelling for {}",
                        candidate.display()
                    ),
                ));
            }
            Ok(metadata) => visit(candidate, metadata)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(capped)
}

fn inspect_managed_sidecars(path: &Path) -> io::Result<(usize, u64, bool)> {
    let lock = lock_path_for(path);
    let recovery = recovery_path_for(&lock);
    let mut files = 0_usize;
    let mut bytes = 0_u64;
    for sidecar in [lock, recovery] {
        match fs::symlink_metadata(sidecar) {
            Ok(metadata) => {
                files += 1;
                if metadata.file_type().is_file() {
                    bytes = bytes.saturating_add(metadata.len());
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    let capped = visit_store_temps(path, |_, metadata| {
        files += 1;
        if metadata.file_type().is_file() {
            bytes = bytes.saturating_add(metadata.len());
        }
        Ok(())
    })?;
    Ok((files, bytes, capped))
}

fn inspect_managed_file(path: &Path) -> io::Result<LocalFileInventory> {
    let resolved_path = resolved_path_for_comparison(path)?;
    let (sidecar_files, sidecar_bytes, sidecar_scan_capped) = inspect_managed_sidecars(path)?;
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            let managed_file = metadata.file_type().is_file();
            Ok(LocalFileInventory {
                path: resolved_path,
                exists: true,
                bytes: if managed_file { metadata.len() } else { 0 },
                managed_file,
                sidecar_files,
                sidecar_bytes,
                sidecar_scan_capped,
            })
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(LocalFileInventory {
            path: resolved_path,
            exists: false,
            bytes: 0,
            managed_file: true,
            sidecar_files,
            sidecar_bytes,
            sidecar_scan_capped,
        }),
        Err(error) => Err(error),
    }
}

fn inspect_managed_cache(path: &Path) -> io::Result<LocalCacheInventory> {
    let resolved_path = resolved_path_for_comparison(path)?;
    let (mut sidecar_files, mut sidecar_bytes, sidecar_scan_capped) =
        inspect_managed_sidecars(path)?;
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(LocalCacheInventory {
                path: resolved_path,
                exists: false,
                bytes: 0,
                files: 0,
                unexpected_entries: 0,
                truncated: false,
                sidecar_files,
                sidecar_bytes,
                sidecar_scan_capped,
            });
        }
        Err(error) => return Err(error),
    };
    if !metadata.file_type().is_dir() {
        return Ok(LocalCacheInventory {
            path: resolved_path,
            exists: true,
            bytes: 0,
            files: 0,
            unexpected_entries: 1,
            truncated: false,
            sidecar_files,
            sidecar_bytes,
            sidecar_scan_capped,
        });
    }

    let mut bytes = 0_u64;
    let mut files = 0_usize;
    let mut unexpected_entries = 0_usize;
    let mut truncated = false;
    for (index, entry) in fs::read_dir(path)?.enumerate() {
        if index == MAX_MANAGED_CACHE_ENTRIES {
            truncated = true;
            break;
        }
        let entry = entry?;
        let metadata = fs::symlink_metadata(entry.path())?;
        if metadata.file_type().is_file()
            && radio_tracks::generated_track(&entry.file_name()).is_some()
        {
            files += 1;
            bytes = bytes.saturating_add(metadata.len());
        } else if metadata.file_type().is_file() && radio_tracks::is_stage(&entry.file_name()) {
            sidecar_files += 1;
            sidecar_bytes = sidecar_bytes.saturating_add(metadata.len());
        } else {
            unexpected_entries += 1;
        }
    }
    Ok(LocalCacheInventory {
        path: resolved_path,
        exists: true,
        bytes,
        files,
        unexpected_entries,
        truncated,
        sidecar_files,
        sidecar_bytes,
        sidecar_scan_capped,
    })
}

fn lexical_absolute_path(path: &Path) -> io::Result<PathBuf> {
    if path
        .components()
        .any(|component| component == std::path::Component::ParentDir)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "{} contains parent traversal, which managed erasure does not accept",
                path.display()
            ),
        ));
    }
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut normalized = PathBuf::new();
    for component in absolute.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "{} contains parent traversal, which managed erasure does not accept",
                        path.display()
                    ),
                ));
            }
            std::path::Component::Prefix(_)
            | std::path::Component::RootDir
            | std::path::Component::Normal(_) => normalized.push(component.as_os_str()),
        }
    }
    Ok(normalized)
}

fn resolved_path_for_comparison(path: &Path) -> io::Result<PathBuf> {
    let normalized = lexical_absolute_path(path)?;
    let mut ancestor = normalized.as_path();
    let mut missing_suffix = Vec::new();
    loop {
        match fs::symlink_metadata(ancestor) {
            Ok(_) => {
                let mut resolved = fs::canonicalize(ancestor)?;
                for name in missing_suffix.iter().rev() {
                    resolved.push(name);
                }
                return Ok(resolved);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let name = ancestor.file_name().ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!("{} has no resolvable filesystem ancestor", path.display()),
                    )
                })?;
                missing_suffix.push(name.to_os_string());
                ancestor = ancestor.parent().ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!("{} has no resolvable filesystem ancestor", path.display()),
                    )
                })?;
            }
            Err(error) => return Err(error),
        }
    }
}

#[cfg(not(windows))]
fn paths_equal_for_erasure(left: &Path, right: &Path) -> bool {
    left == right
}

#[cfg(windows)]
fn paths_equal_for_erasure(left: &Path, right: &Path) -> bool {
    left.to_string_lossy().to_lowercase() == right.to_string_lossy().to_lowercase()
}

#[cfg(not(windows))]
fn paths_overlap_for_erasure(left: &Path, right: &Path) -> bool {
    left.starts_with(right) || right.starts_with(left)
}

#[cfg(windows)]
fn paths_overlap_for_erasure(left: &Path, right: &Path) -> bool {
    let folded_components = |path: &Path| {
        path.components()
            .map(|component| component.as_os_str().to_string_lossy().to_lowercase())
            .collect::<Vec<_>>()
    };
    let left = folded_components(left);
    let right = folded_components(right);
    left.starts_with(&right) || right.starts_with(&left)
}

/// The directory entry used to name sidecars follows links in the parent only.
/// A store selected through a final symlink has separate entry and target paths.
fn resolved_entry(path: &Path) -> io::Result<PathBuf> {
    let absolute = lexical_absolute_path(path)?;
    match absolute.file_name() {
        Some(name) => Ok(resolved_path_for_comparison(state_parent(&absolute))?.join(name)),
        None => Ok(absolute),
    }
}

// Existing Unix aliases can have different spellings on a case-insensitive
// or normalizing volume. Compare the entries without following final links.
fn paths_alias_for_erasure(left: &Path, right: &Path) -> bool {
    paths_equal_for_erasure(left, right) || same_unix_entry(left, right)
}

#[cfg(unix)]
fn same_unix_entry(left: &Path, right: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    matches!(
        (fs::symlink_metadata(left), fs::symlink_metadata(right)),
        (Ok(a), Ok(b)) if a.dev() == b.dev() && a.ino() == b.ino()
    )
}

#[cfg(not(unix))]
fn same_unix_entry(_left: &Path, _right: &Path) -> bool {
    false
}

fn is_reserved_sidecar(owner: &Path, other: &Path) -> bool {
    let lock = lock_path_for(owner);
    let recovery = recovery_path_for(&lock);
    other.ancestors().any(|candidate| {
        if !paths_alias_for_erasure(state_parent(owner), state_parent(candidate)) {
            return false;
        }
        paths_alias_for_erasure(&lock, candidate)
            || paths_alias_for_erasure(&recovery, candidate)
            || candidate
                .file_name()
                .and_then(|name| expected_temp_name(owner, name))
                .is_some_and(|name| paths_alias_for_erasure(&owner.with_file_name(name), candidate))
    })
}

fn validate_local_state_paths(paths: &LocalStatePaths) -> io::Result<()> {
    let stores = [
        ("journey", &paths.journey),
        ("scores", &paths.scores),
        ("Cairn drafts", &paths.cairn),
        ("experience journal", &paths.journal),
        ("project", &paths.project),
        ("App preferences", &paths.preferences),
        ("crash log", &paths.crash_log),
        ("radio cache", &paths.radio_cache),
    ]
    .map(|(name, path)| {
        Ok((
            name,
            resolved_entry(path)?,
            resolved_path_for_comparison(path)?,
        ))
    })
    .into_iter()
    .collect::<io::Result<Vec<_>>>()?;
    for (index, (name, entry, target)) in stores.iter().enumerate() {
        for (other_name, other_entry, other_target) in &stores[index + 1..] {
            if paths_equal_for_erasure(target, other_target) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("{name} and {other_name} resolve to the same path"),
                ));
            }
            if paths_overlap_for_erasure(target, other_target) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("{name} and {other_name} paths overlap"),
                ));
            }
            for (owner, other) in [
                (entry, other_entry),
                (entry, other_target),
                (other_entry, entry),
                (other_entry, target),
            ] {
                if paths_overlap_for_erasure(owner, other) || is_reserved_sidecar(owner, other) {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!("{name} and {other_name} paths or transaction sidecars overlap"),
                    ));
                }
            }
        }
    }
    if let Some(source) = paths.protected_radio_source.as_deref() {
        let source_entry = resolved_entry(source)?;
        let source_target = resolved_path_for_comparison(source)?;
        for (name, entry, target) in &stores {
            for source in [&source_entry, &source_target] {
                if paths_overlap_for_erasure(source, entry)
                    || paths_overlap_for_erasure(source, target)
                    || is_reserved_sidecar(entry, source)
                {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!(
                            "selected radio source and {name} paths or transaction sidecars overlap"
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Inspect every Numinous-managed local state store without changing it.
pub fn inspect_local_state(paths: &LocalStatePaths) -> io::Result<LocalStateInventory> {
    let journey_file = inspect_managed_file(&paths.journey)?;
    let scores_file = inspect_managed_file(&paths.scores)?;
    let cairn_file = inspect_managed_file(&paths.cairn)?;
    let journal = inspect_managed_file(&paths.journal)?;
    let project = inspect_managed_file(&paths.project)?;
    let preferences = inspect_managed_file(&paths.preferences)?;
    let journey = if journey_file.managed_file {
        load_journey_file(&paths.journey)
    } else {
        Journey::default()
    };
    let scores = if scores_file.managed_file {
        load_scoreboard_file(&paths.scores)
    } else {
        Scoreboard::default()
    };
    let local_drafts = if cairn_file.managed_file {
        crate::cairn::local_bequest_count(&paths.cairn)
    } else {
        0
    };
    Ok(LocalStateInventory {
        journey: LocalJourneyInventory {
            file: journey_file,
            rooms_entered: journey.visited.len(),
            wins: journey.wins,
            plays: journey.plays,
            secrets_heard: journey.secrets,
        },
        scores: LocalScoresInventory {
            file: scores_file,
            entries: scores.entries.len(),
        },
        cairn: LocalCairnInventory {
            file: cairn_file,
            local_drafts,
        },
        journal,
        project,
        preferences,
        radio_cache: inspect_managed_cache(&paths.radio_cache)?,
        crash_log: inspect_managed_file(&paths.crash_log)?,
    })
}

fn reject_unmanaged_file(path: &Path) -> io::Result<()> {
    let inventory = inspect_managed_file(path)?;
    if inventory.managed_file {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is not a regular managed file", path.display()),
        ))
    }
}

fn preflight_managed_file(path: &Path) -> io::Result<()> {
    reject_unmanaged_file(path)?;
    let _temps = orphan_temp_files(path)?;
    Ok(())
}

fn remove_managed_file_locked(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    let parent = open_parent_directory(path)?;
    remove_orphan_temp_files(path)?;
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    #[cfg(unix)]
    let _sync_result = parent.sync_all();
    Ok(())
}

fn managed_cache_entries(path: &Path) -> io::Result<Option<Vec<PathBuf>>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    if !metadata.file_type().is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is not a managed cache directory", path.display()),
        ));
    }
    let mut entries = Vec::new();
    for (index, entry) in fs::read_dir(path)?.enumerate() {
        if index == MAX_MANAGED_CACHE_ENTRIES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{} exceeds the managed cache entry cap", path.display()),
            ));
        }
        let entry = entry?;
        let metadata = fs::symlink_metadata(entry.path())?;
        if !metadata.file_type().is_file()
            || (radio_tracks::generated_track(&entry.file_name()).is_none()
                && !radio_tracks::is_stage(&entry.file_name()))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "{} contains an entry not owned by the generated-radio cache and was not changed",
                    path.display()
                ),
            ));
        }
        entries.push(entry.path());
    }
    Ok(Some(entries))
}

fn remove_managed_cache_locked(path: &Path) -> io::Result<()> {
    remove_orphan_temp_files(path)?;
    let Some(entries) = managed_cache_entries(path)? else {
        return Ok(());
    };
    for entry in entries {
        fs::remove_file(entry)?;
    }
    fs::remove_dir(path)
}

fn erase_file_target(
    selected: bool,
    target: &'static str,
    path: &Path,
) -> Result<(), LocalStateEraseError> {
    if !selected {
        return Ok(());
    }
    remove_managed_file_locked(path).map_err(|source| LocalStateEraseError { target, source })
}

fn acquire_erasure_locks(
    paths: &LocalStatePaths,
    selection: LocalStateEraseSelection,
) -> Result<Vec<LocalStateLock>, LocalStateEraseError> {
    let mut selected = Vec::new();
    for (enabled, target, path) in [
        (selection.journey, "journey", &paths.journey),
        (selection.scores, "scores", &paths.scores),
        (selection.cairn, "Cairn drafts", &paths.cairn),
        (selection.journal, "experience journal", &paths.journal),
        (selection.project, "project", &paths.project),
        (selection.preferences, "App preferences", &paths.preferences),
        (selection.radio_cache, "radio cache", &paths.radio_cache),
        (selection.crash_log, "crash log", &paths.crash_log),
    ] {
        if enabled {
            let resolved =
                resolved_path_for_comparison(path).map_err(|source| LocalStateEraseError {
                    target: "local-state path layout",
                    source,
                })?;
            selected.push((resolved, target, path));
        }
    }
    selected.sort_by(|left, right| left.0.cmp(&right.0));
    let mut locks = Vec::with_capacity(selected.len());
    for (_, target, path) in selected {
        locks.push(
            lock_local_state(path).map_err(|source| LocalStateEraseError { target, source })?,
        );
    }
    Ok(locks)
}

fn preflight_selected_state(
    paths: &LocalStatePaths,
    selection: LocalStateEraseSelection,
) -> Result<(), LocalStateEraseError> {
    for (enabled, target, path) in [
        (selection.journey, "journey", &paths.journey),
        (selection.scores, "scores", &paths.scores),
        (selection.cairn, "Cairn drafts", &paths.cairn),
        (selection.journal, "experience journal", &paths.journal),
        (selection.project, "project", &paths.project),
        (selection.preferences, "App preferences", &paths.preferences),
        (selection.crash_log, "crash log", &paths.crash_log),
    ] {
        if enabled {
            preflight_managed_file(path)
                .map_err(|source| LocalStateEraseError { target, source })?;
        }
    }
    if selection.radio_cache {
        orphan_temp_files(&paths.radio_cache).map_err(|source| LocalStateEraseError {
            target: "radio cache",
            source,
        })?;
        managed_cache_entries(&paths.radio_cache).map_err(|source| LocalStateEraseError {
            target: "radio cache",
            source,
        })?;
    }
    Ok(())
}

/// Erase the exact selected local stores, then return a fresh residue inventory.
///
/// The generated-radio directory is attempted first because an unexpected
/// entry must fail closed before any personal record is removed. Remaining
/// stores then proceed from ancillary diagnostics to primary Journey state.
/// Every selected lock is released with checked cleanup before residue is
/// inspected, so a successful receipt includes no transaction sidecars.
pub fn erase_local_state(
    paths: &LocalStatePaths,
    selection: LocalStateEraseSelection,
) -> Result<LocalStateInventory, LocalStateEraseError> {
    validate_local_state_paths(paths).map_err(|source| LocalStateEraseError {
        target: "local-state path layout",
        source,
    })?;
    let locks = acquire_erasure_locks(paths, selection)?;
    preflight_selected_state(paths, selection)?;
    if selection.radio_cache {
        remove_managed_cache_locked(&paths.radio_cache).map_err(|source| LocalStateEraseError {
            target: "radio cache",
            source,
        })?;
    }
    erase_file_target(selection.crash_log, "crash log", &paths.crash_log)?;
    erase_file_target(selection.preferences, "App preferences", &paths.preferences)?;
    erase_file_target(selection.project, "project", &paths.project)?;
    erase_file_target(selection.journal, "experience journal", &paths.journal)?;
    erase_file_target(selection.cairn, "Cairn drafts", &paths.cairn)?;
    erase_file_target(selection.scores, "scores", &paths.scores)?;
    erase_file_target(selection.journey, "journey", &paths.journey)?;
    for lock in locks.into_iter().rev() {
        lock.release().map_err(|source| LocalStateEraseError {
            target: "transaction lock cleanup",
            source,
        })?;
    }
    inspect_local_state(paths).map_err(|source| LocalStateEraseError {
        target: "post-erasure inventory",
        source,
    })
}

/// Load a Journey file, repairing malformed text through [`Journey::from_text`].
///
/// A file that cannot be read at all comes back as a default journey, which
/// is indistinguishable from a first run. Faces that speak to the player
/// about their progress should call [`read_journey_file`] instead and say
/// what happened: a silent default closes the veil, hides earned trophies,
/// and re-announces the same level every run.
#[must_use]
pub fn load_journey_file(path: &Path) -> Journey {
    try_load_journey_file(path).unwrap_or_default()
}

/// Load a Journey file, distinguishing a first run from an unreadable one.
///
/// A missing file is a fresh player and returns a default journey. Anything
/// else (invalid UTF-8, oversized, permission denied) is an error the caller
/// must decide how to speak about, because the player behind that file has a
/// history and this process cannot see it. Writes fail closed against the
/// same condition, so nothing here risks overwriting what could not be read.
///
/// # Errors
/// Propagates the read failure for every case except a missing file.
pub fn read_journey_file(path: &Path) -> io::Result<Journey> {
    try_load_journey_file(path)
}

/// Load the versioned App preferences, returning defaults on first launch.
///
/// # Errors
///
/// Returns an error for unreadable, oversized, unsupported, or malformed
/// preference files. Callers should surface that failure and retain defaults.
pub fn read_app_preferences_file(path: &Path) -> io::Result<AppPreferences> {
    read_app_preferences_snapshot(path).map(|snapshot| snapshot.preferences)
}

/// Inspect App launch preferences without creating, repairing, or saving files.
///
/// Missing files return defaults with explicit provenance. Supported older
/// schemas use the same migration defaults as an App launch.
///
/// # Errors
/// Returns an error for unreadable, oversized, unsupported, or malformed files,
/// rather than presenting a failed read as a missing preferences document.
pub fn read_app_preferences_snapshot(path: &Path) -> io::Result<AppPreferencesSnapshot> {
    match read_local_text_bounded(path, MAX_PREFERENCES_FILE_BYTES) {
        Ok(text) => AppPreferences::try_from_text(&text)
            .map(|preferences| AppPreferencesSnapshot {
                preferences,
                source: PreferencesSource::Saved,
            })
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(AppPreferencesSnapshot {
            preferences: AppPreferences::default(),
            source: PreferencesSource::Defaults,
        }),
        Err(error) => Err(error),
    }
}

/// Atomically replace the complete versioned App preference snapshot.
///
/// An existing unreadable or malformed file is preserved rather than silently
/// overwritten, matching the fail-closed behavior of other managed stores.
///
/// # Errors
///
/// Returns an error when validation, locking, or the atomic replacement fails.
pub fn persist_app_preferences_file(path: &Path, preferences: AppPreferences) -> io::Result<()> {
    let text = preferences.to_text();
    if text.len() as u64 > MAX_PREFERENCES_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "App preferences exceed the managed size limit",
        ));
    }
    let _lock = PersistLock::acquire(path)?;
    match read_local_text_bounded(path, MAX_PREFERENCES_FILE_BYTES) {
        Ok(existing) => AppPreferences::try_from_text(&existing)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => AppPreferences::default(),
        Err(error) => return Err(error),
    };
    atomic_write(path, text.as_bytes())
}

/// Load a score file, repairing malformed text through [`Scoreboard::from_text`].
#[must_use]
pub fn load_scoreboard_file(path: &Path) -> Scoreboard {
    try_load_scoreboard_file(path).unwrap_or_default()
}

/// Load a journal file, returning an empty journal when it cannot be read.
#[must_use]
pub fn load_journal_file(path: &Path) -> Journal {
    try_load_journal_file(path).unwrap_or_default()
}

/// Inspect the journal file and every recognized adjacent transaction sidecar.
pub fn inspect_journal_file(path: &Path) -> io::Result<LocalFileInventory> {
    inspect_managed_file(path)
}

fn try_load_journey_file(path: &Path) -> io::Result<Journey> {
    match read_local_text_bounded(path, MAX_JOURNEY_FILE_BYTES) {
        Ok(text) => Ok(Journey::from_text(&text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Journey::default()),
        Err(error) => Err(error),
    }
}

/// Load a journal without hiding an oversized or malformed persisted record.
pub fn try_load_journal_file(path: &Path) -> io::Result<Journal> {
    match read_local_text_bounded(path, MAX_JOURNAL_FILE_BYTES) {
        Ok(text) => Journal::try_from_text(&text)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Journal::default()),
        Err(error) => Err(error),
    }
}

/// Appends a new record to the player's journal.
pub fn record_journal_file(
    path: &Path,
    record: JournalRecord<'_>,
) -> io::Result<crate::JournalEntry> {
    let _lock = PersistLock::acquire(path)?;
    let mut journal = try_load_journal_file(path)?;
    let entry_id = journal
        .record(record)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    let entry = journal
        .entries
        .iter()
        .find(|entry| entry.entry_id == entry_id)
        .cloned()
        .ok_or_else(|| io::Error::other("new journal entry was not retained"))?;
    persist_journal(path, &journal)?;
    Ok(entry)
}

/// Appends a provenance-preserving correction to the player's journal.
pub fn correct_journal_file(
    path: &Path,
    recorded_at_utc: u64,
    event_at_utc: Option<u64>,
    source: &str,
    supersedes: u64,
    text: &str,
    affect: Option<&str>,
) -> io::Result<crate::JournalEntry> {
    let _lock = PersistLock::acquire(path)?;
    let mut journal = try_load_journal_file(path)?;
    let entry_id = journal
        .correct(
            recorded_at_utc,
            event_at_utc,
            source,
            supersedes,
            text,
            affect,
        )
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    let entry = journal
        .entries
        .iter()
        .find(|entry| entry.entry_id == entry_id)
        .cloned()
        .ok_or_else(|| io::Error::other("new journal correction was not retained"))?;
    persist_journal(path, &journal)?;
    Ok(entry)
}

fn persist_journal(path: &Path, journal: &Journal) -> io::Result<()> {
    let serialized = journal.to_text();
    if serialized.len() as u64 > MAX_JOURNAL_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("journal would exceed {MAX_JOURNAL_FILE_BYTES} bytes"),
        ));
    }
    atomic_write(path, serialized.as_bytes())?;
    Ok(())
}

impl LocalStatePaths {
    /// Erase only this profile's journal after checking for store and sidecar aliases.
    ///
    /// # Errors
    /// Returns a layout error before locking when another configured store overlaps.
    /// I/O errors and residual files are reported by the single-store eraser.
    pub fn erase_journal(&self) -> io::Result<LocalFileInventory> {
        validate_local_state_paths(self)?;
        erase_journal_file(&self.journal)
    }
}

/// Wipes the player's journal and reports the verified managed residue.
pub fn erase_journal_file(path: &Path) -> io::Result<LocalFileInventory> {
    {
        let lock = PersistLock::acquire(path)?;
        preflight_managed_file(path)?;
        remove_managed_file_locked(path)?;
        lock.release()?;
    }
    let inventory = inspect_managed_file(path)?;
    if inventory.exists || inventory.sidecar_files != 0 || inventory.sidecar_scan_capped {
        return Err(io::Error::other(
            "journal erasure left recoverable managed residue",
        ));
    }
    Ok(inventory)
}

/// Result of publishing an immutable portable project document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectDocumentExport {
    /// A complete document was atomically published at a new path.
    Created,
    /// The destination already contained exactly the canonical document bytes.
    AlreadyPresent,
}

/// Read one portable project document, bounded before parsing to 256 KiB.
///
/// This does not load a project chain, create a missing file, or import anything.
///
/// # Errors
///
/// Returns an error for missing, unreadable, invalid UTF-8, oversized, or
/// malformed documents, including local revision chains.
pub fn read_project_document_file(path: &Path) -> io::Result<ProjectDocument> {
    let text = read_local_text_bounded(path, MAX_PROJECT_FILE_BYTES)?;
    ProjectDocument::parse(&text).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

/// Publish canonical portable document bytes without replacing any destination.
///
/// An exact existing match is idempotent and does not rewrite the file. New
/// bytes are flushed in a same-directory temporary file before an atomic hard
/// link publishes them. No local project chain, journal, or lock is touched.
///
/// # Errors
///
/// Returns an error when an existing destination differs or cannot be read,
/// preparation fails, or the filesystem cannot publish a hard link. Temporary
/// files are cleaned up on failure; there is no replacing fallback.
pub fn export_project_document_file(
    path: &Path,
    document: &ProjectDocument,
) -> io::Result<ProjectDocumentExport> {
    let text = document.to_document();
    match matching_project_document(path, &text) {
        Ok(outcome) => return Ok(outcome),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    ensure_parent(path)?;
    #[cfg(unix)]
    let parent = open_parent_directory(path)?;
    let (temp, mut file) = allocate_temp_file(path)?;
    let pending = PendingTempFile::new(temp.clone());
    let prepared = file
        .write_all(text.as_bytes())
        .and_then(|()| file.sync_all());
    drop(file);
    prepared?;
    let outcome = match fs::hard_link(&temp, path) {
        Ok(()) => ProjectDocumentExport::Created,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            matching_project_document(path, &text)?
        }
        Err(error) => return Err(error),
    };
    drop(pending);
    #[cfg(unix)]
    {
        // Publication has committed. A failed directory barrier cannot turn
        // that complete file into an uncommitted result.
        let _sync_result = parent.sync_all();
    }
    Ok(outcome)
}

fn matching_project_document(path: &Path, text: &str) -> io::Result<ProjectDocumentExport> {
    if read_local_text_bounded(path, MAX_PROJECT_FILE_BYTES)? == text {
        Ok(ProjectDocumentExport::AlreadyPresent)
    } else {
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "destination contains different bytes; choose another project export path",
        ))
    }
}

/// Load a project chain from an explicit path.
///
/// A missing file is an empty chain. A malformed file is an error, so a later
/// keep cannot replace it. The caller passes the path. The MCP default is
/// [`LocalStatePaths::project`].
///
/// # Errors
///
/// Returns an error when the file is unreadable, oversized, or not a
/// supported project revision chain.
pub fn try_load_project_file(path: &Path) -> io::Result<ProjectChain> {
    match read_local_text_bounded(path, MAX_PROJECT_FILE_BYTES) {
        Ok(text) => ProjectChain::parse(&text)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(ProjectChain::new()),
        Err(error) => Err(error),
    }
}

/// Append a kept revision to an explicit project file.
///
/// # Errors
///
/// Returns an error when the draft is refused, the chain cannot be read, or
/// the write fails. An unchanged payload does not write.
pub fn keep_project_file(path: &Path, draft: &ProjectDraft) -> io::Result<ProjectStore> {
    let _lock = PersistLock::acquire(path)?;
    let mut chain = try_load_project_file(path)?;
    let outcome = chain
        .keep(draft)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    if matches!(outcome, ProjectStore::Appended { .. }) {
        write_project_file(path, &chain)?;
    }
    Ok(outcome)
}

/// Import one portable document into an explicit project file.
///
/// `confirm` must be set before a new revision is appended.
///
/// # Errors
///
/// Returns an error when the document is refused, the chain cannot be read,
/// or the write fails.
pub fn import_project_file(
    path: &Path,
    document: &str,
    recorded_at_utc: u64,
    origin: Option<u64>,
    confirm: bool,
) -> io::Result<ProjectStore> {
    let _lock = PersistLock::acquire(path)?;
    let mut chain = try_load_project_file(path)?;
    let outcome = chain
        .import(document, recorded_at_utc, origin, confirm)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    if matches!(outcome, ProjectStore::Appended { .. }) {
        write_project_file(path, &chain)?;
    }
    Ok(outcome)
}

/// Append a correction to an explicit project file.
///
/// # Errors
///
/// Returns an error when the target is missing or already corrected, the
/// draft is refused, or the write fails.
pub fn correct_project_file(
    path: &Path,
    supersedes: u64,
    draft: &ProjectDraft,
) -> io::Result<ProjectStore> {
    let _lock = PersistLock::acquire(path)?;
    let mut chain = try_load_project_file(path)?;
    let outcome = chain
        .correct(supersedes, draft)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    if matches!(outcome, ProjectStore::Appended { .. }) {
        write_project_file(path, &chain)?;
    }
    Ok(outcome)
}

/// Wipe one explicit project file and report the verified managed residue.
///
/// Journal files are a different store. Erasing a project does not erase a
/// journal, and erasing a journal does not erase a project.
///
/// # Errors
///
/// Returns an error when the path is not a managed file or residue remains.
pub fn erase_project_file(path: &Path) -> io::Result<LocalFileInventory> {
    {
        let lock = PersistLock::acquire(path)?;
        preflight_managed_file(path)?;
        remove_managed_file_locked(path)?;
        lock.release()?;
    }
    let inventory = inspect_managed_file(path)?;
    if inventory.exists || inventory.sidecar_files != 0 || inventory.sidecar_scan_capped {
        return Err(io::Error::other(
            "project erasure left recoverable managed residue",
        ));
    }
    Ok(inventory)
}

fn write_project_file(path: &Path, chain: &ProjectChain) -> io::Result<()> {
    let serialized = chain.to_text();
    if serialized.len() as u64 > MAX_PROJECT_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            ProjectError::TooLarge,
        ));
    }
    atomic_write(path, serialized.as_bytes())
}

fn try_load_scoreboard_file(path: &Path) -> io::Result<Scoreboard> {
    match read_local_text_bounded(path, MAX_SCOREBOARD_FILE_BYTES) {
        Ok(text) => Ok(Scoreboard::from_text(&text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Scoreboard::default()),
        Err(error) => Err(error),
    }
}

/// Persist the delta from `before` to `after`, merged onto the newest file.
///
/// Counters are applied as saturating deltas; token sets add only tokens gained
/// since `before`; daily streaks are replayed on top of the latest record. The
/// returned Journey is the merged state that was written.
pub fn persist_journey_delta(
    path: &Path,
    before: &Journey,
    after: &Journey,
) -> io::Result<Journey> {
    if before == after {
        return Ok(load_journey_file(path));
    }
    let _lock = PersistLock::acquire(path)?;
    let mut latest = try_load_journey_file(path)?;
    merge_journey_delta(before, after, &mut latest);
    atomic_write(path, latest.to_text().as_bytes())?;
    Ok(latest)
}

/// Record one score under the shared high-score rules.
///
/// Returns true only when the score was a new record and therefore written.
pub fn record_score_file(path: &Path, key: &str, score: i64) -> io::Result<bool> {
    let _lock = PersistLock::acquire(path)?;
    let mut board = try_load_scoreboard_file(path)?;
    let changed = board.record(key, score);
    if changed {
        atomic_write(path, board.to_text().as_bytes())?;
    }
    Ok(changed)
}

/// Remove a persisted state file while holding its lock.
///
/// Missing files are already forgotten and are treated as success.
pub fn remove_persisted_file(path: &Path) -> io::Result<()> {
    let _lock = PersistLock::acquire(path)?;
    #[cfg(unix)]
    let parent = open_parent_directory(path)?;
    match fs::remove_file(path) {
        Ok(()) => {
            #[cfg(unix)]
            let _sync_result = parent.sync_all();
            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn orphan_temp_files(path: &Path) -> io::Result<Vec<PathBuf>> {
    let mut temps = Vec::new();
    let capped = visit_store_temps(path, |candidate, metadata| {
        if !metadata.file_type().is_file() && !metadata.file_type().is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "{} is not a removable state temporary file",
                    candidate.display()
                ),
            ));
        }
        temps.push(candidate);
        Ok(())
    })?;
    if capped {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "could not bound adjacent temporary-file cleanup for {}",
                path.display()
            ),
        ));
    }
    Ok(temps)
}

fn remove_orphan_temp_files(path: &Path) -> io::Result<()> {
    for temp in orphan_temp_files(path)? {
        fs::remove_file(temp)?;
    }
    Ok(())
}

/// Append one record while holding the file's persistence lock, rejecting a
/// write that would make the file exceed `max_bytes`.
///
/// The path must be absent or a regular file. A symlink is refused before any
/// byte is written and before Unix permissions are tightened, so the link's
/// target is left unchanged.
pub(crate) fn append_local_file_bounded(
    path: &Path,
    bytes: &[u8],
    max_bytes: u64,
) -> io::Result<()> {
    let _lock = PersistLock::acquire(path)?;
    reject_private_append_path(path)?;
    let mut file = open_private_append(path)?;
    restrict_private_file(&file)?;
    let appended_bytes = u64::try_from(bytes.len()).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "local persistence record is too large",
        )
    })?;
    let resulting_bytes = file
        .metadata()?
        .len()
        .checked_add(appended_bytes)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "local persistence file size overflow",
            )
        })?;
    if resulting_bytes > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "local persistence file is too large",
        ));
    }
    file.write_all(bytes)
}

/// Maximum bytes permitted in the local diagnostic crash log before refusing appends.
const MAX_CRASH_LOG_FILE_BYTES: u64 = 1024 * 1024;

/// Append a diagnostic entry using the same lock and private-file policy as
/// player state. On Unix, new and existing files are restricted to their owner
/// before writing. A symlink is refused, so that restriction and the appended
/// bytes never apply to the link's target. Other platforms retain the
/// containing directory's ACL policy.
pub fn append_crash_log_file(path: &Path, entry: &str) -> io::Result<()> {
    append_local_file_bounded(path, entry.as_bytes(), MAX_CRASH_LOG_FILE_BYTES)
}

fn symlink_state_error(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("{} is a symlink, not a private state file", path.display()),
    )
}

/// Refuse anything that is already present and is not a regular file.
///
/// Absence is allowed: the append creates the file. This check is the clear
/// error. The no-follow open keeps a symlink that appears in between from
/// being followed.
fn reject_private_append_path(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
        Ok(metadata) if metadata.file_type().is_symlink() => Err(symlink_state_error(path)),
        Ok(metadata) if metadata.file_type().is_file() => Ok(()),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} is not a private state file", path.display()),
        )),
    }
}

#[cfg(unix)]
const fn unix_o_nofollow_flag() -> i32 {
    // Do not follow a final symlink. Linux/Android O_NOFOLLOW varies by
    // architecture (0x8000 on arm/aarch64/powerpc/powerpc64, 0x20000 on
    // x86/x86_64/riscv/s390x/loongarch64). macOS and iOS use 0x0100.
    if cfg!(any(target_os = "linux", target_os = "android")) {
        if cfg!(any(
            target_arch = "arm",
            target_arch = "aarch64",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        )) {
            0x8000
        } else {
            0x20000
        }
    } else if cfg!(any(target_os = "macos", target_os = "ios")) {
        0x0100
    } else {
        0
    }
}

fn open_private_append(path: &Path) -> io::Result<File> {
    let mut options = private_file_options();
    options.create(true).read(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        let no_follow = unix_o_nofollow_flag();
        if no_follow != 0 {
            options.custom_flags(no_follow);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // FILE_FLAG_OPEN_REPARSE_POINT: the handle is the link, not its target.
        options.custom_flags(0x0020_0000);
    }
    let file = match options.open(path) {
        Ok(file) => file,
        // O_NOFOLLOW fails with ELOOP when the final component is a symlink.
        // Linux and Android use 40. macOS and iOS use 62.
        Err(error) if is_eloop(&error) => return Err(symlink_state_error(path)),
        Err(error) => return Err(error),
    };
    reject_reparse_point(path, file)
}

fn is_eloop(error: &io::Error) -> bool {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        error.raw_os_error() == Some(40)
    }
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        error.raw_os_error() == Some(62)
    }
    #[cfg(not(any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios"
    )))]
    {
        let _ = error;
        false
    }
}

fn reject_reparse_point(path: &Path, file: File) -> io::Result<File> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT on the handle opened above.
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
        if file.metadata()?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return Err(symlink_state_error(path));
        }
    }
    #[cfg(not(windows))]
    let _ = path;
    Ok(file)
}

fn private_file_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    // Set a portable property too, so the builder is mutable on every platform.
    options.write(true);
    options
}

fn restrict_private_file(file: &File) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
        if file.metadata()?.permissions().mode() & 0o077 != 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "local state file permissions are not private",
            ));
        }
    }
    #[cfg(not(unix))]
    let _ = file;
    Ok(())
}

fn merge_journey_delta(before: &Journey, after: &Journey, latest: &mut Journey) {
    for id in after.visited.difference(&before.visited) {
        latest.visit(id);
    }
    for id in after.consolidated.difference(&before.consolidated) {
        latest.consolidate(id);
    }
    for id in after.chosen.difference(&before.chosen) {
        latest.chosen.insert(id.clone());
    }
    for id in after.seen.difference(&before.seen) {
        latest.seen.insert(id.clone());
    }
    latest.wins = latest
        .wins
        .saturating_add(after.wins.saturating_sub(before.wins));
    latest.secrets = latest
        .secrets
        .saturating_add(after.secrets.saturating_sub(before.secrets));
    latest.plays = latest
        .plays
        .saturating_add(after.plays.saturating_sub(before.plays));
    // Only advance the daily record. `record_daily` is not monotone (it resets
    // the streak whenever the day is not exactly the next one), so replaying a
    // stale or out-of-order delta whose day is at or behind what another writer
    // already recorded would move `last_daily` backward and destroy a longer
    // streak. Guarding on strict advance keeps the record monotone.
    if after.last_daily > latest.last_daily {
        let _ = latest.record_daily(after.last_daily);
    }
    for token in after.wagers.difference(&before.wagers) {
        latest.note_wager_token(token);
    }
}

fn require_regular(path: &Path, metadata: &fs::Metadata) -> io::Result<()> {
    if metadata.is_file() {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{} is not a regular file", path.display()),
        ))
    }
}

/// Open a regular file for bounded reads. Regular-file symlink targets
/// remain readable. On the shipped Unix targets O_NONBLOCK also protects the
/// open itself if a FIFO replaces the target after the preliminary stat.
pub(crate) fn open_regular_file(path: &Path) -> io::Result<File> {
    require_regular(path, &fs::metadata(path)?)?;
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(all(
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, 0o4000);
    #[cfg(target_os = "macos")]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, 0x0004);
    let file = options.open(path)?;
    require_regular(path, &file.metadata()?)?;
    Ok(file)
}

/// Open a regular file for bounded reads without following symlinks at the leaf.
///
/// Rejects symlinks, FIFOs, sockets, and devices without blocking on Unix FIFOs.
///
/// # Errors
/// Returns an I/O error if `path` is missing, is a symlink or non-regular file,
/// or cannot be opened for reading.
pub fn open_regular_file_nofollow(path: &Path) -> io::Result<File> {
    let link_meta = fs::symlink_metadata(path)?;
    if link_meta.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("refusing symlinked file {}", path.display()),
        ));
    }
    require_regular(path, &link_meta)?;
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        #[cfg(all(
            target_os = "linux",
            any(target_arch = "x86_64", target_arch = "aarch64")
        ))]
        let nonblock = 0o4000;
        #[cfg(target_os = "macos")]
        let nonblock = 0x0004;
        #[cfg(not(any(
            target_os = "macos",
            all(
                target_os = "linux",
                any(target_arch = "x86_64", target_arch = "aarch64")
            )
        )))]
        let nonblock = 0;
        let flags = unix_o_nofollow_flag() | nonblock;
        if flags != 0 {
            options.custom_flags(flags);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000);
    }
    let file = match options.open(path) {
        Ok(file) => file,
        Err(error) if is_eloop(&error) => return Err(symlink_state_error(path)),
        Err(error) => return Err(error),
    };
    let file = reject_reparse_point(path, file)?;
    require_regular(path, &file.metadata()?)?;
    Ok(file)
}

#[derive(Debug, PartialEq, Eq)]
enum LockEntry {
    Missing,
    Regular,
    Busy,
}

impl LockEntry {
    fn at(path: &Path) -> io::Result<Self> {
        match fs::symlink_metadata(path) {
            Ok(metadata) => require_regular(path, &metadata).map(|()| Self::Regular),
            Err(error) => Self::from_lookup_error(error),
        }
    }

    fn from_lookup_error(error: io::Error) -> io::Result<Self> {
        if error.kind() == io::ErrorKind::NotFound {
            Ok(Self::Missing)
        } else if windows_lock_contention(&error) {
            // A Windows name can remain inaccessible while deletion is pending.
            Ok(Self::Busy)
        } else {
            Err(error)
        }
    }

    fn clear_or_recover(self, recover: impl FnOnce() -> bool) -> bool {
        match self {
            Self::Missing => true,
            Self::Regular => recover(),
            Self::Busy => false,
        }
    }
}

fn read_local_text_bounded(path: &Path, max_bytes: u64) -> io::Result<String> {
    let file = open_regular_file(path)?;
    if file.metadata()?.len() > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "local persistence file is too large",
        ));
    }
    let mut text = String::new();
    file.take(max_bytes + 1).read_to_string(&mut text)?;
    if text.len() as u64 > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "local persistence file is too large",
        ));
    }
    Ok(text)
}

struct PersistLock {
    path: PathBuf,
    token: String,
    armed: bool,
}

struct PendingPersistLock {
    path: PathBuf,
    token: String,
    armed: bool,
}

struct PendingTempFile {
    path: PathBuf,
    armed: bool,
}

impl PendingTempFile {
    fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for PendingTempFile {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

impl PendingPersistLock {
    fn new(path: PathBuf, token: String) -> Self {
        Self {
            path,
            token,
            armed: true,
        }
    }

    fn into_lock(mut self) -> PersistLock {
        self.armed = false;
        PersistLock {
            path: self.path.clone(),
            token: self.token.clone(),
            armed: true,
        }
    }
}

impl Drop for PendingPersistLock {
    fn drop(&mut self) {
        if self.armed {
            remove_lock_if_owned(&self.path, &self.token);
        }
    }
}

impl PersistLock {
    fn acquire(path: &Path) -> io::Result<Self> {
        ensure_parent(path)?;
        let lock_path = lock_path_for(path);
        let recovery_path = recovery_path_for(&lock_path);
        for _ in 0..LOCK_RETRIES {
            if !LockEntry::at(&recovery_path)?
                .clear_or_recover(|| recover_stale_marker(&recovery_path))
            {
                thread::sleep(LOCK_SLEEP);
                continue;
            }
            match private_file_options()
                .write(true)
                .create_new(true)
                .open(&lock_path)
            {
                Ok(mut file) => {
                    let token = lock_token();
                    if let Err(error) = writeln!(file, "token {token}") {
                        drop(file);
                        let _ = fs::remove_file(&lock_path);
                        return Err(error);
                    }
                    let pending = PendingPersistLock::new(lock_path.clone(), token);
                    let metadata_result = (|| -> io::Result<()> {
                        writeln!(file, "pid {}", std::process::id())?;
                        writeln!(file, "started_unix_secs {}", current_unix_secs())?;
                        file.sync_all()
                    })();
                    drop(file);
                    metadata_result?;
                    if LockEntry::at(&recovery_path)? != LockEntry::Missing {
                        drop(pending);
                        thread::sleep(LOCK_SLEEP);
                        continue;
                    }
                    return Ok(pending.into_lock());
                }
                Err(error) if should_retry_lock(&error) => {
                    if !LockEntry::at(&lock_path)?
                        .clear_or_recover(|| recover_stale_lock(&lock_path))
                    {
                        thread::sleep(LOCK_SLEEP);
                    }
                }
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("timed out waiting for {}", lock_path.display()),
        ))
    }

    fn release(mut self) -> io::Result<()> {
        release_lock_if_owned(&self.path, &self.token)?;
        self.armed = false;
        Ok(())
    }
}

impl Drop for PersistLock {
    fn drop(&mut self) {
        if self.armed {
            remove_lock_if_owned(&self.path, &self.token);
        }
    }
}

struct RecoveryMarker {
    path: PathBuf,
}

impl RecoveryMarker {
    fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl Drop for RecoveryMarker {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn lock_path_for(path: &Path) -> PathBuf {
    let mut name = file_name(path);
    name.push(".lock");
    path.with_file_name(name)
}

fn recovery_path_for(lock_path: &Path) -> PathBuf {
    let mut name = file_name(lock_path);
    name.push(".recover");
    lock_path.with_file_name(name)
}

fn temp_path_for(path: &Path) -> PathBuf {
    path.with_file_name(temp_name(
        path,
        std::process::id(),
        TEMP_COUNTER.fetch_add(1, Ordering::Relaxed),
    ))
}

fn temp_name(path: &Path, pid: u32, counter: u64) -> OsString {
    let mut name = OsString::from(".");
    name.push(file_name(path));
    name.push(temp_suffix(pid, counter));
    name
}

fn temp_suffix(pid: u32, counter: u64) -> String {
    format!(".{pid}.{counter}.tmp")
}

fn file_name(path: &Path) -> OsString {
    path.file_name()
        .map(OsString::from)
        .unwrap_or_else(|| OsString::from("numinous-state"))
}

fn ensure_parent(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    Ok(())
}

fn should_retry_lock(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::AlreadyExists || windows_lock_contention(error)
}

fn windows_lock_contention(error: &io::Error) -> bool {
    // Sharing violation, lock violation and delete pending can also occur
    // while another writer is finishing with the directory entry.
    cfg!(windows)
        && (error.kind() == io::ErrorKind::PermissionDenied
            || matches!(error.raw_os_error(), Some(32 | 33 | 303)))
}

fn recover_stale_lock(lock_path: &Path) -> bool {
    let recovery_path = recovery_path_for(lock_path);
    let Ok(mut marker) = private_file_options()
        .write(true)
        .create_new(true)
        .open(&recovery_path)
    else {
        return false;
    };
    let _guard = RecoveryMarker::new(recovery_path);
    let _ = writeln!(marker, "pid {}", std::process::id());
    let _ = writeln!(marker, "started_unix_secs {}", current_unix_secs());
    let _ = marker.sync_all();
    lock_is_recoverable(lock_path) && fs::remove_file(lock_path).is_ok()
}

fn recover_stale_marker(recovery_path: &Path) -> bool {
    lock_is_recoverable(recovery_path) && fs::remove_file(recovery_path).is_ok()
}

fn remove_lock_if_owned(lock_path: &Path, token: &str) {
    if lock_token_matches(lock_path, token) {
        let _ = fs::remove_file(lock_path);
    }
}

fn release_lock_if_owned(lock_path: &Path, token: &str) -> io::Result<()> {
    match fs::symlink_metadata(lock_path) {
        Ok(_) if lock_token_matches(lock_path, token) => fs::remove_file(lock_path),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("lock ownership changed for {}", lock_path.display()),
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn lock_token_matches(lock_path: &Path, token: &str) -> bool {
    read_lock_text_lossy(lock_path)
        .map(|text| {
            text.lines()
                .any(|line| line.trim().strip_prefix("token ") == Some(token))
        })
        .unwrap_or(false)
}

fn lock_is_recoverable(lock_path: &Path) -> bool {
    if !matches!(LockEntry::at(lock_path), Ok(LockEntry::Regular)) {
        return false;
    }
    let text = match read_lock_text_lossy(lock_path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == io::ErrorKind::InvalidData => None,
        Err(_) => return false,
    };
    let started = text.as_ref().and_then(|text| {
        text.lines().find_map(|line| {
            line.trim()
                .strip_prefix("started_unix_secs ")
                .and_then(|value| value.parse::<u64>().ok())
        })
    });
    let age = started
        .map(|started| current_unix_secs().saturating_sub(started))
        .or_else(|| lock_modified_age_secs(lock_path));
    let pid = text.as_ref().and_then(|text| {
        text.lines().find_map(|line| {
            line.trim()
                .strip_prefix("pid ")
                .and_then(|value| value.parse::<u32>().ok())
        })
    });
    match pid {
        // The holder is confidently gone (`process_may_be_running` returns true
        // on any uncertainty, so a false is reliable and PID reuse is guarded).
        // Recover after a short grace rather than the full staleness window: a
        // hard crash leaks the lock, and the old age-first gate then blocked
        // every writer for up to 30 minutes.
        Some(pid) if !process_may_be_running(pid) => {
            age.is_some_and(|age| age >= LOCK_DEAD_PID_GRACE_SECS)
        }
        // The holder may still be alive: never steal an active lock.
        Some(_) => false,
        // No PID recorded: fall back to the staleness window alone.
        None => age.is_some_and(|age| age >= LOCK_STALE_AFTER_SECS),
    }
}

fn read_lock_text_lossy(lock_path: &Path) -> io::Result<String> {
    let file = open_regular_file(lock_path)?;
    if file.metadata()?.len() > MAX_LOCK_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "persistence lock file is too large",
        ));
    }
    let mut bytes = Vec::new();
    file.take(MAX_LOCK_FILE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_LOCK_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "persistence lock file is too large",
        ));
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn lock_modified_age_secs(lock_path: &Path) -> Option<u64> {
    fs::metadata(lock_path)
        .ok()
        .and_then(|metadata| metadata.modified().ok())
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .map(|age| age.as_secs())
}

fn lock_token() -> String {
    format!(
        "{}-{}-{}",
        std::process::id(),
        current_unix_secs(),
        TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

#[cfg(target_os = "linux")]
fn process_may_be_running(pid: u32) -> bool {
    if pid == std::process::id() {
        return true;
    }
    Path::new("/proc").join(pid.to_string()).exists()
}

#[cfg(windows)]
fn process_may_be_running(pid: u32) -> bool {
    if pid == std::process::id() {
        return true;
    }
    let Some(system_root) = std::env::var_os("SystemRoot") else {
        return true;
    };
    let tasklist = PathBuf::from(system_root)
        .join("System32")
        .join("tasklist.exe");
    if !tasklist.is_file() {
        return true;
    }
    let Ok(output) = std::process::Command::new(tasklist)
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()
    else {
        return true;
    };
    if !output.status.success() {
        return true;
    }
    String::from_utf8_lossy(&output.stdout).contains(&format!("\",\"{pid}\","))
}

#[cfg(target_os = "macos")]
fn process_may_be_running(pid: u32) -> bool {
    let own_pid = std::process::id();
    if pid == own_pid {
        return true;
    }
    let selection = format!("{pid},{own_pid}");
    let Ok(output) = std::process::Command::new("/bin/ps")
        .args(["-p", &selection, "-o", "pid="])
        .env("LC_ALL", "C")
        .output()
    else {
        return true;
    };
    if !output.status.success() {
        return true;
    }
    let mut own_pid_is_listed = false;
    let mut target_pid_is_listed = false;
    for listed_pid in String::from_utf8_lossy(&output.stdout)
        .split_ascii_whitespace()
        .filter_map(|value| value.parse::<u32>().ok())
    {
        own_pid_is_listed |= listed_pid == own_pid;
        target_pid_is_listed |= listed_pid == pid;
    }
    !own_pid_is_listed || target_pid_is_listed
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn process_may_be_running(_pid: u32) -> bool {
    true
}

fn current_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    ensure_parent(path)?;
    #[cfg(unix)]
    let parent = open_parent_directory(path)?;
    let (temp, file) = allocate_temp_file(path)?;
    #[cfg(unix)]
    {
        write_and_commit(path, &temp, file, bytes, || parent.sync_all())
    }
    #[cfg(not(unix))]
    {
        write_and_commit(path, &temp, file, bytes, || Ok(()))
    }
}

fn allocate_temp_file(path: &Path) -> io::Result<(PathBuf, File)> {
    for _ in 0..16 {
        let temp = temp_path_for(path);
        match private_file_options().create_new(true).open(&temp) {
            Ok(file) => return Ok((temp, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!("could not allocate temp file for {}", path.display()),
    ))
}

fn write_and_commit(
    path: &Path,
    temp: &Path,
    mut file: File,
    bytes: &[u8],
    sync_parent: impl FnOnce() -> io::Result<()>,
) -> io::Result<()> {
    let mut pending = PendingTempFile::new(temp.to_path_buf());
    let prepare_result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    prepare_result?;
    replace_temp_file(path, temp)?;
    pending.disarm();
    // The rename is the commit point for callers that merge deltas. A parent
    // sync failure after that point cannot be reported as an uncommitted write:
    // retrying the same delta would apply its counters twice. Attempt the
    // metadata barrier, then preserve the committed result on failure.
    let _sync_result = sync_parent();
    Ok(())
}

fn replace_temp_file(path: &Path, temp: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        retry_atomic_replace_with(|| fs::rename(temp, path))
    }
    #[cfg(not(windows))]
    {
        fs::rename(temp, path)
    }
}

#[cfg(unix)]
fn open_parent_directory(path: &Path) -> io::Result<File> {
    File::open(state_parent(path))
}

#[cfg(any(windows, test))]
fn should_retry_atomic_replace(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::AlreadyExists | io::ErrorKind::PermissionDenied
    )
}

#[cfg(any(windows, test))]
fn retry_atomic_replace_with(mut replace: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    let mut attempt = 0_usize;
    loop {
        match replace() {
            Ok(()) => return Ok(()),
            Err(error) if should_retry_atomic_replace(&error) => {
                attempt += 1;
                if attempt == 16 {
                    return Err(error);
                }
                thread::sleep(LOCK_SLEEP);
            }
            Err(error) => return Err(error),
        }
    }
}

#[cfg(test)]
#[path = "persistence_tests.rs"]
mod tests;

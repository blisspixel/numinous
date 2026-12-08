//! Share packaging helpers (panel Share v1 polish).
//!
//! Still PNG and short looping APNG remain the binary formats. This module
//! writes a small sidecar text note so a shared file carries room id, era,
//! kind, and version without inventing a container format.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

/// What kind of share artifact was written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareKind {
    /// Still PNG postcard.
    Postcard,
    /// Short looping APNG.
    Loop,
}

impl ShareKind {
    /// Stable label for the sidecar.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Postcard => "postcard",
            Self::Loop => "loop",
        }
    }
}

/// Metadata written next to a share export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareMeta {
    /// Catalog room id.
    pub room_id: String,
    /// Visual era name.
    pub era: String,
    /// Postcard or loop.
    pub kind: ShareKind,
    /// Package version string (usually `CARGO_PKG_VERSION`).
    pub version: String,
}

impl ShareMeta {
    /// Sidecar text body.
    #[must_use]
    pub fn to_text(&self) -> String {
        format!(
            "numinous-share 1\nroom {}\nera {}\nkind {}\nversion {}\n",
            self.room_id,
            self.era,
            self.kind.label(),
            self.version
        )
    }
}

/// Path of the sidecar file for a share binary path.
#[must_use]
pub fn sidecar_path(share_path: &Path) -> PathBuf {
    let mut path = share_path.to_path_buf();
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("bin");
    path.set_extension(format!("{ext}.share.txt"));
    path
}

/// Write a sidecar next to `share_path`. Best-effort: returns the sidecar path.
///
/// # Errors
/// Propagates filesystem errors from create/write.
pub fn write_share_sidecar(share_path: &Path, meta: &ShareMeta) -> std::io::Result<PathBuf> {
    let path = sidecar_path(share_path);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(meta.to_text().as_bytes())?;
    Ok(path)
}

/// A share bundle: one directory holding still, loop, and a human README.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareBundleMeta {
    /// Catalog room id.
    pub room_id: String,
    /// Visual era name.
    pub era: String,
    /// Package version string.
    pub version: String,
    /// Optional variation seed recorded for replay.
    pub variation: u64,
}

impl ShareBundleMeta {
    /// Manifest body for `README.share.txt` inside a share folder.
    #[must_use]
    pub fn readme_text(&self, has_postcard: bool, has_loop: bool) -> String {
        let mut lines = vec![
            "numinous-share-bundle 1".to_string(),
            format!("room {}", self.room_id),
            format!("era {}", self.era),
            format!("variation {}", self.variation),
            format!("version {}", self.version),
            String::new(),
            "Contents:".to_string(),
        ];
        if has_postcard {
            lines.push("- postcard.png  still frame of the visit".to_string());
        }
        if has_loop {
            lines.push("- loop.png      short looping APNG of one phase cycle".to_string());
        }
        lines.push("- README.share.txt  this note".to_string());
        lines.push(String::new());
        lines.push("Open the PNG files in any browser or image viewer.".to_string());
        lines.push("APNG loops in modern browsers and some image hosts.".to_string());
        lines.join("\n") + "\n"
    }
}

/// A Studio share bundle: the creation, its link, a postcard, and the sung
/// melody as MIDI, together.
///
/// Each piece does a different job: the PNG is the object that escapes the
/// app, the `.num` reopens the creation exactly, the link is the frictionless
/// handoff, and the MIDI is a 12-TET projection of the voice a stranger can
/// open in a DAW. One README names all four so a stranger holding the folder
/// knows what they have, how to open it, and what the MIDI file cannot keep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudioShareMeta {
    /// The shared expression source, exactly as saved.
    pub expression: String,
    /// The native link that reopens the creation exactly.
    pub link: String,
    /// Package version string.
    pub version: String,
    /// The creation's name, when it has one.
    pub title: Option<String>,
    /// The creation's author, when recorded.
    pub author: Option<String>,
    /// The prose credit the forker wrote, when present.
    pub credit: Option<String>,
    /// The parent creation's link, when this one is a fork.
    pub descends: Option<String>,
}

impl StudioShareMeta {
    /// Manifest body for `README.share.txt` inside a Studio share folder.
    #[must_use]
    pub fn readme_text(&self) -> String {
        let mut lines = vec!["numinous-studio-share 1".to_string()];
        if let Some(title) = &self.title {
            lines.push(format!("title {title}"));
        }
        if let Some(author) = &self.author {
            lines.push(format!("author {author}"));
        }
        if let Some(credit) = &self.credit {
            lines.push(format!("credit {credit}"));
        }
        lines.push(format!("expression {}", self.expression));
        lines.push(format!("version {}", self.version));
        lines.extend([
            String::new(),
            "Contents:".to_string(),
            "- creation.num      the creation itself; reopens exactly".to_string(),
            "- postcard.png      still frame of the curve".to_string(),
            "- melody.mid        the sung melody as a Standard MIDI File".to_string(),
            "- melody.musicxml   the sung melody as a MusicXML 4.0 score".to_string(),
            "- README.share.txt  this note".to_string(),
            String::new(),
            "Reopen it: drop creation.num on the Numinous window, pass it as a".to_string(),
            "launch argument, or run numinous open-studio creation.num.".to_string(),
            "Remix it: edit after reopening and your share credits this one,".to_string(),
            "or run numinous fork creation.num --out my-remix.num.".to_string(),
            "This link reopens the same creation, paused until confirmed:".to_string(),
            self.link.clone(),
            String::new(),
            "The MIDI file is a 12-TET projection of the sung melody: nearest".to_string(),
            "key, leftover cents as pitch bend over plus or minus two".to_string(),
            "semitones. Large intervals between notes are preserved; pitches".to_string(),
            "outside the available keys and bend range are clamped. Notes".to_string(),
            "become one voice, rounded to 960 ticks per second. When starts".to_string(),
            "share a tick, the last valid source note wins. An overlay".to_string(),
            "program's MIDI is the first graph; every graph sings in WAV.".to_string(),
            "The declared duration and trailing silence remain; the native".to_string(),
            "waveform and overlapping envelopes do not. Open it in a DAW or".to_string(),
            "player that reads Standard MIDI Files. The MusicXML score uses the".to_string(),
            "same 960-divisions-per-second 4/4 grid at 120 BPM with fractional".to_string(),
            "semitone alters for microtonal steps.".to_string(),
        ]);
        if let Some(descends) = &self.descends {
            lines.push(String::new());
            lines.push("It descends from this creation:".to_string());
            lines.push(descends.clone());
        }
        lines.join("\n") + "\n"
    }
}

/// Write the Studio bundle README into an existing share directory.
///
/// # Errors
/// Propagates filesystem errors; refuses an existing file.
pub fn write_studio_share_readme(dir: &Path, meta: &StudioShareMeta) -> std::io::Result<PathBuf> {
    let path = dir.join("README.share.txt");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(meta.readme_text().as_bytes())?;
    Ok(path)
}

fn share_bundle_dir(parent: &Path, room_id: &str, stamp: u64, nonce: [u8; 16]) -> PathBuf {
    let safe: String = room_id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let safe = if safe.is_empty() {
        "room".to_string()
    } else {
        safe
    };
    let suffix: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
    parent.join(format!("numinous-share-{safe}-{stamp}-{suffix}"))
}

/// Create a fresh, unpredictably named share bundle below `parent`.
///
/// The caller supplies 128 bits from the operating system random source. The
/// final component is created exclusively, so an existing file, directory, or
/// link is rejected.
///
/// # Errors
/// Propagates the final directory creation error.
pub fn create_share_bundle_dir(
    parent: &Path,
    room_id: &str,
    stamp: u64,
    nonce: [u8; 16],
) -> std::io::Result<PathBuf> {
    let path = share_bundle_dir(parent, room_id, stamp, nonce);
    std::fs::create_dir(&path)?;
    Ok(path)
}

/// Write the bundle README into an existing share directory.
///
/// # Errors
/// Propagates filesystem errors.
pub fn write_share_bundle_readme(
    dir: &Path,
    meta: &ShareBundleMeta,
    has_postcard: bool,
    has_loop: bool,
) -> std::io::Result<PathBuf> {
    let path = dir.join("README.share.txt");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(meta.readme_text(has_postcard, has_loop).as_bytes())?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::{
        ShareBundleMeta, ShareKind, ShareMeta, create_share_bundle_dir, share_bundle_dir,
        sidecar_path, write_share_bundle_readme, write_share_sidecar,
    };
    use std::path::PathBuf;

    #[test]
    fn sidecar_path_appends_share_txt() {
        let path = PathBuf::from("out/room-loop.png");
        assert_eq!(
            sidecar_path(&path),
            PathBuf::from("out/room-loop.png.share.txt")
        );
    }

    #[test]
    fn sidecar_round_trips_on_disk() {
        let dir =
            std::env::temp_dir().join(format!("numinous-share-sidecar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let share = dir.join("mandelbrot.png");
        std::fs::write(&share, b"fake").expect("share file");
        let meta = ShareMeta {
            room_id: "mandelbrot".into(),
            era: "Modern".into(),
            kind: ShareKind::Postcard,
            version: "0.2.0-alpha.1".into(),
        };
        let side = write_share_sidecar(&share, &meta).expect("sidecar");
        let text = std::fs::read_to_string(&side).expect("read");
        assert!(text.contains("room mandelbrot"));
        assert!(text.contains("kind postcard"));
        assert!(text.contains("era Modern"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn share_bundle_dir_sanitizes_room_ids() {
        let parent = PathBuf::from("/tmp");
        let dir = share_bundle_dir(&parent, "times tables!", 42, [7; 16]);
        assert!(
            dir.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .contains("times-tables-")
        );
        assert!(dir.to_string_lossy().ends_with("42") || dir.to_string_lossy().contains("-42"));
    }

    #[test]
    fn share_bundle_directory_is_exclusive_and_nonce_distinct() {
        let parent =
            std::env::temp_dir().join(format!("numinous-share-exclusive-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&parent);
        std::fs::create_dir(&parent).expect("parent");
        let first =
            create_share_bundle_dir(&parent, "lorenz", 42, [1; 16]).expect("fresh first bundle");
        let second =
            create_share_bundle_dir(&parent, "lorenz", 42, [2; 16]).expect("fresh second bundle");

        assert_ne!(first, second);
        assert!(create_share_bundle_dir(&parent, "lorenz", 42, [1; 16]).is_err());
        assert!(first.is_dir());
        assert!(second.is_dir());
        std::fs::remove_dir_all(parent).expect("cleanup");
    }

    #[test]
    fn derived_metadata_writers_refuse_existing_files() {
        let dir =
            std::env::temp_dir().join(format!("numinous-share-existing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir(&dir).expect("parent");
        let share = dir.join("postcard.png");
        std::fs::write(&share, b"image").expect("share fixture");
        let sidecar = sidecar_path(&share);
        std::fs::write(&sidecar, b"sentinel").expect("sidecar sentinel");
        let meta = ShareMeta {
            room_id: "lorenz".into(),
            era: "Modern".into(),
            kind: ShareKind::Postcard,
            version: "0.2.0-alpha.1".into(),
        };

        assert!(write_share_sidecar(&share, &meta).is_err());
        assert_eq!(std::fs::read(&sidecar).expect("sentinel"), b"sentinel");
        std::fs::remove_dir_all(dir).expect("cleanup");
    }

    #[test]
    fn studio_readme_names_the_bundle_the_link_and_the_midi_loss() {
        let meta = super::StudioShareMeta {
            expression: "sin(a*x)".into(),
            link: "numinous://studio?expr=sin%28a%2Ax%29&xmin=-2&xmax=2&a=0.5".into(),
            version: "0.2.0-alpha.5".into(),
            title: Some("Slow Waves".into()),
            author: None,
            credit: Some("After Quiet Orbit by First Hand".into()),
            descends: Some("numinous://studio?expr=x&xmin=-1&xmax=1&a=0".into()),
        };
        let text = meta.readme_text();
        assert!(text.starts_with("numinous-studio-share 1\n"));
        assert!(text.contains("creation.num"));
        assert!(text.contains("postcard.png"));
        assert!(text.contains("melody.mid"));
        assert!(text.contains("melody.musicxml"));
        assert!(text.contains("12-TET"));
        assert!(text.contains("plus or minus two"));
        assert!(text.contains("clamped"));
        assert!(text.contains("expression sin(a*x)"));
        assert!(text.contains("numinous://studio?"));
        assert!(text.contains("paused until confirmed"));
        assert!(text.contains("title Slow Waves"));
        assert!(text.contains("credit After Quiet Orbit by First Hand"));
        assert!(!text.contains("author "), "an absent author writes no line");
        assert!(text.contains("It descends from this creation:"));

        let dir =
            std::env::temp_dir().join(format!("numinous-studio-share-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir(&dir).expect("parent");
        let readme = super::write_studio_share_readme(&dir, &meta).expect("readme");
        assert_eq!(std::fs::read_to_string(readme).expect("read"), text);
        assert!(
            super::write_studio_share_readme(&dir, &meta).is_err(),
            "an existing README is refused, never overwritten"
        );
        std::fs::remove_dir_all(dir).expect("cleanup");
    }

    #[test]
    fn bundle_readme_lists_contents() {
        let dir =
            std::env::temp_dir().join(format!("numinous-share-bundle-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let meta = ShareBundleMeta {
            room_id: "lorenz".into(),
            era: "Phosphor".into(),
            version: "0.2.0-alpha.1".into(),
            variation: 3,
        };
        let readme = write_share_bundle_readme(&dir, &meta, true, true).expect("readme");
        let text = std::fs::read_to_string(readme).expect("read");
        assert!(text.contains("postcard.png"));
        assert!(text.contains("loop.png"));
        assert!(text.contains("room lorenz"));
        assert!(text.contains("variation 3"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

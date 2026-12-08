use std::{
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};

use numinous_core::rooms::game_of_life::LifeSession;
use numinous_core::{Era, Raster, Room, RoomInput};

pub(crate) const POSTCARD_SIZE: u32 = 900;
/// Share loops are smaller than still postcards so a short animated APNG stays
/// a practical file size while remaining readable in a feed.
pub(crate) const LOOP_SIZE: u32 = 480;
/// Twenty-four frames at 12 fps is a two-second cycle: long enough to read
/// motion, short enough to encode on a keypress.
pub(crate) const LOOP_FRAMES: u32 = 24;
/// Frame delay numerator/denominator in seconds (1/12 s per frame).
const LOOP_DELAY_NUM: u16 = 1;
const LOOP_DELAY_DEN: u16 = 12;
const MAX_POSTCARD_COLLISIONS: u16 = 999;

pub(crate) fn default_postcard_dir() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
}

pub(crate) fn write_room_postcard(
    room: &dyn Room,
    phase: f64,
    inputs: &[RoomInput],
    era: Era,
    dir: &Path,
) -> std::io::Result<PathBuf> {
    let rgba = render_room_postcard_rgba(room, phase, inputs, era);
    let path = write_rendered_postcard(room.meta().id, u64::from(phase_code(phase)), &rgba, dir)?;
    write_share_note(
        &path,
        room.meta().id,
        era,
        numinous_core::ShareKind::Postcard,
    );
    Ok(path)
}

pub(crate) fn write_rendered_postcard(
    room_id: &str,
    state_code: u64,
    rgba: &[u8],
    dir: &Path,
) -> std::io::Result<PathBuf> {
    let encoded = encode_rgba_png(POSTCARD_SIZE, POSTCARD_SIZE, rgba)?;
    for path in postcard_paths(dir, room_id, state_code) {
        match write_png_file(&path, &encoded) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "all postcard filenames for this room and state already exist",
    ))
}

fn write_share_note(path: &Path, room_id: &str, era: Era, kind: numinous_core::ShareKind) {
    let meta = numinous_core::ShareMeta {
        room_id: room_id.to_string(),
        era: era.name().to_string(),
        kind,
        version: env!("CARGO_PKG_VERSION").to_string(),
    };
    let _ = numinous_core::write_share_sidecar(path, &meta);
}

/// Export one full phase cycle of the current visit as a looping APNG.
///
/// Gesture history and Visual Era match the still postcard path so a short
/// loop is the same visit the player is watching, not a clean re-deal.
pub(crate) fn write_room_loop(
    room: &dyn Room,
    start_phase: f64,
    inputs: &[RoomInput],
    era: Era,
    dir: &Path,
) -> std::io::Result<PathBuf> {
    let frames = render_room_loop_frames(room, start_phase, inputs, era);
    let path = write_rendered_loop(
        room.meta().id,
        u64::from(phase_code(start_phase)),
        &frames,
        dir,
    )?;
    write_share_note(&path, room.meta().id, era, numinous_core::ShareKind::Loop);
    Ok(path)
}

/// Export advancing generations from a Life visit without mutating the live
/// session. The first frame is the current generation; each later frame is
/// one B3/S23 step so the loop is the causal universe, not a phase scrub.
pub(crate) fn write_life_loop(
    room_id: &str,
    accent: [u8; 3],
    session: &LifeSession,
    era: Era,
    dir: &Path,
) -> std::io::Result<PathBuf> {
    let frames = render_life_loop_frames(session, accent, era);
    let path = write_rendered_loop(room_id, session.generation(), &frames, dir)?;
    write_share_note(&path, room_id, era, numinous_core::ShareKind::Loop);
    Ok(path)
}

/// Create a fresh exclusive bundle folder below `parent` and fill it, or
/// discard it whole. Shared by every bundle writer, because a half-written
/// share folder looks shareable and is not, whichever face wrote it.
fn write_bundle_all_or_nothing(
    parent: &Path,
    room_id: &str,
    fill: impl FnOnce(&Path) -> std::io::Result<()>,
) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(parent)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut nonce = [0_u8; 16];
    getrandom::fill(&mut nonce).map_err(std::io::Error::other)?;
    let dir = numinous_core::create_share_bundle_dir(parent, room_id, stamp, nonce)?;
    match fill(&dir) {
        Ok(()) => Ok(dir),
        Err(error) => {
            // The folder above was created fresh with an unpredictable name,
            // so discarding it discards only what this call wrote.
            let _ = std::fs::remove_dir_all(&dir);
            Err(error)
        }
    }
}

/// Package still + short loop + README into one share folder (CLI parity).
pub(crate) fn write_room_share_bundle(
    room: &dyn Room,
    phase: f64,
    inputs: &[RoomInput],
    era: Era,
    variation: u64,
    parent: &Path,
) -> std::io::Result<PathBuf> {
    write_bundle_all_or_nothing(parent, room.meta().id, |dir| {
        let postcard_path = dir.join("postcard.png");
        let loop_path = dir.join("loop.png");
        let postcard_rgba = render_room_postcard_rgba(room, phase, inputs, era);
        let postcard_encoded = encode_rgba_png(POSTCARD_SIZE, POSTCARD_SIZE, &postcard_rgba)?;
        write_png_file(&postcard_path, &postcard_encoded)?;
        write_share_note(
            &postcard_path,
            room.meta().id,
            era,
            numinous_core::ShareKind::Postcard,
        );

        let frames = render_room_loop_frames(room, phase, inputs, era);
        let loop_encoded = encode_rgba_apng(LOOP_SIZE, LOOP_SIZE, &frames)?;
        write_png_file(&loop_path, &loop_encoded)?;
        write_share_note(
            &loop_path,
            room.meta().id,
            era,
            numinous_core::ShareKind::Loop,
        );

        numinous_core::write_share_bundle_readme(
            dir,
            &numinous_core::ShareBundleMeta {
                room_id: room.meta().id.to_string(),
                era: era.name().to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                variation,
            },
            true,
            true,
        )?;
        Ok(())
    })
}

/// Studio share bundle from one action. `creation.num` reopens the creation
/// exactly, the README carries the `numinous://` link, the postcard is the
/// object that escapes the app, and `melody.mid` is the sung melody as a
/// Standard MIDI File, the same projection CLI and MCP already write.
///
/// All or nothing: a failure part way through discards the fresh bundle
/// folder rather than leaving a half-written share that looks complete.
pub(crate) fn write_studio_share_bundle(
    creation: &numinous_core::StudioCreation,
    postcard_rgba: &[u8],
    parent: &Path,
) -> std::io::Result<PathBuf> {
    // A titled creation lends its slug to the folder, so a directory of
    // shares reads as work instead of as indistinguishable nonces. The
    // nonce stays for exclusivity, and the discovery prefix still holds
    // because the label always starts with "studio".
    let label = match creation.title().map(slug_of) {
        Some(slug) if !slug.is_empty() => format!("studio-{slug}"),
        _ => "studio".to_string(),
    };
    write_bundle_all_or_nothing(parent, &label, |dir| {
        fill_studio_share_bundle(dir, creation, postcard_rgba)
    })
}

/// A filesystem-safe slug of a creation title: lowercase alphanumerics with
/// single dashes, bounded so a maximal title cannot bloat the path.
fn slug_of(title: &str) -> String {
    let mut slug = String::new();
    for c in title.chars().take(24) {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_string()
}

fn fill_studio_share_bundle(
    dir: &Path,
    creation: &numinous_core::StudioCreation,
    postcard_rgba: &[u8],
) -> std::io::Result<()> {
    let num_path = dir.join("creation.num");
    let mut num_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&num_path)?;
    num_file.write_all(creation.to_num_file().as_bytes())?;

    // No room sidecar here: a sidecar's room id names a catalog room, the
    // Studio is not one, and the bundle README already names everything.
    let postcard_path = dir.join("postcard.png");
    let encoded = encode_rgba_png(POSTCARD_SIZE, POSTCARD_SIZE, postcard_rgba)?;
    write_png_file(&postcard_path, &encoded)?;

    // After the postcard so a picture that cannot encode still discards the
    // folder before a melody lands next to an incomplete share. The MIDI
    // bytes are the same SoundSpec projection CLI `sing --out song.mid` and
    // MCP `midi: true` already write.
    let midi_melody = creation.to_midi_melody(numinous_core::DEFAULT_MELODY_NOTES);
    let midi_path = dir.join("melody.mid");
    let mut midi_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&midi_path)?;
    midi_file.write_all(&midi_melody.midi())?;

    let musicxml_path = dir.join("melody.musicxml");
    let mut musicxml_file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&musicxml_path)?;
    musicxml_file.write_all(midi_melody.musicxml(creation.title()).as_bytes())?;

    numinous_core::write_studio_share_readme(
        dir,
        &numinous_core::StudioShareMeta {
            expression: creation.source().to_string(),
            link: creation.to_link(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            title: creation.title().map(str::to_string),
            author: creation.author().map(str::to_string),
            credit: creation.credit().map(str::to_string),
            descends: creation.descends().map(str::to_string),
        },
    )?;
    Ok(())
}

/// Life share bundle: current generation still + advancing loop + README.
pub(crate) fn write_life_share_bundle(
    room_id: &str,
    accent: [u8; 3],
    session: &LifeSession,
    era: Era,
    variation: u64,
    parent: &Path,
) -> std::io::Result<PathBuf> {
    write_bundle_all_or_nothing(parent, room_id, |dir| {
        let size = POSTCARD_SIZE as usize;
        let mut raster = Raster::with_accent(size, size, accent);
        session.render(&mut raster);
        let mut rgba = raster.to_rgba();
        era.apply(&mut rgba, size, size);
        let postcard_path = dir.join("postcard.png");
        let postcard_encoded = encode_rgba_png(POSTCARD_SIZE, POSTCARD_SIZE, &rgba)?;
        write_png_file(&postcard_path, &postcard_encoded)?;
        write_share_note(
            &postcard_path,
            room_id,
            era,
            numinous_core::ShareKind::Postcard,
        );

        let frames = render_life_loop_frames(session, accent, era);
        let loop_path = dir.join("loop.png");
        let loop_encoded = encode_rgba_apng(LOOP_SIZE, LOOP_SIZE, &frames)?;
        write_png_file(&loop_path, &loop_encoded)?;
        write_share_note(&loop_path, room_id, era, numinous_core::ShareKind::Loop);

        numinous_core::write_share_bundle_readme(
            dir,
            &numinous_core::ShareBundleMeta {
                room_id: room_id.to_string(),
                era: era.name().to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                variation,
            },
            true,
            true,
        )?;
        Ok(())
    })
}

pub(crate) fn write_rendered_loop(
    room_id: &str,
    state_code: u64,
    frames: &[Vec<u8>],
    dir: &Path,
) -> std::io::Result<PathBuf> {
    if frames.len() != LOOP_FRAMES as usize {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!(
                "short loop requires exactly {LOOP_FRAMES} frames, got {}",
                frames.len()
            ),
        ));
    }
    let expected = (LOOP_SIZE as usize) * (LOOP_SIZE as usize) * 4;
    for (index, frame) in frames.iter().enumerate() {
        if frame.len() != expected {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!(
                    "short loop frame {index} has {} bytes, expected {expected}",
                    frame.len()
                ),
            ));
        }
    }
    let encoded = encode_rgba_apng(LOOP_SIZE, LOOP_SIZE, frames)?;
    for path in loop_paths(dir, room_id, state_code) {
        match write_png_file(&path, &encoded) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "all short-loop filenames for this room and state already exist",
    ))
}

fn render_room_postcard_rgba(
    room: &dyn Room,
    phase: f64,
    inputs: &[RoomInput],
    era: Era,
) -> Vec<u8> {
    render_room_rgba(room, phase, inputs, era, POSTCARD_SIZE)
}

fn render_room_loop_frames(
    room: &dyn Room,
    start_phase: f64,
    inputs: &[RoomInput],
    era: Era,
) -> Vec<Vec<u8>> {
    let start = if start_phase.is_finite() {
        start_phase
    } else {
        0.0
    };
    (0..LOOP_FRAMES)
        .map(|index| {
            let phase = start + f64::from(index) / f64::from(LOOP_FRAMES);
            render_room_rgba(room, phase, inputs, era, LOOP_SIZE)
        })
        .collect()
}

fn render_life_loop_frames(session: &LifeSession, accent: [u8; 3], era: Era) -> Vec<Vec<u8>> {
    let mut session = session.clone();
    let size = LOOP_SIZE as usize;
    let mut frames = Vec::with_capacity(LOOP_FRAMES as usize);
    for _ in 0..LOOP_FRAMES {
        let mut raster = Raster::with_accent(size, size, accent);
        session.render(&mut raster);
        let mut rgba = raster.to_rgba();
        era.apply(&mut rgba, size, size);
        frames.push(rgba);
        session.advance();
    }
    frames
}

fn render_room_rgba(
    room: &dyn Room,
    phase: f64,
    inputs: &[RoomInput],
    era: Era,
    size: u32,
) -> Vec<u8> {
    let dim = size as usize;
    let mut raster = Raster::with_accent(dim, dim, room.meta().accent);
    // Share captures the live visit: the same gesture trail the window
    // renders from, so a held or just-flung room saves as seen.
    room.render_input(&mut raster, phase, inputs);
    let mut rgba = raster.to_rgba();
    era.apply(&mut rgba, dim, dim);
    rgba
}

fn postcard_paths<'a>(
    dir: &'a Path,
    room_id: &'a str,
    state_code: u64,
) -> impl Iterator<Item = PathBuf> + 'a {
    std::iter::once(postcard_path(dir, room_id, state_code)).chain(
        (1..=MAX_POSTCARD_COLLISIONS)
            .map(move |serial| postcard_collision_path(dir, room_id, state_code, serial)),
    )
}

fn loop_paths<'a>(
    dir: &'a Path,
    room_id: &'a str,
    state_code: u64,
) -> impl Iterator<Item = PathBuf> + 'a {
    std::iter::once(loop_path(dir, room_id, state_code)).chain(
        (1..=MAX_POSTCARD_COLLISIONS)
            .map(move |serial| loop_collision_path(dir, room_id, state_code, serial)),
    )
}

/// Keep share filenames inside the destination directory even if a room id
/// ever carried separators or shell-hostile characters.
fn filename_safe_id(room_id: &str) -> String {
    // Strip leading dots first so a id like "..hidden" does not become a
    // leading-underscore artifact after character filtering.
    let stripped = room_id.trim_start_matches('.');
    let safe: String = stripped
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if safe.is_empty() {
        "room".to_string()
    } else {
        safe
    }
}

fn postcard_path(dir: &Path, room_id: &str, state_code: u64) -> PathBuf {
    let id = filename_safe_id(room_id);
    dir.join(format!("numinous-{id}-{state_code:03}.png"))
}

fn postcard_collision_path(dir: &Path, room_id: &str, state_code: u64, serial: u16) -> PathBuf {
    let id = filename_safe_id(room_id);
    dir.join(format!("numinous-{id}-{state_code:03}-{serial:03}.png"))
}

fn loop_path(dir: &Path, room_id: &str, state_code: u64) -> PathBuf {
    let id = filename_safe_id(room_id);
    dir.join(format!("numinous-{id}-loop-{state_code:03}.png"))
}

fn loop_collision_path(dir: &Path, room_id: &str, state_code: u64, serial: u16) -> PathBuf {
    let id = filename_safe_id(room_id);
    dir.join(format!(
        "numinous-{id}-loop-{state_code:03}-{serial:03}.png"
    ))
}

fn phase_code(phase: f64) -> u32 {
    if phase.is_finite() {
        (phase.clamp(0.0, 9.99) * 100.0) as u32
    } else {
        0
    }
}

fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut encoded = Vec::new();
    let mut encoder = png::Encoder::new(&mut encoded, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(png_error)?;
    writer.write_image_data(rgba).map_err(png_error)?;
    drop(writer);
    Ok(encoded)
}

fn encode_rgba_apng(width: u32, height: u32, frames: &[Vec<u8>]) -> std::io::Result<Vec<u8>> {
    let mut encoded = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut encoded, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        // Fast compression keeps a 24-frame keypress export responsive.
        encoder.set_compression(png::Compression::Fast);
        encoder
            .set_animated(frames.len() as u32, 0)
            .map_err(png_error)?;
        encoder
            .set_frame_delay(LOOP_DELAY_NUM, LOOP_DELAY_DEN)
            .map_err(png_error)?;
        encoder
            .set_dispose_op(png::DisposeOp::Background)
            .map_err(png_error)?;
        let mut writer = encoder.write_header().map_err(png_error)?;
        for frame in frames {
            writer.write_image_data(frame).map_err(png_error)?;
        }
        writer.finish().map_err(png_error)?;
    }
    Ok(encoded)
}

fn write_png_file(path: &Path, encoded: &[u8]) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(encoded)
}

fn png_error(error: png::EncodingError) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_codes_are_stable_and_filename_safe() {
        assert_eq!(phase_code(0.0), 0);
        assert_eq!(phase_code(0.42), 42);
        assert_eq!(phase_code(1.0), 100);
        assert_eq!(phase_code(-1.0), 0);
        assert_eq!(phase_code(f64::NAN), 0);
        assert_eq!(phase_code(f64::INFINITY), 0);
        assert_eq!(phase_code(100.0), 999);
    }

    #[test]
    fn a_failed_studio_bundle_discards_its_own_folder() {
        // A half-written bundle looks shareable and is not. The bad postcard
        // buffer fails after creation.num has landed and before melody.mid
        // is written, which is exactly the partial state the cleanup exists
        // to remove.
        let parent = std::env::temp_dir().join(format!(
            "numinous-studio-bundle-cleanup-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&parent);
        let creation =
            numinous_core::StudioCreation::new("sin(x)", -1.0, 1.0, 0.0).expect("creation");

        let _error = write_studio_share_bundle(&creation, &[0_u8; 4], &parent)
            .expect_err("a short postcard buffer cannot encode");
        let leftovers: Vec<_> = std::fs::read_dir(&parent)
            .expect("parent listing")
            .flatten()
            .collect();
        assert!(
            leftovers.is_empty(),
            "a failed bundle must not leave a folder behind: {leftovers:?}"
        );
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_studio_bundle_writes_the_sung_melody_as_midi() {
        let parent = std::env::temp_dir().join(format!(
            "numinous-studio-bundle-midi-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&parent);
        let graph = numinous_core::StudioCreation::new("sin(x)", -1.0, 1.0, 0.0)
            .expect("graph")
            .with_scale(numinous_core::StudioScale::Pentatonic);
        let rgba = vec![0_u8; (POSTCARD_SIZE as usize).pow(2) * 4];
        let dir = write_studio_share_bundle(&graph, &rgba, &parent).expect("graph bundle");
        let midi = std::fs::read(dir.join("melody.mid")).expect("melody.mid");
        assert_eq!(&midi[0..4], b"MThd");
        assert_eq!(
            midi,
            graph
                .to_midi_melody(numinous_core::DEFAULT_MELODY_NOTES)
                .midi(),
            "the share must sing the stored scale, not a silent default"
        );
        assert_ne!(
            midi,
            graph
                .clone()
                .with_scale(numinous_core::StudioScale::Continuous)
                .to_melody(numinous_core::DEFAULT_MELODY_NOTES)
                .midi(),
            "a pentatonic share must not write the continuous voice"
        );
        let readme = std::fs::read_to_string(dir.join("README.share.txt")).expect("readme");
        assert!(readme.contains("melody.mid"), "{readme}");
        assert!(readme.contains("melody.musicxml"), "{readme}");
        assert!(readme.contains("12-TET"), "{readme}");
        let musicxml =
            std::fs::read_to_string(dir.join("melody.musicxml")).expect("melody.musicxml");
        assert!(musicxml.contains("<score-partwise version=\"4.0\">"));
        assert_eq!(
            musicxml,
            graph
                .to_midi_melody(numinous_core::DEFAULT_MELODY_NOTES)
                .musicxml(graph.title()),
            "the share MusicXML must match the stored melody"
        );

        let parametric = numinous_core::StudioCreation::new_parametric(
            "cos(3*t)",
            "sin(2*t)",
            0.0,
            std::f64::consts::TAU,
            1.0,
        )
        .expect("parametric");
        let parametric_dir =
            write_studio_share_bundle(&parametric, &rgba, &parent).expect("parametric bundle");
        let parametric_midi =
            std::fs::read(parametric_dir.join("melody.mid")).expect("parametric midi");
        assert_eq!(
            parametric_midi,
            parametric
                .to_midi_melody(numinous_core::DEFAULT_MELODY_NOTES)
                .midi()
        );
        let y_voice = numinous_core::to_melody(
            &numinous_core::parse("sin(2*t)").expect("y(t)"),
            0.0,
            std::f64::consts::TAU,
            numinous_core::DEFAULT_MELODY_NOTES,
            1.0,
        )
        .midi();
        let x_voice = numinous_core::to_melody(
            &numinous_core::parse("cos(3*t)").expect("x(t)"),
            0.0,
            std::f64::consts::TAU,
            numinous_core::DEFAULT_MELODY_NOTES,
            1.0,
        )
        .midi();
        assert_eq!(
            parametric_midi, y_voice,
            "a parametric share sings y(t), the same voice the Studio plays"
        );
        assert_ne!(
            parametric_midi, x_voice,
            "a parametric share must not sing the x(t) path as if it were the voice"
        );

        let overlay =
            numinous_core::StudioCreation::new_program(["sin(x)", "cos(x)"], -1.0, 1.0, 1.0)
                .expect("overlay");
        let overlay_dir =
            write_studio_share_bundle(&overlay, &rgba, &parent).expect("overlay bundle");
        let overlay_midi = std::fs::read(overlay_dir.join("melody.mid")).expect("overlay midi");
        assert_eq!(
            overlay_midi,
            overlay
                .to_midi_melody(numinous_core::DEFAULT_MELODY_NOTES)
                .midi()
        );
        assert_eq!(
            overlay_midi,
            numinous_core::StudioCreation::new("sin(x)", -1.0, 1.0, 1.0)
                .expect("lead")
                .to_midi_melody(numinous_core::DEFAULT_MELODY_NOTES)
                .midi(),
            "overlay MIDI stays the first graph"
        );
        assert_ne!(
            overlay
                .to_melody(numinous_core::DEFAULT_MELODY_NOTES)
                .notes
                .len(),
            overlay
                .to_midi_melody(numinous_core::DEFAULT_MELODY_NOTES)
                .notes
                .len(),
            "WAV mixes every overlay graph"
        );

        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn postcard_path_uses_room_id_and_state_code() {
        let path = postcard_path(Path::new("out"), "times_tables", 42);
        assert_eq!(
            path.file_name().and_then(|name| name.to_str()),
            Some("numinous-times_tables-042.png")
        );
        let collision = postcard_collision_path(Path::new("out"), "times_tables", 42, 7);
        assert_eq!(
            collision.file_name().and_then(|name| name.to_str()),
            Some("numinous-times_tables-042-007.png")
        );
    }

    #[test]
    fn share_filenames_reject_path_separators_and_dots() {
        let hostile = postcard_path(Path::new("out"), "../evil/room", 1);
        assert_eq!(
            hostile.file_name().and_then(|name| name.to_str()),
            Some("numinous-_evil_room-001.png")
        );
        assert_eq!(hostile.parent(), Some(Path::new("out")));
        let dotted = loop_path(Path::new("out"), "..hidden", 2);
        assert_eq!(
            dotted.file_name().and_then(|name| name.to_str()),
            Some("numinous-hidden-loop-002.png")
        );
        assert_eq!(filename_safe_id(""), "room");
        assert_eq!(filename_safe_id("..."), "room");
    }

    #[test]
    fn postcard_render_includes_pokes_and_visual_era() {
        let rooms = numinous_core::all_rooms();
        let room = rooms
            .iter()
            .find(|room| room.meta().id == "julia")
            .expect("julia room exists")
            .as_ref();

        let touch = [RoomInput::PointerDown {
            x: 0.9,
            y: 0.1,
            t: 0.35,
        }];
        let plain = render_room_postcard_rgba(room, 0.35, &[], Era::Modern);
        let poked = render_room_postcard_rgba(room, 0.35, &touch, Era::Modern);
        let phosphor = render_room_postcard_rgba(room, 0.35, &touch, Era::Phosphor);

        assert_ne!(plain, poked, "postcards should preserve placed hands");
        assert_ne!(
            poked, phosphor,
            "postcards should preserve the selected visual era"
        );
    }

    #[test]
    fn write_room_postcard_creates_a_valid_png() {
        let rooms = numinous_core::all_rooms();
        let room = rooms.first().expect("at least one room").as_ref();
        // Scoped to this process like the other scratch dirs here. A fixed
        // name is wiped on entry, so a second run of the same suite alongside
        // this one deletes the directory being written into.
        let dir =
            std::env::temp_dir().join(format!("numinous_postcard_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create postcard dir");

        let touch = [RoomInput::PointerDown {
            x: 0.25,
            y: 0.75,
            t: 0.25,
        }];
        let path =
            write_room_postcard(room, 0.25, &touch, Era::Modern, &dir).expect("write postcard");
        let second_path = write_room_postcard(room, 0.25, &touch, Era::Modern, &dir)
            .expect("write colliding postcard");
        assert_ne!(
            path, second_path,
            "postcard writes should create a fresh file instead of replacing the previous frame"
        );
        let file = std::fs::File::open(&path).expect("open postcard");
        let decoder = png::Decoder::new(std::io::BufReader::new(file));
        let mut reader = decoder.read_info().expect("read png header");
        let info = reader.info();

        assert_eq!(info.width, POSTCARD_SIZE);
        assert_eq!(info.height, POSTCARD_SIZE);
        assert_eq!(info.color_type, png::ColorType::Rgba);
        assert_eq!(info.bit_depth, png::BitDepth::Eight);

        let mut frame = vec![
            0;
            reader
                .output_buffer_size()
                .expect("postcard dimensions fit address space")
        ];
        let output = reader.next_frame(&mut frame).expect("decode postcard");
        let pixels = &frame[..output.buffer_size()];
        assert_eq!(output.width, POSTCARD_SIZE);
        assert_eq!(output.height, POSTCARD_SIZE);
        assert_eq!(pixels.len(), (POSTCARD_SIZE * POSTCARD_SIZE * 4) as usize);
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .map(|chunk| chunk.as_slice())
                .any(|pixel| pixel != [10, 11, 15, 255]),
            "postcard should contain room ink, not only the background"
        );

        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(second_path);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn write_room_share_bundle_lists_postcard_loop_and_readme() {
        let rooms = numinous_core::all_rooms();
        let room = rooms
            .iter()
            .find(|room| room.meta().id == "lorenz")
            .expect("lorenz")
            .as_ref();
        let parent =
            std::env::temp_dir().join(format!("numinous_share_bundle_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&parent);
        std::fs::create_dir_all(&parent).expect("parent");
        let dir = write_room_share_bundle(room, 0.2, &[], Era::Modern, 7, &parent).expect("bundle");
        assert!(dir.join("postcard.png").is_file());
        assert!(dir.join("loop.png").is_file());
        let readme = std::fs::read_to_string(dir.join("README.share.txt")).expect("readme");
        assert!(readme.contains("postcard.png"));
        assert!(readme.contains("loop.png"));
        assert!(readme.contains("room lorenz"));
        assert!(readme.contains("variation 7"));
        let _ = std::fs::remove_dir_all(parent);
    }

    #[test]
    fn loop_path_names_room_and_state() {
        let path = loop_path(Path::new("out"), "times_tables", 42);
        assert_eq!(
            path.file_name().and_then(|name| name.to_str()),
            Some("numinous-times_tables-loop-042.png")
        );
        let collision = loop_collision_path(Path::new("out"), "times_tables", 42, 3);
        assert_eq!(
            collision.file_name().and_then(|name| name.to_str()),
            Some("numinous-times_tables-loop-042-003.png")
        );
    }

    #[test]
    fn write_room_loop_creates_a_multi_frame_apng() {
        let rooms = numinous_core::all_rooms();
        let room = rooms
            .iter()
            .find(|room| room.meta().id == "times-tables")
            .or_else(|| rooms.first())
            .expect("at least one room")
            .as_ref();
        let dir =
            std::env::temp_dir().join(format!("numinous_short_loop_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create loop dir");

        let touch = [RoomInput::PointerDown {
            x: 0.4,
            y: 0.6,
            t: 0.1,
        }];
        let path = write_room_loop(room, 0.1, &touch, Era::Modern, &dir).expect("write loop");
        let second =
            write_room_loop(room, 0.1, &touch, Era::Modern, &dir).expect("write colliding loop");
        assert_ne!(path, second, "loop writes must not overwrite");

        let file = std::fs::File::open(&path).expect("open loop");
        let decoder = png::Decoder::new(std::io::BufReader::new(file));
        let mut reader = decoder.read_info().expect("read loop header");
        let info = reader.info();
        assert_eq!(info.width, LOOP_SIZE);
        assert_eq!(info.height, LOOP_SIZE);
        assert_eq!(info.color_type, png::ColorType::Rgba);
        let animation = info
            .animation_control
            .expect("short loop is an animated PNG");
        assert_eq!(animation.num_frames, LOOP_FRAMES);
        assert_eq!(animation.num_plays, 0, "loops play indefinitely");

        let mut frame = vec![
            0;
            reader
                .output_buffer_size()
                .expect("loop dimensions fit address space")
        ];
        let first = reader.next_frame(&mut frame).expect("decode first frame");
        assert_eq!(first.width, LOOP_SIZE);
        assert!(
            frame[..first.buffer_size()]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|chunk| chunk.as_slice())
                .any(|pixel| pixel != [10, 11, 15, 255]),
            "loop frame should contain room ink"
        );

        let plain = render_room_loop_frames(room, 0.0, &[], Era::Modern);
        assert_eq!(plain.len(), LOOP_FRAMES as usize);
        assert_ne!(
            plain[0],
            plain[LOOP_FRAMES as usize / 2],
            "untouched phase sweep should change at least one mid-cycle frame"
        );
        let held = render_room_loop_frames(room, 0.1, &touch, Era::Modern);
        assert_ne!(
            held[0], plain[0],
            "short loops should preserve placed hands on the opening frame"
        );
        // Times Tables freezes K under a held dial, so a shared loop of a held
        // visit is honest motion-of-state, not a re-deal of the ambient sweep.
        assert_eq!(
            held[0],
            held[LOOP_FRAMES as usize / 2],
            "held dial visits should keep the hand-chosen multiplier across frames"
        );

        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(second);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn life_loop_advances_without_mutating_the_source_session() {
        let mut session = LifeSession::new(0);
        assert!(session.launch((0.5, 0.5)));
        let before_gen = session.generation();
        let before_launches = session.launches();

        let dir =
            std::env::temp_dir().join(format!("numinous_life_loop_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create life loop dir");
        let path = write_life_loop("game-of-life", [40, 210, 90], &session, Era::Modern, &dir)
            .expect("write life loop");

        assert_eq!(session.generation(), before_gen);
        assert_eq!(session.launches(), before_launches);

        let file = std::fs::File::open(&path).expect("open life loop");
        let decoder = png::Decoder::new(std::io::BufReader::new(file));
        let reader = decoder.read_info().expect("read life loop header");
        let animation = reader
            .info()
            .animation_control
            .expect("life loop is animated");
        assert_eq!(animation.num_frames, LOOP_FRAMES);

        let frames = render_life_loop_frames(&session, [40, 210, 90], Era::Modern);
        assert_ne!(
            frames[0], frames[1],
            "Life short loop should show generation motion"
        );

        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_dir_all(dir);
    }
}

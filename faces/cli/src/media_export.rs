//! PNG, looping APNG, share-bundle, gallery, contact-sheet, and WAV exports.

use std::fs::{File, OpenOptions};
use std::io::BufWriter;
use std::path::Path;

use numinous_core::{Raster, Surface, all_rooms, draw_text};

use super::render_input::{
    RoomRenderInput, validate_render_dimensions, validate_render_request, visible_status,
};
use super::{
    SonifyLayer, accepted_inputs, find_room_with_variation, not_found_message, render_guidance,
    terminal_safe_path,
};

/// Short loop frame count and timing match the App Share path (2 s at 12 fps).
pub(super) const LOOP_FRAMES: u32 = 24;
const LOOP_DELAY_NUM: u16 = 1;
const LOOP_DELAY_DEN: u16 = 12;
const MAX_APNG_FRAME_BYTES: usize = 64 * 1024 * 1024;

/// Render a room to a PNG image at `path`, returning a status message.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_png(
    id: &str,
    width: usize,
    height: usize,
    t: f64,
    path: &Path,
    allow_hidden: bool,
    era: numinous_core::Era,
    input: RoomRenderInput<'_>,
) -> Result<String, String> {
    let room = find_room_with_variation(id, allow_hidden, input.variation)
        .ok_or_else(|| not_found_message(id))?;
    let mut raster = Raster::with_accent(width, height, room.meta().accent);
    if !input.gesture.is_empty() {
        room.render_input(&mut raster, t, input.gesture);
    } else if input.pokes.is_empty() {
        room.render(&mut raster, t);
    } else {
        let events = numinous_core::inputs_from_pokes(input.pokes, t);
        room.render_input(&mut raster, t, &events);
    }
    if era != numinous_core::Era::Modern {
        let (w, h) = (raster.width(), raster.height());
        let mut rgba = raster.to_rgba();
        era.apply(&mut rgba, w, h);
        raster.set_rgba(&rgba);
    }
    write_png(path, &raster)?;
    let mut report = format!(
        "wrote {} ({}x{})\n",
        terminal_safe_path(path),
        raster.width(),
        raster.height()
    );
    report.push_str(&format!("Appearance: {}\n", raster.appearance_signature()));
    report.push_str(&render_guidance(room.as_ref(), t, input));
    Ok(report)
}

/// Encode a raster as an RGBA PNG at `path`.
fn write_png(path: &Path, raster: &Raster) -> Result<(), String> {
    let file = File::create(path)
        .map_err(|e| format!("could not create {}: {e}", terminal_safe_path(path)))?;
    write_png_to(file, raster)
}

fn write_png_new(path: &Path, raster: &Raster) -> Result<(), String> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("could not create {}: {e}", terminal_safe_path(path)))?;
    write_png_to(file, raster)
}

fn write_derived_png(path: &Path, raster: &Raster) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => {
            std::fs::remove_file(path)
                .map_err(|e| format!("could not replace {}: {e}", terminal_safe_path(path)))?;
        }
        Ok(_) => {
            return Err(format!(
                "refusing to replace non-file gallery member {}",
                terminal_safe_path(path)
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "could not inspect {}: {error}",
                terminal_safe_path(path)
            ));
        }
    }
    write_png_new(path, raster)
}

fn write_png_to(file: File, raster: &Raster) -> Result<(), String> {
    let (w, h) = (raster.width(), raster.height());
    let mut encoder = png::Encoder::new(BufWriter::new(file), w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("png header failed: {e}"))?;
    writer
        .write_image_data(&raster.to_rgba())
        .map_err(|e| format!("png write failed: {e}"))?;
    // Finish explicitly: the drop path swallows the IEND write and the final
    // flush, and a truncated PNG announced as written is a lie with a
    // filename. The APNG and WAV writers already surface this moment.
    writer
        .finish()
        .map_err(|e| format!("png finish failed: {e}"))?;
    Ok(())
}

pub(super) fn apng_frame_bytes(width: usize, height: usize) -> Result<usize, String> {
    let bytes = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or_else(|| "APNG frame dimensions overflow the allocation size.".to_string())?;
    if bytes > MAX_APNG_FRAME_BYTES {
        return Err(format!(
            "APNG frame needs {bytes} bytes; the limit is {MAX_APNG_FRAME_BYTES}."
        ));
    }
    Ok(bytes)
}

/// Export one phase cycle as a looping APNG, sharing poke/gesture history.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_loop_apng(
    id: &str,
    size: usize,
    start_t: f64,
    path: &Path,
    allow_hidden: bool,
    era: numinous_core::Era,
    input: RoomRenderInput<'_>,
    exclusive: bool,
) -> Result<String, String> {
    let room = find_room_with_variation(id, allow_hidden, input.variation)
        .ok_or_else(|| not_found_message(id))?;
    let expected_frame_bytes = apng_frame_bytes(size, size)?;
    let frames = (0..LOOP_FRAMES).map(|index| {
        let t = start_t + f64::from(index) / f64::from(LOOP_FRAMES);
        let mut raster = Raster::with_accent(size, size, room.meta().accent);
        if !input.gesture.is_empty() {
            room.render_input(&mut raster, t, input.gesture);
        } else if input.pokes.is_empty() {
            room.render(&mut raster, t);
        } else {
            let events = numinous_core::inputs_from_pokes(input.pokes, t);
            room.render_input(&mut raster, t, &events);
        }
        let mut rgba = raster.to_rgba();
        if era != numinous_core::Era::Modern {
            era.apply(&mut rgba, raster.width(), raster.height());
        }
        if rgba.len() != expected_frame_bytes {
            return Err(format!(
                "APNG frame has {} bytes; expected {expected_frame_bytes}.",
                rgba.len()
            ));
        }
        Ok(rgba)
    });
    write_apng(
        path,
        size as u32,
        size as u32,
        LOOP_FRAMES,
        frames,
        exclusive,
    )?;
    let mut report = format!(
        "wrote {} ({}x{}, {LOOP_FRAMES} frames, loop)\n",
        terminal_safe_path(path),
        size,
        size
    );
    report.push_str(&render_guidance(room.as_ref(), start_t, input));
    Ok(report)
}

/// Package still + loop + README into one share folder.
pub(super) fn render_share_bundle(
    id: &str,
    parent: &Path,
    size: usize,
    t: f64,
    allow_hidden: bool,
    era: numinous_core::Era,
    variation: u64,
) -> Result<String, String> {
    // The still, the loop, and the recorded metadata must be one visit: a
    // postcard rendered from the base deal beside a loop of variation N is
    // a bundle that disagrees with itself and can never be replayed.
    validate_render_request(size, size, t)?;
    let Some(room) = find_room_with_variation(id, allow_hidden, variation) else {
        return Err(not_found_message(id));
    };
    std::fs::create_dir_all(parent).map_err(|e| format!("could not create share parent: {e}"))?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut nonce = [0_u8; 16];
    getrandom::fill(&mut nonce).map_err(|e| format!("could not generate share name: {e}"))?;
    let dir = numinous_core::create_share_bundle_dir(parent, room.meta().id, stamp, nonce)
        .map_err(|e| format!("could not create share folder: {e}"))?;

    let postcard_path = dir.join("postcard.png");
    let loop_path = dir.join("loop.png");
    let input = RoomRenderInput::new(variation, &[]);
    // Still: one frame at t.
    let mut raster = Raster::with_accent(size, size, room.meta().accent);
    room.render(&mut raster, t);
    let mut rgba = raster.to_rgba();
    if era != numinous_core::Era::Modern {
        era.apply(&mut rgba, raster.width(), raster.height());
    }
    write_png_file(&postcard_path, size as u32, size as u32, &rgba)?;
    let _ = numinous_core::write_share_sidecar(
        &postcard_path,
        &numinous_core::ShareMeta {
            room_id: room.meta().id.to_string(),
            era: era.name().to_string(),
            kind: numinous_core::ShareKind::Postcard,
            version: env!("CARGO_PKG_VERSION").to_string(),
        },
    );
    // Loop APNG into the bundle.
    render_loop_apng(id, size, t, &loop_path, allow_hidden, era, input, true)?;
    let _ = numinous_core::write_share_sidecar(
        &loop_path,
        &numinous_core::ShareMeta {
            room_id: room.meta().id.to_string(),
            era: era.name().to_string(),
            kind: numinous_core::ShareKind::Loop,
            version: env!("CARGO_PKG_VERSION").to_string(),
        },
    );
    numinous_core::write_share_bundle_readme(
        &dir,
        &numinous_core::ShareBundleMeta {
            room_id: room.meta().id.to_string(),
            era: era.name().to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            variation,
        },
        true,
        true,
    )
    .map_err(|e| format!("could not write share README: {e}"))?;
    Ok(format!(
        "wrote share bundle {}\n  postcard.png  loop.png  README.share.txt\n",
        terminal_safe_path(&dir)
    ))
}

/// Write a single-frame PNG (Share still inside a bundle).
fn write_png_file(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("could not create {}: {e}", terminal_safe_path(path)))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("png header failed: {e}"))?;
    writer
        .write_image_data(rgba)
        .map_err(|e| format!("png write failed: {e}"))?;
    // Finish explicitly, as write_png_to does: the drop path swallows the
    // IEND write and the final flush.
    writer
        .finish()
        .map_err(|e| format!("png finish failed: {e}"))?;
    Ok(())
}

/// Encode a square looping APNG (Share v1 short loop).
fn write_apng(
    path: &Path,
    width: u32,
    height: u32,
    frame_count: u32,
    frames: impl IntoIterator<Item = Result<Vec<u8>, String>>,
    exclusive: bool,
) -> Result<(), String> {
    let expected_frame_bytes = apng_frame_bytes(width as usize, height as usize)?;
    let file = if exclusive {
        OpenOptions::new().write(true).create_new(true).open(path)
    } else {
        File::create(path)
    }
    .map_err(|e| format!("could not create {}: {e}", terminal_safe_path(path)))?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder
        .set_animated(frame_count, 0)
        .map_err(|e| format!("apng animation header failed: {e}"))?;
    encoder
        .set_frame_delay(LOOP_DELAY_NUM, LOOP_DELAY_DEN)
        .map_err(|e| format!("apng frame delay failed: {e}"))?;
    encoder
        .set_dispose_op(png::DisposeOp::Background)
        .map_err(|e| format!("apng dispose failed: {e}"))?;
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("apng header failed: {e}"))?;
    let mut written = 0_u32;
    for frame in frames {
        let frame = frame?;
        if frame.len() != expected_frame_bytes {
            return Err(format!(
                "APNG frame has {} bytes; expected {expected_frame_bytes}.",
                frame.len()
            ));
        }
        writer
            .write_image_data(&frame)
            .map_err(|e| format!("apng frame write failed: {e}"))?;
        written += 1;
    }
    if written != frame_count {
        return Err(format!(
            "APNG frame source produced {written} frames; expected {frame_count}."
        ));
    }
    writer
        .finish()
        .map_err(|e| format!("apng finish failed: {e}"))?;
    Ok(())
}

/// Render every room into one tiled contact-sheet PNG.
pub(super) fn contact_sheet(path: &Path, cols: usize, tile: usize) -> Result<String, String> {
    let rooms = all_rooms();
    // Bound both argv numbers before any multiply. `cols * tile` sizes the sheet
    // and `col * tile` / `row * tile` place every cell, so an absurd --cols/--tile
    // would overflow usize (a panic under overflow-checks, wrapped garbage in
    // release). More columns than rooms only adds empty cells, and 4096 is the
    // Raster dimension cap, so a larger tile would be clamped away regardless.
    let cols = cols.clamp(1, rooms.len().max(1));
    let rows = rooms.len().div_ceil(cols);
    // Fit every tile inside one bounded raster. Clamping the final raster
    // silently removed the lower rows from ordinary catalog exports.
    let tile = tile.clamp(1, (4096 / cols.max(rows)).max(1));
    let mut sheet = Raster::new(cols * tile, rows * tile);
    let label_scale = (tile as i32 / 160).clamp(1, 3);
    for (i, room) in rooms.iter().enumerate() {
        let mut cell = Raster::with_accent(tile, tile, room.meta().accent);
        room.render(&mut cell, room.postcard_t());
        let (x, y) = ((i % cols) * tile, (i / cols) * tile);
        // Label inside its tile so a compact caption cannot paint over the
        // next room. The cell surface clips both geometry and lettering.
        draw_text(
            &mut cell,
            &room.meta().title.to_uppercase(),
            8,
            8,
            label_scale,
            '#',
        );
        sheet.blit(&cell, x, y);
    }
    write_png(path, &sheet)?;
    Ok(format!(
        "wrote contact sheet {} ({} rooms, {}x{})\n",
        terminal_safe_path(path),
        rooms.len(),
        sheet.width(),
        sheet.height()
    ))
}

/// Render a room's sound to a 16-bit mono WAV at `path`, returning a status message.
#[cfg(test)]
pub(super) fn sonify_wav(
    id: &str,
    t: f64,
    path: &Path,
    allow_hidden: bool,
    input: RoomRenderInput<'_>,
) -> Result<String, String> {
    sonify_wav_layer(id, t, path, allow_hidden, input, SonifyLayer::Mathematical)
}

pub(super) fn sonify_wav_layer(
    id: &str,
    t: f64,
    path: &Path,
    allow_hidden: bool,
    input: RoomRenderInput<'_>,
    layer: SonifyLayer,
) -> Result<String, String> {
    let room = find_room_with_variation(id, allow_hidden, input.variation)
        .ok_or_else(|| not_found_message(id))?;
    match layer {
        SonifyLayer::Mathematical => {
            let inputs = accepted_inputs(t, input);
            let spec = room.sound_input(t, &inputs);
            let sample_rate = 44_100u32;
            write_wav(path, &spec.render(sample_rate), sample_rate, 1)?;
            let mut report = format!(
                "wrote {} ({:.1}s, {} notes)\n",
                terminal_safe_path(path),
                spec.duration,
                spec.notes.len()
            );
            if let Some(status) = visible_status(room.as_ref(), t, input) {
                report.push_str(&format!("Status: {status}\n"));
            }
            Ok(report)
        }
        SonifyLayer::RoomBed => {
            let motif = room
                .motif()
                .ok_or_else(|| format!("Room '{id}' has no stable room bed to export.\n"))?;
            let arrangement = motif.arrangement();
            if arrangement.notes.len() > numinous_core::MAX_ROOM_BED_EVENTS {
                return Err(format!(
                    "Room '{id}' has {} arranged events, above the export limit of {}.\n",
                    arrangement.notes.len(),
                    numinous_core::MAX_ROOM_BED_EVENTS
                ));
            }
            let samples = arrangement.render_stereo(numinous_core::ROOM_BED_SOURCE_RATE);
            let metrics = numinous_core::stereo_signal_metrics(&samples);
            let fingerprint = numinous_core::spectral_fingerprint(
                &samples,
                2,
                numinous_core::ROOM_BED_SOURCE_RATE,
            );
            let spectrum = fingerprint
                .iter()
                .map(|band| format!("{band:.5}"))
                .collect::<Vec<_>>()
                .join(" ");
            write_wav(path, &samples, numinous_core::ROOM_BED_SOURCE_RATE, 2)?;
            Ok(format!(
                "wrote {} (room bed, {:.2}s, {} events, stereo {} Hz, variation {})\nSignal: peak {:.5}, RMS {:.5}, crest {:.2} dB, balance {:+.2} dB, width {:.2} dB, max step {:.5}, spectrum {spectrum}\nBoundary: stable pre-master bed only; no reverb, parameter voice, device resampling, crossfade, radio, or Studio mix.\n",
                terminal_safe_path(path),
                arrangement.seconds(),
                arrangement.notes.len(),
                numinous_core::ROOM_BED_SOURCE_RATE,
                input.variation,
                metrics.peak,
                metrics.rms,
                metrics.crest_db,
                metrics.channel_balance_db,
                metrics.side_to_mid_db,
                metrics.max_step,
            ))
        }
    }
}

/// Write one or two channels of 16-bit PCM samples to a WAV file at `path`.
pub(super) fn write_wav(
    path: &Path,
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
) -> Result<(), String> {
    if !(1..=2).contains(&channels) || !samples.len().is_multiple_of(usize::from(channels)) {
        return Err(format!(
            "cannot write {} samples as {channels}-channel PCM.\n",
            samples.len()
        ));
    }
    let wav_spec = hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, wav_spec)
        .map_err(|e| format!("could not create {}: {e}", terminal_safe_path(path)))?;
    for &sample in samples {
        writer
            .write_sample(numinous_core::quantize_pcm16(sample))
            .map_err(|e| format!("wav write failed: {e}"))?;
    }
    writer
        .finalize()
        .map_err(|e| format!("wav finalize failed: {e}"))
}

/// Render every room to `<dir>/<id>.png`, returning a status message.
pub(super) fn gallery(dir: &Path, width: usize, height: usize) -> Result<String, String> {
    validate_render_dimensions(width, height)?;
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("could not create {}: {e}", terminal_safe_path(dir)))?;
    let mut count = 0usize;
    for room in all_rooms() {
        let id = room.meta().id;
        let path = dir.join(format!("{id}.png"));
        let mut raster = Raster::with_accent(width, height, room.meta().accent);
        room.render(&mut raster, room.postcard_t());
        write_derived_png(&path, &raster)?;
        count += 1;
    }
    Ok(format!(
        "wrote {count} room images to {}\n",
        terminal_safe_path(dir)
    ))
}

//! CLI radio catalog, offline WAV import, opt-in tune2 requests, and tune/sing synthesis.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use super::studio::overlay_or_graph_melody;
use super::{local_state_paths, read_bounded, terminal_safe, terminal_safe_path, write_wav};

pub(super) const MAX_ENV_FILE_BYTES: u64 = 16 * 1024;
const ELEVENLABS_MUSIC_URL: &str = "https://api.elevenlabs.io/v1/music?output_format=pcm_44100";

/// Verified default ElevenLabs music model for `numinous tune2`.
const DEFAULT_ELEVENLABS_MUSIC_MODEL: &str = "music_v2";

/// Read ELEVENLABS_API_KEY from a .env file in the working directory, so a
/// key can live in the repo root (gitignored) instead of the shell.
fn env_file_key() -> Result<String, std::env::VarError> {
    env_file_key_from(Path::new(".env"))
}

pub(super) fn env_file_key_from(path: &Path) -> Result<String, std::env::VarError> {
    let file = numinous_core::open_regular_file_nofollow(path)
        .map_err(|_| std::env::VarError::NotPresent)?;
    if file
        .metadata()
        .map(|metadata| metadata.len() > MAX_ENV_FILE_BYTES)
        .unwrap_or(false)
    {
        return Err(std::env::VarError::NotPresent);
    }
    let mut text = String::new();
    file.take(MAX_ENV_FILE_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|_| std::env::VarError::NotPresent)?;
    if text.len() as u64 > MAX_ENV_FILE_BYTES {
        return Err(std::env::VarError::NotPresent);
    }
    for line in text.lines() {
        let line = line.trim();
        if let Some(value) = line.strip_prefix("ELEVENLABS_API_KEY=") {
            let value = value.trim().trim_matches('"').trim_matches('\'');
            if !value.is_empty() {
                return Ok(value.to_string());
            }
        }
    }
    Err(std::env::VarError::NotPresent)
}

/// Where fetched and locally imported radio tracks live in the managed local cache.
pub(super) fn radio_dir() -> PathBuf {
    local_state_paths().radio_cache
}

fn paths_match(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => false,
    }
}

/// Resolve target directory for `numinous radio import` and whether the target
/// requires an explicit `NUMINOUS_RADIO` override rather than joining the
/// default bundled + `~/.numinous-radio` rotation automatically.
pub(super) fn resolve_radio_import_target(
    cli_dir: Option<PathBuf>,
    env_override: Option<PathBuf>,
    default_cache: PathBuf,
) -> (PathBuf, bool) {
    match cli_dir {
        Some(custom) => {
            let explicit_override = !paths_match(&custom, &default_cache) || env_override.is_some();
            (custom, explicit_override)
        }
        None => match env_override {
            Some(custom) => (custom, true),
            None => (default_cache, false),
        },
    }
}

/// Locate bundled `assets/radio` if present beside the binary, working tree,
/// or crate workspace (matching App discovery order).
fn bundled_radio_dir() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        candidates.push(parent.join("assets").join("radio"));
        candidates.push(parent.join("radio"));
    }
    if let Ok(current) = std::env::current_dir() {
        candidates.push(current.join("assets").join("radio"));
    }
    candidates.push(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("assets")
            .join("radio"),
    );
    candidates.into_iter().find(|path| path.is_dir())
}

fn count_station_tracks(dir: &Path, station_id: &str) -> usize {
    let prefix = format!("{station_id}-");
    let legacy_wav = format!("{station_id}.wav");
    let legacy_mp3 = format!("{station_id}.mp3");
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter(|entry| {
                    let is_regular_file = entry
                        .file_type()
                        .map(|ft| !ft.is_symlink() && ft.is_file())
                        .unwrap_or(false);
                    if !is_regular_file {
                        return false;
                    }
                    let path = entry.path();
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    let supported = matches!(
                        path.extension().and_then(|ext| ext.to_str()),
                        Some("wav" | "mp3")
                    );
                    supported
                        && (name.starts_with(&prefix) || name == legacy_wav || name == legacy_mp3)
                })
                .count()
        })
        .unwrap_or(0)
}

/// Pure status report for `numinous radio`.
pub(super) fn radio_status_report() -> String {
    let override_dir = std::env::var_os("NUMINOUS_RADIO")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let cache_dir = radio_dir();
    let bundled = bundled_radio_dir();
    radio_status_report_for(override_dir.as_deref(), &cache_dir, bundled.as_deref())
}

pub(super) fn radio_status_report_for(
    override_dir: Option<&Path>,
    cache_dir: &Path,
    bundled_dir: Option<&Path>,
) -> String {
    use std::fmt::Write as _;

    let mut out = String::new();
    let _ = writeln!(
        out,
        "THE DIAL (Music Engine B). Import local WAVs offline: numinous radio import <station> <path.wav>"
    );

    let same_as_bundled = bundled_dir.is_some_and(|dir| paths_match(dir, cache_dir));
    if let Some(dir) = override_dir {
        let _ = writeln!(
            out,
            "Active radio directory (NUMINOUS_RADIO override): {}\n",
            terminal_safe_path(dir)
        );
    } else if let Some(bundled) = bundled_dir
        && !same_as_bundled
    {
        let _ = writeln!(
            out,
            "Active radio directories (bundled soundtrack + local imports):"
        );
        let _ = writeln!(out, "  bundled: {}", terminal_safe_path(bundled));
        let _ = writeln!(out, "  local:   {}\n", terminal_safe_path(cache_dir));
    } else if let Some(bundled) = bundled_dir {
        let _ = writeln!(
            out,
            "Active radio directory (bundled assets/radio): {}\n",
            terminal_safe_path(bundled)
        );
    } else {
        let _ = writeln!(
            out,
            "Active radio directory (local imports ~/.numinous-radio): {}\n",
            terminal_safe_path(cache_dir)
        );
    }

    for st in numinous_core::STATIONS {
        let status = if let Some(dir) = override_dir {
            let tracks = count_station_tracks(dir, st.id);
            if tracks == 0 {
                format!(
                    "no tracks yet: numinous radio import {} <track.wav> (free: numinous tune; paid API: numinous tune2 {})",
                    st.id, st.id
                )
            } else {
                format!("{} on rotation", numinous_core::counted(tracks, "track"))
            }
        } else {
            let bundled_count = bundled_dir.map_or(0, |dir| count_station_tracks(dir, st.id));
            let local_count = if same_as_bundled {
                0
            } else {
                count_station_tracks(cache_dir, st.id)
            };
            let total = bundled_count + local_count;
            if total == 0 {
                format!(
                    "no tracks yet: numinous radio import {} <track.wav> (free: numinous tune; paid API: numinous tune2 {})",
                    st.id, st.id
                )
            } else if bundled_count > 0 && local_count > 0 {
                format!(
                    "{} on rotation ({bundled_count} bundled + {local_count} imported)",
                    numinous_core::counted(total, "track")
                )
            } else if bundled_count > 0 {
                format!(
                    "{} on rotation ({bundled_count} bundled)",
                    numinous_core::counted(total, "track")
                )
            } else {
                format!(
                    "{} on rotation ({local_count} imported)",
                    numinous_core::counted(total, "track")
                )
            }
        };
        let _ = writeln!(out, "  {:<8} {:<18} {status}", st.id, st.name);
        let preview: String = st.brief.chars().take(76).collect();
        let _ = writeln!(out, "           {preview}...\n");
    }
    let _ = writeln!(
        out,
        "Local import directory: {}",
        terminal_safe_path(cache_dir)
    );
    if let Some(dir) = bundled_dir {
        let _ = writeln!(out, "Bundled soundtrack:     {}", terminal_safe_path(dir));
    }
    if override_dir.is_some() {
        let _ = writeln!(
            out,
            "Unset NUMINOUS_RADIO to play the bundled soundtrack and local imports together."
        );
    }
    let _ = writeln!(
        out,
        "Offline workflow: numinous tune --seed 42 --bars 4 --out seed42.wav && numinous radio import chill seed42.wav"
    );
    let _ = writeln!(
        out,
        "Opt-in provider path (paid API, requires ELEVENLABS_API_KEY and --yes): numinous tune2 <station> --yes"
    );
    out
}

/// Validate and import a local 16-bit PCM WAV file into `target_dir` offline.
pub(super) fn radio_import_report(
    station_id: &str,
    source_wav: &Path,
    target_dir: &Path,
    explicit_override: bool,
) -> Result<String, String> {
    let Some(station) = numinous_core::station(station_id) else {
        return Err(format!(
            "No station '{}' on the dial. Valid stations: trance, chill, arcade.\n",
            terminal_safe(station_id)
        ));
    };
    let (published, info) =
        numinous_core::persistence::radio_tracks::import_wav(target_dir, station.id, source_wav)
            .map_err(|error| {
                format!(
                    "Could not import {}: {}\n",
                    terminal_safe_path(source_wav),
                    terminal_safe(&error.to_string())
                )
            })?;
    let layout = if info.channels == 1 { "mono" } else { "stereo" };
    let play_hint = if explicit_override {
        format!(
            "set NUMINOUS_RADIO={} and open numinous-app (press Y for {}; overrides default rotation while set)",
            terminal_safe_path(target_dir),
            station.name
        )
    } else {
        format!(
            "open numinous-app and press Y for {} (joins the bundled station rotation automatically)",
            station.name
        )
    };
    Ok(format!(
        "IMPORTED {} -> {} ({})\n  audio:  {:.2}s, {} Hz, 16-bit PCM {layout}, {} bytes\n  sha256: {}\n  play:   {play_hint}\n",
        terminal_safe_path(source_wav),
        terminal_safe_path(&published),
        station.name,
        info.duration_seconds(),
        info.sample_rate,
        info.bytes,
        info.sha256,
    ))
}

/// Tune a station: call ElevenLabs Music with the station's brief, receive
/// raw PCM, and cache it as a WAV the app and CLI can loop.
pub(super) fn radio_tune(
    station_id: &str,
    seconds: Option<u64>,
    count: usize,
    yes: bool,
) -> ExitCode {
    let key = match std::env::var("ELEVENLABS_API_KEY") {
        Ok(key) => Some((key, "the ELEVENLABS_API_KEY environment variable")),
        Err(_) => env_file_key()
            .ok()
            .map(|key| (key, "the .env file in this directory")),
    };
    let model_id = match read_elevenlabs_music_model_env() {
        Ok(model) => model,
        Err(reason) => {
            eprintln!("{reason}");
            return ExitCode::FAILURE;
        }
    };
    let dir = radio_dir();
    radio_tune_with(
        station_id,
        seconds,
        count,
        yes,
        key.as_ref().map(|(k, s)| (k.as_str(), *s)),
        &model_id,
        &dir,
        ELEVENLABS_MUSIC_URL,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "injecting key, model, cache dir, and endpoint allows loopback zero-network and error tests"
)]
pub(super) fn radio_tune_with(
    station_id: &str,
    seconds: Option<u64>,
    count: usize,
    yes: bool,
    key: Option<(&str, &str)>,
    model_id: &str,
    dir: &Path,
    endpoint_url: &str,
) -> ExitCode {
    let Some(station) = numinous_core::station(station_id) else {
        eprintln!(
            "No station '{}' on the dial. See: numinous radio",
            terminal_safe(station_id)
        );
        return ExitCode::FAILURE;
    };
    // Money never moves silently: the player is told where the key came
    // from and what will be spent, and nothing happens without --yes. A key
    // quietly discovered in a .env file once funded a track the player
    // never knowingly ordered.
    let Some((key, key_source)) = key else {
        eprintln!(
            "Set ELEVENLABS_API_KEY to tune the radio. The station briefs are ready;\n\
             see docs/MUSIC.md for the pipeline and pricing notes.\n\
             Free local alternatives need no key: numinous tune and numinous radio import"
        );
        return ExitCode::FAILURE;
    };
    println!(
        "Tuning {count} track(s) for {} via ElevenLabs ({model_id}), a paid API call per track.",
        station.name
    );
    println!("Key source: {key_source}.");
    if !yes {
        println!(
            "Nothing was spent. Add --yes to proceed, or use local WAV import: numinous radio import"
        );
        return ExitCode::SUCCESS;
    }
    for _ in 0..count {
        let number = match numinous_core::persistence::radio_tracks::next_number(dir, station.id) {
            Ok(number) => number,
            Err(error) => {
                eprintln!("Could not choose the next station recording: {error}");
                return ExitCode::FAILURE;
            }
        };
        let track = number - 1;
        let secs = seconds
            .unwrap_or_else(|| numinous_core::length_for(station, track))
            .clamp(10, 600);
        if !fetch_track_from_url(endpoint_url, station, track, secs, key, model_id, dir) {
            return ExitCode::FAILURE;
        }
    }
    println!(
        "Added {} to {}. In the app, Y tunes the dial.",
        numinous_core::counted(count, "track"),
        station.name
    );
    ExitCode::SUCCESS
}

/// Read and validate `ELEVENLABS_MUSIC_MODEL` from the environment.
fn read_elevenlabs_music_model_env() -> Result<String, String> {
    match std::env::var("ELEVENLABS_MUSIC_MODEL") {
        Ok(value) => resolve_elevenlabs_music_model(Some(&value)),
        Err(std::env::VarError::NotPresent) => resolve_elevenlabs_music_model(None),
        Err(std::env::VarError::NotUnicode(_)) => {
            Err("ELEVENLABS_MUSIC_MODEL must be valid UTF-8".to_string())
        }
    }
}

/// Resolve the ElevenLabs music `model_id` for `numinous tune2`.
///
/// Defaults to the verified `music_v2` model when `ELEVENLABS_MUSIC_MODEL` is
/// unset or empty, and accepts explicit overrides such as `music_v2_5` so
/// station rotations can be re-tuned on newer models without a release.
pub(super) fn resolve_elevenlabs_music_model(
    override_value: Option<&str>,
) -> Result<String, String> {
    let Some(raw) = override_value else {
        return Ok(DEFAULT_ELEVENLABS_MUSIC_MODEL.to_string());
    };
    if raw.bytes().any(|b| b.is_ascii_control()) {
        return Err(format!(
            "ELEVENLABS_MUSIC_MODEL must not contain control characters, got {raw:?}"
        ));
    }
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(DEFAULT_ELEVENLABS_MUSIC_MODEL.to_string());
    }
    if trimmed.len() <= 64
        && trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
    {
        Ok(trimmed.to_string())
    } else {
        Err(format!(
            "ELEVENLABS_MUSIC_MODEL must be a valid model id (for example music_v2 or music_v2_5), got {trimmed:?}"
        ))
    }
}

/// Fetch one track of a station's playlist from `endpoint_url`. True on success.
fn fetch_track_from_url(
    endpoint_url: &str,
    station: &numinous_core::Station,
    track: usize,
    seconds: u64,
    key: &str,
    model_id: &str,
    dir: &Path,
) -> bool {
    println!(
        "Tuning {} ({}): brief {:03}, {seconds} seconds, model {model_id}...",
        station.id,
        station.name,
        track + 1
    );
    let body = serde_json::json!({
        "prompt": numinous_core::brief_for(station, track),
        "music_length_ms": seconds * 1000,
        // Keep model_id explicit (the API default is deprecated music_v1).
        // Defaults to verified music_v2; set ELEVENLABS_MUSIC_MODEL (for
        // example music_v2_5) to re-tune on a newer model. force_instrumental
        // guarantees instrumental output. (seed is rejected alongside prompt.)
        "model_id": model_id,
        "force_instrumental": true,
    });
    let response = send_music_request(
        endpoint_url,
        key,
        &body.to_string(),
        std::time::Duration::from_secs(600),
    );
    let response = match response {
        Ok(r) => r,
        Err(error) => match *error {
            MusicRequestError::HttpStatus(response) => {
                let code = response.status();
                let detail = bounded_response_detail(response.into_body().into_reader());
                eprintln!("The station is off the air (HTTP {code}): {detail}");
                return false;
            }
            MusicRequestError::Request(e) => {
                eprintln!("Could not reach the tower: {e}");
                return false;
            }
        },
    };
    let Some(max_pcm_bytes) = max_track_bytes(seconds) else {
        eprintln!("The requested track duration is too large.");
        return false;
    };
    let pcm = match read_bounded(response.into_body().into_reader(), max_pcm_bytes) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => {
            eprintln!("The tower sent more audio than the requested duration permits.");
            return false;
        }
        Err(e) => {
            eprintln!("The signal broke up: {e}");
            return false;
        }
    };
    // Raw 16-bit little-endian PCM at 44.1k, stereo interleaved (verified
    // against the live API): cache it as a stereo WAV, width intact.
    if let Err(message) = validate_pcm_body(&pcm) {
        eprintln!("{message} ({} bytes). Try again.", pcm.len());
        return false;
    }
    match cache_station_pcm(dir, station.id, &pcm) {
        Ok(path) => {
            println!(
                "  ON AIR: {} ({:.0}s, stereo)",
                terminal_safe_path(&path),
                pcm.len() as f64 / 4.0 / 44_100.0
            );
            true
        }
        Err(e) => {
            eprintln!(
                "could not cache the track: {}",
                terminal_safe(&e.to_string())
            );
            false
        }
    }
}

/// Encode complete interleaved stereo samples in private before publication.
pub(super) fn cache_station_pcm(
    dir: &Path,
    station_id: &str,
    pcm: &[u8],
) -> std::io::Result<PathBuf> {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: 44_100,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    numinous_core::persistence::radio_tracks::publish(dir, station_id, |file| {
        let mut writer = hound::WavWriter::new(std::io::BufWriter::new(file), spec)
            .map_err(std::io::Error::other)?;
        for &[lo, hi] in pcm.as_chunks::<2>().0 {
            writer
                .write_sample(i16::from_le_bytes([lo, hi]))
                .map_err(std::io::Error::other)?;
        }
        writer.finalize().map_err(std::io::Error::other)
    })
}

#[derive(Debug)]
pub(super) enum MusicRequestError {
    HttpStatus(ureq::http::Response<ureq::Body>),
    Request(ureq::Error),
}

pub(super) fn send_music_request(
    url: &str,
    key: &str,
    body: &str,
    timeout: std::time::Duration,
) -> Result<ureq::http::Response<ureq::Body>, Box<MusicRequestError>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .http_status_as_error(false)
        .timeout_global(Some(timeout))
        .build()
        .into();
    let response = agent
        .post(url)
        .header("xi-api-key", key)
        .content_type("application/json")
        .send(body)
        .map_err(|error| Box::new(MusicRequestError::Request(error)))?;
    if response.status().is_success() {
        Ok(response)
    } else {
        Err(Box::new(MusicRequestError::HttpStatus(response)))
    }
}

pub(super) fn bounded_response_detail(reader: impl std::io::Read) -> String {
    read_bounded(reader, 8 * 1024)
        .ok()
        .flatten()
        .map(|bytes| {
            let text = String::from_utf8_lossy(&bytes);
            terminal_safe(&text)
        })
        .unwrap_or_else(|| "response detail unavailable or oversized".to_string())
}

pub(super) fn max_track_bytes(seconds: u64) -> Option<usize> {
    seconds
        .checked_add(2)?
        .checked_mul(44_100 * 2 * 2)?
        .try_into()
        .ok()
}

pub(super) fn validate_pcm_body(pcm: &[u8]) -> Result<(), &'static str> {
    if !pcm.len().is_multiple_of(4) {
        return Err("The tower sent an incomplete 16-bit stereo frame");
    }
    if pcm.len() < 8_820 * 2 {
        return Err("The tower sent almost nothing");
    }
    Ok(())
}

/// Compose the seeded chiptune and write it to a WAV file.
pub(super) fn tune_wav(seed: u64, bars: usize, path: &Path) -> Result<String, String> {
    let pattern = numinous_core::compose(seed, bars);
    let sample_rate = 44_100u32;
    write_wav(path, &pattern.render(sample_rate), sample_rate, 1)?;
    Ok(format!(
        "wrote {} ({:.1}s, seed {seed}): the chip speaks\n",
        terminal_safe_path(path),
        pattern.seconds()
    ))
}

/// Turn `source` into a melody over `[xmin, xmax]` and write it as a WAV.
#[cfg(test)]
pub(super) fn sing_wav(
    source: &str,
    xmin: f64,
    xmax: f64,
    notes: usize,
    a: f64,
    path: &Path,
) -> Result<String, String> {
    sing_to_path(
        source,
        xmin,
        xmax,
        notes,
        a,
        numinous_core::StudioScale::Continuous,
        &[],
        None,
        path,
    )
}

/// Turn `source` into a melody and write WAV (.wav), MIDI (.mid/.midi), or MusicXML (.musicxml/.xml).
#[expect(
    clippy::too_many_arguments,
    reason = "a melody export is source, window, count, knob, scale, sliders, reading, and path"
)]
pub(super) fn sing_to_path(
    source: &str,
    xmin: f64,
    xmax: f64,
    notes: usize,
    a: f64,
    scale: numinous_core::StudioScale,
    sliders: &[numinous_core::StudioSlider],
    reading: Option<numinous_core::FieldReading>,
    path: &Path,
) -> Result<String, String> {
    let (wav_spec, midi_spec) =
        overlay_or_graph_melody(source, xmin, xmax, notes, a, scale, sliders, reading)?;
    let ext = match path.extension() {
        None => "wav".to_string(),
        Some(raw) => match raw.to_str() {
            Some(valid) => valid.to_ascii_lowercase(),
            None => {
                return Err(format!(
                    "sing writes .wav, .mid, or .musicxml; non-UTF-8 extension on {}\n",
                    terminal_safe_path(path)
                ));
            }
        },
    };
    let spec = match ext.as_str() {
        "wav" => {
            write_wav(path, &wav_spec.render(44_100), 44_100, 1)?;
            wav_spec
        }
        "mid" | "midi" => {
            std::fs::write(path, midi_spec.midi()).map_err(|error| {
                format!("could not create {}: {error}", terminal_safe_path(path))
            })?;
            midi_spec
        }
        "musicxml" | "xml" => {
            std::fs::write(path, midi_spec.musicxml(Some(source))).map_err(|error| {
                format!("could not create {}: {error}", terminal_safe_path(path))
            })?;
            midi_spec
        }
        other => {
            return Err(format!(
                "sing writes .wav, .mid, or .musicxml, not .{}\n",
                terminal_safe(other)
            ));
        }
    };
    Ok(format!(
        "wrote {} ({:.1}s, {} notes) from y = {} on the {} scale\n",
        terminal_safe_path(path),
        spec.duration,
        spec.notes.len(),
        terminal_safe(source),
        scale.name()
    ))
}

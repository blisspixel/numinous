//! Naming and atomic publication of locally generated radio tracks.

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};

use super::{
    PendingTempFile, allocate_temp_file, expected_temp_name, lock_local_state,
    open_regular_file_nofollow, private_file_options,
};

/// Maximum accepted radio audio file size in bytes (64 MiB).
pub const MAX_RADIO_WAV_BYTES: u64 = 64 * 1024 * 1024;
/// Maximum accepted radio source sample count (`MAX_RADIO_WAV_BYTES / 2`).
pub const MAX_RADIO_SOURCE_SAMPLES: usize = MAX_RADIO_WAV_BYTES as usize / 2;
/// Maximum accepted radio track duration in seconds (8 minutes).
pub const MAX_RADIO_TRACK_SECONDS: usize = 60 * 8;
/// Maximum decoded stereo `f32` buffer size in bytes (128 MiB).
pub const MAX_RADIO_DECODED_STEREO_BYTES: usize = 128 * 1024 * 1024;
/// Maximum accepted radio sample rate in Hz (384 kHz).
pub const MAX_RADIO_SAMPLE_RATE: u32 = 384_000;
const MAX_WAV_CHUNKS: usize = 64;

/// Metadata and SHA-256 provenance digest of a bounded, playable 16-bit PCM WAV.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedRadioWav {
    /// Sample rate in Hz (`1..=384_000`).
    pub sample_rate: u32,
    /// Channel count (`1` mono or `2` stereo).
    pub channels: u16,
    /// Total sample frames (`>= 2`, within `MAX_RADIO_TRACK_SECONDS`).
    pub frames: usize,
    /// Validated file length in bytes (`<= MAX_RADIO_WAV_BYTES`).
    pub bytes: u64,
    /// Lowercase hex SHA-256 digest of the validated WAV bytes.
    pub sha256: String,
}

impl ValidatedRadioWav {
    /// Exact track duration in seconds (`frames / sample_rate`).
    #[must_use]
    pub fn duration_seconds(&self) -> f64 {
        self.frames as f64 / f64::from(self.sample_rate)
    }
}

/// Validate raw bytes as a bounded, playable 16-bit integer PCM WAV file
/// matching the App radio cache playback limits.
///
/// # Errors
///
/// Fails with [`io::ErrorKind::InvalidData`] when the bytes exceed size,
/// sample-rate, channel, bit-depth, or duration bounds, or carry a malformed
/// or truncated RIFF/WAVE container.
pub fn validate_wav_bytes(bytes: &[u8]) -> io::Result<ValidatedRadioWav> {
    let invalid = |msg: &str| io::Error::new(io::ErrorKind::InvalidData, msg);
    let len = bytes.len();
    if len < 44 || (len as u64) > MAX_RADIO_WAV_BYTES {
        return Err(invalid(
            "WAV file must be non-empty and at most 64 MiB (16-bit PCM)",
        ));
    }
    if &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(invalid("file does not have a RIFF/WAVE header"));
    }

    let mut offset = 12usize;
    let mut chunks = 0usize;
    let mut fmt: Option<(u16, u32, u16)> = None;
    let mut data_bytes: Option<usize> = None;

    while offset + 8 <= len {
        chunks += 1;
        if chunks > MAX_WAV_CHUNKS {
            return Err(invalid("WAV container exceeds bounded chunk count"));
        }
        let id = &bytes[offset..offset + 4];
        let size = u32::from_le_bytes([
            bytes[offset + 4],
            bytes[offset + 5],
            bytes[offset + 6],
            bytes[offset + 7],
        ]) as usize;
        let payload_start = offset + 8;
        let Some(payload_end) = payload_start.checked_add(size) else {
            return Err(invalid("WAV chunk size overflows bounds"));
        };
        if payload_end > len {
            return Err(invalid("WAV chunk extends past end of file"));
        }
        if id == b"fmt " {
            if size < 16 {
                return Err(invalid("WAV fmt chunk is truncated"));
            }
            let audio_format = u16::from_le_bytes([bytes[payload_start], bytes[payload_start + 1]]);
            let channels = u16::from_le_bytes([bytes[payload_start + 2], bytes[payload_start + 3]]);
            let sample_rate = u32::from_le_bytes([
                bytes[payload_start + 4],
                bytes[payload_start + 5],
                bytes[payload_start + 6],
                bytes[payload_start + 7],
            ]);
            let block_align =
                u16::from_le_bytes([bytes[payload_start + 12], bytes[payload_start + 13]]);
            let bits_per_sample =
                u16::from_le_bytes([bytes[payload_start + 14], bytes[payload_start + 15]]);
            if audio_format != 1 || bits_per_sample != 16 {
                return Err(invalid("only 16-bit integer PCM WAV files are supported"));
            }
            if !(1..=2).contains(&channels) {
                return Err(invalid(
                    "only mono (1) or stereo (2) WAV files are supported",
                ));
            }
            if sample_rate == 0 || sample_rate > MAX_RADIO_SAMPLE_RATE {
                return Err(invalid("WAV sample rate must be between 1 and 384000 Hz"));
            }
            if block_align != channels * 2 {
                return Err(invalid("WAV block alignment does not match 16-bit PCM"));
            }
            fmt = Some((channels, sample_rate, block_align));
        } else if id == b"data" {
            data_bytes = Some(size);
            if fmt.is_some() {
                break;
            }
        }
        // RIFF chunks are word-aligned (padded by 1 byte when odd-sized).
        let padded = size
            .checked_add(size & 1)
            .ok_or_else(|| invalid("WAV chunk alignment overflows bounds"))?;
        offset = payload_start
            .checked_add(padded)
            .ok_or_else(|| invalid("WAV chunk offset overflows bounds"))?;
    }

    let (channels, sample_rate, block_align) =
        fmt.ok_or_else(|| invalid("WAV file is missing a fmt chunk"))?;
    let data_len = data_bytes.ok_or_else(|| invalid("WAV file is missing a data chunk"))?;
    if data_len == 0 || !data_len.is_multiple_of(usize::from(block_align)) {
        return Err(invalid(
            "WAV data chunk must hold whole 16-bit PCM sample frames",
        ));
    }
    let frames = data_len / usize::from(block_align);
    if frames < 2 {
        return Err(invalid("WAV track must contain at least 2 sample frames"));
    }
    let samples = frames
        .checked_mul(usize::from(channels))
        .ok_or_else(|| invalid("WAV sample count overflows bounds"))?;
    let max_frames = usize::try_from(
        u64::from(sample_rate)
            .checked_mul(MAX_RADIO_TRACK_SECONDS as u64)
            .ok_or_else(|| invalid("WAV duration limit overflows bounds"))?,
    )
    .map_err(|_| invalid("WAV duration limit exceeds platform bounds"))?;
    let stereo_bytes = frames
        .checked_mul(2)
        .and_then(|v| v.checked_mul(std::mem::size_of::<f32>()))
        .ok_or_else(|| invalid("WAV decoded stereo buffer size overflows bounds"))?;
    if frames > max_frames
        || samples > MAX_RADIO_SOURCE_SAMPLES
        || stereo_bytes > MAX_RADIO_DECODED_STEREO_BYTES
    {
        return Err(invalid(
            "WAV track exceeds playback limits (at most 480 seconds and 128 MiB decoded stereo)",
        ));
    }

    let sha256 = crate::sha256::hex(&crate::sha256::digest(bytes));
    Ok(ValidatedRadioWav {
        sample_rate,
        channels,
        frames,
        bytes: len as u64,
        sha256,
    })
}

/// Validate a local WAV file without following symlinks and publish it
/// atomically into `dir` for `station_id`.
///
/// The source file is read once up to [`MAX_RADIO_WAV_BYTES`], validated in
/// memory so there is no validation-to-publish race, and published under the
/// same local-state lock used by [`publish`].
///
/// # Errors
///
/// Fails on an unknown station, symlink or non-regular source file, oversized
/// or malformed WAV input, or a filesystem publication error.
pub fn import_wav(
    dir: &Path,
    station_id: &str,
    source_wav: &Path,
) -> io::Result<(PathBuf, ValidatedRadioWav)> {
    let station = station_by_id(station_id)?;
    let file = open_regular_file_nofollow(source_wav)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > MAX_RADIO_WAV_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "source WAV must be a non-empty regular file of at most 64 MiB",
        ));
    }
    let mut bytes = Vec::with_capacity(usize::try_from(metadata.len()).unwrap_or(0));
    file.take(MAX_RADIO_WAV_BYTES.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if (bytes.len() as u64) > MAX_RADIO_WAV_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "source WAV exceeds the 64 MiB playback ceiling",
        ));
    }
    let validated = validate_wav_bytes(&bytes)?;
    let published = publish(dir, station.id, |dest| dest.write_all(&bytes))?;
    Ok((published, validated))
}

const STAGE: &str = "numinous-recording";

pub(super) fn is_stage(name: &OsStr) -> bool {
    expected_temp_name(Path::new(STAGE), name).as_deref() == Some(name)
}

fn track_name(station: &crate::Station, number: usize) -> String {
    format!("{}-{number:03}.wav", station.id)
}

/// Recognize only the exact spelling produced for a positive station number.
pub(super) fn generated_track(name: &OsStr) -> Option<(&'static crate::Station, usize)> {
    let name = name.to_str()?;
    let (id, digits) = name.strip_suffix(".wav")?.rsplit_once('-')?;
    let station = crate::station(id)?;
    let number = digits.parse::<usize>().ok()?;
    (number > 0 && name == track_name(station, number)).then_some((station, number))
}

fn station_by_id(id: &str) -> io::Result<&'static crate::Station> {
    crate::station(id).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "unknown station"))
}

/// Next number for choosing a station's brief. A concurrent publication may
/// change the number before the recording is ready.
///
/// # Errors
///
/// Fails on an unknown station, an unreadable directory, or exhausted numbers.
pub fn next_number(dir: &Path, id: &str) -> io::Result<usize> {
    let station = station_by_id(id)?;
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(1),
        Err(error) => return Err(error),
    };
    let mut highest = 0;
    for entry in entries {
        if let Some((found, number)) = generated_track(&entry?.file_name())
            && found.id == station.id
        {
            highest = highest.max(number);
        }
    }
    highest
        .checked_add(1)
        .ok_or_else(|| io::Error::other("station track numbers exhausted"))
}

/// Finish a recording privately and publish it at a new numbered path under
/// the same cache lock used for erasure. A crash can leave an ordinary managed
/// cache sidecar; no partially encoded file enters the playlist. Success
/// means the completed recording is visible at the returned path. Unix
/// directory synchronization is best effort, as for the other player stores.
///
/// # Errors
///
/// Fails if the recording cannot be written or published. An occupied
/// destination is preserved. A completed stage is retained on publication errors.
pub fn publish(
    dir: &Path,
    id: &str,
    write_recording: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<PathBuf> {
    let station = station_by_id(id)?;
    let _lock = lock_local_state(dir)?;
    fs::create_dir_all(dir)?;
    let mut number = next_number(dir, station.id)?;
    let (temp, mut file) = allocate_temp_file(&dir.join(STAGE))?;
    let mut pending = PendingTempFile::new(temp.clone());
    write_recording(&mut file)?;
    file.sync_all()?;
    drop(file);
    loop {
        let path = dir.join(track_name(station, number));
        let published = match fs::hard_link(&temp, &path) {
            Err(error) if error.kind() != io::ErrorKind::AlreadyExists => {
                copy_wav_exclusively(&temp, &path)
            }
            result => result,
        };
        match published {
            Ok(()) => {
                #[cfg(unix)]
                if let Ok(parent) = File::open(dir) {
                    let _ = parent.sync_all();
                }
                return Ok(path);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && number < usize::MAX => {
                number += 1;
            }
            Err(error) => {
                pending.disarm();
                return Err(io::Error::new(
                    error.kind(),
                    format!(
                        "could not finish {} ({error}). The complete recording remains at {}",
                        path.display(),
                        temp.display()
                    ),
                ));
            }
        }
    }
}

/// Filesystems such as FAT do not support hard links. Create the destination
/// exclusively and make its RIFF signature visible only after every payload
/// byte is durable. A power loss may leave an unplayable numbered file. Its
/// complete private stage survives until successful publication or erasure.
fn copy_wav_exclusively(temp: &Path, path: &Path) -> io::Result<()> {
    let mut source = File::open(temp)?;
    let mut magic = [0; 4];
    source.read_exact(&mut magic)?;
    if &magic != b"RIFF" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "recording lacks a RIFF header",
        ));
    }
    let mut target = private_file_options().create_new(true).open(path)?;
    copy_wav_payload(&mut source, &mut target)
}

fn copy_wav_payload(source: &mut impl Read, target: &mut File) -> io::Result<()> {
    target.write_all(&[0; 4])?;
    io::copy(source, target)?;
    target.sync_all()?;
    target.rewind()?;
    target.write_all(b"RIFF")?;
    target.sync_all()
}

#[cfg(test)]
// Stereo PCM, one sample frame, including a valid RIFF length and data chunk.
pub(super) const SAMPLE_WAV: &[u8; 48] = b"RIFF\x28\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0\x44\xac\0\0\x10\xb1\x02\0\x04\0\x10\0data\x04\0\0\0\x01\0\x02\0";

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn exclusive_copy_publishes_the_wav_signature_last_and_preserves_occupied_paths() {
        let root = std::env::temp_dir().join(format!("numinous-radio-copy-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let temp = root.join("prepared");
        let dest = root.join("trance-001.wav");
        let wav = SAMPLE_WAV;
        fs::write(&temp, wav).unwrap();
        fs::write(&dest, b"prior recording").unwrap();
        assert_eq!(
            copy_wav_exclusively(&temp, &dest).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read(&dest).unwrap(), b"prior recording");
        fs::remove_file(&dest).unwrap();
        copy_wav_exclusively(&temp, &dest).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), wav);

        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("read interrupted"))
            }
        }
        let partial = root.join("trance-002.wav");
        let mut file = File::create(&partial).unwrap();
        let mut interrupted = Cursor::new(&wav[4..24]).chain(Broken);
        assert!(copy_wav_payload(&mut interrupted, &mut file).is_err());
        drop(file);
        let partial_bytes = fs::read(partial).unwrap();
        assert_eq!(&partial_bytes[..4], &[0; 4]);
        assert_eq!(&partial_bytes[4..], &wav[4..24]);
        assert_eq!(fs::read(&temp).unwrap(), wav);
        fs::write(&temp, b"oops").unwrap();
        assert_eq!(
            copy_wav_exclusively(&temp, &root.join("other"))
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        assert!(!root.join("other").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn validate_and_import_wav_enforces_bounds_and_publishes_atomically() {
        let root =
            std::env::temp_dir().join(format!("numinous-radio-import-core-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        // Build a deterministic 2-second mono 16-bit PCM WAV via core SoundSpec.
        let spec = crate::SoundSpec::chord(&[220.0, 330.0], 2.0, 0.25);
        let wav = spec.wav(44_100);
        let src = root.join("local-render.wav");
        fs::write(&src, &wav).unwrap();

        let radio_dir = root.join("radio");
        let (published, info) = import_wav(&radio_dir, "chill", &src).expect("import succeeds");
        assert_eq!(published, radio_dir.join("chill-001.wav"));
        assert_eq!(info.sample_rate, 44_100);
        assert_eq!(info.channels, 1);
        assert_eq!(info.frames, 88_200);
        assert_eq!(info.bytes, wav.len() as u64);
        assert_eq!(
            info.sha256,
            crate::sha256::hex(&crate::sha256::digest(&wav))
        );
        assert_eq!(fs::read(&published).unwrap(), wav);

        // Reject malformed, single-frame, oversized-rate, and unknown-station inputs.
        assert!(validate_wav_bytes(b"not a wav").is_err());
        assert!(
            validate_wav_bytes(SAMPLE_WAV).is_err(),
            "1-frame WAV rejected"
        );

        let mut bad_rate = wav.clone();
        bad_rate[24..28].copy_from_slice(&500_000u32.to_le_bytes());
        assert!(validate_wav_bytes(&bad_rate).is_err());

        let mut forged_len = wav[..44].to_vec();
        forged_len[40..44].copy_from_slice(&(10_000_000u32).to_le_bytes());
        assert!(validate_wav_bytes(&forged_len).is_err());

        assert!(import_wav(&radio_dir, "polka", &src).is_err());
        assert!(!radio_dir.join("polka-001.wav").exists());

        let _ = fs::remove_dir_all(root);
    }
}

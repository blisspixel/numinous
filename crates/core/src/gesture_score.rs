//! Deterministic five-second gesture-score performance capsules (`60 FPS`, up to 300 frames).
//!
//! Captures clock-locked [`RoomInput`] events across catalog rooms (including
//! flagship dial rooms `times-tables`, `lorenz`, and `littlewood-ultraflat`)
//! without disk I/O during rendering, enabling frame-exact replay across all
//! faces, WAV audio stem extraction, and attributed mid-performance fork/remix.

use crate::canvas::Canvas;
use crate::raster::Raster;
use crate::registry::room_by_id_with;
use crate::room::RoomInput;
use crate::sha256::{digest as sha256_digest, hex as sha256_hex};
use crate::sound::SoundSpec;

/// Schema identifier for clock-locked gesture scores.
pub const GESTURE_SCORE_SCHEMA: &str = "numinous.gesture-score";

/// Current schema version for clock-locked gesture scores.
pub const GESTURE_SCORE_VERSION: u32 = 1;

/// Playback clock frame rate in frames per second (`60 FPS`).
pub const SCORE_FPS: u16 = 60;

/// Maximum score duration in frames (`5 seconds * 60 FPS = 300 frames`).
pub const MAX_SCORE_FRAMES: u16 = 300;

/// Maximum number of timed input events stored in one gesture score.
pub const MAX_SCORE_EVENTS: usize = 256;

/// Maximum character length for score metadata title or author credit.
pub const MAX_SCORE_META_CHARS: usize = 64;

/// One clock-locked room input scheduled at frame `frame`.
#[derive(Debug, Clone, PartialEq)]
pub struct ScoreEvent {
    /// Zero-based frame offset (`0..total_frames`).
    pub frame: u16,
    /// Validated room input event (`Down`, `Move`, `Up`, `Cancel`, or `Key`).
    pub input: RoomInput,
}

/// Portable, deterministic five-second performance capsule.
#[derive(Debug, Clone, PartialEq)]
pub struct GestureScore {
    /// Schema identifier (`numinous.gesture-score`).
    pub schema: &'static str,
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Canonical target room identifier.
    pub room_id: String,
    /// Deterministic per-visit room variation seed.
    pub variation: u64,
    /// Score length in 60 FPS frames (`1..=300`).
    pub total_frames: u16,
    /// Frame-ordered input events (`<= 256`).
    pub events: Vec<ScoreEvent>,
    /// Optional human/agent performance title (`<= 64` printable ASCII chars).
    pub title: Option<String>,
    /// Optional non-identifying performance attribution (`<= 64` printable ASCII chars).
    pub author: Option<String>,
    /// Canonical digest of the parent score when forked mid-performance.
    pub parent_digest: Option<String>,
    /// Canonical lowercase hex SHA-256 digest of this score capsule.
    pub digest: String,
}

/// Deterministic render of a [`GestureScore`] at one frame index.
#[derive(Debug, Clone, PartialEq)]
pub struct ScoreFrameRender {
    /// Frame index rendered.
    pub frame: u16,
    /// Phase `t` in `[0.0, 1.0)`.
    pub phase: f64,
    /// ASCII representation of the room frame.
    pub ascii: String,
    /// Live status readout if the room produces one.
    pub status: Option<String>,
    /// Number of sound notes in the frame's audio stem.
    pub note_count: usize,
    /// RGBA pixels rendered identically to the App raster surface.
    pub rgba: Vec<u8>,
    /// Canonical lowercase hex SHA-256 digest of the RGBA pixels.
    pub frame_digest: String,
}

fn sanitize_meta(value: Option<String>, label: &str) -> Result<Option<String>, String> {
    match value {
        None => Ok(None),
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > MAX_SCORE_META_CHARS
                || !trimmed
                    .chars()
                    .all(|c| c.is_ascii() && !c.is_ascii_control())
            {
                return Err(format!(
                    "{label} must be printable ASCII of at most {MAX_SCORE_META_CHARS} chars"
                ));
            }
            Ok(Some(trimmed.to_string()))
        }
    }
}

fn serialize_input(input: &RoomInput) -> String {
    match input {
        RoomInput::PointerDown { x, y, t } => format!("D:{x:.6},{y:.6},{t:.6}"),
        RoomInput::PointerMove { x, y, t } => format!("M:{x:.6},{y:.6},{t:.6}"),
        RoomInput::PointerUp { x, y, t } => format!("U:{x:.6},{y:.6},{t:.6}"),
        RoomInput::PointerCancel => "C".to_string(),
        RoomInput::Wheel { delta } => format!("W:{delta:.6}"),
        RoomInput::Key { ch } => format!("K:{}", u32::from(*ch)),
    }
}

fn compute_score_digest(
    room_id: &str,
    variation: u64,
    total_frames: u16,
    events: &[ScoreEvent],
    title: Option<&str>,
    author: Option<&str>,
    parent_digest: Option<&str>,
) -> String {
    let ev_str: Vec<String> = events
        .iter()
        .map(|ev| format!("{}@{}", ev.frame, serialize_input(&ev.input)))
        .collect();
    let payload = format!(
        "{GESTURE_SCORE_SCHEMA}:{GESTURE_SCORE_VERSION}|{room_id}|{variation}|{total_frames}|{}|{}|{}|{}",
        title.unwrap_or(""),
        author.unwrap_or(""),
        parent_digest.unwrap_or(""),
        ev_str.join(";")
    );
    sha256_hex(&sha256_digest(payload.as_bytes()))
}

impl GestureScore {
    /// Construct a validated, clock-locked [`GestureScore`] capsule.
    pub fn new(
        room_id: &str,
        variation: u64,
        total_frames: u16,
        mut events: Vec<ScoreEvent>,
        title: Option<String>,
        author: Option<String>,
        parent_digest: Option<String>,
    ) -> Result<Self, String> {
        let room = room_by_id_with(room_id, variation)
            .ok_or_else(|| format!("unknown room '{}'", crate::echoable_id(room_id)))?;
        let canonical = room.meta().id.to_string();
        if total_frames == 0 || total_frames > MAX_SCORE_FRAMES {
            return Err(format!(
                "total_frames must be in 1..={MAX_SCORE_FRAMES}, got {total_frames}"
            ));
        }
        if events.len() > MAX_SCORE_EVENTS {
            return Err(format!(
                "gesture score accepts at most {MAX_SCORE_EVENTS} events"
            ));
        }
        for ev in &events {
            if ev.frame >= total_frames {
                return Err(format!(
                    "event frame {} must be < total_frames ({total_frames})",
                    ev.frame
                ));
            }
            match ev.input {
                RoomInput::PointerDown { x, y, t }
                | RoomInput::PointerMove { x, y, t }
                | RoomInput::PointerUp { x, y, t } => {
                    if !x.is_finite()
                        || !y.is_finite()
                        || !t.is_finite()
                        || !(0.0..=1.0).contains(&x)
                        || !(0.0..=1.0).contains(&y)
                        || !(0.0..=1.0).contains(&t)
                    {
                        return Err(
                            "pointer event coordinates and phase must be finite in [0, 1]"
                                .to_string(),
                        );
                    }
                }
                RoomInput::Wheel { delta } if !delta.is_finite() => {
                    return Err("wheel delta must be finite".to_string());
                }
                RoomInput::Key { ch } if !ch.is_ascii_graphic() && ch != ' ' => {
                    return Err("key input must be printable ASCII".to_string());
                }
                RoomInput::PointerCancel | RoomInput::Wheel { .. } | RoomInput::Key { .. } => {}
            }
        }
        events.sort_by_key(|ev| ev.frame);
        let title = sanitize_meta(title, "title")?;
        let author = sanitize_meta(author, "author")?;
        if let Some(ref p) = parent_digest
            && (p.len() != 64 || !p.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
        {
            return Err("parent_digest must be a 64-char lowercase hex SHA-256".to_string());
        }
        let digest = compute_score_digest(
            &canonical,
            variation,
            total_frames,
            &events,
            title.as_deref(),
            author.as_deref(),
            parent_digest.as_deref(),
        );
        Ok(Self {
            schema: GESTURE_SCORE_SCHEMA,
            schema_version: GESTURE_SCORE_VERSION,
            room_id: canonical,
            variation,
            total_frames,
            events,
            title,
            author,
            parent_digest,
            digest,
        })
    }

    /// Reconstruct active room inputs and clock phase at `frame`.
    pub fn inputs_at(&self, frame: u16) -> Result<(f64, Vec<RoomInput>), String> {
        if frame >= self.total_frames {
            return Err(format!(
                "frame {frame} out of range for total_frames {}",
                self.total_frames
            ));
        }
        let phase = (f64::from(frame) / f64::from(self.total_frames)).clamp(0.0, 0.999);
        let inputs: Vec<RoomInput> = self
            .events
            .iter()
            .filter(|ev| ev.frame <= frame)
            .map(|ev| ev.input)
            .collect();
        Ok((phase, inputs))
    }

    /// Replay frame `frame` deterministically with zero disk I/O.
    pub fn render_frame(
        &self,
        frame: u16,
        width: usize,
        height: usize,
    ) -> Result<ScoreFrameRender, String> {
        if !(8..=256).contains(&width) || !(6..=128).contains(&height) {
            return Err("render width must be 8..=256 and height 6..=128".to_string());
        }
        let room = room_by_id_with(&self.room_id, self.variation)
            .ok_or_else(|| format!("unknown room '{}'", self.room_id))?;
        let (phase, inputs) = self.inputs_at(frame)?;
        let mut ascii = Canvas::new(width, height);
        let mut raster = Raster::with_accent(width, height, room.meta().accent);
        room.render_input(&mut ascii, phase, &inputs);
        room.render_input(&mut raster, phase, &inputs);
        let status = room.status_input(phase, &inputs);
        let spec = room.sound_input(phase, &inputs);
        let rgba = raster.to_rgba();
        let frame_digest = sha256_hex(&sha256_digest(&rgba));
        Ok(ScoreFrameRender {
            frame,
            phase,
            ascii: ascii.to_text(),
            status,
            note_count: spec.notes.len(),
            rgba,
            frame_digest,
        })
    }

    /// Render the audio stem at clock-locked frame `frame`.
    pub fn sound_stem(&self, frame: u16) -> Result<SoundSpec, String> {
        let room = room_by_id_with(&self.room_id, self.variation)
            .ok_or_else(|| format!("unknown room '{}'", self.room_id))?;
        let (phase, inputs) = self.inputs_at(frame)?;
        Ok(room.sound_input(phase, &inputs))
    }

    /// Fork and remix from `split_frame`, keeping events at `<= split_frame` and
    /// replacing subsequent events while binding `parent_digest = Some(self.digest)`.
    pub fn fork_from_frame(
        &self,
        split_frame: u16,
        new_events: Vec<ScoreEvent>,
        title: Option<String>,
        author: Option<String>,
    ) -> Result<Self, String> {
        if split_frame >= self.total_frames {
            return Err(format!(
                "split_frame {split_frame} must be < total_frames ({})",
                self.total_frames
            ));
        }
        let mut combined: Vec<ScoreEvent> = self
            .events
            .iter()
            .filter(|ev| ev.frame <= split_frame)
            .cloned()
            .collect();
        for ev in new_events {
            if ev.frame <= split_frame {
                return Err(format!(
                    "remixed event at frame {} must occur after split_frame ({split_frame})",
                    ev.frame
                ));
            }
            combined.push(ev);
        }
        Self::new(
            &self.room_id,
            self.variation,
            self.total_frames,
            combined,
            title,
            author,
            Some(self.digest.clone()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replays_deterministically_across_flagships_and_forks_with_lineage() {
        let events = vec![
            ScoreEvent {
                frame: 10,
                input: RoomInput::PointerDown {
                    x: 0.3,
                    y: 0.4,
                    t: 0.1,
                },
            },
            ScoreEvent {
                frame: 60,
                input: RoomInput::PointerMove {
                    x: 0.6,
                    y: 0.7,
                    t: 0.4,
                },
            },
            ScoreEvent {
                frame: 120,
                input: RoomInput::PointerUp {
                    x: 0.6,
                    y: 0.7,
                    t: 0.5,
                },
            },
        ];
        for room_id in ["times-tables", "lorenz", "littlewood-ultraflat"] {
            let score = GestureScore::new(
                room_id,
                0,
                300,
                events.clone(),
                Some("Five second solo".to_string()),
                Some("a visitor".to_string()),
                None,
            )
            .unwrap();
            let f1 = score.render_frame(120, 48, 24).unwrap();
            let f2 = score.render_frame(120, 48, 24).unwrap();
            assert_eq!(f1, f2);
            assert_eq!(f1.frame_digest.len(), 64);

            let forked = score
                .fork_from_frame(
                    60,
                    vec![ScoreEvent {
                        frame: 180,
                        input: RoomInput::PointerMove {
                            x: 0.2,
                            y: 0.8,
                            t: 0.7,
                        },
                    }],
                    Some("Remixed ending".to_string()),
                    None,
                )
                .unwrap();
            assert_eq!(forked.parent_digest.as_deref(), Some(score.digest.as_str()));
            assert_eq!(forked.events.len(), 3);
            assert_ne!(forked.digest, score.digest);
            // Prefix before split matches bit for bit
            assert_eq!(
                score.render_frame(30, 48, 24).unwrap().frame_digest,
                forked.render_frame(30, 48, 24).unwrap().frame_digest
            );
            let stem = forked.sound_stem(180).unwrap();
            assert_eq!(&stem.wav(8_000)[0..4], b"RIFF");
        }
    }

    #[test]
    fn enforces_duration_and_coordinate_bounds() {
        assert!(GestureScore::new("times-tables", 0, 301, vec![], None, None, None).is_err());
        assert!(GestureScore::new("times-tables", 0, 0, vec![], None, None, None).is_err());
        assert!(
            GestureScore::new(
                "times-tables",
                0,
                60,
                vec![ScoreEvent {
                    frame: 60,
                    input: RoomInput::PointerCancel,
                }],
                None,
                None,
                None,
            )
            .is_err()
        );
    }
}

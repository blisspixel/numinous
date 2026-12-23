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

/// Playback pacing mode for timeline cursor comparison (`#552`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimelinePacing {
    /// Original recorded 60 FPS event timing (`1.0x`).
    Original,
    /// Spread recorded gesture transitions evenly across the score duration.
    Even,
    /// Uniform speed scaling factor in `0.25..=4.0` relative to the original clock.
    Tempo(f64),
}

impl TimelinePacing {
    /// Validate pacing parameters and format a canonical pacing label.
    pub fn label(&self) -> Result<String, String> {
        match *self {
            Self::Original => Ok("original".to_string()),
            Self::Even => Ok("even".to_string()),
            Self::Tempo(factor) => {
                if !factor.is_finite() || !(0.25..=4.0).contains(&factor) {
                    return Err("tempo scaling factor must be finite in 0.25..=4.0".to_string());
                }
                Ok(format!("tempo:{factor:.2}x"))
            }
        }
    }
}

/// Salient parameter transition marker along a gesture score timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct SalientChange {
    /// Zero-based marker index (`0..3`).
    pub index: usize,
    /// Source score frame index of the transition.
    pub frame: u16,
    /// Normalized clock phase at `frame`.
    pub phase: f64,
    /// Short marker label (`change 1`..`change 3`).
    pub label: String,
    /// Parameter or input description at the transition.
    pub detail: String,
}

/// Deterministic timeline cursor readout under a chosen [`TimelinePacing`].
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineCursor {
    /// Requested timeline frame index (`0..total_frames`).
    pub frame: u16,
    /// Source frame selected under the requested pacing rule.
    pub mapped_frame: u16,
    /// Normalized clock phase `t` in `[0, 1)`.
    pub phase: f64,
    /// Canonical pacing label (`original`, `even`, or `tempo:<f>x`).
    pub pacing: String,
    /// Number of active gesture events at this cursor position.
    pub active_events: usize,
    /// Room status string evaluated at the cursor if available.
    pub status: Option<String>,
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
        self.render_frame_paced(frame, width, height, TimelinePacing::Original)
            .map(|(rendered, _)| rendered)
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

    /// Deterministic Times Tables three-change fixture (`300 frames` at `60 FPS`).
    #[must_use]
    pub fn times_tables_showcase() -> Self {
        let events = vec![
            ScoreEvent {
                frame: 30,
                input: RoomInput::PointerDown {
                    x: 0.20,
                    y: 0.35,
                    t: 0.10,
                },
            },
            ScoreEvent {
                frame: 135,
                input: RoomInput::PointerMove {
                    x: 0.65,
                    y: 0.25,
                    t: 0.45,
                },
            },
            ScoreEvent {
                frame: 240,
                input: RoomInput::PointerMove {
                    x: 0.85,
                    y: 0.72,
                    t: 0.80,
                },
            },
        ];
        Self::new(
            "times-tables",
            0,
            MAX_SCORE_FRAMES,
            events,
            Some("Times Tables Three-Change Solo".to_string()),
            Some("showcase".to_string()),
            None,
        )
        .expect("static times-tables showcase fixture must satisfy GestureScore invariants")
    }

    /// Select up to three salient parameter change markers across the score.
    #[must_use]
    pub fn salient_changes(&self) -> Vec<SalientChange> {
        let n = self.events.len();
        if n == 0 {
            return Vec::new();
        }
        let chosen: Vec<usize> = if n <= 3 {
            (0..n).collect()
        } else {
            vec![0, n / 2, n - 1]
        };
        chosen
            .into_iter()
            .enumerate()
            .map(|(idx, ev_idx)| {
                let ev = &self.events[ev_idx];
                let phase = (f64::from(ev.frame) / f64::from(self.total_frames)).clamp(0.0, 0.999);
                let detail = match ev.input {
                    RoomInput::PointerDown { x, y, t } => {
                        format!("down ({x:.2}, {y:.2}) @ t={t:.2}")
                    }
                    RoomInput::PointerMove { x, y, t } => {
                        format!("move ({x:.2}, {y:.2}) @ t={t:.2}")
                    }
                    RoomInput::PointerUp { x, y, t } => {
                        format!("up ({x:.2}, {y:.2}) @ t={t:.2}")
                    }
                    RoomInput::PointerCancel => "cancel".to_string(),
                    RoomInput::Wheel { delta } => format!("wheel {delta:+.2}"),
                    RoomInput::Key { ch } => format!("key '{ch}'"),
                };
                SalientChange {
                    index: idx,
                    frame: ev.frame,
                    phase,
                    label: format!("change {}", idx + 1),
                    detail,
                }
            })
            .collect()
    }

    /// Compute the source frame, phase, and active event inputs under `pacing`.
    pub fn paced_inputs_at(
        &self,
        frame: u16,
        pacing: TimelinePacing,
    ) -> Result<(u16, f64, Vec<RoomInput>, String), String> {
        if frame >= self.total_frames {
            return Err(format!(
                "frame {frame} out of range for total_frames {}",
                self.total_frames
            ));
        }
        let pacing_label = pacing.label()?;
        let max_frame = self.total_frames - 1;
        match pacing {
            TimelinePacing::Original => {
                let (phase, inputs) = self.inputs_at(frame)?;
                Ok((frame, phase, inputs, pacing_label))
            }
            TimelinePacing::Tempo(factor) => {
                let scaled = (f64::from(frame) * factor)
                    .round()
                    .clamp(0.0, f64::from(max_frame)) as u16;
                let (phase, inputs) = self.inputs_at(scaled)?;
                Ok((scaled, phase, inputs, pacing_label))
            }
            TimelinePacing::Even => {
                let n = self.events.len();
                if n == 0 || usize::from(self.total_frames) <= n + 1 {
                    let (phase, inputs) = self.inputs_at(frame)?;
                    return Ok((frame, phase, inputs, pacing_label));
                }
                let total = usize::from(self.total_frames);
                let even_slots: Vec<usize> = (0..n).map(|i| ((i + 1) * total) / (n + 1)).collect();
                let active_count = even_slots
                    .iter()
                    .filter(|&&slot| slot <= usize::from(frame))
                    .count();
                let inputs: Vec<RoomInput> = self.events[..active_count]
                    .iter()
                    .map(|ev| ev.input)
                    .collect();

                // Piece-wise linear map from evenly spaced trigger slots back to original frames.
                let mut anchors_even = Vec::with_capacity(n + 2);
                let mut anchors_orig = Vec::with_capacity(n + 2);
                anchors_even.push(0_usize);
                anchors_orig.push(0_usize);
                for (idx, &slot) in even_slots.iter().enumerate() {
                    anchors_even.push(slot);
                    anchors_orig.push(usize::from(self.events[idx].frame));
                }
                anchors_even.push(usize::from(max_frame));
                anchors_orig.push(usize::from(max_frame));

                let f_us = usize::from(frame);
                let mut mapped = f_us;
                for w in 0..anchors_even.len() - 1 {
                    let e0 = anchors_even[w];
                    let e1 = anchors_even[w + 1];
                    if f_us >= e0 && f_us <= e1 {
                        let o0 = anchors_orig[w];
                        let o1 = anchors_orig[w + 1];
                        let span = e1.saturating_sub(e0).max(1);
                        let delta = o1.saturating_sub(o0);
                        mapped = o0 + ((f_us - e0) * delta) / span;
                        break;
                    }
                }
                let mapped_u16 = (mapped.min(usize::from(max_frame))) as u16;
                let phase =
                    (f64::from(mapped_u16) / f64::from(self.total_frames)).clamp(0.0, 0.999);
                Ok((mapped_u16, phase, inputs, pacing_label))
            }
        }
    }

    /// Evaluate exact room values and active transition count at cursor `frame`.
    pub fn cursor_readout(
        &self,
        frame: u16,
        pacing: TimelinePacing,
    ) -> Result<TimelineCursor, String> {
        let (mapped_frame, phase, inputs, pacing_label) = self.paced_inputs_at(frame, pacing)?;
        let room = room_by_id_with(&self.room_id, self.variation)
            .ok_or_else(|| format!("unknown room '{}'", self.room_id))?;
        let status = room.status_input(phase, &inputs);
        Ok(TimelineCursor {
            frame,
            mapped_frame,
            phase,
            pacing: pacing_label,
            active_events: inputs.len(),
            status,
        })
    }

    /// Deterministically render a frame using paced cursor mapping (`#552`).
    pub fn render_frame_paced(
        &self,
        frame: u16,
        width: usize,
        height: usize,
        pacing: TimelinePacing,
    ) -> Result<(ScoreFrameRender, TimelineCursor), String> {
        if !(8..=256).contains(&width) || !(6..=128).contains(&height) {
            return Err("render width must be 8..=256 and height 6..=128".to_string());
        }
        let (mapped_frame, phase, inputs, pacing_label) = self.paced_inputs_at(frame, pacing)?;
        let room = room_by_id_with(&self.room_id, self.variation)
            .ok_or_else(|| format!("unknown room '{}'", self.room_id))?;
        let mut ascii = Canvas::new(width, height);
        let mut raster = Raster::with_accent(width, height, room.meta().accent);
        room.render_input(&mut ascii, phase, &inputs);
        room.render_input(&mut raster, phase, &inputs);
        let status = room.status_input(phase, &inputs);
        let spec = room.sound_input(phase, &inputs);
        let rgba = raster.to_rgba();
        let frame_digest = sha256_hex(&sha256_digest(&rgba));
        let cursor = TimelineCursor {
            frame,
            mapped_frame,
            phase,
            pacing: pacing_label,
            active_events: inputs.len(),
            status: status.clone(),
        };
        Ok((
            ScoreFrameRender {
                frame,
                phase,
                ascii: ascii.to_text(),
                status,
                note_count: spec.notes.len(),
                rgba,
                frame_digest,
            },
            cursor,
        ))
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
        assert!(TimelinePacing::Tempo(0.1).label().is_err());
        assert!(TimelinePacing::Tempo(f64::NAN).label().is_err());
    }

    #[test]
    fn times_tables_showcase_exposes_three_salient_changes_and_pacing_modes() {
        let showcase = GestureScore::times_tables_showcase();
        assert_eq!(showcase.room_id, "times-tables");
        assert_eq!(showcase.total_frames, 300);

        let changes = showcase.salient_changes();
        assert_eq!(changes.len(), 3);
        assert_eq!(changes[0].frame, 30);
        assert_eq!(changes[1].frame, 135);
        assert_eq!(changes[2].frame, 240);

        // At frame 45: Original has 1 active event (frame 30), Even waits until frame 75 (0 active),
        // and Tempo(2.0x) maps to frame 90.
        let orig = showcase
            .cursor_readout(45, TimelinePacing::Original)
            .unwrap();
        let even = showcase.cursor_readout(45, TimelinePacing::Even).unwrap();
        let fast = showcase
            .cursor_readout(45, TimelinePacing::Tempo(2.0))
            .unwrap();
        assert_eq!(orig.mapped_frame, 45);
        assert_eq!(orig.active_events, 1);
        assert_eq!(even.active_events, 0);
        assert_ne!(even.mapped_frame, orig.mapped_frame);
        assert_eq!(fast.mapped_frame, 90);
        assert_ne!(orig.phase, even.phase);
        assert_ne!(orig.phase, fast.phase);

        // Forking from frame 135 yields a distinct draft preserving the parent digest and prefix.
        let forked = showcase
            .fork_from_frame(
                135,
                vec![ScoreEvent {
                    frame: 210,
                    input: RoomInput::PointerUp {
                        x: 0.4,
                        y: 0.6,
                        t: 0.7,
                    },
                }],
                Some("Forked middle".to_string()),
                None,
            )
            .unwrap();
        assert_eq!(
            forked.parent_digest.as_deref(),
            Some(showcase.digest.as_str())
        );
        assert_ne!(forked.digest, showcase.digest);
        assert_eq!(
            showcase.render_frame(60, 48, 24).unwrap().frame_digest,
            forked.render_frame(60, 48, 24).unwrap().frame_digest
        );
    }
}

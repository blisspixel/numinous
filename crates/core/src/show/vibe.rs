//! Vibe: radio and chill direction.
//!
//! Vibe is Watch with the music in front (`docs/DESIGN.md`, "Vibe: radio and
//! chill"). A radio station plays through its tracks while the core director
//! chooses flash-certified rooms matched to the active track's tempo and key,
//! transitions only on phrase or track boundaries, holds stills under reduced
//! motion (changing only on track boundaries), and accumulates nothing over
//! long sessions.

use super::director::{DirectorCue, tempos_follow};
use super::features::{RoomFeatures, feature_table, fifths_distance};
use super::profiles::director_profile;
use crate::{
    FRONT_HALL, KNOWN_OVER_FLASH_AREA, KNOWN_OVER_FLASH_BUDGET, Motion, SplitMix64,
    is_engineered_aha_room, radio,
};

/// Maximum effective playback time scale permitted during Vibe mode.
///
/// Holding Vibe inside `1.5x` keeps beat-paced rooms smooth and well inside
/// the certified photosensitivity envelope while still answering the mix's
/// energy.
pub const VIBE_MAX_TIME_SCALE: f64 = 1.5;

/// Seconds the track title card remains visible after a track change before
/// fading completely away to preserve screensaver manners.
pub const VIBE_TITLE_FADE_SECONDS: f64 = 4.0;

/// Number of four-beat bars between phrase-aligned room changes in full motion.
const PHRASE_BARS: f64 = 8.0;
/// Beats per bar for phrase-seam timing.
const BEATS_PER_BAR: f64 = 4.0;
/// Minimum phrase duration in seconds so fast tracks still let rooms breathe.
const MIN_PHRASE_SECONDS: f64 = 12.0;
/// Maximum phrase duration in seconds so slow ambient tracks still evolve.
const MAX_PHRASE_SECONDS: f64 = 30.0;
/// Cues a room must wait before returning in a Vibe session.
const RECENCY: usize = 60;
/// Top finalists sampled by the deterministic draw.
const FINALISTS: usize = 3;
/// Integer weights for the top three finalists.
const FINALIST_ODDS: [u64; FINALISTS] = [5, 3, 2];
/// Weight of matching the active radio track's tempo.
const TRACK_TEMPO_WEIGHT: i64 = 18;
/// Weight of matching the active radio track's key on the circle of fifths.
const TRACK_KEY_WEIGHT: i64 = 14;
/// Weight of hue contrast against the room currently on stage.
const HUE_WEIGHT: i64 = 10;
/// Weight of ink density contrast against the room currently on stage.
const DENSITY_WEIGHT: i64 = 6;
/// Weight of matching the station's energy level.
const STATION_ENERGY_WEIGHT: i64 = 10;
/// Weight of Front Hall rooms in the weighted rotation.
const FRONT_HALL_WEIGHT: i64 = 12;
/// Penalty for repeating the wing from two cues back.
const RECENT_WING_PENALTY: i64 = 20;
/// Hue step at which contrast saturates, in degrees.
const HUE_SATURATION_DEGREES: u16 = 120;
/// Neutral score out of 100 when one side of a comparison is unknown.
const UNKNOWN_TERM: i64 = 50;

/// Musical profile derived from one radio station track card.
#[derive(Debug, Clone, PartialEq)]
pub struct VibeTrackProfile {
    /// Stable dial identifier (`trance`, `chill`, `arcade`).
    pub station_id: &'static str,
    /// Station display name (`NUMINA FM`, `THE ATTRACTOR`, `EIGHT BIT SUNRISE`).
    pub station_name: &'static str,
    /// Zero-based track index in the station playlist.
    pub track_index: usize,
    /// Parsed or station-default tempo in beats per minute.
    pub tempo_bpm: u32,
    /// Parsed musical key root pitch class from C (0) to B (11), if stated.
    pub pitch_class: Option<u8>,
    /// Target energy level (`1..=5`) for this station.
    pub energy_target: u32,
    /// Phrase-seam interval in seconds (eight four-beat bars, clamped).
    pub phrase_seconds: f64,
    /// Brief non-intrusive display title shown on track change and then faded.
    pub title: String,
}

/// Derive a [`VibeTrackProfile`] directly from [`radio::STATIONS`] and its
/// rotation deck so Vibe never drifts from the station definitions.
#[must_use]
pub fn vibe_track_profile(station_id: &str, track_index: usize) -> Option<VibeTrackProfile> {
    let station = radio::station(station_id)?;
    let card = station.deck[track_index % station.deck.len()];
    let default_bpm = match station.id {
        "trance" => 132,
        "chill" => 76,
        _ => 116,
    };
    let tempo_bpm = parse_bpm(card).unwrap_or(default_bpm);
    let pitch_class = parse_pitch_class(card);
    let energy_target = match station.id {
        "trance" => 4,
        "chill" => 2,
        _ => 3,
    };
    let raw_phrase = PHRASE_BARS * BEATS_PER_BAR * 60.0 / f64::from(tempo_bpm.max(40));
    let phrase_seconds = raw_phrase.clamp(MIN_PHRASE_SECONDS, MAX_PHRASE_SECONDS);
    let title = format!("{} - TRACK {}", station.name, track_index.saturating_add(1));
    Some(VibeTrackProfile {
        station_id: station.id,
        station_name: station.name,
        track_index,
        tempo_bpm,
        pitch_class,
        energy_target,
        phrase_seconds,
        title,
    })
}

/// Whether a catalog room is certified to join a Vibe station.
///
/// Vibe excludes near-static rooms as well as any room listed on either
/// [`KNOWN_OVER_FLASH_BUDGET`] or [`KNOWN_OVER_FLASH_AREA`], so every Vibe room
/// stays within both whole-frame and regional photosensitivity budgets.
#[must_use]
pub fn vibe_room_eligible(room_id: &str) -> bool {
    if KNOWN_OVER_FLASH_BUDGET
        .iter()
        .any(|&(id, _, _)| id == room_id)
    {
        return false;
    }
    if KNOWN_OVER_FLASH_AREA
        .iter()
        .any(|&(id, _, _, _)| id == room_id)
    {
        return false;
    }
    feature_table()
        .iter()
        .find(|room| room.room_id == room_id)
        .is_some_and(|room| !room.is_near_static())
}

/// Effective Vibe phase rate multiplier from live visualizer energy, bounded by
/// [`VIBE_MAX_TIME_SCALE`] and the room's certified flash ceiling.
#[must_use]
pub fn vibe_time_scale(room_id: &str, visualizer_scale: f64) -> f64 {
    let pump = if visualizer_scale.is_finite() && visualizer_scale > 0.0 {
        visualizer_scale.clamp(0.65, VIBE_MAX_TIME_SCALE)
    } else {
        1.0
    };
    crate::presented_time_scale(1.0, pump, room_id).min(VIBE_MAX_TIME_SCALE)
}

/// Action emitted by [`VibeSeamClock`] on a frame tick or track boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VibeSeamAction {
    /// Keep the current room on stage.
    Hold,
    /// Crossfade to a newly chosen room on a musical phrase seam.
    ChangeOnPhrase,
    /// Crossfade to a newly chosen room on a track boundary.
    ChangeOnTrack,
}

/// Pure seam and title-fade clock for a Vibe session.
///
/// Full motion changes rooms on phrase boundaries and track changes. Reduced
/// motion holds stills completely motionless and changes only on track
/// boundaries.
#[derive(Debug, Clone, PartialEq)]
pub struct VibeSeamClock {
    phrase_elapsed: f64,
    phrase_seconds: f64,
    title_remaining: f64,
    track_changes: u64,
    phrase_changes: u64,
}

fn sanitize_phrase_seconds(seconds: f64) -> f64 {
    if seconds.is_finite() {
        seconds.clamp(1.0, MAX_PHRASE_SECONDS)
    } else {
        MIN_PHRASE_SECONDS
    }
}

impl VibeSeamClock {
    /// Start a fresh clock aligned to `track`, showing the track title briefly.
    #[must_use]
    pub fn new(track: &VibeTrackProfile) -> Self {
        Self {
            phrase_elapsed: 0.0,
            phrase_seconds: sanitize_phrase_seconds(track.phrase_seconds),
            title_remaining: VIBE_TITLE_FADE_SECONDS,
            track_changes: 0,
            phrase_changes: 0,
        }
    }

    /// Notify the clock that the station moved to a new track.
    ///
    /// Resets the phrase counter, refreshes the brief track title card, and
    /// returns [`VibeSeamAction::ChangeOnTrack`] in both full and reduced
    /// motion.
    pub fn on_track_change(&mut self, track: &VibeTrackProfile) -> VibeSeamAction {
        self.phrase_elapsed = 0.0;
        self.phrase_seconds = sanitize_phrase_seconds(track.phrase_seconds);
        self.title_remaining = VIBE_TITLE_FADE_SECONDS;
        self.track_changes = self.track_changes.saturating_add(1);
        VibeSeamAction::ChangeOnTrack
    }

    /// Advance the clock by `dt` presentation seconds under `motion`.
    ///
    /// Non-finite or non-positive steps are ignored. Under reduced motion this
    /// fades the track title and never triggers a mid-track phrase switch.
    pub fn tick(&mut self, dt: f64, motion: Motion) -> VibeSeamAction {
        if !dt.is_finite() || dt <= 0.0 {
            return VibeSeamAction::Hold;
        }
        self.title_remaining = (self.title_remaining - dt).max(0.0);
        if !motion.animates() {
            return VibeSeamAction::Hold;
        }
        let next = self.phrase_elapsed + dt;
        if !next.is_finite() {
            self.phrase_elapsed = 0.0;
            self.phrase_changes = self.phrase_changes.saturating_add(1);
            return VibeSeamAction::ChangeOnPhrase;
        }
        self.phrase_elapsed = next;
        if self.phrase_elapsed >= self.phrase_seconds {
            self.phrase_elapsed %= self.phrase_seconds;
            self.phrase_changes = self.phrase_changes.saturating_add(1);
            return VibeSeamAction::ChangeOnPhrase;
        }
        VibeSeamAction::Hold
    }

    /// Normalized progress `[0, 1)` through the current phrase.
    #[must_use]
    pub fn phrase_progress(&self) -> f64 {
        (self.phrase_elapsed / self.phrase_seconds).clamp(0.0, 1.0)
    }

    /// Opacity `[0, 1]` for the brief track title card. Zero once faded.
    #[must_use]
    pub fn title_alpha(&self) -> f32 {
        if self.title_remaining <= 0.0 {
            return 0.0;
        }
        // Hold full legibility for the first half of the card, then fade out.
        let fade_window = VIBE_TITLE_FADE_SECONDS * 0.5;
        if self.title_remaining >= fade_window {
            1.0
        } else {
            (self.title_remaining / fade_window).clamp(0.0, 1.0) as f32
        }
    }

    /// Whether the brief track title card should currently be drawn.
    #[must_use]
    pub fn title_visible(&self) -> bool {
        self.title_remaining > 0.0
    }

    /// Total phrase-seam changes triggered so far.
    #[must_use]
    pub const fn phrase_changes(&self) -> u64 {
        self.phrase_changes
    }

    /// Total track-seam changes triggered so far.
    #[must_use]
    pub const fn track_changes(&self) -> u64 {
        self.track_changes
    }
}

/// Music-led room director for Vibe mode.
///
/// Selects flash-certified rooms matched to the active radio track's tempo and
/// key while maintaining color, density, and wing variety over unbounded
/// sessions with constant memory.
#[derive(Debug, Clone)]
pub struct VibeDirector {
    seed: u64,
    generator: SplitMix64,
    track: VibeTrackProfile,
    history: Vec<usize>,
    position: usize,
}

impl VibeDirector {
    /// Start a Vibe director for `station_id` at `track_index` with `seed`.
    #[must_use]
    pub fn new(station_id: &str, track_index: usize, seed: u64) -> Option<Self> {
        let track = vibe_track_profile(station_id, track_index)?;
        Some(Self {
            seed,
            generator: SplitMix64::new(seed ^ 0x5649_4245_u64),
            track,
            history: Vec::with_capacity(RECENCY),
            position: 0,
        })
    }

    /// The musical profile of the track currently leading room selection.
    #[must_use]
    pub fn current_track(&self) -> &VibeTrackProfile {
        &self.track
    }

    /// Switch the active station and track profile used for subsequent cues.
    pub fn set_track(&mut self, station_id: &str, track_index: usize) -> Option<VibeTrackProfile> {
        let profile = vibe_track_profile(station_id, track_index)?;
        self.track = profile.clone();
        Some(profile)
    }

    /// Choose the next flash-certified room cue for the active track.
    ///
    /// Bounded history guarantees constant memory across hours of continuous
    /// playback.
    pub fn next_cue(&mut self) -> DirectorCue {
        let table = feature_table();
        let on_stage = self.history.last().and_then(|&index| table.get(index));
        let two_back_wing = self
            .history
            .len()
            .checked_sub(2)
            .and_then(|index| table.get(self.history[index]))
            .map(|features| features.wing);
        let eligible_count = table
            .iter()
            .filter(|room| vibe_room_eligible(room.room_id))
            .count();
        let recency = RECENCY.min(eligible_count / 2);
        let recent = &self.history[self.history.len().saturating_sub(recency)..];

        let mut ranked: Vec<(i64, &RoomFeatures)> = table
            .iter()
            .filter(|room| {
                vibe_room_eligible(room.room_id)
                    && on_stage.is_none_or(|stage| room.wing != stage.wing)
                    && !recent.contains(&room.catalog_index)
            })
            .map(|room| {
                (
                    score_vibe_room(&self.track, on_stage, room, two_back_wing),
                    room,
                )
            })
            .collect();

        if ranked.is_empty() {
            ranked = table
                .iter()
                .filter(|room| vibe_room_eligible(room.room_id))
                .map(|room| {
                    (
                        score_vibe_room(&self.track, on_stage, room, two_back_wing),
                        room,
                    )
                })
                .collect();
        }

        ranked.sort_by(|(left, a), (right, b)| {
            right.cmp(left).then(a.catalog_index.cmp(&b.catalog_index))
        });
        ranked.truncate(FINALISTS);
        let odds = &FINALIST_ODDS[..ranked.len()];
        let mut draw = self.generator.below(odds.iter().sum());
        let mut chosen = ranked[0].1;
        for ((_, room), &weight) in ranked.iter().zip(odds) {
            if draw < weight {
                chosen = *room;
                break;
            }
            draw -= weight;
        }
        let staged = is_engineered_aha_room(chosen.room_id);
        let variation = if self.seed == 0 || staged {
            0
        } else {
            self.generator.next_u64()
        };
        if self.history.len() >= RECENCY {
            self.history.remove(0);
        }
        self.history.push(chosen.catalog_index);
        let position = self.position;
        self.position += 1;
        DirectorCue::from_parts(
            position,
            director_profile(chosen.room_id).expect("catalog room has a director profile"),
            chosen.catalog_index,
            variation,
        )
    }

    /// Number of recent room indices retained in the bounded recency ring.
    #[must_use]
    pub fn retained_history_len(&self) -> usize {
        self.history.len()
    }
}

fn score_vibe_room(
    track: &VibeTrackProfile,
    on_stage: Option<&RoomFeatures>,
    next: &RoomFeatures,
    two_back_wing: Option<&str>,
) -> i64 {
    let track_tempo = match next.tempo {
        Some(room_bpm) if tempos_follow(track.tempo_bpm, room_bpm) => 100,
        Some(room_bpm) if tempos_follow(track.tempo_bpm / 2, room_bpm) => 80,
        Some(room_bpm) if tempos_follow(track.tempo_bpm, room_bpm * 2) => 80,
        Some(room_bpm) => {
            let diff = track.tempo_bpm.abs_diff(room_bpm).min(60);
            i64::from(60 - diff)
        }
        None => UNKNOWN_TERM,
    };
    let track_key = match (track.pitch_class, next.pitch_class) {
        (Some(a), Some(b)) => match fifths_distance(a, b) {
            0 => 100,
            1 => 85,
            2 => 55,
            _ => 10,
        },
        _ => UNKNOWN_TERM,
    };
    let energy = 100 - i64::from(next.energy().abs_diff(track.energy_target)) * 25;
    let hue = match (on_stage.and_then(|stage| stage.hue), next.hue) {
        (Some(a), Some(b)) => {
            let step = a.abs_diff(b).min(360 - a.abs_diff(b));
            i64::from(step.min(HUE_SATURATION_DEGREES)) * 100 / i64::from(HUE_SATURATION_DEGREES)
        }
        _ => UNKNOWN_TERM,
    };
    let density = match on_stage {
        Some(stage) => i64::from(stage.ink_level().abs_diff(next.ink_level())) * 25,
        None => UNKNOWN_TERM,
    };
    let front = if FRONT_HALL.contains(next.room_id) {
        100
    } else {
        15
    };
    let repeat = if two_back_wing == Some(next.wing) {
        100
    } else {
        0
    };
    TRACK_TEMPO_WEIGHT * track_tempo
        + TRACK_KEY_WEIGHT * track_key
        + STATION_ENERGY_WEIGHT * energy
        + HUE_WEIGHT * hue
        + DENSITY_WEIGHT * density
        + FRONT_HALL_WEIGHT * front
        - RECENT_WING_PENALTY * repeat
}

/// Extract an integer BPM preceding `" BPM"` in a station deck card.
fn parse_bpm(card: &str) -> Option<u32> {
    let idx = card.find(" BPM")?;
    let prefix = card[..idx].trim_end();
    let digits = prefix.rsplit([' ', ',']).next()?;
    digits.parse::<u32>().ok().filter(|&bpm| bpm >= 40)
}

/// Extract a pitch class (`0..=11` for C..=B) from a station deck card key name.
fn parse_pitch_class(card: &str) -> Option<u8> {
    const KEYS: [(&str, u8); 24] = [
        ("C sharp ", 1),
        ("D flat ", 1),
        ("D sharp ", 3),
        ("E flat ", 3),
        ("F sharp ", 6),
        ("G flat ", 6),
        ("G sharp ", 8),
        ("A flat ", 8),
        ("A sharp ", 10),
        ("B flat ", 10),
        ("C major", 0),
        ("C minor", 0),
        ("D major", 2),
        ("D minor", 2),
        ("E major", 4),
        ("E minor", 4),
        ("F major", 5),
        ("F minor", 5),
        ("G major", 7),
        ("G minor", 7),
        ("A major", 9),
        ("A minor", 9),
        ("B major", 11),
        ("B minor", 11),
    ];
    for (needle, class) in KEYS {
        if card.contains(needle) {
            return Some(class);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::photosensitivity::{
        MAX_FLASHES_PER_SECOND, frame_luminance, frame_red_state, peak_flashes_per_second,
        peak_red_flashes_per_second, regional::RegionalFlashCapture,
    };
    use crate::{APP_FRAMES_PER_SECOND, ROOM_CATALOG, Raster, room_by_id_with};

    #[test]
    fn every_station_track_yields_a_bounded_musical_profile() {
        for station in &radio::STATIONS {
            for track in 0..station.deck.len() {
                let profile = vibe_track_profile(station.id, track).expect("known station");
                assert_eq!(profile.station_id, station.id);
                assert_eq!(profile.station_name, station.name);
                assert!((60..=180).contains(&profile.tempo_bpm), "{profile:?}");
                assert!(
                    (MIN_PHRASE_SECONDS..=MAX_PHRASE_SECONDS).contains(&profile.phrase_seconds),
                    "{profile:?}"
                );
                assert!(!profile.title.is_empty());
            }
        }
        assert!(vibe_track_profile("unknown", 0).is_none());
        // Spot-check parsed BPM and key from the live station cards.
        let trance0 = vibe_track_profile("trance", 0).unwrap();
        assert_eq!(trance0.tempo_bpm, 138);
        assert_eq!(trance0.pitch_class, Some(9)); // A minor
        let trance1 = vibe_track_profile("trance", 1).unwrap();
        assert_eq!(trance1.tempo_bpm, 128);
        assert_eq!(trance1.pitch_class, Some(6)); // F sharp minor
        let chill2 = vibe_track_profile("chill", 2).unwrap();
        assert_eq!(chill2.pitch_class, Some(1)); // D flat major
    }

    #[test]
    fn vibe_director_excludes_every_over_budget_and_regional_overage_room() {
        let eligible = ROOM_CATALOG
            .iter()
            .filter(|meta| vibe_room_eligible(meta.id))
            .count();
        assert!(
            eligible >= 150,
            "vibe rotation should remain rich after flash filtering, got {eligible}"
        );
        for station in &radio::STATIONS {
            let mut director = VibeDirector::new(station.id, 0, 2026_1207).unwrap();
            for step in 0..240 {
                if step % 20 == 0 {
                    director.set_track(station.id, step / 20);
                }
                let cue = director.next_cue();
                assert!(
                    vibe_room_eligible(cue.room_id()),
                    "{} chose ineligible room {}",
                    station.id,
                    cue.room_id()
                );
                assert!(
                    !KNOWN_OVER_FLASH_BUDGET
                        .iter()
                        .any(|&(id, _, _)| id == cue.room_id()),
                    "{} must not enter vibe",
                    cue.room_id()
                );
                assert!(
                    !KNOWN_OVER_FLASH_AREA
                        .iter()
                        .any(|&(id, _, _, _)| id == cue.room_id()),
                    "{} must not enter vibe",
                    cue.room_id()
                );
            }
        }
    }

    #[test]
    fn vibe_long_session_is_deterministic_and_bounded_in_memory() {
        let mut a = VibeDirector::new("chill", 0, 42).unwrap();
        let mut b = VibeDirector::new("chill", 0, 42).unwrap();
        for step in 0..2_000 {
            if step % 25 == 0 {
                let station = radio::STATIONS[(step / 25) % radio::STATIONS.len()].id;
                a.set_track(station, step / 25);
                b.set_track(station, step / 25);
            }
            let cue_a = a.next_cue();
            let cue_b = b.next_cue();
            assert_eq!(cue_a, cue_b);
            assert!(a.retained_history_len() <= RECENCY);
        }
    }

    #[test]
    fn vibe_seam_clock_aligns_full_motion_to_phrases_and_reduced_motion_to_tracks() {
        let track = vibe_track_profile("trance", 1).unwrap(); // 128 BPM -> 15.0s phrase
        assert!((track.phrase_seconds - 15.0).abs() < 1e-6);

        let mut full = VibeSeamClock::new(&track);
        assert!(full.title_visible());
        assert_eq!(full.title_alpha(), 1.0);
        // Never changes mid-phrase.
        for _ in 0..14 {
            assert_eq!(full.tick(1.0, Motion::Full), VibeSeamAction::Hold);
        }
        assert!(!full.title_visible());
        assert_eq!(full.title_alpha(), 0.0);
        // Fires exactly on the phrase seam.
        assert_eq!(full.tick(1.0, Motion::Full), VibeSeamAction::ChangeOnPhrase);
        assert_eq!(full.phrase_changes(), 1);

        // Reduced motion holds stills across many phrases and changes only on track seam.
        let mut reduced = VibeSeamClock::new(&track);
        for _ in 0..60 {
            assert_eq!(reduced.tick(1.0, Motion::Reduced), VibeSeamAction::Hold);
        }
        assert_eq!(reduced.phrase_changes(), 0);
        assert!(!reduced.title_visible());

        let next_track = vibe_track_profile("chill", 0).unwrap();
        assert_eq!(
            reduced.on_track_change(&next_track),
            VibeSeamAction::ChangeOnTrack
        );
        assert_eq!(reduced.track_changes(), 1);
        assert!(reduced.title_visible());
    }

    #[test]
    fn vibe_sequence_with_dark_stage_dissolves_stays_inside_flash_envelope() {
        // Measure an actual multi-room Vibe sequence across all three stations
        // including dark-stage dissolves on phrase/track seams at 60 FPS.
        let width = 120usize;
        let height = 70usize;
        let fps = APP_FRAMES_PER_SECOND;
        let mut director = VibeDirector::new("chill", 0, 7).unwrap();
        let cues = [
            director.next_cue(),
            {
                director.set_track("trance", 0);
                director.next_cue()
            },
            {
                director.set_track("arcade", 1);
                director.next_cue()
            },
        ];
        let mut luminance = Vec::new();
        let mut red = Vec::new();
        let mut regional = RegionalFlashCapture::new(width, height).expect("capture");

        let mut previous_rgba: Option<Vec<u8>> = None;
        for cue in cues {
            let room = room_by_id_with(cue.room_id(), cue.variation()).expect("room");
            let scale = vibe_time_scale(cue.room_id(), VIBE_MAX_TIME_SCALE);
            // 1.5 seconds per room (90 frames at 60 FPS) with a 0.2s leave + 0.35s arrive dissolve.
            let frames = 90usize;
            for frame in 0..frames {
                let progress = frame as f64 / frames as f64;
                let phase = cue.window().phase_at((progress * scale).min(1.0));
                let mut raster = Raster::with_accent(width, height, room.meta().accent);
                room.render(&mut raster, phase);
                let mut rgba = raster.to_rgba();
                if let Some(prev) = previous_rgba.as_ref() {
                    if frame < 12 {
                        // Leaving half dims previous frame toward dark stage.
                        let level = 1.0 - crate::fmath::powi(frame as f64 / 12.0, 2);
                        rgba = dim_toward_stage(prev, level);
                    } else if frame < 33 {
                        // Arriving half rises from dark stage.
                        let q = (frame - 12) as f64 / 21.0;
                        let level = 1.0 - crate::fmath::powi(1.0 - q, 2);
                        rgba = dim_toward_stage(&rgba, level);
                    }
                }
                luminance.push(frame_luminance(&rgba));
                red.push(frame_red_state(&rgba));
                assert!(regional.push(&rgba));
                if frame + 1 == frames {
                    previous_rgba = Some(rgba);
                }
            }
        }

        let wf_gen = peak_flashes_per_second(&luminance, fps);
        let wf_red = peak_red_flashes_per_second(&red, fps);
        let reg = regional.at_step(1, fps as usize).expect("regional");
        assert!(
            wf_gen <= MAX_FLASHES_PER_SECOND,
            "vibe sequence whole-frame general flash rate {wf_gen} exceeded budget"
        );
        assert!(
            wf_red <= MAX_FLASHES_PER_SECOND,
            "vibe sequence whole-frame red flash rate {wf_red} exceeded budget"
        );
        assert!(
            (reg.general.rate as f64) <= MAX_FLASHES_PER_SECOND,
            "vibe sequence regional general flash rate {} exceeded budget",
            reg.general.rate
        );
        assert!(
            (reg.red.rate as f64) <= MAX_FLASHES_PER_SECOND,
            "vibe sequence regional red flash rate {} exceeded budget",
            reg.red.rate
        );
    }

    fn dim_toward_stage(rgba: &[u8], level: f64) -> Vec<u8> {
        let stage = crate::palette::STAGE;
        let mut out = rgba.to_vec();
        for px in out.as_chunks_mut::<4>().0 {
            for c in 0..3 {
                let s = f64::from(stage[c]);
                let v = f64::from(px[c]);
                px[c] = if v > s {
                    (s + (v - s) * level).round().clamp(0.0, 255.0) as u8
                } else {
                    px[c]
                };
            }
        }
        out
    }
}

//! The App's Vibe mode: radio and chill.
//!
//! Vibe is Watch with the music in front (`docs/DESIGN.md`, "Vibe: radio and
//! chill"). The radio station plays on its live broadcast clock while the core
//! [`VibeDirector`] chooses flash-certified rooms matched to the track's tempo
//! and key. Rooms change on phrase or track seams through the dark-stage
//! dissolve, screensaver manners hide reveals/prompts/scores/Journey, reduced
//! motion holds stills changing only on track boundaries, any touch hands the
//! current room into Play without stopping the music, and Esc returns to the
//! Cabinet.

use std::sync::Arc;
use std::time::{Instant, SystemTime};

use numinous_core::{
    DirectorCue, VibeDirector, VibeSeamAction, VibeSeamClock, room_by_id_with, vibe_time_scale,
};
use winit::keyboard::{Key, NamedKey};

use super::App;
use crate::{controls, gamepad};

/// Default station index when Vibe starts with no station tuned (`chill` / THE ATTRACTOR).
const DEFAULT_VIBE_STATION: usize = 1;

/// Live state for an active Vibe session.
pub(super) struct VibePlay {
    pub(super) director: VibeDirector,
    pub(super) clock: VibeSeamClock,
    pub(super) cue: DirectorCue,
    pub(super) station_index: usize,
    pub(super) track_index: usize,
    pub(super) track_title: String,
    /// Normalized progress `[0, 1]` through the current cue's [`PhaseWindow`].
    pub(super) window_progress: f64,
}

impl VibePlay {
    /// Visible track title while the brief track-change card is still fading,
    /// or `None` once faded so screensaver manners stay completely clean.
    pub(super) fn visible_track_title(&self) -> Option<&str> {
        self.clock
            .title_visible()
            .then_some(self.track_title.as_str())
    }

    /// Opacity `[0, 1]` of the brief track-change title card.
    pub(super) fn title_alpha(&self) -> f32 {
        self.clock.title_alpha()
    }
}

impl App {
    /// Close the Cabinet and enter Vibe mode with a station on the air.
    pub(super) fn start_vibe(&mut self) {
        self.close_menu();
        self.release_overture();
        self.stop_listen();
        self.the_show = false;
        self.show_journey = false;
        self.show_info = false;
        self.paused = false;
        self.room_wager = None;
        self.clear_pointer_state();
        if !self.save_warning_showing() {
            self.banner = None;
        }

        // Keep an already-tuned station; otherwise tune THE ATTRACTOR (chill).
        let station_index = self.radio.unwrap_or_else(|| {
            let idx = DEFAULT_VIBE_STATION.min(numinous_core::STATIONS.len().saturating_sub(1));
            self.radio = Some(idx);
            self.tune_in();
            // Vibe shows its own brief fading track title; suppress the dial banner.
            if !self.save_warning_showing() {
                self.banner = None;
            }
            idx
        });

        // Prefer the live output mix so the music paces the room when audio is live.
        if matches!(
            self.visualizer_source,
            numinous_audio::VisualizerSource::RoomBed | numinous_audio::VisualizerSource::Silent
        ) {
            self.visualizer_source = numinous_audio::VisualizerSource::OutputMix;
        }

        let station = &numinous_core::STATIONS[station_index];
        let track_index = self.radio_index;
        let seed = vibe_session_seed(station_index, track_index);
        let mut director = VibeDirector::new(station.id, track_index, seed)
            .expect("STATIONS entries are valid vibe stations");
        let track = director.current_track().clone();
        let clock = VibeSeamClock::new(&track);
        let cue = director.next_cue();

        self.vibe = Some(VibePlay {
            director,
            clock,
            cue,
            station_index,
            track_index,
            track_title: track.title,
            window_progress: 0.0,
        });
        self.apply_vibe_cue(cue, false);
    }

    /// Leave Vibe mode without recording a visit (e.g. when entering another mode).
    pub(super) fn stop_vibe(&mut self) {
        self.vibe = None;
    }

    /// Hand the current Vibe room straight into Play without stopping the music.
    pub(super) fn take_over_from_vibe(&mut self) -> bool {
        if self.vibe.take().is_none() {
            return false;
        }
        // Now the player intentionally owns this room: record their Play visit
        // while keeping the room picture, phase, and radio stream intact.
        self.visit_current();
        self.sync_room_parameter_voice();
        true
    }

    /// Whether Vibe currently owns the foreground room (not covered by a modal or menu).
    pub(super) fn vibe_active(&self) -> bool {
        self.vibe.is_some() && !self.modal_mode_active() && !(self.show_help && self.menu.is_open())
    }

    /// Name of the active Vibe station, for the window title.
    pub(super) fn vibe_station_name(&self) -> Option<&'static str> {
        let play = self.vibe.as_ref()?;
        numinous_core::STATIONS
            .get(play.station_index)
            .map(|station| station.name)
    }

    /// Brief fading track title for the HUD when Vibe is active.
    pub(super) fn vibe_hud_title(&self) -> Option<(&str, f32)> {
        let play = self.vibe.as_ref()?;
        let title = play.visible_track_title()?;
        Some((title, play.title_alpha()))
    }

    /// Advance Vibe by `elapsed` ambient seconds and `presentation_elapsed`
    /// presentation seconds.
    pub(super) fn advance_vibe(&mut self, elapsed: f64, presentation_elapsed: f64) {
        if !self.vibe_active() || self.paused {
            return;
        }

        // Advance the live radio broadcast clock when the current track finishes.
        if self
            .radio_until
            .is_some_and(|deadline| Instant::now() >= deadline)
            && !self.radio_paths.is_empty()
        {
            self.radio_index = (self.radio_index + 1) % self.radio_paths.len();
            let _ = self.radio_play_or_advance(0.0);
        }

        let current_station = self.radio.unwrap_or(DEFAULT_VIBE_STATION);
        let current_track = self.radio_index;

        let track_changed = self.vibe.as_ref().is_some_and(|play| {
            play.station_index != current_station || play.track_index != current_track
        });

        let mut next_cue: Option<DirectorCue> = None;
        if track_changed {
            let station_id = numinous_core::STATIONS[current_station].id;
            if let Some(play) = self.vibe.as_mut() {
                play.station_index = current_station;
                play.track_index = current_track;
                if let Some(profile) = play.director.set_track(station_id, current_track) {
                    let _ = play.clock.on_track_change(&profile);
                    play.track_title = profile.title;
                }
                let cue = play.director.next_cue();
                play.cue = cue;
                play.window_progress = 0.0;
                next_cue = Some(cue);
            }
        } else {
            let motion = self.motion;
            let action = self.vibe.as_mut().map_or(VibeSeamAction::Hold, |play| {
                play.clock.tick(presentation_elapsed, motion)
            });
            if action == VibeSeamAction::ChangeOnPhrase
                && let Some(play) = self.vibe.as_mut()
            {
                let cue = play.director.next_cue();
                play.cue = cue;
                play.window_progress = 0.0;
                next_cue = Some(cue);
            }
        }

        if let Some(cue) = next_cue {
            self.apply_vibe_cue(cue, true);
            return;
        }

        // Advance phase gently within the cue window, paced by live mix energy
        // and strictly bounded inside Vibe's certified flash envelope.
        if self.motion.animates() {
            let dt = if elapsed.is_finite() && elapsed > 0.0 {
                elapsed
            } else {
                0.0
            };
            let room_id = self.rooms[self.current].meta().id;
            let scale = vibe_time_scale(room_id, self.visualizer_scale);
            if let Some(play) = self.vibe.as_mut() {
                let phrase = play.director.current_track().phrase_seconds.max(1.0);
                // Traverse the cue's phase window smoothly across the phrase,
                // modulated gently by mix energy without exceeding the cap.
                play.window_progress =
                    (play.window_progress + (dt / phrase) * scale).clamp(0.0, 1.0);
                self.t = play.cue.window().phase_at(play.window_progress);
            }
        } else if let Some(play) = self.vibe.as_ref() {
            // Reduced motion holds the room's certified still frame.
            self.t = play.cue.still();
        }
        self.frame += 1;
        if self.banner.as_mut().is_some_and(|banner| !banner.tick()) {
            self.banner = None;
        }
    }

    /// Install a Vibe cue on stage through the dark-stage dissolve without
    /// recording a Journey visit or restarting the radio.
    fn apply_vibe_cue(&mut self, cue: DirectorCue, dissolve: bool) {
        let index = cue.catalog_index();
        if index >= self.rooms.len() {
            return;
        }
        if let Some(room) = room_by_id_with(cue.room_id(), cue.variation()) {
            self.rooms[index] = room;
        }
        self.current = index;
        self.reset_room_runtime();
        self.room_card = 0;
        self.t = if self.motion.animates() {
            cue.window().phase_at(0.0)
        } else {
            cue.still()
        };
        // Radio owns Bus::Music; only refresh room bed if radio has no tracks.
        if self.audio_program != crate::audio_state::Program::Radio {
            self.tune = Arc::new(Vec::new());
            self.update_room_change_audio();
        }
        if dissolve {
            self.dissolve.begin(self.motion);
        }
    }

    /// Handle a keyboard press while Vibe is active.
    ///
    /// - `Esc` opens the Cabinet without stopping the music.
    /// - `R` cycles the station and `N` skips to the next track inside Vibe,
    ///   triggering a track-seam room change.
    /// - `M`, `-`, `=` keep mute and volume available inside Vibe.
    /// - Modifier/lock/function keys stay passive so Alt+Tab or Shift combos do
    ///   not accidentally eject Vibe.
    /// - Any play key hands the current room immediately into Play (returning
    ///   `false` so the caller can also act on the press, or consuming pure
    ///   hand-over keys cleanly).
    pub(super) fn vibe_key(&mut self, key: &Key) -> bool {
        if self.vibe.is_none() {
            return false;
        }
        let normalized = controls::normalized_command_key(key);
        match normalized {
            Key::Named(NamedKey::Escape) => {
                self.open_home_menu();
                true
            }
            Key::Named(
                NamedKey::Shift
                | NamedKey::Control
                | NamedKey::Alt
                | NamedKey::Super
                | NamedKey::Meta
                | NamedKey::CapsLock
                | NamedKey::NumLock
                | NamedKey::ScrollLock
                | NamedKey::PrintScreen
                | NamedKey::F1
                | NamedKey::F2
                | NamedKey::F3
                | NamedKey::F4
                | NamedKey::F5
                | NamedKey::F6
                | NamedKey::F7
                | NamedKey::F8
                | NamedKey::F9
                | NamedKey::F10
                | NamedKey::F11
                | NamedKey::F12,
            ) => false,
            Key::Character(ref c) if matches!(c.as_str(), "r" | "y") => {
                self.cycle_radio_in_vibe();
                true
            }
            Key::Character(ref c) if c.as_str() == "n" => {
                self.skip_track_in_vibe();
                true
            }
            Key::Character(ref c) if matches!(c.as_str(), "m" | "-" | "=" | "+" | "f") => false,
            _ => {
                // Any touch welcomes the hand into Play without stopping music.
                self.take_over_from_vibe();
                false
            }
        }
    }

    /// Handle a gamepad command while Vibe is active.
    pub(super) fn vibe_gamepad(&mut self, command: gamepad::Command) -> bool {
        if !self.vibe_active() || self.study.is_some() || self.console.is_open() {
            return false;
        }
        match command {
            gamepad::Command::Menu | gamepad::Command::Back => {
                self.open_home_menu();
                true
            }
            gamepad::Command::CycleRadio => {
                self.cycle_radio_in_vibe();
                true
            }
            gamepad::Command::Right | gamepad::Command::Faster => {
                self.skip_track_in_vibe();
                true
            }
            gamepad::Command::PrimaryDown
            | gamepad::Command::NextRoom
            | gamepad::Command::PreviousRoom
            | gamepad::Command::Inspect => {
                self.take_over_from_vibe();
                false
            }
            _ => false,
        }
    }

    fn cycle_radio_in_vibe(&mut self) {
        let stations = numinous_core::STATIONS.len();
        let next = self.radio.map_or(0, |i| (i + 1) % stations);
        self.radio = Some(next);
        self.tune_in();
        if !self.save_warning_showing() {
            self.banner = None;
        }
        self.sync_vibe_to_current_track();
    }

    fn skip_track_in_vibe(&mut self) {
        self.skip_radio_track();
        if !self.save_warning_showing() {
            self.banner = None;
        }
        self.sync_vibe_to_current_track();
    }

    /// Force an immediate track-seam change to match the current radio station
    /// and track index (used on manual station/track switch and in tests).
    pub(super) fn sync_vibe_to_current_track(&mut self) {
        let station_index = self.radio.unwrap_or(DEFAULT_VIBE_STATION);
        let track_index = self.radio_index;
        let station_id = numinous_core::STATIONS[station_index].id;
        let next_cue = if let Some(play) = self.vibe.as_mut() {
            play.station_index = station_index;
            play.track_index = track_index;
            if let Some(profile) = play.director.set_track(station_id, track_index) {
                let _ = play.clock.on_track_change(&profile);
                play.track_title = profile.title;
            }
            let cue = play.director.next_cue();
            play.cue = cue;
            play.window_progress = 0.0;
            Some(cue)
        } else {
            None
        };
        if let Some(cue) = next_cue {
            self.apply_vibe_cue(cue, true);
        }
    }

    /// Build a deterministic track profile for the current Vibe session.
    #[cfg(test)]
    pub(super) fn vibe_track_profile(&self) -> Option<numinous_core::VibeTrackProfile> {
        let play = self.vibe.as_ref()?;
        let station = numinous_core::STATIONS.get(play.station_index)?;
        numinous_core::vibe_track_profile(station.id, play.track_index)
    }
}

/// Draw Vibe's brief fading track title strip near the bottom edge.
///
/// Screensaver manners: nothing else is drawn over the room. Once `alpha`
/// reaches zero, this is a no-op.
pub(super) fn draw_vibe_track_title(
    raster: &mut numinous_core::Raster,
    title: &str,
    alpha: f32,
    width: usize,
    height: usize,
    text_size: numinous_core::StudyTextSize,
) {
    if !alpha.is_finite() || alpha <= 0.0 || title.is_empty() || width == 0 || height == 0 {
        return;
    }
    let base_scale = if width >= 1200 { 2 } else { 1 };
    let scale = text_size.pixel_scale(base_scale).max(1);
    let band_height = (18 * scale).min(height as i32);
    let top = (height as i32 - band_height).max(0);
    // Dim softly, proportional to fade opacity, so the room stays primary.
    let keep = (100.0 - 45.0 * alpha.clamp(0.0, 1.0)).round() as u32;
    if keep < 100 {
        raster.dim_rows(top, height as i32, keep);
    }
    let glyph = if alpha >= 0.6 {
        '*'
    } else if alpha >= 0.3 {
        '+'
    } else {
        '.'
    };
    let max_chars = ((width as i32 - 24).max(6) / (6 * scale)).max(1) as usize;
    let upper = title.to_uppercase();
    let fitted: String = upper.chars().take(max_chars).collect();
    numinous_core::draw_text(
        raster,
        &fitted,
        12,
        height as i32 - 12 * scale,
        scale,
        glyph,
    );
}

fn vibe_session_seed(station_index: usize, track_index: usize) -> u64 {
    let day = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400);
    day.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ ((station_index as u64).wrapping_shl(16))
        ^ (track_index as u64)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use numinous_core::{Motion, VIBE_TITLE_FADE_SECONDS, vibe_room_eligible};
    use winit::keyboard::{Key, NamedKey};

    use crate::tests::headless;

    #[test]
    fn vibe_starts_radio_selects_certified_room_and_records_no_journey_visit() {
        let mut app = headless("vibe-start");
        let visits_before = app.journey.visited.len();

        app.start_vibe();

        assert!(app.vibe.is_some());
        assert!(!app.the_show);
        assert!(app.radio.is_some(), "vibe must tune a radio station");
        let room_id = app.rooms[app.current].meta().id;
        assert!(
            vibe_room_eligible(room_id),
            "vibe opened on ineligible room {room_id}"
        );
        assert_eq!(
            app.journey.visited.len(),
            visits_before,
            "vibe must not accumulate Journey visits"
        );
        assert!(
            app.vibe_hud_title().is_some(),
            "brief track title should surface on entry"
        );
    }

    #[test]
    fn vibe_changes_rooms_on_phrase_and_track_seams_through_dissolve() {
        let mut app = headless("vibe-seams");
        app.motion = Motion::Full;
        app.start_vibe();
        app.radio_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
        let first_room = app.current;
        let phrase = app.vibe_track_profile().unwrap().phrase_seconds;

        // Mid-phrase ticks keep the current room and fade out the title card.
        app.advance_vibe(phrase * 0.4, phrase * 0.4);
        assert_eq!(app.current, first_room, "vibe must never switch mid-phrase");
        assert!(
            app.vibe_hud_title().is_none(),
            "track title must fade away for screensaver manners"
        );

        // Crossing the phrase boundary switches rooms through the dark-stage dissolve.
        app.advance_vibe(phrase * 0.7, phrase * 0.7);
        let second_room = app.current;
        assert_ne!(second_room, first_room, "phrase seam must advance room");
        assert!(
            !app.dissolve.is_steady(),
            "vibe room change must use the dark-stage dissolve"
        );

        // A track change immediately switches on the track seam and surfaces the title.
        app.radio_index = app.radio_index.wrapping_add(1);
        app.advance_vibe(0.016, 0.016);
        assert_ne!(app.current, second_room, "track seam must advance room");
        assert!(
            app.vibe_hud_title().is_some(),
            "track change must briefly surface the new track title"
        );
        assert_eq!(
            app.journey.visited.len(),
            0,
            "vibe seams must never accumulate Journey progress"
        );
    }

    #[test]
    fn vibe_reduced_motion_holds_still_and_changes_only_on_track_boundaries() {
        let mut app = headless("vibe-reduced");
        app.motion = Motion::Reduced;
        app.start_vibe();
        app.radio_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
        let first_room = app.current;
        let still_phase = app.t;

        // Advance well past multiple phrases: reduced motion holds the still.
        for _ in 0..80 {
            app.advance_vibe(1.0, 1.0);
        }
        assert_eq!(app.current, first_room);
        assert_eq!(app.t, still_phase);
        assert!(app.vibe_hud_title().is_none());

        // Track boundary changes to the next room's certified still.
        app.radio_index = app.radio_index.wrapping_add(1);
        app.advance_vibe(0.016, 0.016);
        assert_ne!(app.current, first_room);
        assert!(app.vibe_hud_title().is_some());
    }

    #[test]
    fn vibe_any_touch_hands_current_room_into_play_without_stopping_music() {
        let mut app = headless("vibe-touch");
        app.start_vibe();
        let track = Arc::new(vec![0.25f32, -0.25, 0.5, -0.5]);
        app.radio_track = Arc::clone(&track);
        app.audio_program = crate::audio_state::Program::Radio;
        let room_before = app.current;
        let phase_before = app.t;

        // Pointer touch immediately hands the current room into Play.
        app.begin_pointer_at((0.5, 0.5));

        assert!(app.vibe.is_none(), "touch must leave Vibe into Play");
        assert_eq!(app.current, room_before, "hand-off keeps current room");
        assert!(
            (app.t - phase_before).abs() < 1e-9,
            "hand-off keeps current phase"
        );
        assert!(
            Arc::ptr_eq(&app.radio_track, &track),
            "music must keep playing across Vibe -> Play hand-off"
        );
        assert_eq!(app.audio_program, crate::audio_state::Program::Radio);
        assert_eq!(
            app.journey.visited.len(),
            1,
            "entering Play intentionally records the visit"
        );
    }

    #[test]
    fn vibe_esc_returns_to_cabinet_without_stopping_music() {
        let mut app = headless("vibe-esc");
        app.start_vibe();
        let track = Arc::new(vec![0.3f32, -0.3]);
        app.radio_track = Arc::clone(&track);
        app.audio_program = crate::audio_state::Program::Radio;

        assert!(app.vibe_key(&Key::Named(NamedKey::Escape)));
        assert!(app.menu.is_open());
        assert!(Arc::ptr_eq(&app.radio_track, &track));
        // Gamepad must not hijack Cabinet navigation while menu is open over Vibe.
        assert!(!app.vibe_gamepad(crate::gamepad::Command::Menu));
        assert!(!app.vibe_gamepad(crate::gamepad::Command::PrimaryDown));
        assert!(app.vibe.is_some());
    }

    #[test]
    fn vibe_ignores_modifier_keys_and_skips_tracks_with_n() {
        let mut app = headless("vibe-mods-skip");
        app.start_vibe();
        assert!(!app.vibe_key(&Key::Named(NamedKey::Shift)));
        assert!(!app.vibe_key(&Key::Named(NamedKey::Alt)));
        assert!(app.vibe.is_some(), "modifier keys must not exit Vibe");
        assert!(app.vibe_key(&Key::Character("n".into())));
        assert!(app.vibe.is_some(), "N track skip stays inside Vibe");
    }

    #[test]
    fn vibe_screensaver_manners_suppress_chrome_after_title_fades() {
        let mut app = headless("vibe-screensaver");
        app.start_vibe();
        app.radio_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
        app.show_info = true;
        // Fade out the brief track title card.
        app.advance_vibe(VIBE_TITLE_FADE_SECONDS + 1.0, VIBE_TITLE_FADE_SECONDS + 1.0);
        assert!(app.vibe_hud_title().is_none());

        let width = 320usize;
        let height = 200usize;
        let room = app.rooms[app.current].as_ref();
        let mut blank = numinous_core::Raster::with_accent(width, height, room.meta().accent);
        let before = blank.to_rgba();
        app.draw_room_interface(&mut blank, room, &[], width, height);
        assert_eq!(
            blank.to_rgba(),
            before,
            "vibe screensaver mode must draw zero chrome, prompts, or reveals once title fades"
        );
    }

    #[test]
    fn vibe_and_listen_suppress_spectrum_pokes_and_audio_hud() {
        let mut app = headless("vibe-listen-compose");
        app.start_vibe();
        app.radio_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
        app.advance_vibe(VIBE_TITLE_FADE_SECONDS + 1.0, VIBE_TITLE_FADE_SECONDS + 1.0);
        let width = 320usize;
        let height = 200usize;
        let bands = Some((
            [0.95f32; numinous_core::BAND_COUNT],
            numinous_audio::VisualizerSource::OutputMix,
        ));
        let accent = app.rooms[app.current].meta().accent;
        let blank = numinous_core::Raster::with_accent(width, height, accent);
        let before = blank.to_rgba();
        let (rgba, _, _) =
            app.compose_frame_with_bands(blank, width, height, bands, std::time::Instant::now());
        assert_eq!(rgba, before, "vibe compose must draw no audio/spectrum HUD");
        assert!(app.pokes.is_empty(), "vibe must not plant spectrum pokes");

        app.start_listen();
        let blank2 = numinous_core::Raster::with_accent(width, height, accent);
        let before2 = blank2.to_rgba();
        let (rgba2, _, _) =
            app.compose_frame_with_bands(blank2, width, height, bands, std::time::Instant::now());
        assert_eq!(
            rgba2, before2,
            "listen compose must draw no audio/spectrum HUD"
        );
        assert!(app.pokes.is_empty(), "listen must not plant spectrum pokes");
    }

    #[test]
    fn imported_local_wav_matches_saved_reference_in_vibe_listen_and_mute_pipeline() {
        use std::path::PathBuf;

        let dir = std::env::temp_dir().join(format!(
            "numinous-local-soundtrack-e2e-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp radio dir");

        // 1. Render a cleared deterministic local WAV offline via Numinous's own chiptune engine
        //    (same exact output as `numinous tune --seed 42 --bars 4 --out seed42.wav`; zero paid calls, zero
        //    network) and import it through the shared core atomic WAV import path.
        let pattern = numinous_core::compose(42, 4);
        let local_wav = numinous_core::wav_bytes(&pattern.render(44_100), 44_100);
        let src_path = dir.join("source-local-render.wav");
        std::fs::write(&src_path, &local_wav).expect("write deterministic local wav");

        let (published_wav, validated) =
            numinous_core::persistence::radio_tracks::import_wav(&dir, "chill", &src_path)
                .expect("offline local WAV import");
        assert!(published_wav.ends_with("chill-001.wav"));
        assert_eq!(validated.sample_rate, 44_100);
        assert_eq!(validated.channels, 1);
        assert!((validated.duration_seconds() - f64::from(pattern.seconds())).abs() < 0.05);
        assert_eq!(validated.sha256.len(), 64);

        // 2. Pair with a saved bundled CC0 reference track in the same station rotation.
        let bundled_ref = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("assets")
            .join("radio")
            .join("chill-001.mp3");
        let staged_ref = dir.join("chill-002.mp3");
        std::fs::copy(&bundled_ref, &staged_ref).expect("copy bundled reference track");

        // 3. Discovery, duration, loop wrap, and seek + mono->stereo upmix parity.
        let tracks = crate::radio_cache::station_tracks(&dir, "chill");
        assert_eq!(tracks.len(), 2, "imported WAV + saved reference MP3");
        assert!(tracks[0].ends_with("chill-001.wav"));
        assert!(tracks[1].ends_with("chill-002.mp3"));

        let dur_local = crate::radio_cache::duration_seconds(&tracks[0]).expect("local duration");
        let dur_ref = crate::radio_cache::duration_seconds(&tracks[1]).expect("ref duration");
        let total = dur_local + dur_ref;
        assert!(dur_local >= 3.0);
        assert!(dur_ref >= 10.0);

        let (idx0, pos0) = crate::radio_cache::live_position(&tracks, 1.5).expect("pos 0");
        assert_eq!(idx0, 0);
        assert!((pos0 - 1.5).abs() < 1e-6);

        let (idx1, pos1) =
            crate::radio_cache::live_position(&tracks, dur_local + 2.0).expect("pos 1");
        assert_eq!(idx1, 1);
        assert!((pos1 - 2.0).abs() < 1e-4);

        let (wrap_idx, wrap_pos) =
            crate::radio_cache::live_position(&tracks, total + 0.75).expect("loop wrap");
        assert_eq!(wrap_idx, 0, "loop wraps back to imported local WAV");
        assert!((wrap_pos - 0.75).abs() < 1e-4);

        let loaded_local =
            crate::radio_cache::load_track(&tracks[0], 1.0, 44_100).expect("load local WAV");
        let loaded_ref =
            crate::radio_cache::load_track(&tracks[1], 1.0, 44_100).expect("load reference MP3");
        assert_eq!(loaded_local.stereo.len() % 2, 0, "mono upmixed to stereo");
        assert!(
            loaded_local
                .stereo
                .as_chunks::<2>()
                .0
                .iter()
                .all(|pair| (pair[0] - pair[1]).abs() < 1e-7),
            "mono WAV upmix duplicates L == R"
        );
        assert!(loaded_local.stereo.iter().any(|s| s.abs() > 0.05));
        assert!(loaded_ref.stereo.iter().any(|s| s.abs() > 0.01));

        // 4. Same Vibe & Listen pipeline transitions, timing, visual reaction, and mute/silence.
        //    Keep deadline-controlled transitions deterministic under parallel test load.
        let mut app = headless("local-soundtrack-vibe");
        app.motion = Motion::Full;
        app.radio = Some(1); // chill
        app.radio_paths = tracks.clone();
        assert!(app.sync_radio_at(0.5), "sync onto imported local WAV");
        assert_eq!(app.radio_index, 0);
        assert_eq!(app.audio_program, crate::audio_state::Program::Radio);
        assert!(!app.radio_track.is_empty());

        app.start_vibe();
        // Hold the current track on the air while verifying the phrase seam.
        app.radio_until = Some(std::time::Instant::now() + std::time::Duration::from_secs(60));
        let room_on_local = app.current;
        let phrase = app.vibe_track_profile().unwrap().phrase_seconds;
        app.advance_vibe(phrase * 1.1, phrase * 1.1);
        assert_eq!(app.radio_index, 0, "still on imported local WAV");
        assert_ne!(
            app.current, room_on_local,
            "phrase seam advances room during local WAV playback"
        );

        // Expire the local WAV deadline so Vibe rolls cleanly onto track 1 (saved reference MP3).
        let room_before_ref = app.current;
        app.radio_until = Some(std::time::Instant::now());
        app.advance_vibe(0.016, 0.016);
        assert_eq!(
            app.radio_index, 1,
            "deadline rollover advances from local WAV to saved reference MP3"
        );
        assert_ne!(
            app.current, room_before_ref,
            "track seam transitions cleanly to saved reference"
        );
        assert!(app.vibe_hud_title().is_some());

        // 7-band spectrum visual reaction on BOTH tracks: sample live 2048-frame playback tap
        // windows across the track (matching `output_mix_bands`) AND whole-track
        // `spectral_fingerprint`.
        fn peak_tap_bands(stereo: &[f32], sample_rate: u32) -> [f32; numinous_core::BAND_COUNT] {
            let mut best = [0.0f32; numinous_core::BAND_COUNT];
            let mut best_sum = 0.0f32;
            for chunk in stereo.chunks(2_048 * 2).take(64) {
                if chunk.len() < 64 {
                    continue;
                }
                let bands = numinous_core::arrangement_spectrum(chunk, sample_rate);
                let sum: f32 = bands.iter().sum();
                if sum > best_sum {
                    best_sum = sum;
                    best = bands;
                }
            }
            best
        }
        let local_bands = peak_tap_bands(&loaded_local.stereo, loaded_local.sample_rate);
        let ref_bands = peak_tap_bands(&loaded_ref.stereo, loaded_ref.sample_rate);
        let local_fp =
            numinous_core::spectral_fingerprint(&loaded_local.stereo, 2, loaded_local.sample_rate);
        let ref_fp =
            numinous_core::spectral_fingerprint(&loaded_ref.stereo, 2, loaded_ref.sample_rate);
        assert!(local_bands.iter().all(|b| b.is_finite() && *b >= 0.0));
        assert!(ref_bands.iter().all(|b| b.is_finite() && *b >= 0.0));
        assert!(
            local_bands.iter().any(|&b| b > 0.1),
            "local WAV drives visualizer: {local_bands:?}"
        );
        assert!(
            ref_bands.iter().any(|&b| b > 0.1),
            "ref MP3 drives visualizer: {ref_bands:?}"
        );
        assert!(
            local_fp.iter().any(|&b| b > 0.1),
            "local WAV fingerprint active: {local_fp:?}"
        );
        assert!(
            ref_fp.iter().any(|&b| b > 0.1),
            "ref MP3 fingerprint active: {ref_fp:?}"
        );

        // Listen display reacts to local WAV bands and settles calmly on mute/silence.
        let mut listen = numinous_core::ListenDisplayState::new(numinous_core::ListenPreset::Bars);
        listen.update(local_bands, 0.25, Motion::Full, false);
        assert!(listen.smoothed_bands().iter().any(|&b| b > 0.05));
        let mut raster = numinous_core::Raster::new(120, 60);
        listen.render(&mut raster, Motion::Full, None);
        assert!(raster.to_rgba().iter().any(|&px| px > 12));

        // Mute / silence preserves playlist and settles calmly.
        app.set_muted(true);
        assert!(app.muted);
        assert_eq!(app.radio_paths.len(), 2);
        for _ in 0..40 {
            listen.update([0.0; numinous_core::BAND_COUNT], 0.1, Motion::Full, true);
        }
        assert!(
            listen.smoothed_bands().iter().all(|&b| b < 0.05),
            "silence/mute settles bands calmly"
        );

        let _ = std::fs::remove_dir_all(dir);
    }
}

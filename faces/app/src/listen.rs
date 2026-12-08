//! The App's Listen mode: the full-frame music display (`docs/DESIGN.md`,
//! "Listen: the music display").
//!
//! One shared audio band analysis (room bed, mixed output, or OS loopback),
//! and switchable original Numinous presets (`Bars`, `Scope`, `Density Field`)
//! that draw the whole frame. Presets switch live without stopping the music,
//! silence and mute hold a calm finished frame, reduced motion answers level
//! without strobing, no reveals/prompts/scores/Journey accumulate, any touch
//! leaves into Play, and Esc returns to the Cabinet.

use std::time::Instant;

use numinous_core::{BAND_COUNT, ListenDisplayState, ListenPreset, Raster};
use winit::keyboard::{Key, NamedKey};

use super::App;
use crate::{controls, gamepad, vibe};

/// Active state for Listen mode.
pub(super) struct ListenPlay {
    pub(super) display: ListenDisplayState,
    pub(super) label: String,
    pub(super) last_station: Option<usize>,
    pub(super) last_track: usize,
    pub(super) last_source: numinous_audio::VisualizerSource,
    /// Optional mono waveform snapshot sampled from the active live audio tap.
    pub(super) waveform: Vec<f32>,
}

impl ListenPlay {
    pub(super) fn visible_label(&self) -> Option<(&str, f32)> {
        self.display
            .label_visible()
            .then_some((self.label.as_str(), self.display.label_alpha()))
    }
}

impl App {
    /// Close the Cabinet and enter Listen mode with the active audio source.
    pub(super) fn start_listen(&mut self) {
        self.close_menu();
        self.release_overture();
        self.stop_vibe();
        self.the_show = false;
        self.show_journey = false;
        self.show_info = false;
        self.paused = false;
        self.room_wager = None;
        self.clear_pointer_state();
        if !self.save_warning_showing() {
            self.banner = None;
        }

        // Prefer the mixed output when radio is playing so Listen hears the music;
        // fallback inside visualizer_bands still covers RoomBed gracefully.
        if self.radio.is_some()
            && matches!(
                self.visualizer_source,
                numinous_audio::VisualizerSource::RoomBed
                    | numinous_audio::VisualizerSource::Silent
            )
        {
            self.visualizer_source = numinous_audio::VisualizerSource::OutputMix;
        }

        let display = ListenDisplayState::new(ListenPreset::Bars);
        let label = self.format_listen_label(display.preset(), self.visualizer_source);
        self.listen = Some(ListenPlay {
            display,
            label,
            last_station: self.radio,
            last_track: self.radio_index,
            last_source: self.visualizer_source,
            waveform: Vec::new(),
        });
    }

    /// Leave Listen without recording a Play visit (used when entering another mode).
    pub(super) fn stop_listen(&mut self) {
        self.listen = None;
    }

    /// Leave Listen into Play on touch, keeping the current room and music uninterrupted.
    pub(super) fn take_over_from_listen(&mut self) -> bool {
        if self.listen.take().is_none() {
            return false;
        }
        self.visit_current();
        self.sync_room_parameter_voice();
        true
    }

    /// Active Listen preset display name for the window title.
    pub(super) fn listen_preset_name(&self) -> Option<&'static str> {
        self.listen
            .as_ref()
            .map(|play| play.display.preset().name())
    }

    /// Whether Listen owns the foreground frame.
    pub(super) fn listen_active(&self) -> bool {
        self.listen.is_some()
            && !self.modal_mode_active()
            && !(self.show_help && self.menu.is_open())
    }

    /// Advance Listen smoothing, waveform snapshot, and radio broadcast clock.
    pub(super) fn advance_listen(&mut self, presentation_elapsed: f64) {
        if !self.listen_active() || self.paused {
            return;
        }

        // Keep the radio station advancing on its live broadcast clock while listening.
        if self
            .radio_until
            .is_some_and(|deadline| Instant::now() >= deadline)
            && !self.radio_paths.is_empty()
        {
            self.radio_index = (self.radio_index + 1) % self.radio_paths.len();
            let _ = self.radio_play_or_advance(0.0);
        }

        let (bands, source) = self
            .visualizer_bands()
            .unwrap_or(([0.0; BAND_COUNT], self.visualizer_source));
        let waveform = self.sample_listen_waveform(source);
        let silent = self.muted || bands.iter().all(|&b| !b.is_finite() || b <= 1e-4);

        let station = self.radio;
        let track = self.radio_index;
        let motion = self.motion;
        let changed_source_or_track = self.listen.as_ref().is_some_and(|play| {
            play.last_station != station || play.last_track != track || play.last_source != source
        });
        let preset_now = self.listen.as_ref().map(|play| play.display.preset());
        let refreshed_label = changed_source_or_track
            .then(|| preset_now.map(|p| self.format_listen_label(p, source)))
            .flatten();

        if let Some(play) = self.listen.as_mut() {
            if let Some(label) = refreshed_label {
                play.label = label;
                play.last_station = station;
                play.last_track = track;
                play.last_source = source;
                play.display.notify_label_change();
            }
            play.waveform = waveform;
            play.display
                .update(bands, presentation_elapsed, motion, silent);
        }
        self.frame += 1;
        if self.banner.as_mut().is_some_and(|banner| !banner.tick()) {
            self.banner = None;
        }
    }

    /// Render the full-frame Listen visualization plus brief fading label.
    pub(super) fn draw_listen_frame(&self, width: usize, height: usize) -> Option<Raster> {
        let play = self.listen.as_ref()?;
        let preset = play.display.preset();
        let mut raster = Raster::with_accent(width, height, preset.accent());
        let wave = (!play.waveform.is_empty()).then_some(play.waveform.as_slice());
        play.display.render(&mut raster, self.motion, wave);
        if let Some((label, alpha)) = play.visible_label() {
            vibe::draw_vibe_track_title(
                &mut raster,
                label,
                alpha,
                width,
                height,
                self.interface_text_size,
            );
        }
        if self.console.is_open() {
            crate::console::draw(&mut raster, &self.console, width, height);
        }
        if self.input_mode == crate::input_legend::InputMode::Controller
            && let Some(point) = self.gamepad.cursor()
        {
            gamepad::draw_cursor(&mut raster, point, width, height);
        }
        Some(raster)
    }

    /// Switch preset live without stopping music.
    pub(super) fn switch_listen_preset(&mut self, step: isize) {
        let source = self.visualizer_source;
        let next_preset = if let Some(play) = self.listen.as_mut() {
            play.display.cycle_preset(step);
            Some(play.display.preset())
        } else {
            None
        };
        if let Some(preset) = next_preset {
            let label = self.format_listen_label(preset, source);
            if let Some(play) = self.listen.as_mut() {
                play.label = label;
            }
        }
    }

    /// Select an explicit Listen preset live without stopping music.
    pub(super) fn select_listen_preset(&mut self, preset: ListenPreset) {
        let source = self.visualizer_source;
        let label = self.format_listen_label(preset, source);
        if let Some(play) = self.listen.as_mut() {
            play.display.set_preset(preset);
            play.label = label;
        }
    }

    /// Handle keyboard input while Listen is active.
    ///
    /// - `Esc` opens the Cabinet without stopping music.
    /// - `Left`/`Right`/`A`/`D` and `1`/`2`/`3` switch presets live.
    /// - `V` cycles the visualizer source (Room Bed / Output Mix / OS Loopback).
    /// - `R` / `Y` cycle the radio station and `N` skips tracks inside Listen.
    /// - `F` toggles fullscreen and `M` / `-` / `=` stay on normal mute/volume controls.
    /// - `Space` / `Enter` or other play keys hand off into Play without stopping music.
    pub(super) fn listen_key(&mut self, key: &Key) -> bool {
        if self.listen.is_none() {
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
            Key::Named(NamedKey::ArrowRight) => {
                self.switch_listen_preset(1);
                true
            }
            Key::Named(NamedKey::ArrowLeft) => {
                self.switch_listen_preset(-1);
                true
            }
            Key::Character(ref c) if c.as_str() == "d" => {
                self.switch_listen_preset(1);
                true
            }
            Key::Character(ref c) if c.as_str() == "a" => {
                self.switch_listen_preset(-1);
                true
            }
            Key::Character(ref c) if c.as_str() == "1" => {
                self.select_listen_preset(ListenPreset::Bars);
                true
            }
            Key::Character(ref c) if c.as_str() == "2" => {
                self.select_listen_preset(ListenPreset::Scope);
                true
            }
            Key::Character(ref c) if c.as_str() == "3" => {
                self.select_listen_preset(ListenPreset::DensityField);
                true
            }
            Key::Character(ref c) if c.as_str() == "v" => {
                self.cycle_visualizer_source();
                if !self.save_warning_showing() {
                    self.banner = None;
                }
                if let Some(preset) = self.listen.as_ref().map(|p| p.display.preset()) {
                    let label = self.format_listen_label(preset, self.visualizer_source);
                    if let Some(play) = self.listen.as_mut() {
                        play.label = label;
                        play.last_source = self.visualizer_source;
                        play.display.notify_label_change();
                    }
                }
                true
            }
            Key::Character(ref c) if matches!(c.as_str(), "r" | "y") => {
                self.cycle_radio();
                if !self.save_warning_showing() {
                    self.banner = None;
                }
                true
            }
            Key::Character(ref c) if c.as_str() == "n" => {
                self.skip_radio_track();
                if !self.save_warning_showing() {
                    self.banner = None;
                }
                true
            }
            Key::Character(ref c) if matches!(c.as_str(), "m" | "-" | "=" | "+" | "f") => false,
            _ => {
                self.take_over_from_listen();
                false
            }
        }
    }

    /// Handle gamepad input while Listen is active.
    pub(super) fn listen_gamepad(&mut self, command: gamepad::Command) -> bool {
        if !self.listen_active() || self.study.is_some() || self.console.is_open() {
            return false;
        }
        match command {
            gamepad::Command::Menu | gamepad::Command::Back => {
                self.open_home_menu();
                true
            }
            gamepad::Command::NextRoom | gamepad::Command::Right => {
                self.switch_listen_preset(1);
                true
            }
            gamepad::Command::PreviousRoom | gamepad::Command::Left => {
                self.switch_listen_preset(-1);
                true
            }
            gamepad::Command::CycleRadio => {
                self.cycle_radio();
                if !self.save_warning_showing() {
                    self.banner = None;
                }
                true
            }
            gamepad::Command::Faster => {
                self.skip_radio_track();
                if !self.save_warning_showing() {
                    self.banner = None;
                }
                true
            }
            gamepad::Command::CycleEra => {
                self.cycle_visualizer_source();
                if !self.save_warning_showing() {
                    self.banner = None;
                }
                if let Some(preset) = self.listen.as_ref().map(|p| p.display.preset()) {
                    let label = self.format_listen_label(preset, self.visualizer_source);
                    if let Some(play) = self.listen.as_mut() {
                        play.label = label;
                        play.last_source = self.visualizer_source;
                        play.display.notify_label_change();
                    }
                }
                true
            }
            gamepad::Command::PrimaryDown | gamepad::Command::Inspect => {
                self.take_over_from_listen();
                false
            }
            _ => false,
        }
    }

    fn format_listen_label(
        &self,
        preset: ListenPreset,
        source: numinous_audio::VisualizerSource,
    ) -> String {
        let source_text = match source {
            numinous_audio::VisualizerSource::Loopback => self
                .loopback
                .as_ref()
                .map(|c| format!("LOOPBACK {}", c.device_name()))
                .unwrap_or_else(|| "LOOPBACK".to_string()),
            _ => {
                if let Some(station) = self.radio.and_then(|i| numinous_core::STATIONS.get(i)) {
                    format!("{} - TRACK {}", station.name, self.radio_index + 1)
                } else {
                    source.label().to_string()
                }
            }
        };
        format!("{}  |  {}", preset.name(), source_text)
    }

    fn sample_listen_waveform(&self, source: numinous_audio::VisualizerSource) -> Vec<f32> {
        let interleaved = match source {
            numinous_audio::VisualizerSource::Loopback => self
                .loopback
                .as_ref()
                .map(|capture| capture.snapshot_frames(256)),
            numinous_audio::VisualizerSource::OutputMix => self
                .player
                .as_ref()
                .map(|player| player.snapshot_output_tap(256)),
            numinous_audio::VisualizerSource::RoomBed
            | numinous_audio::VisualizerSource::Silent => None,
        };
        let Some(samples) = interleaved else {
            return Vec::new();
        };
        if samples.len() < 32 {
            return Vec::new();
        }
        samples
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| 0.5 * (pair[0] + pair[1]))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use numinous_core::{LISTEN_LABEL_FADE_SECONDS, ListenPreset, Motion};
    use winit::keyboard::{Key, NamedKey};

    use crate::tests::headless;

    #[test]
    fn listen_enters_draws_full_frame_and_records_no_journey_visit() {
        let mut app = headless("listen-start");
        let visits_before = app.journey.visited.len();

        app.start_listen();

        assert!(app.listen.is_some());
        assert!(!app.the_show);
        assert!(app.vibe.is_none());
        assert_eq!(app.journey.visited.len(), visits_before);
        let frame = app
            .draw_listen_frame(200, 120)
            .expect("listen draws a full frame");
        let blank = numinous_core::Raster::with_accent(200, 120, ListenPreset::Bars.accent());
        assert_ne!(frame.to_rgba(), blank.to_rgba());
    }

    #[test]
    fn listen_switches_presets_live_without_stopping_music() {
        let mut app = headless("listen-switch");
        let track = Arc::new(vec![0.4f32, -0.4, 0.2, -0.2]);
        app.radio = Some(1);
        app.radio_track = Arc::clone(&track);
        app.audio_program = crate::audio_state::Program::Radio;

        app.start_listen();
        assert_eq!(
            app.listen.as_ref().unwrap().display.preset(),
            ListenPreset::Bars
        );

        assert!(app.listen_key(&Key::Named(NamedKey::ArrowRight)));
        assert_eq!(
            app.listen.as_ref().unwrap().display.preset(),
            ListenPreset::Scope
        );
        assert!(
            Arc::ptr_eq(&app.radio_track, &track),
            "preset switch must never stop or replace playing music"
        );

        assert!(app.listen_key(&Key::Character("3".into())));
        assert_eq!(
            app.listen.as_ref().unwrap().display.preset(),
            ListenPreset::DensityField
        );
        assert!(Arc::ptr_eq(&app.radio_track, &track));
    }

    #[test]
    fn listen_silence_and_mute_hold_calm_finished_frame() {
        let mut app = headless("listen-mute");
        app.muted = true;
        app.start_listen();
        for _ in 0..60 {
            app.advance_listen(1.0 / 60.0);
        }
        let smoothed = app.listen.as_ref().unwrap().display.smoothed_bands();
        assert!(
            smoothed.iter().all(|&b| b == 0.0),
            "muted Listen must decay smoothly to zero energy"
        );
        let frame = app.draw_listen_frame(160, 100).expect("frame");
        let blank = numinous_core::Raster::with_accent(160, 100, ListenPreset::Bars.accent());
        assert_ne!(
            frame.to_rgba(),
            blank.to_rgba(),
            "muted Listen still holds a calm finished picture"
        );
    }

    #[test]
    fn listen_reduced_motion_holds_phase_and_fades_label() {
        let mut app = headless("listen-reduced");
        app.motion = Motion::Reduced;
        app.start_listen();
        let initial_phase = app.listen.as_ref().unwrap().display.phase();
        for _ in 0..30 {
            app.advance_listen(0.2);
        }
        let play = app.listen.as_ref().unwrap();
        assert_eq!(play.display.phase(), initial_phase);
        assert!(!play.display.label_visible());
    }

    #[test]
    fn listen_touch_leaves_into_play_and_esc_opens_cabinet_without_stopping_music() {
        let mut app = headless("listen-handoff");
        let track = Arc::new(vec![0.35f32, -0.35]);
        app.radio = Some(0);
        app.radio_track = Arc::clone(&track);
        app.audio_program = crate::audio_state::Program::Radio;

        app.start_listen();
        assert!(!app.listen_key(&Key::Named(NamedKey::Shift)));
        assert!(!app.listen_key(&Key::Named(NamedKey::Alt)));
        assert!(app.listen.is_some(), "modifier keys must not exit Listen");
        assert!(app.listen_key(&Key::Character("n".into())));
        assert!(app.listen.is_some(), "N track skip stays inside Listen");
        assert!(app.listen_key(&Key::Named(NamedKey::Escape)));
        assert!(app.menu.is_open());
        assert!(Arc::ptr_eq(&app.radio_track, &track));
        // Gamepad must not hijack Cabinet navigation while menu is open over Listen.
        assert!(!app.listen_gamepad(crate::gamepad::Command::Left));
        assert!(!app.listen_gamepad(crate::gamepad::Command::Menu));
        assert!(!app.listen_gamepad(crate::gamepad::Command::PrimaryDown));
        assert!(app.listen.is_some());

        app.close_menu();
        app.begin_pointer_at((0.5, 0.5));
        assert!(app.listen.is_none(), "touch must leave Listen into Play");
        assert!(Arc::ptr_eq(&app.radio_track, &track));
        assert_eq!(app.journey.visited.len(), 1);
    }

    #[test]
    fn listen_label_fades_away_for_screensaver_manners() {
        let mut app = headless("listen-label");
        app.start_listen();
        assert!(app.listen.as_ref().unwrap().visible_label().is_some());
        for _ in 0..((LISTEN_LABEL_FADE_SECONDS / 0.2) as usize + 2) {
            app.advance_listen(0.2);
        }
        assert!(app.listen.as_ref().unwrap().visible_label().is_none());
    }
}

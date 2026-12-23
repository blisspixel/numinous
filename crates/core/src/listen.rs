//! Listen: the full-frame music display (`docs/DESIGN.md`, "Listen: the music
//! display").
//!
//! One shared audio band analysis ([`crate::spectrum`]), and three original
//! Numinous visualization presets drawn directly from those bands:
//! - [`ListenPreset::Bars`]: seven damped frequency columns with peak caps.
//! - [`ListenPreset::Scope`]: full-frame harmonic waveform oscilloscope.
//! - [`ListenPreset::DensityField`]: two-dimensional band-driven interference
//!   density field.
//!
//! All presets share bounded attack/release slew rates so even adversarial
//! pulsating audio stays inside the WCAG 2.3.1 photosensitivity envelope on
//! both whole-frame and regional screens, hold a calm finished frame under
//! silence or mute, keep meaning in shape under `NO_COLOR`, and answer level
//! without strobing under reduced motion.

use std::f64::consts::TAU;

use crate::{BAND_COUNT, Motion, Raster, Surface};

/// Seconds a brief preset, source, or track label remains visible before
/// fading out completely.
pub const LISTEN_LABEL_FADE_SECONDS: f64 = 3.5;

/// Maximum upward slew per second for smoothed band levels in full motion.
///
/// Bounding upward and downward slew keeps luminance transitions smooth and
/// guarantees zero whole-frame or regional flashes under rapid audio pulses.
const FULL_ATTACK_PER_SEC: f32 = 2.4;
/// Maximum downward slew per second for smoothed band levels in full motion.
const FULL_RELEASE_PER_SEC: f32 = 1.6;
/// Slower slew rate under reduced motion so level shifts read gently.
const REDUCED_SLEW_PER_SEC: f32 = 0.85;
/// Peak-cap decay rate per second in [`ListenPreset::Bars`].
const PEAK_DECAY_PER_SEC: f32 = 0.35;

/// Original full-frame music display presets for Listen mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ListenPreset {
    /// Seven vertical frequency columns (`sub` through `air`) with peak caps.
    Bars,
    /// Full-frame harmonic waveform oscilloscope.
    Scope,
    /// Two-dimensional interference field whose density answers the bands.
    DensityField,
}

impl ListenPreset {
    /// Every preset in cycle order.
    pub const ALL: [Self; 3] = [Self::Bars, Self::Scope, Self::DensityField];

    /// Stable lowercase identifier.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Bars => "bars",
            Self::Scope => "scope",
            Self::DensityField => "density-field",
        }
    }

    /// Short human-readable display name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Bars => "BARS",
            Self::Scope => "SCOPE",
            Self::DensityField => "DENSITY FIELD",
        }
    }

    /// Accent color for this preset, staying inside the calm dark-stage palette.
    #[must_use]
    pub const fn accent(self) -> [u8; 3] {
        match self {
            Self::Bars => [115, 215, 195],
            Self::Scope => [130, 195, 245],
            Self::DensityField => [215, 175, 125],
        }
    }

    /// Step forward to the next preset, wrapping cleanly.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Bars => Self::Scope,
            Self::Scope => Self::DensityField,
            Self::DensityField => Self::Bars,
        }
    }

    /// Step backward to the previous preset, wrapping cleanly.
    #[must_use]
    pub const fn prev(self) -> Self {
        match self {
            Self::Bars => Self::DensityField,
            Self::Scope => Self::Bars,
            Self::DensityField => Self::Scope,
        }
    }
}

/// Pure, bounded state for the Listen full-frame music display.
#[derive(Debug, Clone, PartialEq)]
pub struct ListenDisplayState {
    preset: ListenPreset,
    smoothed: [f32; BAND_COUNT],
    peaks: [f32; BAND_COUNT],
    phase: f64,
    label_remaining: f64,
}

impl Default for ListenDisplayState {
    fn default() -> Self {
        Self::new(ListenPreset::Bars)
    }
}

impl ListenDisplayState {
    /// Create a fresh Listen display starting on `preset`.
    #[must_use]
    pub fn new(preset: ListenPreset) -> Self {
        Self {
            preset,
            smoothed: [0.0; BAND_COUNT],
            peaks: [0.0; BAND_COUNT],
            phase: 0.0,
            label_remaining: LISTEN_LABEL_FADE_SECONDS,
        }
    }

    /// Active visualization preset.
    #[must_use]
    pub const fn preset(&self) -> ListenPreset {
        self.preset
    }

    /// Switch preset live without resetting smoothed energy or stopping music.
    pub fn set_preset(&mut self, preset: ListenPreset) {
        self.preset = preset;
        self.label_remaining = LISTEN_LABEL_FADE_SECONDS;
    }

    /// Cycle preset forward (`step > 0`) or backward (`step < 0`); `0` is a no-op.
    pub fn cycle_preset(&mut self, step: isize) {
        if step == 0 {
            return;
        }
        let len = ListenPreset::ALL.len() as isize;
        let current = ListenPreset::ALL
            .iter()
            .position(|&p| p == self.preset)
            .unwrap_or(0) as isize;
        let next_idx = (current + step).rem_euclid(len) as usize;
        self.preset = ListenPreset::ALL[next_idx];
        self.label_remaining = LISTEN_LABEL_FADE_SECONDS;
    }

    /// Refresh the brief fading label (for example after a source or track change).
    pub fn notify_label_change(&mut self) {
        self.label_remaining = LISTEN_LABEL_FADE_SECONDS;
    }

    /// Current smoothed normalized band levels in `[0, 1]`.
    #[must_use]
    pub const fn smoothed_bands(&self) -> [f32; BAND_COUNT] {
        self.smoothed
    }

    /// Current oscillation phase (held constant under reduced motion).
    #[must_use]
    pub const fn phase(&self) -> f64 {
        self.phase
    }

    /// Whether the brief preset/source/track label is currently visible.
    #[must_use]
    pub fn label_visible(&self) -> bool {
        self.label_remaining > 0.0
    }

    /// Opacity `[0, 1]` for the brief label; zero once faded.
    #[must_use]
    pub fn label_alpha(&self) -> f32 {
        if self.label_remaining <= 0.0 {
            return 0.0;
        }
        let fade = LISTEN_LABEL_FADE_SECONDS * 0.5;
        if self.label_remaining >= fade {
            1.0
        } else {
            (self.label_remaining / fade).clamp(0.0, 1.0) as f32
        }
    }

    /// Advance smoothing, peak caps, label fade, and phase by `dt` seconds.
    ///
    /// When `muted_or_silent` is true, targets fall gently to zero so the frame
    /// settles into a calm, finished dark-room picture. Under reduced motion,
    /// `phase` stays frozen and only gentle brightness/density smoothing runs.
    pub fn update(
        &mut self,
        raw_bands: [f32; BAND_COUNT],
        dt: f64,
        motion: Motion,
        muted_or_silent: bool,
    ) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt_clamped = dt.min(0.25);
        self.label_remaining = (self.label_remaining - dt_clamped).max(0.0);
        let dt32 = dt_clamped as f32;

        let (attack, release) = if motion.animates() {
            (FULL_ATTACK_PER_SEC * dt32, FULL_RELEASE_PER_SEC * dt32)
        } else {
            (REDUCED_SLEW_PER_SEC * dt32, REDUCED_SLEW_PER_SEC * dt32)
        };

        let mut energy_sum = 0.0f64;
        for (i, &raw) in raw_bands.iter().enumerate() {
            let target = if muted_or_silent || !raw.is_finite() {
                0.0
            } else {
                raw.clamp(0.0, 1.0)
            };
            let current = self.smoothed[i];
            let next = if target > current {
                (current + attack).min(target)
            } else {
                (current - release).max(target)
            };
            self.smoothed[i] = next.clamp(0.0, 1.0);
            self.peaks[i] = (self.peaks[i] - PEAK_DECAY_PER_SEC * dt32)
                .max(self.smoothed[i])
                .clamp(0.0, 1.0);
            energy_sum += f64::from(self.smoothed[i]);
        }

        if motion.animates() {
            let mean_energy = energy_sum / BAND_COUNT as f64;
            let rate = 0.35 + 0.55 * mean_energy;
            self.phase = (self.phase + dt_clamped * rate).rem_euclid(TAU);
        }
    }

    /// Render the active preset into `raster` across its entire frame.
    ///
    /// Optional mono or interleaved stereo `waveform` samples enrich
    /// [`ListenPreset::Scope`] when available; otherwise the scope synthesizes
    /// a smooth harmonic trace directly from the seven smoothed bands.
    pub fn render(&self, raster: &mut Raster, motion: Motion, waveform: Option<&[f32]>) {
        match self.preset {
            ListenPreset::Bars => self.render_bars(raster),
            ListenPreset::Scope => self.render_scope(raster, motion, waveform),
            ListenPreset::DensityField => self.render_density_field(raster, motion),
        }
    }

    fn render_bars(&self, raster: &mut Raster) {
        let w = raster.width() as i32;
        let h = raster.height() as i32;
        let margin_x = (w / 10).max(6);
        let top = (h / 7).max(6);
        let bottom = h - (h / 6).max(8);
        if bottom <= top + 2 || w <= 2 * margin_x + BAND_COUNT as i32 {
            return;
        }
        let usable_w = w - 2 * margin_x;
        let usable_h = bottom - top;

        // Calm finished baseline and faint reference grid even in silence.
        raster.line(margin_x, bottom, w - margin_x, bottom, '-');
        for frac in [25, 50, 75] {
            let gy = bottom - (usable_h * frac) / 100;
            let mut x = margin_x;
            while x < w - margin_x {
                raster.plot(x, gy, '.');
                x += 6;
            }
        }

        let slot_w = (usable_w / BAND_COUNT as i32).max(1);
        let bar_w = (slot_w * 3 / 5).clamp(1, slot_w);
        let pad_x = (slot_w - bar_w) / 2;

        for band in 0..BAND_COUNT {
            let x0 = margin_x + band as i32 * slot_w + pad_x;
            let x1 = (x0 + bar_w - 1).min(w - margin_x);
            let level = f64::from(self.smoothed[band]);
            // Even in silence each band shows a calm low plinth so the picture is finished.
            let bar_h = ((level * f64::from(usable_h)).round() as i32).max(2);
            let y_top = (bottom - bar_h).max(top);

            for y in y_top..bottom {
                let rel = f64::from(bottom - y) / f64::from(usable_h);
                let glyph = if rel > 0.72 {
                    '@'
                } else if rel > 0.45 {
                    '#'
                } else if rel > 0.22 {
                    '*'
                } else {
                    '+'
                };
                raster.line(x0, y, x1, y, glyph);
            }

            // Distinct horizontal cap for peak hold (shape-legible under NO_COLOR).
            let peak_h = ((f64::from(self.peaks[band]) * f64::from(usable_h)).round() as i32)
                .clamp(2, usable_h);
            let peak_y = (bottom - peak_h).max(top);
            raster.line(x0, peak_y, x1, peak_y, '@');
            if peak_y > top {
                raster.plot((x0 + x1) / 2, peak_y - 1, '*');
            }
        }
    }

    fn render_scope(&self, raster: &mut Raster, motion: Motion, waveform: Option<&[f32]>) {
        let w = raster.width() as i32;
        let h = raster.height() as i32;
        if w < 16 || h < 16 {
            return;
        }
        let margin_x = (w / 14).max(4);
        let span_x = (w - 2 * margin_x).max(8);
        let mid_y = h / 2;
        let max_amp = (h as f64 * 0.34).max(4.0);

        // Calm finished horizontal reticle and tick marks.
        raster.line(margin_x, mid_y, w - margin_x, mid_y, '.');
        for tick in 1..4 {
            let tx = margin_x + (span_x * tick) / 4;
            raster.line(tx, mid_y - 4, tx, mid_y + 4, '.');
        }
        let reticle_r = (h / 8).max(4) as f64;
        for step in 0..48 {
            let angle = TAU * step as f64 / 48.0;
            let rx = (w as f64 * 0.5 + reticle_r * crate::fmath::cos(angle)).round() as i32;
            let ry = (mid_y as f64 + reticle_r * crate::fmath::sin(angle)).round() as i32;
            raster.plot(rx, ry, '.');
        }

        let mean_energy = self.smoothed.iter().copied().sum::<f32>() / BAND_COUNT as f32;
        let use_live = motion.animates()
            && mean_energy > 0.02
            && waveform.is_some_and(|samples| samples.len() >= 32);

        let mut prev_main: Option<(i32, i32)> = None;
        let mut prev_ghost: Option<(i32, i32)> = None;

        for step in 0..=span_x {
            let u = step as f64 / span_x as f64;
            let x = margin_x + step;
            let (sample_main, sample_ghost) = if let Some(samples) = waveform.filter(|_| use_live) {
                let idx =
                    ((u * (samples.len() - 1) as f64).round() as usize).min(samples.len() - 1);
                let raw = samples[idx];
                let finite = if raw.is_finite() {
                    f64::from(raw.clamp(-1.0, 1.0))
                } else {
                    0.0
                };
                // Scale gently by smoothed energy so sudden clicks cannot strobe.
                let env = (0.35 + 0.65 * f64::from(mean_energy)).min(1.0);
                let window = crate::fmath::powf(crate::fmath::sin(u * std::f64::consts::PI), 0.45);
                let main = finite * env * window;
                let ghost = self.harmonic_sample(u, 0.5) * window * 0.6;
                (main, ghost)
            } else {
                let window = crate::fmath::powf(crate::fmath::sin(u * std::f64::consts::PI), 0.5);
                let main = self.harmonic_sample(u, 1.0) * window;
                let ghost = self.harmonic_sample(u, 0.5) * window * 0.55;
                (main, ghost)
            };

            let y_main = (mid_y as f64 - sample_main * max_amp).round() as i32;
            let y_ghost = (mid_y as f64 - sample_ghost * max_amp).round() as i32;

            if let Some((px, py)) = prev_ghost {
                raster.line(px, py, x, y_ghost, '+');
            }
            if let Some((px, py)) = prev_main {
                let glyph = if sample_main.abs() > 0.45 { '@' } else { '#' };
                raster.line(px, py, x, y_main, glyph);
                raster.line(px, py + 1, x, y_main + 1, '*');
            }
            prev_main = Some((x, y_main));
            prev_ghost = Some((x, y_ghost));
        }
    }

    fn harmonic_sample(&self, u: f64, phase_scale: f64) -> f64 {
        let mut sum = 0.0f64;
        let mut weight = 0.0f64;
        for (band, &level) in self.smoothed.iter().enumerate() {
            let freq = (band as f64 + 1.0) * 1.5;
            let amp = f64::from(level);
            sum += amp
                * crate::fmath::sin(
                    TAU * freq * u + self.phase * phase_scale * (1.0 + 0.2 * band as f64),
                );
            weight += 1.0;
        }
        // Calm subtle idle wave when silent so the scope still looks finished.
        let idle = 0.04 * crate::fmath::sin(TAU * 2.0 * u + self.phase * 0.25);
        (sum / (weight * 0.55) + idle).clamp(-1.0, 1.0)
    }

    fn render_density_field(&self, raster: &mut Raster, motion: Motion) {
        let w = raster.width();
        let h = raster.height();
        if w < 8 || h < 8 {
            return;
        }
        let bass = f64::from(self.smoothed[0] + self.smoothed[1]) * 0.5;
        let mid = f64::from(self.smoothed[2] + self.smoothed[3] + self.smoothed[4]) / 3.0;
        let treble = f64::from(self.smoothed[5] + self.smoothed[6]) * 0.5;
        let mean = (bass + mid + treble) / 3.0;

        // Coarse stride keeps high-res rasters fast and produces crisp luminous structure.
        let step = ((w.min(h)) / 96).max(2);
        let cx = w as f64 * 0.5;
        let cy = h as f64 * 0.5;
        let scale = w.min(h) as f64 * 0.5;
        let phase = if motion.animates() { self.phase } else { 0.0 };

        let mut y = 0usize;
        while y < h {
            let ny = (y as f64 - cy) / scale;
            let mut x = 0usize;
            while x < w {
                let nx = (x as f64 - cx) / scale;
                let r = (nx * nx + ny * ny).sqrt();
                let theta = crate::fmath::atan2(ny, nx);

                let radial = crate::fmath::cos(r * (6.0 + 3.0 * bass) - phase * 1.4);
                let angular = crate::fmath::cos(theta * 3.0 + r * 3.5 + phase * 0.7);
                let lattice = crate::fmath::cos(nx * 5.0 + phase * 0.5)
                    * crate::fmath::cos(ny * 5.0 - phase * 0.5);

                let field = 0.45 * radial * (0.35 + 0.65 * bass)
                    + 0.35 * angular * (0.25 + 0.75 * mid)
                    + 0.20 * lattice * (0.20 + 0.80 * treble);
                // Soft radial vignette holds a calm centered jewel in silence or sound.
                let envelope = crate::fmath::exp(-0.55 * r * r);
                let density =
                    ((field * 0.5 + 0.5) * envelope * (0.42 + 0.58 * mean)).clamp(0.0, 1.0);

                let glyph = if density > 0.72 {
                    Some('@')
                } else if density > 0.54 {
                    Some('#')
                } else if density > 0.38 {
                    Some('*')
                } else if density > 0.24 {
                    Some('+')
                } else if density > 0.14 {
                    Some('.')
                } else {
                    None
                };

                if let Some(ch) = glyph {
                    for dy in 0..step.min(h - y) {
                        for dx in 0..step.min(w - x) {
                            raster.plot((x + dx) as i32, (y + dy) as i32, ch);
                        }
                    }
                }
                x += step;
            }
            y += step;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::APP_FRAMES_PER_SECOND;
    use crate::photosensitivity::{
        MAX_FLASHES_PER_SECOND, frame_luminance, frame_red_state, peak_flashes_per_second,
        peak_red_flashes_per_second, regional::RegionalFlashCapture,
    };

    #[test]
    fn all_three_presets_render_calm_finished_frames_under_silence() {
        for preset in ListenPreset::ALL {
            let mut state = ListenDisplayState::new(preset);
            for _ in 0..240 {
                state.update([0.0; BAND_COUNT], 1.0 / 60.0, Motion::Full, true);
            }
            assert!(!state.label_visible());
            let mut raster = Raster::with_accent(160, 100, preset.accent());
            let blank = raster.to_rgba();
            state.render(&mut raster, Motion::Full, None);
            assert_ne!(
                raster.to_rgba(),
                blank,
                "preset {} must draw a calm finished frame even in silence",
                preset.id()
            );
        }
    }

    #[test]
    fn presets_respond_distinctly_to_bands_and_cycle_cleanly() {
        let mut state = ListenDisplayState::new(ListenPreset::Bars);
        assert_eq!(state.preset(), ListenPreset::Bars);
        state.cycle_preset(1);
        assert_eq!(state.preset(), ListenPreset::Scope);
        state.cycle_preset(1);
        assert_eq!(state.preset(), ListenPreset::DensityField);
        state.cycle_preset(1);
        assert_eq!(state.preset(), ListenPreset::Bars);
        state.cycle_preset(-1);
        assert_eq!(state.preset(), ListenPreset::DensityField);

        let loud = [0.95, 0.85, 0.7, 0.6, 0.5, 0.4, 0.3];
        let mut frames = Vec::new();
        for preset in ListenPreset::ALL {
            let mut s = ListenDisplayState::new(preset);
            for _ in 0..40 {
                s.update(loud, 1.0 / 60.0, Motion::Full, false);
            }
            let mut r = Raster::with_accent(120, 80, preset.accent());
            s.render(&mut r, Motion::Full, None);
            frames.push(r.to_rgba());
        }
        assert_ne!(frames[0], frames[1]);
        assert_ne!(frames[1], frames[2]);
        assert_ne!(frames[0], frames[2]);
    }

    #[test]
    fn reduced_motion_freezes_phase_and_responds_with_gentle_density() {
        let mut state = ListenDisplayState::new(ListenPreset::DensityField);
        let initial_phase = state.phase();
        let mut quiet = Raster::with_accent(120, 80, ListenPreset::DensityField.accent());
        state.render(&mut quiet, Motion::Reduced, None);

        for _ in 0..60 {
            state.update([0.9; BAND_COUNT], 1.0 / 60.0, Motion::Reduced, false);
        }
        assert_eq!(
            state.phase(),
            initial_phase,
            "reduced motion must keep phase fixed"
        );
        let mut active = Raster::with_accent(120, 80, ListenPreset::DensityField.accent());
        state.render(&mut active, Motion::Reduced, None);
        assert_ne!(
            quiet.to_rgba(),
            active.to_rgba(),
            "reduced motion must still answer level with brightness/density"
        );
    }

    #[test]
    fn all_three_presets_stay_inside_flash_envelope_under_worst_case_strobe_audio() {
        let width = 120usize;
        let height = 70usize;
        let fps = APP_FRAMES_PER_SECOND;
        let dt = 1.0 / fps;

        for preset in ListenPreset::ALL {
            for motion in [Motion::Full, Motion::Reduced] {
                let mut state = ListenDisplayState::new(preset);
                let mut luminance = Vec::with_capacity(180);
                let mut red = Vec::with_capacity(180);
                let mut regional = RegionalFlashCapture::new(width, height).expect("capture");

                // Adversarial 10 Hz square-wave audio pulse (0.0 <-> 1.0 every 3 frames).
                for frame in 0..180usize {
                    let pulse = if (frame / 3).is_multiple_of(2) {
                        [1.0; BAND_COUNT]
                    } else {
                        [0.0; BAND_COUNT]
                    };
                    let wave: Vec<f32> = (0..64)
                        .map(|i| {
                            if (frame / 3).is_multiple_of(2) {
                                (crate::fmath::sin_f32(i as f32 * 0.25)).clamp(-1.0, 1.0)
                            } else {
                                0.0
                            }
                        })
                        .collect();
                    state.update(pulse, dt, motion, false);
                    let mut raster = Raster::with_accent(width, height, preset.accent());
                    state.render(&mut raster, motion, Some(&wave));
                    let rgba = raster.to_rgba();
                    luminance.push(frame_luminance(&rgba));
                    red.push(frame_red_state(&rgba));
                    assert!(regional.push(&rgba));
                }

                let wf_gen = peak_flashes_per_second(&luminance, fps);
                let wf_red = peak_red_flashes_per_second(&red, fps);
                let reg = regional.at_step(1, fps as usize).expect("regional");
                assert!(
                    wf_gen <= MAX_FLASHES_PER_SECOND,
                    "preset {} ({motion:?}) whole-frame general flash {wf_gen} > budget",
                    preset.id()
                );
                assert!(
                    wf_red <= MAX_FLASHES_PER_SECOND,
                    "preset {} ({motion:?}) whole-frame red flash {wf_red} > budget",
                    preset.id()
                );
                assert!(
                    (reg.general.rate as f64) <= MAX_FLASHES_PER_SECOND,
                    "preset {} ({motion:?}) regional general flash {} > budget",
                    preset.id(),
                    reg.general.rate
                );
                assert!(
                    (reg.red.rate as f64) <= MAX_FLASHES_PER_SECOND,
                    "preset {} ({motion:?}) regional red flash {} > budget",
                    preset.id(),
                    reg.red.rate
                );
            }
        }
    }
}

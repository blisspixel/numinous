//! Ultraflat Polynomials: Littlewood `{-1, +1}` waves on the unit circle, Parseval energy, and Barker codes.
//!
//! For any binary polynomial `P(z) = sum_{k=0}^{N-1} a_k z^k` with `a_k in {-1, +1}`,
//! Parseval's theorem locks the mean-square modulus around the unit circle to `N`.
//! Minimizing the peak-to-average crest factor (and maximizing Turyn's merit factor)
//! drives sidelobes down toward near-constant unit-circle flatness, from Rudin-Shapiro's
//! universal `sqrt(2 N)` bound through Barker-13's `MF = 169/12` and recent constructions
//! of real ultraflat Littlewood polynomials (`openai/math` Family 076, 2026 preprint).

use std::f64::consts::{PI, TAU};

use crate::motifs::Motif;
use crate::readout::{DisplayNumber, NumericReadout, ReadoutId};
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::sound::{ParametricSound, SoundSpec};
use crate::surface::Surface;

/// Length-13 Barker sequence: minimal aperiodic autocorrelation `|C_k| <= 1` for all `k >= 1`.
pub const BARKER_13: [i8; 13] = [1, 1, 1, 1, 1, -1, -1, 1, 1, -1, 1, -1, 1];

/// First `len` Rudin-Shapiro `{-1, +1}` coefficients: `(-1)^{popcount(n & (n >> 1))}`.
#[must_use]
pub fn rudin_shapiro_coeffs(len: usize) -> Vec<i8> {
    (0..len)
        .map(|n| {
            let pairs = (n & (n >> 1)).count_ones();
            if pairs.is_multiple_of(2) { 1 } else { -1 }
        })
        .collect()
}

/// Evaluate `|P(e^{i theta})|` for any real coefficient vector `coeffs`.
#[must_use]
pub fn littlewood_modulus_real(coeffs: &[f64], theta: f64) -> f64 {
    let mut re = 0.0_f64;
    let mut im = 0.0_f64;
    for (k, &a) in coeffs.iter().enumerate() {
        let (s, c) = crate::fmath::sin_cos(theta * k as f64);
        re += a * c;
        im += a * s;
    }
    (re * re + im * im).sqrt()
}

/// Evaluate `|P(e^{i theta})|` for binary Littlewood coefficients `a_k in {-1, +1}`.
#[must_use]
pub fn littlewood_modulus(coeffs: &[i8], theta: f64) -> f64 {
    let mut re = 0.0_f64;
    let mut im = 0.0_f64;
    for (k, &a) in coeffs.iter().enumerate() {
        let af = f64::from(a);
        let (s, c) = crate::fmath::sin_cos(theta * k as f64);
        re += af * c;
        im += af * s;
    }
    (re * re + im * im).sqrt()
}

/// Exact integer aperiodic autocorrelation `C_lag = sum_{k=0}^{N-1-lag} a_k * a_{k+lag}`.
#[must_use]
pub fn aperiodic_autocorrelation(coeffs: &[i8], lag: usize) -> i64 {
    if lag >= coeffs.len() {
        return 0;
    }
    coeffs[..coeffs.len() - lag]
        .iter()
        .zip(&coeffs[lag..])
        .map(|(&x, &y)| i64::from(x) * i64::from(y))
        .sum()
}

/// Exact Golay merit factor `N^2 / (2 * sum_{lag=1}^{N-1} C_lag^2)`.
#[must_use]
pub fn merit_factor(coeffs: &[i8]) -> f64 {
    let n = coeffs.len() as f64;
    if coeffs.len() < 2 {
        return f64::INFINITY;
    }
    let sidelobe_energy: i64 = (1..coeffs.len())
        .map(|lag| {
            let c = aperiodic_autocorrelation(coeffs, lag);
            c * c
        })
        .sum();
    if sidelobe_energy == 0 {
        f64::INFINITY
    } else {
        (n * n) / (2.0 * sidelobe_energy as f64)
    }
}

/// Normalized peak-to-RMS crest factor `max_theta |P(e^{i theta})| / RMS(P)`.
#[must_use]
pub fn crest_factor_real(coeffs: &[f64], samples: usize) -> f64 {
    let rms_sq: f64 = coeffs.iter().map(|&c| c * c).sum();
    if rms_sq <= 1e-15 {
        return 0.0;
    }
    let rms = rms_sq.sqrt();
    let count = samples.max(64);
    let mut peak = 0.0_f64;
    for i in 0..count {
        let theta = TAU * (i as f64) / (count as f64);
        let mag = littlewood_modulus_real(coeffs, theta);
        if mag > peak {
            peak = mag;
        }
    }
    peak / rms
}

fn phase_unit(t: f64) -> f64 {
    if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn finite_pokes(pokes: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let start = pokes.len().saturating_sub(MAX_ROOM_POKES);
    pokes[start..]
        .iter()
        .copied()
        .filter(|&(x, y)| x.is_finite() && y.is_finite())
        .map(|(x, y)| (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)))
        .collect()
}

fn blended_profile(blend: f64, seed: u64) -> (Vec<f64>, [i8; 13]) {
    let a = blend.clamp(0.0, 1.0);
    let rs = rudin_shapiro_coeffs(13);
    let base: [i8; 13] = if seed % 2 == 1 {
        rs.try_into().unwrap_or(BARKER_13)
    } else {
        [1; 13]
    };
    let weights: Vec<f64> = base
        .iter()
        .zip(BARKER_13)
        .map(|(&c0, c1)| (1.0 - a) * f64::from(c0) + a * f64::from(c1))
        .collect();
    let discrete = if a > 0.5 { BARKER_13 } else { base };
    (weights, discrete)
}

fn view_params(t: f64, hand: Option<(f64, f64)>) -> (f64, f64, bool) {
    if let Some((x, y)) = hand {
        let blend = if (x - 0.5).abs() < 0.05 && (y - 0.5).abs() < 0.05 {
            1.0
        } else {
            x.clamp(0.0, 1.0)
        };
        let rot = (y - 0.5) * PI;
        (blend, rot, true)
    } else {
        // Smooth cosine wrap from coherent spike (u=0) toward Barker-13 ultraflat (u=1).
        let u = 0.5 * (1.0 - crate::fmath::cos(TAU * phase_unit(t)));
        (u, 0.25 * crate::fmath::sin(TAU * phase_unit(t)), false)
    }
}

fn draw(canvas: &mut dyn Surface, blend: f64, rot: f64, seed: u64) {
    let (w, h) = canvas.draw_bounds();
    if w < 12 || h < 6 {
        return;
    }
    let wf = w as f64;
    let hf = h as f64;
    let aspect = canvas.char_aspect();

    let (weights, discrete) = blended_profile(blend, seed);
    let rms = weights
        .iter()
        .map(|&v| v * v)
        .sum::<f64>()
        .sqrt()
        .max(1e-6);

    // Left viewport: polar plot of |P(e^{i theta})| / RMS vs unit circle RMS=1 reference.
    let cx = wf * 0.28;
    let cy = hf * 0.50;
    let unit_r = (wf * 0.14).min(hf * 0.24 / aspect.max(0.25)).max(2.0);
    let sx = unit_r;
    let sy = unit_r * aspect;

    // RMS = 1 Parseval reference circle (area-preserving spectral budget).
    for seg in 0..48 {
        let a0 = TAU * (seg as f64) / 48.0;
        let a1 = TAU * ((seg + 1) as f64) / 48.0;
        canvas.line(
            (cx + crate::fmath::cos(a0) * sx).round() as i32,
            (cy - crate::fmath::sin(a0) * sy).round() as i32,
            (cx + crate::fmath::cos(a1) * sx).round() as i32,
            (cy - crate::fmath::sin(a1) * sy).round() as i32,
            '.',
        );
    }

    let polar_samples = 96;
    let mut prev: Option<(i32, i32)> = None;
    for i in 0..=polar_samples {
        let theta = TAU * (i as f64) / (polar_samples as f64);
        let mag_norm = (littlewood_modulus_real(&weights, theta) / rms).min(2.6);
        let angle = theta + rot;
        let px = (cx + mag_norm * crate::fmath::cos(angle) * sx).round() as i32;
        let py = (cy - mag_norm * crate::fmath::sin(angle) * sy).round() as i32;
        if let Some((ox, oy)) = prev {
            canvas.line(ox, oy, px, py, '#');
        }
        prev = Some((px, py));
    }

    // Right viewport: discrete autocorrelation sidelobes C_0..C_{N-1}.
    let rx0 = wf * 0.56;
    let rx1 = wf * 0.94;
    let base_y = hf * 0.68;
    canvas.line(
        rx0.round() as i32,
        base_y.round() as i32,
        rx1.round() as i32,
        base_y.round() as i32,
        '-',
    );
    let max_lag = discrete.len();
    for lag in 0..max_lag {
        let c = aperiodic_autocorrelation(&discrete, lag) as f64;
        let frac = (lag as f64) / (max_lag.saturating_sub(1).max(1) as f64);
        let bx = (rx0 + frac * (rx1 - rx0)).round() as i32;
        let bar_h = (c / (discrete.len() as f64)) * (hf * 0.48);
        let by = (base_y - bar_h).round() as i32;
        canvas.line(
            bx,
            base_y.round() as i32,
            bx,
            by,
            if lag == 0 { '#' } else { '*' },
        );
    }
}

/// Ultraflat Polynomials room exploring Parseval energy and sidelobe flattening.
#[derive(Debug, Default)]
pub struct LittlewoodUltraflat {
    seed: u64,
}

impl LittlewoodUltraflat {
    /// Construct at seed 0.
    #[must_use]
    pub fn new() -> Self {
        Self { seed: 0 }
    }

    /// Construct with deterministic variation seed.
    #[must_use]
    pub fn new_with(seed: u64) -> Self {
        Self { seed }
    }
}

impl Room for LittlewoodUltraflat {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (blend, rot, _) = view_params(t, None);
        draw(canvas, blend, rot, self.seed);
    }

    fn postcard_t(&self) -> f64 {
        0.5
    }

    fn motif(&self) -> Option<Motif> {
        Some(Motif {
            key: "littlewood-ultraflat",
            root: 261.63,
            tempo: 92,
            line: &[0, 4, 7, 11, 14, 11, 7, 4],
            encodes: "unit-circle Parseval flattening from all-ones spike to Barker-13 chord",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: MORPH COEFFS (X) & PHASE ROTATION (Y)")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (blend, _, _) = view_params(t, None);
        let (weights, discrete) = blended_profile(blend, self.seed);
        let crest = crest_factor_real(&weights, 180);
        let mf = merit_factor(&discrete);
        Some(format!("DRAG:MORPH  crest={crest:.3} MF={mf:.2}"))
    }

    fn numeric_readouts(&self, t: f64) -> Option<Vec<NumericReadout>> {
        let (blend, _, _) = view_params(t, None);
        let (weights, _) = blended_profile(blend, self.seed);
        let crest = crest_factor_real(&weights, 180);
        Some(vec![
            DisplayNumber::fixed(crest, 3)?.readout(ReadoutId::new(0), "CREST"),
        ])
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (blend, rot, _) = view_params(t, hands.last().copied());
        draw(canvas, blend, rot, self.seed);
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (blend, rot, _) = view_params(t, hands.last().copied());
        let (weights, discrete) = blended_profile(blend, self.seed);
        let crest = crest_factor_real(&weights, 180);
        let mf = merit_factor(&discrete);
        Some(format!("HAND crest={crest:.3} MF={mf:.2} rot={rot:+.2}"))
    }

    fn parameter_sound(&self, t: f64, inputs: &[RoomInput]) -> Option<ParametricSound> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        let (blend, _, _) = view_params(t, hands.last().copied());
        let (weights, _) = blended_profile(blend, self.seed);
        let crest = crest_factor_real(&weights, 128);
        let ratio = (1.0 + 0.18 * crest).clamp(1.05, 2.0) as f32;
        ParametricSound::new(261.63, ratio, 0.15)
    }

    fn sound(&self, t: f64) -> SoundSpec {
        let (blend, _, _) = view_params(t, None);
        let (weights, _) = blended_profile(blend, self.seed);
        let crest = crest_factor_real(&weights, 128);
        let base = 261.63_f32;
        let top = base * (1.0 + 0.18 * crest as f32);
        SoundSpec::arpeggio(&[base, top, base * 1.5], 1.2, 0.18)
    }

    fn reveal(&self) -> &'static str {
        "Parseval's theorem locks the mean squared amplitude of every binary +-1 polynomial \
         to N around the unit circle: pushing down the giant coherent spike forces energy outward \
         into an almost flat ring, minimizing autocorrelation sidelobes to reach Barker sequences."
    }

    fn deep_cuts(&self) -> &'static [&'static str] {
        &[
            "Parseval identity: (1/2pi) integral |P(e^{it})|^2 dt = sum |a_k|^2 = N, so ultraflat \
             polynomials never add energy; they only spread fixed L2 energy uniformly across frequencies.",
            "Rudin and Shapiro constructed binary sequences where |P(e^{it})| <= sqrt(2 N) at every \
             angle simultaneously, beating typical random walks by log-factor margins.",
            "Length-13 Barker sequence attains sidelobes |C_k| <= 1 and merit factor 169/12; Turyn \
             asked whether bounded merit factors exist, and recent 2026 Lean work reports unbounded factors.",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    #[test]
    fn parseval_rudin_shapiro_and_barker_theorems_hold() {
        let rs16 = rudin_shapiro_coeffs(16);
        let mean_sq: f64 = (0..256)
            .map(|m| {
                let th = TAU * (m as f64) / 256.0;
                crate::fmath::powi(littlewood_modulus(&rs16, th), 2)
            })
            .sum::<f64>()
            / 256.0;
        assert!((mean_sq - 16.0).abs() < 1e-10);
        for m in 0..256 {
            let th = TAU * (m as f64) / 256.0;
            assert!(littlewood_modulus(&rs16, th) <= (32.0_f64).sqrt() + 1e-10);
        }
        for lag in 1..BARKER_13.len() {
            assert!(aperiodic_autocorrelation(&BARKER_13, lag).abs() <= 1);
        }
        assert!((merit_factor(&BARKER_13) - 169.0 / 12.0).abs() < 1e-12);

        let r = LittlewoodUltraflat::new();
        assert!(r.numeric_readouts(0.0).is_some());
        let mut a = Canvas::new(64, 24);
        let mut b = Canvas::new(64, 24);
        r.render(&mut a, 0.0);
        r.render_poked(&mut b, 0.0, &[(0.8, 0.7)]);
        assert_ne!(a.to_text(), b.to_text());
    }
}

//! Model-based structural sonification for mathematical invariants.
//!
//! Derives overtones and harmonic partial spectra directly from mathematical
//! structures: Neumann Laplacian radial Bessel `J_1` eigenmode spectra for
//! `hot-spots-eigenmode` and unit-circle Fourier polynomial spectra for
//! `littlewood-ultraflat`, free of clicks, DC offset, or clipping.

use std::f64::consts::TAU;

use crate::fmath;
use crate::rooms::hot_spots_eigenmode::{J1_PRIME_FIRST_ZERO, bessel_j1};
use crate::rooms::littlewood_ultraflat::littlewood_modulus_real;
use crate::sound::{Note, SoundSpec};

/// Positive radial zeros `j'_{1,k}` of `J_1'(x) = 0` for the first four Neumann disk modes.
pub const J1_PRIME_ZEROS: [f64; 4] = [
    J1_PRIME_FIRST_ZERO,
    5.331_442_773_525_032,
    8.536_316_366_346_285,
    11.706_004_902_592_009,
];

/// Objective acoustic metrics computed over a rendered PCM signal without an audio device.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AcousticFingerprint {
    /// Peak absolute sample amplitude in `[0, 1]`.
    pub peak: f32,
    /// Mean DC offset of the waveform.
    pub dc_offset: f32,
    /// Root-mean-square signal level.
    pub rms: f32,
    /// Geometric-to-arithmetic spectral flatness in `(0, 1]`.
    pub spectral_flatness: f64,
    /// Amplitude-weighted spectral centroid in Hz.
    pub spectral_centroid_hz: f64,
}

/// Synthesize Neumann Laplacian radial Bessel `J_1` eigenmode overtones at probe `(r_probe, alpha)`.
#[must_use]
pub fn hot_spots_eigenmode_sound(r_probe: f64, alpha: f64) -> SoundSpec {
    let r = if r_probe.is_finite() {
        r_probe.clamp(0.0, 1.0)
    } else {
        0.5
    };
    let ang = if alpha.is_finite() { alpha } else { 0.0 };
    let fundamental = 174.61_f64;
    let raw_weights: Vec<f64> = J1_PRIME_ZEROS
        .iter()
        .enumerate()
        .map(|(k, &zero)| {
            let phase_factor = fmath::cos(ang * ((k + 1) as f64) * 0.25).abs().max(0.25);
            bessel_j1(zero * r).abs() * phase_factor + 0.02
        })
        .collect();
    let total: f64 = raw_weights.iter().sum::<f64>().max(1e-6);
    let max_budget = 0.48_f64;
    let mut notes = Vec::with_capacity(J1_PRIME_ZEROS.len());
    for (k, (&zero, &w)) in J1_PRIME_ZEROS.iter().zip(&raw_weights).enumerate() {
        let ratio = (zero / J1_PRIME_FIRST_ZERO).clamp(1.0, 7.0);
        notes.push(Note {
            freq: (fundamental * ratio) as f32,
            start: k as f32 * 0.04,
            dur: 1.25 - k as f32 * 0.05,
            amp: ((w / total) * max_budget).clamp(0.02, 0.28) as f32,
        });
    }
    SoundSpec {
        duration: 1.35,
        notes,
    }
}

/// Synthesize a unit-circle Fourier polynomial harmonic spectrum from real coefficients `coeffs`.
///
/// Flat modulus polynomials (e.g. Barker-13) spread energy evenly across partials,
/// whereas coherent/peaked sequences (e.g. constant all-ones) concentrate energy into
/// a sharp low-frequency spike, producing a clear timbral contrast.
#[must_use]
pub fn littlewood_ultraflat_sound(coeffs: &[f64]) -> SoundSpec {
    if coeffs.is_empty() {
        return SoundSpec::tone(261.63, 1.0, 0.16);
    }
    let energy: f64 = coeffs.iter().map(|&c| c * c).sum::<f64>().max(1e-9);
    let rms = energy.sqrt();
    let partials = 8_usize;
    let mags: Vec<f64> = (0..partials)
        .map(|k| {
            let theta = TAU * (k as f64) / ((partials * 2) as f64);
            (littlewood_modulus_real(coeffs, theta) / rms).max(0.05)
        })
        .collect();
    let mag_sum: f64 = mags.iter().sum::<f64>().max(1e-6);
    let total_amp_budget = 0.56_f64;
    let root = 261.63_f64;
    let notes = mags
        .iter()
        .enumerate()
        .map(|(k, &m)| Note {
            freq: (root * (k + 1) as f64 * 0.5 + root * 0.5) as f32,
            start: 0.0,
            dur: 1.20,
            amp: ((m / mag_sum) * total_amp_budget).clamp(0.015, 0.42) as f32,
        })
        .collect();
    SoundSpec {
        duration: 1.25,
        notes,
    }
}

/// Measure peak amplitude, DC offset, RMS, spectral flatness, and spectral centroid of a [`SoundSpec`].
#[must_use]
pub fn spectral_metrics(spec: &SoundSpec, sample_rate: u32) -> AcousticFingerprint {
    let rate = sample_rate.max(1);
    let samples = spec.render(rate);
    if samples.is_empty() {
        return AcousticFingerprint {
            peak: 0.0,
            dc_offset: 0.0,
            rms: 0.0,
            spectral_flatness: 1.0,
            spectral_centroid_hz: 0.0,
        };
    }
    let mut peak = 0.0_f32;
    let mut sum = 0.0_f64;
    let mut sq_sum = 0.0_f64;
    for &s in &samples {
        peak = peak.max(s.abs());
        let sf = f64::from(s);
        sum += sf;
        sq_sum += sf * sf;
    }
    let n = samples.len() as f64;
    let dc_offset = (sum / n) as f32;
    let rms = (sq_sum / n).sqrt() as f32;

    // Evaluate DFT power across a bounded frequency grid [80 Hz .. 2400 Hz].
    let window = samples.len().min(2048);
    let slice = &samples[samples.len() / 4..(samples.len() / 4 + window).min(samples.len())];
    let bins = 24_usize;
    let mut powers = Vec::with_capacity(bins);
    let mut weighted_freq = 0.0_f64;
    let mut power_sum = 0.0_f64;
    let mut log_sum = 0.0_f64;
    for b in 1..=bins {
        let freq = 80.0 + (b as f64) * 90.0;
        let omega = TAU * freq / f64::from(rate);
        let mut re = 0.0_f64;
        let mut im = 0.0_f64;
        for (i, &s) in slice.iter().enumerate() {
            let (sn, cs) = fmath::sin_cos(omega * (i as f64));
            let sf = f64::from(s);
            re += sf * cs;
            im -= sf * sn;
        }
        let mag = (re * re + im * im).sqrt().max(1e-9);
        powers.push(mag);
        weighted_freq += freq * mag;
        power_sum += mag;
        log_sum += fmath::ln(mag);
    }
    let arith = (power_sum / bins as f64).max(1e-9);
    let geom = fmath::exp(log_sum / bins as f64);
    let spectral_flatness = (geom / arith).clamp(0.0, 1.0);
    let spectral_centroid_hz = weighted_freq / power_sum.max(1e-9);

    AcousticFingerprint {
        peak,
        dc_offset,
        rms,
        spectral_flatness,
        spectral_centroid_hz,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rooms::littlewood_ultraflat::BARKER_13;

    #[test]
    fn littlewood_barker_vs_peaked_exhibits_clear_timbral_contrast_and_safety() {
        let barker: Vec<f64> = BARKER_13.iter().map(|&c| f64::from(c)).collect();
        let all_ones = vec![1.0_f64; 13];
        let spec_barker = littlewood_ultraflat_sound(&barker);
        let spec_peaked = littlewood_ultraflat_sound(&all_ones);

        let fp_barker = spectral_metrics(&spec_barker, 16_000);
        let fp_peaked = spectral_metrics(&spec_peaked, 16_000);

        assert!(fp_barker.peak <= 0.95);
        assert!(fp_peaked.peak <= 0.95);
        assert!(fp_barker.dc_offset.abs() < 0.01);
        assert!(fp_peaked.dc_offset.abs() < 0.01);
        assert!(
            fp_barker.spectral_flatness > fp_peaked.spectral_flatness * 1.15,
            "barker should have flatter spectrum: {:?} vs {:?}",
            fp_barker,
            fp_peaked
        );
    }

    #[test]
    fn hot_spots_eigenmode_sound_varies_between_interior_and_rim_without_clipping() {
        let interior = hot_spots_eigenmode_sound(0.15, 0.2);
        let rim = hot_spots_eigenmode_sound(0.98, 0.2);
        let fp_in = spectral_metrics(&interior, 16_000);
        let fp_rim = spectral_metrics(&rim, 16_000);
        assert!(fp_in.peak <= 0.95 && fp_rim.peak <= 0.95);
        assert!(fp_in.dc_offset.abs() < 0.01 && fp_rim.dc_offset.abs() < 0.01);
        assert!(
            (fp_in.spectral_centroid_hz - fp_rim.spectral_centroid_hz).abs() > 15.0,
            "expected audible eigenmode centroid shift: {:?} vs {:?}",
            fp_in,
            fp_rim
        );
        assert_eq!(
            rim.wav(8_000),
            hot_spots_eigenmode_sound(0.98, 0.2).wav(8_000)
        );
    }
}

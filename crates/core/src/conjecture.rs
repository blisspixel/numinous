//! Bounded deterministic Conjecture and Counterexample workbench.
//!
//! Lets human and digital minds test candidate finite configurations against
//! mathematical conjectures (`lonely-runner`, `littlewood-ultraflat`), failing
//! closed on oversized inputs and keeping bounded empirical verification cleanly
//! separated from universal mathematical proof.

use std::f64::consts::TAU;

use crate::canvas::Canvas;
use crate::rooms::littlewood_ultraflat::{
    aperiodic_autocorrelation, littlewood_modulus, merit_factor,
};
use crate::rooms::lonely_runner::{min_circular_separation, solve_exact_witness};
use crate::sha256::{digest as sha256_digest, hex as sha256_hex};
use crate::surface::Surface;

/// Schema identifier for conjecture evaluation witnesses.
pub const CONJECTURE_SCHEMA: &str = "numinous.conjecture-witness";

/// Schema version for conjecture evaluation witnesses.
pub const CONJECTURE_VERSION: u32 = 1;

/// Explicit epistemic scope label distinguishing finite witness evaluation from universal proof.
pub const CONJECTURE_EPISTEMIC_SCOPE: &str = "bounded-empirical-check-not-universal-proof";

/// Minimum number of relative speeds accepted for Lonely Runner.
pub const MIN_LONELY_RUNNERS: usize = 2;

/// Maximum number of relative speeds accepted for Lonely Runner.
pub const MAX_LONELY_RUNNERS: usize = 12;

/// Maximum relative integer speed accepted per runner.
pub const MAX_LONELY_SPEED: u64 = 10_000;

/// Minimum length of binary Littlewood polynomial coefficients.
pub const MIN_LITTLEWOOD_LEN: usize = 2;

/// Maximum length of binary Littlewood polynomial coefficients.
pub const MAX_LITTLEWOOD_LEN: usize = 64;

/// Deterministic evaluation result for a Lonely Runner candidate speed tuple.
#[derive(Debug, Clone, PartialEq)]
pub struct LonelyRunnerEvaluation {
    /// Schema identifier (`numinous.conjecture-witness`).
    pub schema: &'static str,
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Epistemic scope note.
    pub epistemic_scope: &'static str,
    /// Validated relative positive integer speeds (runner 0 is stationary at speed 0).
    pub speeds: Vec<u64>,
    /// Total runner count `n = speeds.len() + 1`.
    pub total_runners: usize,
    /// Exact conjectured lower bound `1 / n`.
    pub threshold: f64,
    /// Witness time `t` in `[0, 1]` attaining maximum minimum circular distance.
    pub witness_t: f64,
    /// Maximum circular separation attained at `witness_t`.
    pub min_separation: f64,
    /// Signed margin `min_separation - threshold`.
    pub margin: f64,
    /// Whether the candidate satisfies `min_separation >= threshold` (within numerical tol).
    pub holds: bool,
    /// Deterministic ASCII plot of circular separation over `t in [0, 1]`.
    pub ascii_render: String,
    /// Canonical lowercase hex SHA-256 verification digest.
    pub digest: String,
}

/// Deterministic evaluation result for a Littlewood `{-1, +1}` coefficient candidate.
#[derive(Debug, Clone, PartialEq)]
pub struct LittlewoodEvaluation {
    /// Schema identifier (`numinous.conjecture-witness`).
    pub schema: &'static str,
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Epistemic scope note.
    pub epistemic_scope: &'static str,
    /// Validated binary coefficients in `{-1, +1}`.
    pub coeffs: Vec<i8>,
    /// Sequence degree `N = coeffs.len()`.
    pub length: usize,
    /// Exact Parseval L2 mean-square energy (`N`).
    pub parseval_energy: f64,
    /// Sampled unit-circle peak modulus `max |P(e^{i theta})|` (512 points).
    pub max_modulus: f64,
    /// Sampled unit-circle minimum modulus `min |P(e^{i theta})|` (512 points).
    pub min_modulus: f64,
    /// Peak-to-RMS crest factor (`max_modulus / sqrt(N)`).
    pub crest_factor: f64,
    /// Rudin-Shapiro universal ceiling ratio (`max_modulus / sqrt(2 N)`).
    pub rudin_shapiro_ratio: f64,
    /// Exact integer Golay merit factor `N^2 / (2 * sum_{k>=1} C_k^2)`.
    pub merit_factor: f64,
    /// Maximum aperiodic autocorrelation sidelobe `max_{k>=1} |C_k|`.
    pub max_sidelobe: i64,
    /// Deterministic ASCII plot of normalized unit-circle modulus.
    pub ascii_render: String,
    /// Canonical lowercase hex SHA-256 verification digest.
    pub digest: String,
}

/// Deterministically evaluate a candidate set of distinct positive runner speeds.
pub fn evaluate_lonely_runner(speeds: &[u64]) -> Result<LonelyRunnerEvaluation, String> {
    if speeds.len() < MIN_LONELY_RUNNERS || speeds.len() > MAX_LONELY_RUNNERS {
        return Err(format!(
            "lonely-runner expects {MIN_LONELY_RUNNERS}..={MAX_LONELY_RUNNERS} relative speeds, got {}",
            speeds.len()
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for &v in speeds {
        if v == 0 || v > MAX_LONELY_SPEED {
            return Err(format!(
                "runner speed {v} must be in 1..={MAX_LONELY_SPEED}"
            ));
        }
        if !seen.insert(v) {
            return Err(format!("duplicate relative runner speed {v}"));
        }
    }
    let total_runners = speeds.len() + 1;
    let threshold = 1.0 / (total_runners as f64);
    let (witness_t, min_separation) = solve_exact_witness(speeds);
    let margin = min_separation - threshold;
    let holds = margin >= -1e-9;

    let mut canvas = Canvas::new(56, 16);
    let wf = 55.0_f64;
    let threshold_y = (14.0 - (threshold / 0.5) * 12.0).round() as i32;
    canvas.line(0, threshold_y, 55, threshold_y, '-');
    let mut prev: Option<(i32, i32)> = None;
    for col in 0_i32..56 {
        let t = (col as f64) / wf;
        let sep = min_circular_separation(t, speeds);
        let y = (14.0 - (sep / 0.5).clamp(0.0, 1.0) * 12.0).round() as i32;
        if let Some((px, py)) = prev {
            canvas.line(px, py, col, y, '*');
        }
        prev = Some((col, y));
    }
    let w_col = (witness_t * wf).round().clamp(0.0, wf) as i32;
    let w_y = (14.0 - (min_separation / 0.5).clamp(0.0, 1.0) * 12.0).round() as i32;
    canvas.plot(w_col, w_y, '#');

    let payload = format!(
        "{CONJECTURE_SCHEMA}:{CONJECTURE_VERSION}|lonely-runner|{speeds:?}|{witness_t:.15e}|{min_separation:.15e}|{holds}"
    );
    let digest = sha256_hex(&sha256_digest(payload.as_bytes()));
    Ok(LonelyRunnerEvaluation {
        schema: CONJECTURE_SCHEMA,
        schema_version: CONJECTURE_VERSION,
        epistemic_scope: CONJECTURE_EPISTEMIC_SCOPE,
        speeds: speeds.to_vec(),
        total_runners,
        threshold,
        witness_t,
        min_separation,
        margin,
        holds,
        ascii_render: canvas.to_text(),
        digest,
    })
}

/// Deterministically evaluate a Littlewood binary polynomial `{-1, +1}` sequence.
pub fn evaluate_littlewood(coeffs: &[i8]) -> Result<LittlewoodEvaluation, String> {
    if coeffs.len() < MIN_LITTLEWOOD_LEN || coeffs.len() > MAX_LITTLEWOOD_LEN {
        return Err(format!(
            "littlewood candidate length must be in {MIN_LITTLEWOOD_LEN}..={MAX_LITTLEWOOD_LEN}, got {}",
            coeffs.len()
        ));
    }
    if let Some(&bad) = coeffs.iter().find(|&&c| c != -1 && c != 1) {
        return Err(format!(
            "littlewood coefficients must be -1 or +1, got {bad}"
        ));
    }
    let length = coeffs.len();
    let parseval_energy = length as f64;
    let samples = 512_usize;
    let mut max_modulus = 0.0_f64;
    let mut min_modulus = f64::INFINITY;
    let mut canvas = Canvas::new(56, 16);
    let mut prev: Option<(i32, i32)> = None;
    let rms = parseval_energy.sqrt();
    let rs_ceil = (2.0 * parseval_energy).sqrt();

    for m in 0..samples {
        let theta = TAU * (m as f64) / (samples as f64);
        let mag = littlewood_modulus(coeffs, theta);
        max_modulus = max_modulus.max(mag);
        min_modulus = min_modulus.min(mag);
    }
    for col in 0_i32..56 {
        let theta = TAU * (col as f64) / 55.0;
        let norm = (littlewood_modulus(coeffs, theta) / (2.0 * rms)).clamp(0.0, 1.0);
        let y = (14.0 - norm * 12.0).round() as i32;
        if let Some((px, py)) = prev {
            canvas.line(px, py, col, y, '#');
        }
        prev = Some((col, y));
    }
    let max_sidelobe = (1..length)
        .map(|lag| aperiodic_autocorrelation(coeffs, lag).abs())
        .max()
        .unwrap_or(0);
    let mf = merit_factor(coeffs);
    let crest_factor = max_modulus / rms;
    let rudin_shapiro_ratio = max_modulus / rs_ceil;

    let payload = format!(
        "{CONJECTURE_SCHEMA}:{CONJECTURE_VERSION}|littlewood-ultraflat|{coeffs:?}|{crest_factor:.15e}|{mf:.15e}|{max_sidelobe}"
    );
    let digest = sha256_hex(&sha256_digest(payload.as_bytes()));
    Ok(LittlewoodEvaluation {
        schema: CONJECTURE_SCHEMA,
        schema_version: CONJECTURE_VERSION,
        epistemic_scope: CONJECTURE_EPISTEMIC_SCOPE,
        coeffs: coeffs.to_vec(),
        length,
        parseval_energy,
        max_modulus,
        min_modulus,
        crest_factor,
        rudin_shapiro_ratio,
        merit_factor: mf,
        max_sidelobe,
        ascii_render: canvas.to_text(),
        digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rooms::littlewood_ultraflat::{BARKER_13, rudin_shapiro_coeffs};

    #[test]
    fn evaluates_lonely_runner_and_fails_closed_on_bad_bounds() {
        assert!(evaluate_lonely_runner(&[1]).is_err());
        assert!(evaluate_lonely_runner(&[1, 1, 2]).is_err());
        assert!(evaluate_lonely_runner(&[0, 1, 2]).is_err());
        assert!(evaluate_lonely_runner(&(1..=13).collect::<Vec<_>>()).is_err());

        let ok = evaluate_lonely_runner(&[1, 2, 3]).unwrap();
        assert_eq!(ok.total_runners, 4);
        assert!(ok.holds);
        assert!((ok.min_separation - 0.25).abs() < 1e-12);
        assert_eq!(ok.epistemic_scope, CONJECTURE_EPISTEMIC_SCOPE);
        assert!(ok.ascii_render.contains('#'));
    }

    #[test]
    fn evaluates_littlewood_barker_vs_all_ones_contrast_and_rejects_bad_bounds() {
        assert!(evaluate_littlewood(&[1]).is_err());
        assert!(evaluate_littlewood(&[1, 2, -1]).is_err());
        assert!(evaluate_littlewood(&[1; 65]).is_err());

        let flat = evaluate_littlewood(&BARKER_13).unwrap();
        let spike = evaluate_littlewood(&[1; 13]).unwrap();
        assert!(flat.crest_factor < spike.crest_factor);
        assert_eq!(flat.max_sidelobe, 1);
        assert!((flat.merit_factor - 169.0 / 12.0).abs() < 1e-12);

        let rs16 = evaluate_littlewood(&rudin_shapiro_coeffs(16)).unwrap();
        assert!(rs16.rudin_shapiro_ratio <= 1.0 + 1e-9);
    }
}

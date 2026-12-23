//! Verified interval-arithmetic enclosures and exportable chaos divergence witnesses.
//!
//! Sampling a chaotic trajectory at floating-point midpoints hides sensitivity to
//! initial conditions and rounding drift. This module provides a compact closed
//! [`Interval64`] with outward-rounded endpoints using IEEE 754 `next_down` and
//! `next_up`, plus deterministic divergence witnesses for classic chaotic maps.
//!
//! Bounds enclose all values reachable under exact arithmetic given IEEE 754
//! correctly rounded elementary operations; they do not claim universal proof
//! beyond the declared parameter box and iteration cap.

use crate::fmath;
use crate::sha256::{digest as sha256_digest, hex as sha256_hex};

/// Schema identifier for serialized interval divergence witnesses.
pub const INTERVAL_WITNESS_SCHEMA: &str = "numinous.interval-witness";

/// Current schema version for interval divergence witnesses.
pub const INTERVAL_WITNESS_VERSION: u32 = 1;

/// Canonical epistemic scope statement distinguishing interval enclosures from universal proof.
pub const INTERVAL_SCOPE_NOTE: &str =
    "Outward-rounded IEEE-754 interval enclosure over declared initial box; not a universal proof.";

fn step_down(value: f64, steps: u32) -> f64 {
    let mut out = value;
    for _ in 0..steps {
        out = out.next_down();
    }
    out
}

fn step_up(value: f64, steps: u32) -> f64 {
    let mut out = value;
    for _ in 0..steps {
        out = out.next_up();
    }
    out
}

/// Closed real interval `[lo, hi]` with outward-rounded arithmetic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval64 {
    /// Guaranteed lower bound.
    pub lo: f64,
    /// Guaranteed upper bound.
    pub hi: f64,
}

impl Interval64 {
    /// Construct a validated finite closed interval `[lo, hi]`.
    pub fn new(lo: f64, hi: f64) -> Result<Self, String> {
        if !lo.is_finite() || !hi.is_finite() {
            return Err("interval endpoints must be finite".to_string());
        }
        if lo > hi {
            return Err(format!("inverted interval bounds: [{lo}, {hi}]"));
        }
        Ok(Self { lo, hi })
    }

    /// Construct a singleton degenerate interval `[x, x]`.
    pub fn point(value: f64) -> Result<Self, String> {
        Self::new(value, value)
    }

    /// Build an interval outward-rounded by one ulp on each finite endpoint.
    fn outward(lo: f64, hi: f64) -> Result<Self, String> {
        let lo_w = step_down(lo, 1);
        let hi_w = step_up(hi, 1);
        if !lo_w.is_finite() || !hi_w.is_finite() {
            return Err("interval overflowed finite f64 range".to_string());
        }
        Self::new(lo_w, hi_w)
    }

    /// Width `hi - lo`.
    #[must_use]
    pub fn width(self) -> f64 {
        (self.hi - self.lo).max(0.0)
    }

    /// Midpoint `(lo + hi) * 0.5`.
    #[must_use]
    pub fn midpoint(self) -> f64 {
        0.5 * (self.lo + self.hi)
    }

    /// Whether point `x` lies inside `[lo, hi]`.
    #[must_use]
    pub fn contains(self, x: f64) -> bool {
        x.is_finite() && x >= self.lo && x <= self.hi
    }

    /// Outward-rounded sum `self + other`.
    pub fn checked_add(self, other: Self) -> Result<Self, String> {
        Self::outward(self.lo + other.lo, self.hi + other.hi)
    }

    /// Outward-rounded difference `self - other`.
    pub fn checked_sub(self, other: Self) -> Result<Self, String> {
        Self::outward(self.lo - other.hi, self.hi - other.lo)
    }

    /// Outward-rounded product `self * other`.
    pub fn checked_mul(self, other: Self) -> Result<Self, String> {
        let products = [
            self.lo * other.lo,
            self.lo * other.hi,
            self.hi * other.lo,
            self.hi * other.hi,
        ];
        let min = products.iter().copied().fold(f64::INFINITY, f64::min);
        let max = products.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        Self::outward(min, max)
    }

    /// Outward-rounded square `self^2` (tight at zero crossings).
    pub fn sq(self) -> Result<Self, String> {
        let a = self.lo * self.lo;
        let b = self.hi * self.hi;
        let (lo, hi) = if self.lo <= 0.0 && 0.0 <= self.hi {
            (0.0, a.max(b))
        } else {
            (a.min(b), a.max(b))
        };
        Self::outward(lo, hi)
    }

    /// Outward-rounded quotient `self / other`, failing closed when `0 in other`.
    pub fn checked_div(self, other: Self) -> Result<Self, String> {
        if other.contains(0.0) {
            return Err("interval division by zero-containing divisor".to_string());
        }
        let quotients = [
            self.lo / other.lo,
            self.lo / other.hi,
            self.hi / other.lo,
            self.hi / other.hi,
        ];
        let min = quotients.iter().copied().fold(f64::INFINITY, f64::min);
        let max = quotients.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        Self::outward(min, max)
    }
}

/// Exportable chaos ensemble-divergence witness produced with interval arithmetic.
#[derive(Debug, Clone, PartialEq)]
pub struct IntervalWitness {
    /// Schema identifier (`numinous.interval-witness`).
    pub schema: &'static str,
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Stable witness identifier.
    pub id: String,
    /// Target dynamical system identifier (`logistic-map` or `henon`).
    pub system: String,
    /// Human-readable parameter summary.
    pub parameters: String,
    /// Initial x interval.
    pub initial_x: Interval64,
    /// Initial y interval (`[0, 0]` for 1D maps).
    pub initial_y: Interval64,
    /// Terminal x interval at `divergence_step` (or `max_steps`).
    pub final_x: Interval64,
    /// Terminal y interval at `divergence_step` (or `max_steps`).
    pub final_y: Interval64,
    /// First iteration index where enclosure width met or exceeded `threshold`, or `None`.
    pub divergence_step: Option<usize>,
    /// Iteration cap for the bounded enclosure run.
    pub max_steps: usize,
    /// Target width threshold triggering divergence detection.
    pub threshold: f64,
    /// Maximum coordinate width at termination.
    pub final_width: f64,
    /// Whether the enclosure reached `threshold` within `max_steps`.
    pub diverged: bool,
    /// Explicit epistemological scope disclaimer.
    pub scope_note: &'static str,
    /// Primary literature citations.
    pub citations: Vec<&'static str>,
    /// Canonical lowercase hex SHA-256 digest of the witness payload.
    pub digest: String,
}

impl IntervalWitness {
    /// Render a Lean 4 witness skeleton quoting the declared parameter box,
    /// outward-rounded interval endpoints, and [`INTERVAL_SCOPE_NOTE`].
    #[must_use]
    pub fn lean_statement(&self) -> String {
        let ident = self.id.replace('-', "_");
        let step_label = match self.divergence_step {
            Some(step) => format!("divergenceStep = some {step}"),
            None => format!("divergenceStep = none, maxSteps = {}", self.max_steps),
        };
        format!(
            "-- {}\n\
             -- system: {}, {}, {}, threshold = {:.17e}, digest = {}\n\
             theorem {ident}_enclosure :\n  \
             let initX := ({:.17e}, {:.17e});\n  \
             let initY := ({:.17e}, {:.17e});\n  \
             let finalX := ({:.17e}, {:.17e});\n  \
             let finalY := ({:.17e}, {:.17e});\n  \
             initX.1 <= initX.2 /\\ initY.1 <= initY.2 /\\ \
             finalX.1 <= finalX.2 /\\ finalY.1 <= finalY.2 := by\n  \
             -- inspect externally against a formalized interval arithmetic kernel\n  \
             sorry",
            self.scope_note,
            self.system,
            self.parameters,
            step_label,
            self.threshold,
            self.digest,
            self.initial_x.lo,
            self.initial_x.hi,
            self.initial_y.lo,
            self.initial_y.hi,
            self.final_x.lo,
            self.final_x.hi,
            self.final_y.lo,
            self.final_y.hi,
        )
    }
}

fn witness_digest(witness: &IntervalWitness) -> String {
    let payload = format!(
        "{INTERVAL_WITNESS_SCHEMA}:{INTERVAL_WITNESS_VERSION}|{}|{}|{}|{:.17e},{:.17e}|{:.17e},{:.17e}|{:.17e},{:.17e}|{:.17e},{:.17e}|{:?}|{}|{:.17e}",
        witness.id,
        witness.system,
        witness.parameters,
        witness.initial_x.lo,
        witness.initial_x.hi,
        witness.initial_y.lo,
        witness.initial_y.hi,
        witness.final_x.lo,
        witness.final_x.hi,
        witness.final_y.lo,
        witness.final_y.hi,
        witness.divergence_step,
        witness.max_steps,
        witness.threshold,
    );
    sha256_hex(&sha256_digest(payload.as_bytes()))
}

/// Certify the exact frame where a logistic ensemble `[x0 - half_width, x0 + half_width]`
/// under `x_{n+1} = r * x_n * (1 - x_n)` reaches `threshold`.
pub fn logistic_divergence_witness(
    r: f64,
    x0: f64,
    half_width: f64,
    threshold: f64,
    max_steps: usize,
) -> Result<IntervalWitness, String> {
    if !r.is_finite()
        || !x0.is_finite()
        || !half_width.is_finite()
        || half_width <= 0.0
        || !threshold.is_finite()
        || threshold <= 0.0
    {
        return Err("logistic interval parameters must be finite and positive".to_string());
    }
    let steps = max_steps.clamp(1, 256);
    let r_iv = Interval64::point(r)?;
    let one = Interval64::point(1.0)?;
    let initial_x = Interval64::new(x0 - half_width, x0 + half_width)?;
    let initial_y = Interval64::point(0.0)?;
    let mut x = initial_x;
    let mut diverged_at = None;
    for step in 1..=steps {
        // Exact interval image of unimodal f(y) = r * y * (1 - y) over y in [x.lo, x.hi]
        let eval_at = |pt: f64| -> Result<Interval64, String> {
            let p = Interval64::point(pt)?;
            r_iv.checked_mul(p)?.checked_mul(one.checked_sub(p)?)
        };
        let fa = eval_at(x.lo)?;
        let fb = eval_at(x.hi)?;
        let mut lo = fa.lo.min(fb.lo);
        let mut hi = fa.hi.max(fb.hi);
        if x.contains(0.5) {
            let f_mid = eval_at(0.5)?;
            lo = lo.min(f_mid.lo);
            hi = hi.max(f_mid.hi);
        }
        x = Interval64::new(lo, hi)?;
        if x.width() >= threshold {
            diverged_at = Some(step);
            break;
        }
    }
    let parameters = format!("r={r:.6}, x0={x0:.6}, half_width={half_width:.2e}");
    let zero_iv = Interval64::point(0.0)?;
    let width = x.width();
    let mut witness = IntervalWitness {
        schema: INTERVAL_WITNESS_SCHEMA,
        schema_version: INTERVAL_WITNESS_VERSION,
        id: "logistic-chaos-divergence".to_string(),
        system: "logistic-map".to_string(),
        parameters,
        initial_x,
        initial_y,
        final_x: x,
        final_y: zero_iv,
        divergence_step: diverged_at,
        max_steps: steps,
        threshold,
        final_width: width,
        diverged: diverged_at.is_some(),
        scope_note: INTERVAL_SCOPE_NOTE,
        citations: vec![
            "Moore (1966), Interval Analysis",
            "May (1976), Simple mathematical models with very complicated dynamics",
            "Tucker (2002), A Rigorous ODE Solver and Smale's 14th Problem",
        ],
        digest: String::new(),
    };
    witness.digest = witness_digest(&witness);
    Ok(witness)
}

/// Certify the exact frame where a Henon ensemble `(x0 +- hw, y0 +- hw)` under
/// `x_{n+1} = 1 - a * x_n^2 + y_n`, `y_{n+1} = b * x_n` exceeds `threshold`.
pub fn henon_divergence_witness(
    a: f64,
    b: f64,
    x0: f64,
    y0: f64,
    half_width: f64,
    threshold: f64,
    max_steps: usize,
) -> Result<IntervalWitness, String> {
    if !a.is_finite()
        || !b.is_finite()
        || !x0.is_finite()
        || !y0.is_finite()
        || !half_width.is_finite()
        || half_width <= 0.0
        || !threshold.is_finite()
        || threshold <= 0.0
    {
        return Err("henon interval parameters must be finite and positive".to_string());
    }
    let steps = max_steps.clamp(1, 256);
    let a_iv = Interval64::point(a)?;
    let b_iv = Interval64::point(b)?;
    let one = Interval64::point(1.0)?;
    let initial_x = Interval64::new(x0 - half_width, x0 + half_width)?;
    let initial_y = Interval64::new(y0 - half_width, y0 + half_width)?;
    let mut x = initial_x;
    let mut y = initial_y;
    let mut diverged_at = None;
    for step in 1..=steps {
        let next_x = one
            .checked_sub(a_iv.checked_mul(x.sq()?)?)?
            .checked_add(y)?;
        let next_y = b_iv.checked_mul(x)?;
        x = next_x;
        y = next_y;
        let width = x.width().max(y.width());
        if width >= threshold {
            diverged_at = Some(step);
            break;
        }
    }
    let parameters =
        format!("a={a:.6}, b={b:.6}, x0={x0:.6}, y0={y0:.6}, half_width={half_width:.2e}");
    let final_width = x.width().max(y.width());
    let mut witness = IntervalWitness {
        schema: INTERVAL_WITNESS_SCHEMA,
        schema_version: INTERVAL_WITNESS_VERSION,
        id: "henon-chaos-divergence".to_string(),
        system: "henon".to_string(),
        parameters,
        initial_x,
        initial_y,
        final_x: x,
        final_y: y,
        divergence_step: diverged_at,
        max_steps: steps,
        threshold,
        final_width,
        diverged: diverged_at.is_some(),
        scope_note: INTERVAL_SCOPE_NOTE,
        citations: vec![
            "Henon (1976), A two-dimensional mapping with a strange attractor",
            "Moore (1966), Interval Analysis",
            "Tucker (2002), A Rigorous ODE Solver and Smale's 14th Problem",
        ],
        digest: String::new(),
    };
    witness.digest = witness_digest(&witness);
    Ok(witness)
}

/// Canonical chaos divergence witnesses exposed to CLI/MCP oracle reporting.
#[must_use]
pub fn default_interval_witnesses() -> Vec<IntervalWitness> {
    let mut witnesses = Vec::new();
    if let Ok(logistic) = logistic_divergence_witness(3.99, 0.31, 1.0e-6, 0.1, 64) {
        witnesses.push(logistic);
    }
    if let Ok(henon) = henon_divergence_witness(1.4, 0.3, 0.1, 0.05, 1.0e-5, 0.1, 64) {
        witnesses.push(henon);
    }
    let _ = fmath::cos(0.0);
    witnesses
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval64_encloses_point_samples_and_rejects_bad_inputs() {
        assert!(Interval64::new(2.0, 1.0).is_err());
        assert!(Interval64::new(f64::NAN, 1.0).is_err());
        let a = Interval64::new(-2.0, 3.0).unwrap();
        let b = Interval64::new(1.5, 4.0).unwrap();
        let sum = a.checked_add(b).unwrap();
        let diff = a.checked_sub(b).unwrap();
        let prod = a.checked_mul(b).unwrap();
        let sq = a.sq().unwrap();
        assert_eq!(sq.lo, step_down(0.0, 1));
        for &x in &[-2.0, -0.5, 0.0, 1.25, 3.0] {
            assert!(sq.contains(x * x));
            for &y in &[1.5, 2.5, 4.0] {
                assert!(sum.contains(x + y));
                assert!(diff.contains(x - y));
                assert!(prod.contains(x * y));
            }
        }
        assert!(a.checked_div(Interval64::new(-1.0, 1.0).unwrap()).is_err());
        let q = a.checked_div(Interval64::new(2.0, 4.0).unwrap()).unwrap();
        assert!(q.contains(-2.0 / 2.0) && q.contains(3.0 / 2.0));
    }

    #[test]
    fn logistic_and_henon_witnesses_enclose_trajectories_and_detect_divergence() {
        let log_w = logistic_divergence_witness(3.99, 0.31, 1.0e-6, 0.1, 64).unwrap();
        assert!(log_w.diverged);
        let step = log_w.divergence_step.unwrap();
        assert!(
            (10..=30).contains(&step),
            "unexpected divergence step {step}"
        );

        // True corner points at the same step must lie strictly inside final_x.
        for delta in [-1.0e-6, 0.0, 1.0e-6] {
            let mut x = 0.31 + delta;
            for _ in 0..step {
                x = 3.99 * x * (1.0 - x);
            }
            assert!(
                log_w.final_x.contains(x),
                "logistic point {x} escaped final_x {:?}",
                log_w.final_x
            );
        }

        let henon_w = henon_divergence_witness(1.4, 0.3, 0.1, 0.05, 1.0e-5, 0.1, 64).unwrap();
        assert!(henon_w.diverged);
        let h_step = henon_w.divergence_step.unwrap();
        assert!((5..=40).contains(&h_step), "unexpected henon step {h_step}");
        for dx in [-1.0e-5, 1.0e-5] {
            for dy in [-1.0e-5, 1.0e-5] {
                let mut x = 0.1 + dx;
                let mut y = 0.05 + dy;
                for _ in 0..h_step {
                    let nx = 1.0 - 1.4 * x * x + y;
                    let ny = 0.3 * x;
                    x = nx;
                    y = ny;
                }
                assert!(henon_w.final_x.contains(x));
                assert!(henon_w.final_y.contains(y));
            }
        }
    }

    #[test]
    fn default_witnesses_are_deterministic_and_distinct_from_universal_proof() {
        let a = default_interval_witnesses();
        let b = default_interval_witnesses();
        assert_eq!(a, b);
        assert_eq!(a.len(), 2);
        for w in &a {
            assert_eq!(w.schema, INTERVAL_WITNESS_SCHEMA);
            assert_eq!(w.schema_version, INTERVAL_WITNESS_VERSION);
            assert_eq!(w.digest.len(), 64);
            assert!(w.scope_note.contains("not a universal proof"));
            let lean = w.lean_statement();
            assert!(lean.contains(w.scope_note));
            assert!(lean.contains(&w.system));
            assert!(lean.contains(&w.digest));
            assert!(lean.contains("theorem "));
            assert!(lean.contains("initX"));
            assert!(lean.contains("finalY"));
        }
    }
}

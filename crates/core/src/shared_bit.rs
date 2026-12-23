//! Shared-bit Euclidean tensor geometry core oracle and interval mapping.
//!
//! Reference: *Euclidean geometry in the asymptotic spectrum of tensors*
//! (November 24, 2026). In this idealized mathematical model, the modeled cost
//! of sharing one bit between two planar points `A` and `B` is their Euclidean
//! distance `d(A, B)`, and across three points `A`, `B`, `C` is half the
//! triangle's perimeter:
//!
//! ```text
//! cost(A, B)    = d(A, B)
//! cost(A, B, C) = 0.5 * (d(A, B) + d(B, C) + d(C, A))
//! ```
//!
//! Placing `C` anywhere on the closed segment `AB` keeps `cost(A, B, C) = d(A, B)`
//! (zero extra modeled cost, ratio `1:1`), even though interior points `C` are
//! geometrically distinct from both `A` and `B` ("same cost" is not "same point").
//! Moving `C` off the segment to the equilateral apex `(0.5, sqrt(3)/2)` over
//! the unit segment `A = (0, 0)`, `B = (1, 0)` raises the cost from `1.0` to
//! `1.5`, a `3:2` perfect fifth above the baseline.
//!
//! Scope boundary: this models an idealized asymptotic tensor-spectrum cost.
//! It is not a prediction about physical network throughput or latency, and it
//! is not a simulation of tensor contractions.

use crate::sound::ParametricSound;

/// Default numerical tolerance for exact fixture comparisons.
pub const DEFAULT_TOLERANCE: f64 = 1e-12;

/// First endpoint of the canonical unit segment `AB`.
pub const UNIT_A: Point2 = Point2 { x: 0.0, y: 0.0 };

/// Second endpoint of the canonical unit segment `AB`.
pub const UNIT_B: Point2 = Point2 { x: 1.0, y: 0.0 };

/// Explicit scope notice separating the idealized model from hardware claims.
pub const MODEL_SCOPE_NOTE: &str = "Idealized asymptotic tensor-spectrum cost model (half the \
    triangle perimeter for three points). Not physical network throughput, not latency, and not \
    a simulation of tensor contractions.";

/// A planar point `(x, y)` in Euclidean 2-space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate.
    pub y: f64,
}

impl Point2 {
    /// Construct a planar point `(x, y)`.
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// True when both coordinates are finite real numbers.
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    /// Euclidean distance `d(self, other)` computed via `hypot`.
    #[must_use]
    pub fn distance(self, other: Self) -> f64 {
        if !self.is_finite() || !other.is_finite() {
            return f64::NAN;
        }
        crate::fmath::hypot(self.x - other.x, self.y - other.y)
    }
}

/// Upper equilateral apex `(0.5, sqrt(3)/2)` over the canonical unit segment
/// [`UNIT_A`] to [`UNIT_B`], where every side has length `1.0` and the modeled
/// three-point cost is `1.5` (`3:2` ratio).
#[must_use]
pub fn equilateral_apex() -> Point2 {
    Point2::new(0.5, 3.0_f64.sqrt() * 0.5)
}

/// Idealized two-point modeled cost `d(a, b)`.
#[must_use]
pub fn two_point_cost(a: Point2, b: Point2) -> f64 {
    a.distance(b)
}

/// Idealized three-point modeled cost: half the perimeter of triangle `abc`,
/// `0.5 * (d(a, b) + d(b, c) + d(c, a))`.
///
/// By symmetry of addition, this is invariant under all 6 permutations of
/// `(a, b, c)`, and by the triangle inequality it is always at least `d(a, b)`.
#[must_use]
pub fn three_point_half_perimeter(a: Point2, b: Point2, c: Point2) -> f64 {
    let ab = a.distance(b);
    let bc = b.distance(c);
    let ca = c.distance(a);
    0.5 * (ab + bc + ca)
}

/// Extra modeled cost above the two-point baseline `d(a, b)`.
///
/// Zero on the closed segment `ab` and `0.5` at the unit equilateral apex.
#[must_use]
pub fn extra_cost(a: Point2, b: Point2, c: Point2) -> f64 {
    three_point_half_perimeter(a, b, c) - two_point_cost(a, b)
}

/// Modeled cost ratio `cost(a, b, c) / cost(a, b)`, or `None` if `a` and `b`
/// coincide or any coordinate is non-finite.
///
/// Equals `1.0` (`1:1` unison) on the closed segment `ab` and `1.5` (`3:2`
/// perfect fifth) at the equilateral apex.
#[must_use]
pub fn cost_ratio(a: Point2, b: Point2, c: Point2) -> Option<f64> {
    let base = two_point_cost(a, b);
    let triple = three_point_half_perimeter(a, b, c);
    if !base.is_finite() || !triple.is_finite() || base <= 0.0 {
        return None;
    }
    let ratio = triple / base;
    ratio.is_finite().then_some(ratio)
}

/// True when adding `c` incurs zero extra modeled cost within `tol`, i.e.,
/// `|cost(a, b, c) - d(a, b)| <= tol`.
///
/// This holds for EVERY point on the closed segment `ab`, including interior
/// points distinct from both `a` and `b`. Use [`is_duplicate_point`] and
/// [`is_distinct_zero_extra_point`] to distinguish "same cost" from "same point".
#[must_use]
pub fn same_cost_as_baseline(a: Point2, b: Point2, c: Point2, tol: f64) -> bool {
    if !tol.is_finite() || tol < 0.0 {
        return false;
    }
    let delta = extra_cost(a, b, c);
    delta.is_finite() && delta.abs() <= tol
}

/// True when `c` coincides with `a` or `b` within `tol`.
#[must_use]
pub fn is_duplicate_point(a: Point2, b: Point2, c: Point2, tol: f64) -> bool {
    if !tol.is_finite() || tol < 0.0 {
        return false;
    }
    let da = c.distance(a);
    let db = c.distance(b);
    (da.is_finite() && da <= tol) || (db.is_finite() && db <= tol)
}

/// True when `c` achieves the exact baseline cost (`same_cost_as_baseline`)
/// while remaining geometrically distinct from both `a` and `b`
/// (`!is_duplicate_point`), i.e., strictly in the interior of segment `ab`.
#[must_use]
pub fn is_distinct_zero_extra_point(a: Point2, b: Point2, c: Point2, tol: f64) -> bool {
    same_cost_as_baseline(a, b, c, tol) && !is_duplicate_point(a, b, c, tol)
}

/// Map the modeled cost ratio `cost(a, b, c) / d(a, b)` into a gentle two-voice
/// musical interval ([`ParametricSound`]) above `root_hz`.
///
/// On the closed segment `ab`, the ratio is `1.0` (`1:1` unison). At the
/// equilateral triangle, the ratio is `1.5` (`3:2` perfect fifth). Extreme
/// ratios are clamped to `[1.0, 4.0]` so audio stays within two octaves.
#[must_use]
pub fn interval_voice(a: Point2, b: Point2, c: Point2, root_hz: f32) -> Option<ParametricSound> {
    let ratio = cost_ratio(a, b, c)?.clamp(1.0, 4.0) as f32;
    ParametricSound::new(root_hz, ratio, 0.06)
}

#[cfg(test)]
mod tests {
    use super::{
        DEFAULT_TOLERANCE, MODEL_SCOPE_NOTE, Point2, UNIT_A, UNIT_B, cost_ratio, equilateral_apex,
        extra_cost, interval_voice, is_distinct_zero_extra_point, is_duplicate_point,
        same_cost_as_baseline, three_point_half_perimeter, two_point_cost,
    };

    #[test]
    fn unit_segment_baseline_and_collinear_interior_distinguish_same_cost_from_same_point() {
        assert!((two_point_cost(UNIT_A, UNIT_B) - 1.0).abs() <= DEFAULT_TOLERANCE);

        // Collinear interior points: same modeled cost (1.0), NOT duplicate points!
        for t in [0.05, 0.25, 0.5, 0.75, 0.95] {
            let c = Point2::new(t, 0.0);
            let cost = three_point_half_perimeter(UNIT_A, UNIT_B, c);
            assert!(
                (cost - 1.0).abs() <= DEFAULT_TOLERANCE,
                "interior t={t} cost={cost}"
            );
            assert!((cost_ratio(UNIT_A, UNIT_B, c).unwrap() - 1.0).abs() <= DEFAULT_TOLERANCE);
            assert!(same_cost_as_baseline(UNIT_A, UNIT_B, c, DEFAULT_TOLERANCE));
            assert!(
                !is_duplicate_point(UNIT_A, UNIT_B, c, DEFAULT_TOLERANCE),
                "interior point t={t} must not be classified as duplicate"
            );
            assert!(
                is_distinct_zero_extra_point(UNIT_A, UNIT_B, c, DEFAULT_TOLERANCE),
                "interior point t={t} has same cost while being a distinct point"
            );
            let voice = interval_voice(UNIT_A, UNIT_B, c, 220.0).expect("unison voice");
            assert!((voice.ratio() - 1.0).abs() < 1e-6);
        }

        // Duplicate endpoints: same cost AND duplicate point.
        for dup in [UNIT_A, UNIT_B] {
            assert!(
                (three_point_half_perimeter(UNIT_A, UNIT_B, dup) - 1.0).abs() <= DEFAULT_TOLERANCE
            );
            assert!(same_cost_as_baseline(
                UNIT_A,
                UNIT_B,
                dup,
                DEFAULT_TOLERANCE
            ));
            assert!(is_duplicate_point(UNIT_A, UNIT_B, dup, DEFAULT_TOLERANCE));
            assert!(!is_distinct_zero_extra_point(
                UNIT_A,
                UNIT_B,
                dup,
                DEFAULT_TOLERANCE
            ));
        }

        // Collinear exterior points are NOT on the closed segment AB: cost rises above 1.0.
        for x in [-0.5, 1.5] {
            let ext = Point2::new(x, 0.0);
            assert!(
                (three_point_half_perimeter(UNIT_A, UNIT_B, ext) - 1.5).abs() <= DEFAULT_TOLERANCE
            );
            assert!(!same_cost_as_baseline(
                UNIT_A,
                UNIT_B,
                ext,
                DEFAULT_TOLERANCE
            ));
        }
    }

    #[test]
    fn equilateral_triangle_raises_cost_to_exact_three_halves_and_perfect_fifth() {
        let apex = equilateral_apex();
        let mirrored = Point2::new(apex.x, -apex.y);
        for c in [apex, mirrored] {
            let cost = three_point_half_perimeter(UNIT_A, UNIT_B, c);
            assert!(
                (cost - 1.5).abs() <= DEFAULT_TOLERANCE,
                "equilateral half-perimeter must be 1.5, got {cost}"
            );
            assert!((extra_cost(UNIT_A, UNIT_B, c) - 0.5).abs() <= DEFAULT_TOLERANCE);
            let ratio = cost_ratio(UNIT_A, UNIT_B, c).expect("ratio");
            assert!(
                (ratio - 1.5).abs() <= DEFAULT_TOLERANCE,
                "equilateral ratio must be 3:2 (1.5), got {ratio}"
            );
            assert!(!same_cost_as_baseline(UNIT_A, UNIT_B, c, DEFAULT_TOLERANCE));
            let voice = interval_voice(UNIT_A, UNIT_B, c, 220.0).expect("fifth voice");
            assert!((voice.ratio() - 1.5).abs() < 1e-6);
            assert!((voice.root_hz() - 220.0).abs() < 1e-6);
        }
    }

    #[test]
    fn half_perimeter_is_invariant_under_all_six_permutations() {
        let a = Point2::new(-0.3, 0.4);
        let b = Point2::new(1.7, -0.2);
        let c = Point2::new(0.6, 1.25);
        let reference = three_point_half_perimeter(a, b, c);
        let permutations = [
            (a, b, c),
            (a, c, b),
            (b, a, c),
            (b, c, a),
            (c, a, b),
            (c, b, a),
        ];
        for (p, q, r) in permutations {
            let value = three_point_half_perimeter(p, q, r);
            assert!(
                (value - reference).abs() <= DEFAULT_TOLERANCE,
                "permutation mismatch: {value} vs {reference}"
            );
        }
    }

    #[test]
    fn triangle_inequality_lower_bound_holds_across_grid_and_non_finite_is_safe() {
        for ix in -5..=10 {
            for iy in -5..=5 {
                let c = Point2::new(f64::from(ix) * 0.2, f64::from(iy) * 0.2);
                let base = two_point_cost(UNIT_A, UNIT_B);
                let triple = three_point_half_perimeter(UNIT_A, UNIT_B, c);
                assert!(
                    triple + DEFAULT_TOLERANCE >= base,
                    "triangle inequality violated at {c:?}: {triple} < {base}"
                );
            }
        }
        let nan = Point2::new(f64::NAN, 0.0);
        assert!(two_point_cost(UNIT_A, nan).is_nan());
        assert!(cost_ratio(UNIT_A, UNIT_A, equilateral_apex()).is_none());
        assert!(cost_ratio(UNIT_A, UNIT_B, nan).is_none());
        assert!(!same_cost_as_baseline(
            UNIT_A,
            UNIT_B,
            nan,
            DEFAULT_TOLERANCE
        ));
        assert!(!is_duplicate_point(UNIT_A, UNIT_B, nan, DEFAULT_TOLERANCE));
        assert!(interval_voice(UNIT_A, UNIT_B, nan, 220.0).is_none());
        assert!(MODEL_SCOPE_NOTE.contains("Not physical network throughput"));
        assert!(MODEL_SCOPE_NOTE.contains("tensor contractions"));
    }
}

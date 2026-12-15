//! Independent bounded logistic-map attracting-cycle certifier and inspection helpers.
//!
//! For the quadratic logistic map `f(x) = r * x * (1 - x)` with derivative
//! `f'(x) = r * (1 - 2 * x)`, this module certifies only what finite
//! arithmetic and linear stability genuinely support for a specific parameter
//! `r` and fixed seed `x0`:
//!
//! - [`LogisticVerdict::AttractingFixed`] when an orbit settles on a fixed
//!   point with `|f'(x)| < 1 - LOGISTIC_STABILITY_MARGIN`.
//! - [`LogisticVerdict::AttractingCycle`] when an orbit settles on a minimal
//!   cycle of period `p >= 2` with `|prod_{k=0}^{p-1} f'(x_k)| < 1 - LOGISTIC_STABILITY_MARGIN`.
//! - [`LogisticVerdict::SpecialOrbit`] when the orbit closes on a periodic
//!   point whose linear multiplier is repelling or non-hyperbolic (for example
//!   `r = 4.0, x0 = 0.5 -> 1.0 -> 0.0` where `|f'(0)| = 4.0`), never
//!   mislabeling it as an attracting fixed point or generalizing from one `x0`.
//! - [`LogisticVerdict::NoShortCycleConfirmed`] when no short attracting cycle
//!   closes within the bounded iteration budget (chaotic parameters such as
//!   `r = 3.9`, near-threshold slow convergence such as `r = 3.0` or
//!   `r = 3.82843`, or insufficient burn-in budget).

/// Upper bound on burn-in iterations accepted by [`classify_logistic_orbit`].
pub const MAX_LOGISTIC_BURN_IN: usize = 20_000;

/// Upper bound on candidate cycle period checked by [`classify_logistic_orbit`].
pub const MAX_LOGISTIC_PERIOD: usize = 32;

/// Default burn-in iterations used for live room inspection.
pub const DEFAULT_LOGISTIC_BURN_IN: usize = 2_000;

/// Default maximum period checked during live room inspection.
pub const DEFAULT_LOGISTIC_MAX_PERIOD: usize = 16;

/// Default cycle closure tolerance for logistic certification.
pub const DEFAULT_LOGISTIC_TOL: f64 = 1e-9;

/// Safety margin below unity required to certify linear stability (`|m| < 1 - margin`).
pub const LOGISTIC_STABILITY_MARGIN: f64 = 1e-4;

/// Curated reference parameters covering fixed, period-4, period-3 island, and chaotic sea.
pub const BIFURCATION_REFERENCE_STOPS: [f64; 4] = [2.9, 3.5, 3.83, 3.9];

/// Zoom half-spans cycled during bifurcation inspection.
pub const BIFURCATION_ZOOM_SPANS: [f64; 4] = [0.40, 0.15, 0.04, 0.015];

/// One step of the logistic map `f(x) = r * x * (1 - x)`.
#[must_use]
pub fn logistic_step(r: f64, x: f64) -> f64 {
    r * x * (1.0 - x)
}

/// First derivative of the logistic map `f'(x) = r * (1 - 2 * x)`.
#[must_use]
pub fn logistic_derivative(r: f64, x: f64) -> f64 {
    r * (1.0 - 2.0 * x)
}

/// Deterministic starting point `x0` for a room variation seed.
///
/// Always `0.5` for seed `0` and fixed solely by `seed` (never mutated by
/// pointer moves or keyboard inputs).
#[must_use]
pub fn logistic_initial_x0(seed: u64) -> f64 {
    if seed == 0 {
        0.5
    } else {
        0.2 + (seed % 60) as f64 * 0.01
    }
}

/// Honest bounded classification of one logistic orbit `(r, x0)`.
#[derive(Debug, Clone, PartialEq)]
pub enum LogisticVerdict {
    /// Orbit converged to a linearly stable fixed point (`|f'(x)| < 1 - margin`).
    AttractingFixed {
        /// Fixed point `x`.
        x: f64,
        /// Linear multiplier `f'(x)`.
        multiplier: f64,
    },
    /// Orbit converged to a linearly stable minimal cycle of period `p >= 2`.
    AttractingCycle {
        /// Minimal period `p >= 2`.
        period: usize,
        /// Cycle points in forward iteration order (`f(points[k]) ~= points[(k + 1) % p]`),
        /// canonically rotated to start at the point nearest `0.5`.
        points: Vec<f64>,
        /// Cycle linear stability multiplier `prod_{k=0}^{p-1} f'(x_k)`.
        multiplier: f64,
    },
    /// Orbit closed onto a periodic point whose multiplier is NOT linearly attracting.
    ///
    /// For example, `r = 4.0, x0 = 0.5` lands on `1.0` then `0.0` where
    /// `|f'(0)| = 4.0 > 1.0`. This must never be mislabeled as an attracting
    /// fixed point or taken to represent generic initial seeds.
    SpecialOrbit {
        /// Minimal period of the closed cycle hit by this specific seed `x0`.
        period_hit: usize,
        /// Points along the hit cycle in forward iteration order.
        points: Vec<f64>,
        /// Linear stability multiplier `prod f'(x_k)` with `|multiplier| >= 1 - margin`.
        multiplier: f64,
        /// Deterministic short explanation of why attraction is not claimed.
        note: &'static str,
    },
    /// No short attracting cycle up to `max_period` was confirmed within the budget.
    NoShortCycleConfirmed {
        /// Minimum finite iterate seen in the post-burn observation tail.
        min_x: f64,
        /// Maximum finite iterate seen in the post-burn observation tail.
        max_x: f64,
        /// Total logistic iterations executed.
        steps_run: usize,
        /// Deterministic reason why no short cycle was certified.
        reason: &'static str,
    },
}

impl LogisticVerdict {
    /// Short monochrome-safe label describing the verdict for this single `(r, x0)`.
    #[must_use]
    pub fn compact_label(&self) -> String {
        match self {
            Self::AttractingFixed { x, .. } => format!("fixed x={x:.3}"),
            Self::AttractingCycle {
                period: 3, points, ..
            } if points.len() == 3 => {
                format!(
                    "p3 island {:.3}->{:.3}->{:.3}",
                    points[0], points[1], points[2]
                )
            }
            Self::AttractingCycle { period, points, .. } => {
                let head = points.first().copied().unwrap_or(0.0);
                format!("p{period} cycle x={head:.3}")
            }
            Self::SpecialOrbit {
                period_hit,
                multiplier,
                ..
            } => format!("special p{period_hit} repel |m|={:.2}", multiplier.abs()),
            Self::NoShortCycleConfirmed { .. } => "no short cycle confirmed".to_string(),
        }
    }
}

/// Certify whether the logistic orbit `(r, x0)` settles into a linearly
/// attracting cycle of period `1..=max_period` within `burn_in` steps.
///
/// The certifier requires:
/// 1. Tight closure `|x_{k + p} - x_k| < tol` across two consecutive full periods,
///    plus direct map residual `|f(points[k]) - points[(k + 1) % p]| < tol`.
/// 2. Minimality of `p` (no smaller `q < p` closes, and for `p >= 2` all cycle
///    points are pairwise separated by more than `10 * tol`).
/// 3. Linear stability `|prod_{k=0}^{p-1} f'(x_k)| < 1.0 - LOGISTIC_STABILITY_MARGIN`.
///    Closed orbits failing linear stability return [`LogisticVerdict::SpecialOrbit`].
#[must_use]
pub fn classify_logistic_orbit(
    r: f64,
    x0: f64,
    burn_in: usize,
    max_period: usize,
    tol: f64,
) -> LogisticVerdict {
    if !r.is_finite()
        || !x0.is_finite()
        || !(0.0..=4.0).contains(&r)
        || !(0.0..=1.0).contains(&x0)
        || !tol.is_finite()
        || tol <= 0.0
        || max_period == 0
    {
        return LogisticVerdict::NoShortCycleConfirmed {
            min_x: if x0.is_finite() { x0 } else { 0.0 },
            max_x: if x0.is_finite() { x0 } else { 0.0 },
            steps_run: 0,
            reason: "invalid_input",
        };
    }

    let burn = burn_in.min(MAX_LOGISTIC_BURN_IN);
    let max_p = max_period.min(MAX_LOGISTIC_PERIOD);
    let mut x = x0;
    let mut steps_run = 0usize;
    for _ in 0..burn {
        let next = logistic_step(r, x);
        steps_run += 1;
        if !next.is_finite() {
            return LogisticVerdict::NoShortCycleConfirmed {
                min_x: x,
                max_x: x,
                steps_run,
                reason: "non_finite_iterate",
            };
        }
        x = next;
    }

    let tail_len = max_p.saturating_mul(3).saturating_add(1);
    let mut tail = Vec::with_capacity(tail_len);
    tail.push(x);
    let mut min_x = x;
    let mut max_x = x;
    for _ in 1..tail_len {
        let next = logistic_step(r, x);
        steps_run += 1;
        if !next.is_finite() {
            return LogisticVerdict::NoShortCycleConfirmed {
                min_x,
                max_x,
                steps_run,
                reason: "non_finite_iterate",
            };
        }
        min_x = min_x.min(next);
        max_x = max_x.max(next);
        tail.push(next);
        x = next;
    }

    // Check candidate minimal periods p = 1..=max_p.
    // A genuine period-p closure must repeat across two full consecutive cycles
    // (2*p transitions) and keep all p points distinct when p >= 2.
    let separation_floor = (tol * 10.0).max(1e-12);
    for p in 1..=max_p {
        let closed = (0..(2 * p)).all(|k| (tail[k + p] - tail[k]).abs() < tol);
        if !closed {
            continue;
        }
        let mut points: Vec<f64> = tail[..p].to_vec();
        // Verify direct one-step residual of the cycle itself.
        let residual_ok = (0..p).all(|k| {
            let expected = points[(k + 1) % p];
            (logistic_step(r, points[k]) - expected).abs() < tol
        });
        if !residual_ok {
            continue;
        }
        // For p >= 2, require pairwise separation so a slowly drifting fixed point
        // cannot spoof a higher period.
        if p >= 2 {
            let distinct = (0..p)
                .all(|i| ((i + 1)..p).all(|j| (points[i] - points[j]).abs() > separation_floor));
            if !distinct {
                continue;
            }
            // Reject any multiple of an already-closed smaller period.
            let has_smaller = (1..p).any(|q| {
                p.is_multiple_of(q)
                    && (0..(2 * q)).all(|k| (tail[k + q] - tail[k]).abs() < separation_floor)
            });
            if has_smaller {
                continue;
            }
        }

        // Canonical rotation preserving forward iteration order: start at the point
        // closest to the critical point x = 0.5 so output is invariant to burn_in % p.
        let start = points
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                (*a - 0.5)
                    .abs()
                    .total_cmp(&(*b - 0.5).abs())
                    .then_with(|| a.total_cmp(b))
            })
            .map_or(0, |(idx, _)| idx);
        points.rotate_left(start);

        let multiplier = points
            .iter()
            .fold(1.0_f64, |acc, &pt| acc * logistic_derivative(r, pt));
        if !multiplier.is_finite() {
            return LogisticVerdict::NoShortCycleConfirmed {
                min_x,
                max_x,
                steps_run,
                reason: "non_finite_multiplier",
            };
        }

        if multiplier.abs() < 1.0 - LOGISTIC_STABILITY_MARGIN {
            return if p == 1 {
                LogisticVerdict::AttractingFixed {
                    x: points[0],
                    multiplier,
                }
            } else {
                LogisticVerdict::AttractingCycle {
                    period: p,
                    points,
                    multiplier,
                }
            };
        }

        return LogisticVerdict::SpecialOrbit {
            period_hit: p,
            points,
            multiplier,
            note: "closed on repelling or non-hyperbolic orbit from this x0; does not imply attraction",
        };
    }

    let reason = if burn < 64 {
        "insufficient_budget_or_no_short_cycle"
    } else {
        "no_short_attracting_cycle_within_budget"
    };
    LogisticVerdict::NoShortCycleConfirmed {
        min_x,
        max_x,
        steps_run,
        reason,
    }
}

/// Collect `count` consecutive logistic iterates after `burn_in` steps.
///
/// Used by frozen orbit stepping in the Bifurcation room so stepping
/// `n -> n + 1` walks the settled orbit in order. When a periodic orbit is
/// active, the sequence starts at the first post-burn iterate nearest `0.5`
/// within the first `DEFAULT_LOGISTIC_MAX_PERIOD` steps so period-3 stepping
/// begins cleanly at `~0.505 -> 0.957 -> 0.156 -> 0.505`.
#[must_use]
pub fn settled_orbit_steps(r: f64, x0: f64, burn_in: usize, count: usize) -> Vec<f64> {
    if count == 0 || !r.is_finite() || !x0.is_finite() {
        return Vec::new();
    }
    let count = count.min(256);
    let burn = burn_in.min(MAX_LOGISTIC_BURN_IN);
    let mut x = x0.clamp(0.0, 1.0);
    for _ in 0..burn {
        x = logistic_step(r, x);
        if !x.is_finite() {
            return Vec::new();
        }
    }
    // Align starting phase to the nearest-to-0.5 point within one short window
    // when the orbit has settled onto a short cycle.
    let align_window = DEFAULT_LOGISTIC_MAX_PERIOD;
    let mut probe = Vec::with_capacity(align_window + count);
    probe.push(x);
    for _ in 1..(align_window + count) {
        x = logistic_step(r, x);
        if !x.is_finite() {
            break;
        }
        probe.push(x);
    }
    let verdict = classify_logistic_orbit(
        r,
        x0,
        burn,
        DEFAULT_LOGISTIC_MAX_PERIOD,
        DEFAULT_LOGISTIC_TOL,
    );
    let start_offset = match verdict {
        LogisticVerdict::AttractingCycle { period, .. } if period <= align_window => (0..period)
            .min_by(|&a, &b| {
                (probe[a] - 0.5)
                    .abs()
                    .total_cmp(&(probe[b] - 0.5).abs())
                    .then_with(|| probe[a].total_cmp(&probe[b]))
            })
            .unwrap_or(0),
        _ => 0,
    };
    probe.into_iter().skip(start_offset).take(count).collect()
}

/// Interactive keyboard commands owned by the Bifurcation room.
///
/// Key decoding lives here rather than inside `rooms/bifurcation.rs` so room
/// mark-role scanning only sees drawn ASCII glyph literals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BifurcationCommand {
    /// Nudge inspected `r` downward (`,`).
    NudgeDown,
    /// Nudge inspected `r` upward (`.`).
    NudgeUp,
    /// Cycle curated reference `r` stops (`c`: 2.9, 3.5, 3.83, 3.9).
    CycleReference,
    /// Jump straight to the period-3 island at `r = 3.83` (`i`).
    JumpPeriodThree,
    /// Toggle nearby comparison parameter `r` (`v`).
    ToggleCompare,
    /// Cycle zoom half-span (`g`).
    CycleZoom,
    /// Freeze or unfreeze orbit stepping at `r` (`z`).
    ToggleFreeze,
    /// Advance frozen orbit by one iterate `n -> n + 1` (`t`).
    StepOrbit,
}

impl BifurcationCommand {
    /// Decode one ASCII keyboard key into a Bifurcation room command.
    #[must_use]
    pub const fn from_key(ch: char) -> Option<Self> {
        match ch.to_ascii_lowercase() {
            ',' => Some(Self::NudgeDown),
            '.' => Some(Self::NudgeUp),
            'c' => Some(Self::CycleReference),
            'i' => Some(Self::JumpPeriodThree),
            'v' => Some(Self::ToggleCompare),
            'g' => Some(Self::CycleZoom),
            'z' => Some(Self::ToggleFreeze),
            't' => Some(Self::StepOrbit),
            _ => None,
        }
    }

    /// True if `ch` is one of the non-colliding Bifurcation room keys.
    #[must_use]
    pub const fn accepts_key(ch: char) -> bool {
        Self::from_key(ch).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BifurcationCommand, DEFAULT_LOGISTIC_BURN_IN, DEFAULT_LOGISTIC_MAX_PERIOD,
        DEFAULT_LOGISTIC_TOL, LogisticVerdict, classify_logistic_orbit, logistic_derivative,
        logistic_initial_x0, logistic_step, settled_orbit_steps,
    };

    /// Independent host-arithmetic verification of a period-3 orbit using
    /// direct Newton refinement on g(x) = f^3(x) - x = 0 from x0 = 0.505.
    fn independent_period3_reference(r: f64) -> ([f64; 3], f64) {
        let mut x = 0.505_f64;
        for _ in 0..40 {
            let x1 = r * x * (1.0 - x);
            let x2 = r * x1 * (1.0 - x1);
            let x3 = r * x2 * (1.0 - x2);
            let d0 = r * (1.0 - 2.0 * x);
            let d1 = r * (1.0 - 2.0 * x1);
            let d2 = r * (1.0 - 2.0 * x2);
            let g = x3 - x;
            let dg = d0 * d1 * d2 - 1.0;
            x -= g / dg;
        }
        let x1 = r * x * (1.0 - x);
        let x2 = r * x1 * (1.0 - x1);
        let mult = (r * (1.0 - 2.0 * x)) * (r * (1.0 - 2.0 * x1)) * (r * (1.0 - 2.0 * x2));
        ([x, x1, x2], mult)
    }

    #[test]
    fn oracle_certifies_period_three_island_at_r_3_83_within_1e9() {
        let (expected_pts, expected_mult) = independent_period3_reference(3.83);
        let verdict = classify_logistic_orbit(
            3.83,
            0.5,
            DEFAULT_LOGISTIC_BURN_IN,
            DEFAULT_LOGISTIC_MAX_PERIOD,
            DEFAULT_LOGISTIC_TOL,
        );
        let LogisticVerdict::AttractingCycle {
            period,
            points,
            multiplier,
        } = verdict
        else {
            panic!("expected AttractingCycle at r=3.83, got {verdict:?}");
        };
        assert_eq!(period, 3);
        assert_eq!(points.len(), 3);
        // Check against independent Newton reference AND published numeric anchors:
        // ~0.5046664874, 0.9574165975, 0.1561493157.
        for (got, want) in points.iter().zip(expected_pts.iter()) {
            assert!(
                (got - want).abs() < 1e-9,
                "period-3 point mismatch: got={got:.12}, want={want:.12}"
            );
        }
        assert!((points[0] - 0.504_666_487_4).abs() < 1e-8);
        assert!((points[1] - 0.957_416_597_5).abs() < 1e-8);
        assert!((points[2] - 0.156_149_315_7).abs() < 1e-8);
        assert!(
            multiplier.abs() < 1.0,
            "multiplier must prove linear attraction: {multiplier}"
        );
        assert!((multiplier - expected_mult).abs() < 1e-8);
        assert!(
            (logistic_step(3.83, points[0]) - points[1]).abs() < 1e-12
                && (logistic_step(3.83, points[1]) - points[2]).abs() < 1e-12
                && (logistic_step(3.83, points[2]) - points[0]).abs() < 1e-12
        );

        // Frozen orbit stepping walks 0.505 -> 0.957 -> 0.156 -> 0.505.
        let steps = settled_orbit_steps(3.83, 0.5, DEFAULT_LOGISTIC_BURN_IN, 6);
        assert_eq!(steps.len(), 6);
        assert!((steps[0] - points[0]).abs() < 1e-9);
        assert!((steps[1] - points[1]).abs() < 1e-9);
        assert!((steps[2] - points[2]).abs() < 1e-9);
        assert!((steps[3] - points[0]).abs() < 1e-9);
    }

    #[test]
    fn oracle_certifies_fixed_point_at_r_2_9_and_period_four_at_r_3_5() {
        let fixed = classify_logistic_orbit(
            2.9,
            0.5,
            DEFAULT_LOGISTIC_BURN_IN,
            DEFAULT_LOGISTIC_MAX_PERIOD,
            DEFAULT_LOGISTIC_TOL,
        );
        let LogisticVerdict::AttractingFixed { x, multiplier } = fixed else {
            panic!("expected AttractingFixed at r=2.9, got {fixed:?}");
        };
        let exact_fixed = 19.0 / 29.0;
        assert!(
            (x - exact_fixed).abs() < 1e-9,
            "got={x:.12}, want={exact_fixed:.12}"
        );
        // f'(1 - 1/r) = 2 - r = -0.9.
        assert!((multiplier - (-0.9)).abs() < 1e-8, "m={multiplier}");

        let p4 = classify_logistic_orbit(
            3.5,
            0.5,
            DEFAULT_LOGISTIC_BURN_IN,
            DEFAULT_LOGISTIC_MAX_PERIOD,
            DEFAULT_LOGISTIC_TOL,
        );
        let LogisticVerdict::AttractingCycle {
            period,
            points,
            multiplier,
        } = p4
        else {
            panic!("expected period-4 AttractingCycle at r=3.5, got {p4:?}");
        };
        assert_eq!(period, 4);
        assert_eq!(points.len(), 4);
        assert!(multiplier.abs() < 1.0, "p4 multiplier={multiplier}");
        for k in 0..4 {
            assert!((logistic_step(3.5, points[k]) - points[(k + 1) % 4]).abs() < 1e-9);
        }
    }

    #[test]
    fn oracle_rejects_r_4_x0_half_as_attracting_and_contrasts_with_x0_0_3() {
        // r = 4.0, x0 = 0.5 lands on 1.0 -> 0.0 in 2 steps where |f'(0)| = 4.0 > 1 (repelling!).
        let special = classify_logistic_orbit(
            4.0,
            0.5,
            DEFAULT_LOGISTIC_BURN_IN,
            DEFAULT_LOGISTIC_MAX_PERIOD,
            DEFAULT_LOGISTIC_TOL,
        );
        let LogisticVerdict::SpecialOrbit {
            period_hit,
            points,
            multiplier,
            ..
        } = special
        else {
            panic!("r=4.0, x0=0.5 must classify as SpecialOrbit, NOT AttractingFixed: {special:?}");
        };
        assert_eq!(period_hit, 1);
        assert_eq!(points, vec![0.0]);
        assert!((multiplier - 4.0).abs() < 1e-12);
        assert!((logistic_derivative(4.0, 0.0) - 4.0).abs() < 1e-12);

        // Generic seed x0 = 0.3 at r = 4.0 does NOT collapse to 0; bounded observation confirms no short cycle.
        let generic = classify_logistic_orbit(
            4.0,
            0.3,
            DEFAULT_LOGISTIC_BURN_IN,
            DEFAULT_LOGISTIC_MAX_PERIOD,
            DEFAULT_LOGISTIC_TOL,
        );
        assert!(
            matches!(generic, LogisticVerdict::NoShortCycleConfirmed { .. }),
            "r=4.0, x0=0.3 must report NoShortCycleConfirmed, got {generic:?}"
        );
    }

    #[test]
    fn oracle_reports_no_short_cycle_for_chaos_near_threshold_and_low_budget() {
        // Chaotic parameter r = 3.9: bounded finite observation confirms no short cycle.
        let chaotic = classify_logistic_orbit(
            3.9,
            0.5,
            DEFAULT_LOGISTIC_BURN_IN,
            DEFAULT_LOGISTIC_MAX_PERIOD,
            DEFAULT_LOGISTIC_TOL,
        );
        assert!(
            matches!(chaotic, LogisticVerdict::NoShortCycleConfirmed { .. }),
            "r=3.9 must report NoShortCycleConfirmed, got {chaotic:?}"
        );

        // Near-threshold slow convergence at r = 3.0 (period-doubling threshold, f'(2/3) = -1):
        let at_pd = classify_logistic_orbit(
            3.0,
            0.5,
            DEFAULT_LOGISTIC_BURN_IN,
            DEFAULT_LOGISTIC_MAX_PERIOD,
            DEFAULT_LOGISTIC_TOL,
        );
        assert!(
            !matches!(
                at_pd,
                LogisticVerdict::AttractingFixed { .. } | LogisticVerdict::AttractingCycle { .. }
            ),
            "r=3.0 must never be certified as an attracting cycle, got {at_pd:?}"
        );

        // Near tangent bifurcation threshold r = 3.82843 (1 + sqrt(8) ~= 3.8284271247):
        // Under a modest burn-in (e.g. 200 steps) convergence is too slow to certify.
        let near_tangent_modest =
            classify_logistic_orbit(3.82843, 0.5, 200, DEFAULT_LOGISTIC_MAX_PERIOD, 1e-9);
        assert!(
            matches!(
                near_tangent_modest,
                LogisticVerdict::NoShortCycleConfirmed { .. }
            ),
            "r=3.82843 with modest budget must not fabricate convergence, got {near_tangent_modest:?}"
        );

        // Insufficient iteration budget on known attracting parameters (r = 2.9 and r = 3.83):
        let low_fixed = classify_logistic_orbit(2.9, 0.5, 5, DEFAULT_LOGISTIC_MAX_PERIOD, 1e-9);
        assert!(
            matches!(low_fixed, LogisticVerdict::NoShortCycleConfirmed { .. }),
            "burn_in=5 at r=2.9 must report NoShortCycleConfirmed, got {low_fixed:?}"
        );
        let low_p3 = classify_logistic_orbit(3.83, 0.5, 5, DEFAULT_LOGISTIC_MAX_PERIOD, 1e-9);
        assert!(
            matches!(low_p3, LogisticVerdict::NoShortCycleConfirmed { .. }),
            "burn_in=5 at r=3.83 must report NoShortCycleConfirmed, got {low_p3:?}"
        );
    }

    #[test]
    fn initial_x0_is_deterministic_and_command_keys_decode_cleanly() {
        assert_eq!(logistic_initial_x0(0), 0.5);
        assert!((logistic_initial_x0(7) - 0.27).abs() < 1e-12);
        for key in [',', '.', 'c', 'i', 'v', 'g', 'z', 't', 'I', 'Z', 'T'] {
            assert!(BifurcationCommand::accepts_key(key), "key {key:?}");
        }
        for reserved in [
            'q', 'm', 'n', 'p', 'e', 'r', 'k', 'j', 'l', 'w', 's', 'a', 'd',
        ] {
            assert!(
                !BifurcationCommand::accepts_key(reserved),
                "reserved {reserved:?}"
            );
        }
    }
}

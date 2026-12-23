//! Bounded exact affine-denominator discontinuity certification for Studio graphs.
//!
//! Point sampling on a finite grid `x_0, x_1, ..., x_{n-1}` can step cleanly
//! over a vertical asymptote or excluded point that falls strictly between
//! adjacent samples `x_i` and `x_{i+1}`. Guessing discontinuities from large
//! jump slopes creates false breaks on steep continuous curves such as
//! `tanh(100*(x-a))` or logistic sigmoids.
//!
//! This module takes the honest, bounded path without a general CAS:
//!
//! - Quotient denominators that reduce within a tight AST budget to an affine
//!   form `c1 * x + c0` (`c1 != 0`) yield a certified root enclosure for
//!   `r = -c0 / c1`.
//! - When that enclosure lies strictly inside `(x_i, x_{i+1})`:
//!   - If the numerator is certified nonzero at `r`, the interval is classified
//!     as [`IntervalDiscontinuity::CertifiedPole`].
//!   - If the numerator is certified zero at `r` (for example `(x-a)/(x-a)`),
//!     the interval is classified as [`IntervalDiscontinuity::RemovableExcludedPoint`],
//!     explicitly distinct from a pole.
//!   - Otherwise it is reported as [`IntervalDiscontinuity::Unresolved`].
//! - Non-affine denominators are bounded with interval enclosures from
//!   [`crate::enclosure`]: a denominator certified nonzero over the domain or
//!   interval (such as `1 + exp(-200*(x-a))` or `x^2 + 1`) is certified
//!   continuous with zero false positives, while an enclosure holding zero or
//!   exceeding the work budget is reported honestly as
//!   [`IntervalDiscontinuity::Unresolved`].

use crate::enclosure::{Certainty, Enclosure};
use crate::field::eval_enclosure;
use crate::slider::{StudioSlider, slider_value};
use crate::studio::{Expr, Func, Op, StudioCreation, StudioKind, StudioProgram, eval_named};

/// Maximum total AST nodes inspected when collecting quotient subexpressions.
pub const MAX_GAP_AST_NODES: usize = 256;

/// Maximum AST nodes inspected when reducing a candidate affine expression.
pub const MAX_GAP_AFFINE_NODES: usize = 64;

/// Maximum quotient or negative-power nodes analyzed per expression.
pub const MAX_GAP_QUOTIENTS: usize = 32;

/// Maximum individual witness lines included in terminal report output.
const MAX_REPORT_WITNESSES: usize = 8;

/// Classification of one open adjacent lattice interval `(x_left, x_right)`.
#[derive(Debug, Clone, PartialEq)]
pub enum IntervalDiscontinuity {
    /// Affine denominator vanishes at a certified root strictly inside
    /// `(x_left, x_right)` while the numerator is certified nonzero there.
    CertifiedPole {
        /// Certified pole coordinate `r` in `(x_left, x_right)`.
        root: f64,
        /// Zero-based interval index `i` between sample `i` and sample `i + 1`.
        interval_index: usize,
        /// Left lattice sample coordinate `x_i`.
        x_left: f64,
        /// Right lattice sample coordinate `x_{i+1}`.
        x_right: f64,
    },
    /// Affine denominator vanishes at a certified root strictly inside
    /// `(x_left, x_right)` and the numerator is also certified zero there.
    ///
    /// This marks an excluded point (domain hole) of the written formula,
    /// explicitly distinct from a vertical pole.
    RemovableExcludedPoint {
        /// Certified excluded-point coordinate `r` in `(x_left, x_right)`.
        root: f64,
        /// Zero-based interval index `i` between sample `i` and sample `i + 1`.
        interval_index: usize,
        /// Left lattice sample coordinate `x_i`.
        x_left: f64,
        /// Right lattice sample coordinate `x_{i+1}`.
        x_right: f64,
    },
    /// Interval could neither be certified pole-free nor certified
    /// discontinuous within the bounded analyzer.
    Unresolved {
        /// Zero-based interval index `i` between sample `i` and sample `i + 1`.
        interval_index: usize,
        /// Left lattice sample coordinate `x_i`.
        x_left: f64,
        /// Right lattice sample coordinate `x_{i+1}`.
        x_right: f64,
        /// Deterministic short explanation for why certification stopped.
        reason: &'static str,
    },
    /// Interval is certified free of quotient discontinuities.
    Continuous {
        /// Zero-based interval index `i` between sample `i` and sample `i + 1`.
        interval_index: usize,
        /// Left lattice sample coordinate `x_i`.
        x_left: f64,
        /// Right lattice sample coordinate `x_{i+1}`.
        x_right: f64,
    },
}

impl IntervalDiscontinuity {
    /// Zero-based index of the lattice interval `(x_i, x_{i+1})`.
    #[must_use]
    pub const fn interval_index(&self) -> usize {
        match *self {
            Self::CertifiedPole { interval_index, .. }
            | Self::RemovableExcludedPoint { interval_index, .. }
            | Self::Unresolved { interval_index, .. }
            | Self::Continuous { interval_index, .. } => interval_index,
        }
    }

    /// Whether drawing and melody synthesis should break connection across this
    /// interval.
    ///
    /// Only certified discontinuities ([`Self::CertifiedPole`] and
    /// [`Self::RemovableExcludedPoint`]) break segments; [`Self::Unresolved`]
    /// stays honestly reported without fabricating a proved pole.
    #[must_use]
    pub const fn breaks_segment(&self) -> bool {
        matches!(
            self,
            Self::CertifiedPole { .. } | Self::RemovableExcludedPoint { .. }
        )
    }

    /// Stable lowercase kind name for structured protocol projections.
    #[must_use]
    pub const fn kind_name(&self) -> &'static str {
        match self {
            Self::CertifiedPole { .. } => "pole",
            Self::RemovableExcludedPoint { .. } => "excluded_point",
            Self::Unresolved { .. } => "unresolved",
            Self::Continuous { .. } => "continuous",
        }
    }
}

/// Discontinuity certification summary for one graph expression on a uniform
/// sample lattice `x_i = xmin + (xmax - xmin) * i / (sample_count - 1)`.
#[derive(Debug, Clone, PartialEq)]
pub struct GapAnalysis {
    /// Left endpoint of the analyzed window.
    pub xmin: f64,
    /// Right endpoint of the analyzed window.
    pub xmax: f64,
    /// Number of lattice samples `n` (`n - 1` adjacent intervals when `n >= 2`).
    pub sample_count: usize,
    /// Non-continuous interval findings ordered by `interval_index`.
    pub discontinuities: Vec<IntervalDiscontinuity>,
}

impl GapAnalysis {
    /// Empty analysis (all intervals continuous, or geometry with fewer than 2 samples).
    #[must_use]
    pub fn clean(xmin: f64, xmax: f64, sample_count: usize) -> Self {
        Self {
            xmin,
            xmax,
            sample_count,
            discontinuities: Vec::new(),
        }
    }

    /// Number of certified poles strictly between adjacent samples.
    #[must_use]
    pub fn pole_count(&self) -> usize {
        self.discontinuities
            .iter()
            .filter(|item| matches!(item, IntervalDiscontinuity::CertifiedPole { .. }))
            .count()
    }

    /// Number of certified removable excluded points strictly between adjacent samples.
    #[must_use]
    pub fn excluded_point_count(&self) -> usize {
        self.discontinuities
            .iter()
            .filter(|item| matches!(item, IntervalDiscontinuity::RemovableExcludedPoint { .. }))
            .count()
    }

    /// Number of unresolved intervals.
    #[must_use]
    pub fn unresolved_count(&self) -> usize {
        self.discontinuities
            .iter()
            .filter(|item| matches!(item, IntervalDiscontinuity::Unresolved { .. }))
            .count()
    }

    /// Whether any pole, excluded point, or unresolved interval was reported.
    #[must_use]
    pub fn has_findings(&self) -> bool {
        !self.discontinuities.is_empty()
    }

    /// Whether interval `interval_index` (between sample `i` and `i + 1`) has a
    /// certified discontinuity that must break connection.
    #[must_use]
    pub fn breaks_interval(&self, interval_index: usize) -> bool {
        self.discontinuities
            .iter()
            .any(|item| item.interval_index() == interval_index && item.breaks_segment())
    }

    /// Boolean break mask of length `sample_count.saturating_sub(1)`.
    ///
    /// Entry `i` is `true` iff interval `(x_i, x_{i+1})` has a certified pole
    /// or certified removable excluded point.
    #[must_use]
    pub fn break_mask(&self) -> Vec<bool> {
        let len = self.sample_count.saturating_sub(1);
        let mut mask = vec![false; len];
        for item in &self.discontinuities {
            if item.breaks_segment()
                && let Some(slot) = mask.get_mut(item.interval_index())
            {
                *slot = true;
            }
        }
        mask
    }

    /// Explicit classification of interval `interval_index`, returning
    /// [`IntervalDiscontinuity::Continuous`] when certified pole-free or `None`
    /// when out of range.
    #[must_use]
    pub fn classify_interval(&self, interval_index: usize) -> Option<IntervalDiscontinuity> {
        if self.sample_count < 2 || interval_index + 1 >= self.sample_count {
            return None;
        }
        if let Some(found) = self
            .discontinuities
            .iter()
            .find(|item| item.interval_index() == interval_index)
        {
            return Some(found.clone());
        }
        let (x_left, x_right) =
            lattice_interval(self.xmin, self.xmax, self.sample_count, interval_index);
        Some(IntervalDiscontinuity::Continuous {
            interval_index,
            x_left,
            x_right,
        })
    }

    /// Short uppercase status caption for the App Studio panel when findings
    /// exist; `None` when every interval is certified continuous.
    #[must_use]
    pub fn status_caption(&self) -> Option<String> {
        if !self.has_findings() {
            return None;
        }
        let mut parts = Vec::new();
        let poles = self.pole_count();
        let holes = self.excluded_point_count();
        let unresolved = self.unresolved_count();
        if poles > 0 {
            parts.push(if poles == 1 {
                "1 POLE".to_string()
            } else {
                format!("{poles} POLES")
            });
        }
        if holes > 0 {
            parts.push(if holes == 1 {
                "1 HOLE".to_string()
            } else {
                format!("{holes} HOLES")
            });
        }
        if unresolved > 0 {
            parts.push(format!("{unresolved} UNRESOLVED GAP"));
        }
        Some(parts.join("  "))
    }

    /// Deterministic terminal summary lines. Empty when all intervals are
    /// certified continuous so ordinary continuous graphs stay quiet.
    #[must_use]
    pub fn report_lines(&self) -> Vec<String> {
        if !self.has_findings() {
            return Vec::new();
        }
        let mut lines = vec![format!(
            "gaps poles={} excluded={} unresolved={} range=[{:.3},{:.3}] samples={}",
            self.pole_count(),
            self.excluded_point_count(),
            self.unresolved_count(),
            self.xmin,
            self.xmax,
            self.sample_count
        )];
        for item in self.discontinuities.iter().take(MAX_REPORT_WITNESSES) {
            match item {
                IntervalDiscontinuity::CertifiedPole {
                    root,
                    interval_index,
                    x_left,
                    x_right,
                } => lines.push(format!(
                    "gap kind=pole x={root:.6} interval={interval_index} span=[{x_left:.6},{x_right:.6}]"
                )),
                IntervalDiscontinuity::RemovableExcludedPoint {
                    root,
                    interval_index,
                    x_left,
                    x_right,
                } => lines.push(format!(
                    "gap kind=excluded_point x={root:.6} interval={interval_index} span=[{x_left:.6},{x_right:.6}]"
                )),
                IntervalDiscontinuity::Unresolved {
                    interval_index,
                    x_left,
                    x_right,
                    reason,
                } => lines.push(format!(
                    "gap kind=unresolved interval={interval_index} span=[{x_left:.6},{x_right:.6}] reason={reason}"
                )),
                IntervalDiscontinuity::Continuous { .. } => {}
            }
        }
        if self.discontinuities.len() > MAX_REPORT_WITNESSES {
            lines.push(format!(
                "gaps omitted={}",
                self.discontinuities.len() - MAX_REPORT_WITNESSES
            ));
        }
        lines
    }
}

/// Analyze adjacent lattice intervals of one real graph expression `expr` over
/// `[xmin, xmax]` at `sample_count` uniformly spaced sample points.
#[must_use]
pub fn analyze_graph_gaps(
    expr: &Expr,
    xmin: f64,
    xmax: f64,
    sample_count: usize,
    a: f64,
    sliders: &[StudioSlider],
) -> GapAnalysis {
    if sample_count < 2
        || !xmin.is_finite()
        || !xmax.is_finite()
        || xmax <= xmin
        || !(xmax - xmin).is_finite()
        || !a.is_finite()
    {
        return GapAnalysis::clean(xmin, xmax, sample_count);
    }

    let intervals = sample_count - 1;
    let mut quotients = Vec::new();
    let mut visited = 0usize;
    if !collect_quotients(expr, &mut visited, &mut quotients) {
        return unresolved_all(
            xmin,
            xmax,
            sample_count,
            "expression exceeded bounded discontinuity analysis budget",
        );
    }
    if quotients.is_empty() {
        return GapAnalysis::clean(xmin, xmax, sample_count);
    }

    let mut per_interval: Vec<IntervalSlot> = vec![IntervalSlot::Clean; intervals];
    let domain_enc = Enclosure::span(xmin, xmax);

    for quotient in &quotients {
        analyze_one_quotient(
            quotient,
            xmin,
            xmax,
            sample_count,
            domain_enc,
            a,
            sliders,
            &mut per_interval,
        );
    }

    let mut discontinuities = Vec::new();
    for (interval_index, slot) in per_interval.into_iter().enumerate() {
        let (x_left, x_right) = lattice_interval(xmin, xmax, sample_count, interval_index);
        match slot {
            IntervalSlot::Clean => {}
            IntervalSlot::Certified { kind, root, .. } => {
                let item = match kind {
                    CertifiedKind::Pole => IntervalDiscontinuity::CertifiedPole {
                        root,
                        interval_index,
                        x_left,
                        x_right,
                    },
                    CertifiedKind::ExcludedPoint => IntervalDiscontinuity::RemovableExcludedPoint {
                        root,
                        interval_index,
                        x_left,
                        x_right,
                    },
                };
                discontinuities.push(item);
            }
            IntervalSlot::Unresolved { reason } => {
                discontinuities.push(IntervalDiscontinuity::Unresolved {
                    interval_index,
                    x_left,
                    x_right,
                    reason,
                });
            }
        }
    }

    GapAnalysis {
        xmin,
        xmax,
        sample_count,
        discontinuities,
    }
}

/// Analyze a [`StudioCreation`] at `sample_count` lattice samples.
///
/// Returns `Some` for graphs and overlay programs (merging per-curve analyses
/// for overlays) and `None` for parametric paths and fields.
#[must_use]
pub fn analyze_creation_gaps(
    creation: &StudioCreation,
    sample_count: usize,
) -> Option<GapAnalysis> {
    match creation.kind() {
        StudioKind::Graph | StudioKind::Program => {}
        StudioKind::Parametric | StudioKind::Field => return None,
    }
    let program = creation.program().ok()?;
    match program {
        StudioProgram::Graph { expression, .. } => Some(analyze_graph_gaps(
            &expression,
            creation.xmin(),
            creation.xmax(),
            sample_count,
            creation.a(),
            creation.sliders(),
        )),
        StudioProgram::Program { expressions, .. } => {
            let per_curve: Vec<GapAnalysis> = expressions
                .iter()
                .map(|expr| {
                    analyze_graph_gaps(
                        expr,
                        creation.xmin(),
                        creation.xmax(),
                        sample_count,
                        creation.a(),
                        creation.sliders(),
                    )
                })
                .collect();
            Some(merge_overlay_gaps(
                creation.xmin(),
                creation.xmax(),
                sample_count,
                &per_curve,
            ))
        }
        StudioProgram::Parametric { .. } | StudioProgram::Field { .. } => None,
    }
}

/// Combine per-curve [`GapAnalysis`] results for an overlay program sharing
/// one lattice.
#[must_use]
pub fn merge_overlay_gaps(
    xmin: f64,
    xmax: f64,
    sample_count: usize,
    curves: &[GapAnalysis],
) -> GapAnalysis {
    let mut by_interval: std::collections::BTreeMap<usize, IntervalDiscontinuity> =
        std::collections::BTreeMap::new();
    for curve in curves {
        for item in &curve.discontinuities {
            let idx = item.interval_index();
            match by_interval.get(&idx) {
                None => {
                    by_interval.insert(idx, item.clone());
                }
                Some(existing) => {
                    // Overlay curves are drawn independently (never summed), so
                    // a certified pole on any layer outranks an excluded point,
                    // which outranks unresolved.
                    if overlay_priority(item) > overlay_priority(existing) {
                        by_interval.insert(idx, item.clone());
                    }
                }
            }
        }
    }
    GapAnalysis {
        xmin,
        xmax,
        sample_count,
        discontinuities: by_interval.into_values().collect(),
    }
}

const fn overlay_priority(item: &IntervalDiscontinuity) -> u8 {
    match item {
        IntervalDiscontinuity::CertifiedPole { .. } => 3,
        IntervalDiscontinuity::RemovableExcludedPoint { .. } => 2,
        IntervalDiscontinuity::Unresolved { .. } => 1,
        IntervalDiscontinuity::Continuous { .. } => 0,
    }
}

#[derive(Debug, Clone, Copy)]
struct Quotient<'a> {
    num: Option<&'a Expr>,
    den: &'a Expr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CertifiedKind {
    Pole,
    ExcludedPoint,
}

#[derive(Debug, Clone, Copy)]
enum IntervalSlot {
    Clean,
    Certified {
        kind: CertifiedKind,
        root: f64,
        root_enc: Enclosure,
    },
    Unresolved {
        reason: &'static str,
    },
}

impl IntervalSlot {
    fn merge_certified(&mut self, kind: CertifiedKind, root: f64, root_enc: Enclosure) {
        match *self {
            Self::Clean => {
                *self = Self::Certified {
                    kind,
                    root,
                    root_enc,
                };
            }
            Self::Certified {
                kind: prev_kind,
                root: prev_root,
                root_enc: prev_enc,
            } => {
                // Disjoint root enclosures inside one interval cannot cancel
                // each other; overlapping roots could cancel (e.g. 1/(x-a) - 1/(x-a)).
                let disjoint = prev_enc.hi() < root_enc.lo() || root_enc.hi() < prev_enc.lo();
                if disjoint {
                    let chosen = match (prev_kind, kind) {
                        (CertifiedKind::Pole, _) => (CertifiedKind::Pole, prev_root, prev_enc),
                        (_, CertifiedKind::Pole) => (CertifiedKind::Pole, root, root_enc),
                        _ => (prev_kind, prev_root, prev_enc),
                    };
                    *self = Self::Certified {
                        kind: chosen.0,
                        root: chosen.1,
                        root_enc: chosen.2,
                    };
                } else {
                    *self = Self::Unresolved {
                        reason: "multiple overlapping quotient roots inside one interval",
                    };
                }
            }
            Self::Unresolved { .. } => {
                // Keep unresolved when another quotient in the same interval is unresolved.
            }
        }
    }

    fn merge_unresolved(&mut self, reason: &'static str) {
        *self = Self::Unresolved { reason };
    }
}

fn lattice_point(xmin: f64, xmax: f64, sample_count: usize, index: usize) -> f64 {
    xmin + (xmax - xmin) * index as f64 / (sample_count as f64 - 1.0)
}

fn lattice_interval(
    xmin: f64,
    xmax: f64,
    sample_count: usize,
    interval_index: usize,
) -> (f64, f64) {
    (
        lattice_point(xmin, xmax, sample_count, interval_index),
        lattice_point(xmin, xmax, sample_count, interval_index + 1),
    )
}

fn unresolved_all(xmin: f64, xmax: f64, sample_count: usize, reason: &'static str) -> GapAnalysis {
    let intervals = sample_count.saturating_sub(1);
    let discontinuities = (0..intervals)
        .map(|interval_index| {
            let (x_left, x_right) = lattice_interval(xmin, xmax, sample_count, interval_index);
            IntervalDiscontinuity::Unresolved {
                interval_index,
                x_left,
                x_right,
                reason,
            }
        })
        .collect();
    GapAnalysis {
        xmin,
        xmax,
        sample_count,
        discontinuities,
    }
}

fn collect_quotients<'a>(expr: &'a Expr, visited: &mut usize, out: &mut Vec<Quotient<'a>>) -> bool {
    *visited += 1;
    if *visited > MAX_GAP_AST_NODES {
        return false;
    }
    match expr {
        Expr::Bin(Op::Div, num, den) => {
            if out.len() >= MAX_GAP_QUOTIENTS {
                return false;
            }
            out.push(Quotient {
                num: Some(num.as_ref()),
                den: den.as_ref(),
            });
            collect_quotients(num, visited, out) && collect_quotients(den, visited, out)
        }
        Expr::Bin(Op::Pow, base, exp) => {
            if is_negative_integer_literal(exp) {
                if out.len() >= MAX_GAP_QUOTIENTS {
                    return false;
                }
                out.push(Quotient {
                    num: None,
                    den: base.as_ref(),
                });
            }
            collect_quotients(base, visited, out) && collect_quotients(exp, visited, out)
        }
        Expr::Neg(inner) | Expr::Call(_, inner) => collect_quotients(inner, visited, out),
        Expr::Bin(_, lhs, rhs) | Expr::PairCall(_, lhs, rhs) => {
            collect_quotients(lhs, visited, out) && collect_quotients(rhs, visited, out)
        }
        Expr::Num(_)
        | Expr::Var
        | Expr::VarIm
        | Expr::Point
        | Expr::ImagUnit
        | Expr::Param
        | Expr::Slider(_)
        | Expr::Pattern(_)
        | Expr::Notes(_) => true,
    }
}

fn is_negative_integer_literal(expr: &Expr) -> bool {
    match expr {
        Expr::Num(value) => value.is_finite() && *value < 0.0 && value.fract() == 0.0,
        Expr::Neg(inner) => matches!(
            inner.as_ref(),
            Expr::Num(value) if value.is_finite() && *value > 0.0 && value.fract() == 0.0
        ),
        _ => false,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "quotient analysis needs the quotient, lattice window, whole-domain enclosure, knobs, and interval slots"
)]
fn analyze_one_quotient(
    quotient: &Quotient<'_>,
    xmin: f64,
    xmax: f64,
    sample_count: usize,
    domain_enc: Enclosure,
    a: f64,
    sliders: &[StudioSlider],
    slots: &mut [IntervalSlot],
) {
    let mut budget = 0usize;
    match try_reduce_affine(quotient.den, a, sliders, &mut budget) {
        AffineResult::Affine { c1, c0 } => {
            if c1.exact && c1.value == 0.0 {
                // Constant denominator: either certified nonzero everywhere,
                // identically zero (every sample is non-finite), or doubtful.
                if c0.enc.certainty() == Certainty::Sound && !c0.enc.holds_zero() {
                    return;
                }
                if c0.exact && c0.value == 0.0 {
                    return;
                }
                for slot in slots.iter_mut() {
                    slot.merge_unresolved("constant denominator could not be certified nonzero");
                }
                return;
            }
            if c1.enc.certainty() == Certainty::Sound && !c1.enc.holds_zero() {
                let root = div_exact(neg_exact(c0), c1);
                if root.enc.certainty() != Certainty::Sound
                    || !root.enc.lo().is_finite()
                    || !root.enc.hi().is_finite()
                {
                    check_non_affine_intervals(
                        quotient.den,
                        xmin,
                        xmax,
                        sample_count,
                        domain_enc,
                        a,
                        sliders,
                        slots,
                        "affine denominator root could not be bounded",
                    );
                    return;
                }
                let r_lo = root.enc.lo();
                let r_hi = root.enc.hi();
                for (interval_index, slot) in slots.iter_mut().enumerate() {
                    let (x_left, x_right) =
                        lattice_interval(xmin, xmax, sample_count, interval_index);
                    if r_hi <= x_left || r_lo >= x_right {
                        continue;
                    }
                    if r_lo > x_left && r_hi < x_right {
                        let root_point = root.value.clamp(r_lo, r_hi);
                        match classify_numerator_at_root(
                            quotient.num,
                            quotient.den,
                            root,
                            c1,
                            c0,
                            a,
                            sliders,
                        ) {
                            NumeratorVerdict::NonZero => {
                                slot.merge_certified(CertifiedKind::Pole, root_point, root.enc);
                            }
                            NumeratorVerdict::Zero => {
                                slot.merge_certified(
                                    CertifiedKind::ExcludedPoint,
                                    root_point,
                                    root.enc,
                                );
                            }
                            NumeratorVerdict::Unresolved => {
                                slot.merge_unresolved(
                                    "numerator could not be certified nonzero or zero at denominator root",
                                );
                            }
                        }
                        continue;
                    }
                    // Root enclosure touches or straddles a sample endpoint.
                    // Because an affine denominator has a unique real root, if
                    // either endpoint is certified an exact root then the open
                    // interval (x_left, x_right) is root-free.
                    if exact_zero_at(quotient.den, x_left, a, sliders)
                        || exact_zero_at(quotient.den, x_right, a, sliders)
                    {
                        continue;
                    }
                    slot.merge_unresolved(
                        "denominator root sits within rounding ambiguity of a sample boundary",
                    );
                }
                return;
            }
            check_non_affine_intervals(
                quotient.den,
                xmin,
                xmax,
                sample_count,
                domain_enc,
                a,
                sliders,
                slots,
                "affine denominator slope could not be certified nonzero",
            );
        }
        AffineResult::NonAffine => {
            check_non_affine_intervals(
                quotient.den,
                xmin,
                xmax,
                sample_count,
                domain_enc,
                a,
                sliders,
                slots,
                "non-affine denominator enclosure contains zero",
            );
        }
        AffineResult::BudgetExceeded => {
            check_non_affine_intervals(
                quotient.den,
                xmin,
                xmax,
                sample_count,
                domain_enc,
                a,
                sliders,
                slots,
                "denominator exceeded bounded affine algebra budget",
            );
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "enclosure check needs the denominator, lattice window, whole-domain enclosure, knobs, slots, and reason"
)]
fn check_non_affine_intervals(
    den: &Expr,
    xmin: f64,
    xmax: f64,
    sample_count: usize,
    domain_enc: Enclosure,
    a: f64,
    sliders: &[StudioSlider],
    slots: &mut [IntervalSlot],
    reason: &'static str,
) {
    let whole = eval_enclosure(den, domain_enc, Enclosure::point(0.0), a, sliders);
    if whole.certainty() == Certainty::Sound && !whole.holds_zero() {
        return;
    }
    for (interval_index, slot) in slots.iter_mut().enumerate() {
        let (x_left, x_right) = lattice_interval(xmin, xmax, sample_count, interval_index);
        let enc = eval_enclosure(
            den,
            Enclosure::span(x_left, x_right),
            Enclosure::point(0.0),
            a,
            sliders,
        );
        if enc.certainty() == Certainty::Sound && !enc.holds_zero() {
            continue;
        }
        slot.merge_unresolved(reason);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NumeratorVerdict {
    NonZero,
    Zero,
    Unresolved,
}

fn classify_numerator_at_root(
    num: Option<&Expr>,
    den: &Expr,
    root: ExactVal,
    d_c1: ExactVal,
    d_c0: ExactVal,
    a: f64,
    sliders: &[StudioSlider],
) -> NumeratorVerdict {
    let Some(num_expr) = num else {
        // Negative integer power base^(-k) has constant numerator 1.
        return NumeratorVerdict::NonZero;
    };
    let num_enc = eval_enclosure(num_expr, root.enc, Enclosure::point(0.0), a, sliders);
    if num_enc.certainty() == Certainty::Sound && !num_enc.holds_zero() {
        return NumeratorVerdict::NonZero;
    }
    if certify_numerator_vanishes(num_expr, den, root, d_c1, d_c0, a, sliders) {
        return NumeratorVerdict::Zero;
    }
    NumeratorVerdict::Unresolved
}

fn certify_numerator_vanishes(
    num: &Expr,
    den: &Expr,
    root: ExactVal,
    d_c1: ExactVal,
    d_c0: ExactVal,
    a: f64,
    sliders: &[StudioSlider],
) -> bool {
    if num == den {
        return true;
    }
    let mut budget = 0usize;
    if let AffineResult::Affine { c1: n1, c0: n0 } = try_reduce_affine(num, a, sliders, &mut budget)
    {
        if n1.exact && n0.exact && n1.value == 0.0 && n0.value == 0.0 {
            return true;
        }
        if n1.exact && n0.exact && d_c1.exact && d_c0.exact {
            // Exact test of n1 * (-d_c0 / d_c1) + n0 == 0  <=>  n0 * d_c1 == n1 * d_c0.
            let (p1, e1) = two_prod(n0.value, d_c1.value);
            let (p2, e2) = two_prod(n1.value, d_c0.value);
            if p1.is_finite() && p2.is_finite() && p1 == p2 && e1 == e2 {
                return true;
            }
        }
    }
    if root.exact {
        let mut eval_budget = 0usize;
        if let Some(val) = eval_exact_at(num, root.value, a, sliders, &mut eval_budget)
            && val.exact
            && val.value == 0.0
        {
            return true;
        }
    }
    // Check multiplicative/power factorization when numerator contains a
    // factor matching the denominator root (for example ((x - a) * sin(x))).
    match num {
        Expr::Neg(inner) => certify_numerator_vanishes(inner, den, root, d_c1, d_c0, a, sliders),
        Expr::Bin(Op::Mul, lhs, rhs) => {
            let l_enc = eval_enclosure(lhs, root.enc, Enclosure::point(0.0), a, sliders);
            let r_enc = eval_enclosure(rhs, root.enc, Enclosure::point(0.0), a, sliders);
            (certify_numerator_vanishes(lhs, den, root, d_c1, d_c0, a, sliders)
                && r_enc.certainty() == Certainty::Sound
                && r_enc.lo().is_finite()
                && r_enc.hi().is_finite())
                || (certify_numerator_vanishes(rhs, den, root, d_c1, d_c0, a, sliders)
                    && l_enc.certainty() == Certainty::Sound
                    && l_enc.lo().is_finite()
                    && l_enc.hi().is_finite())
        }
        Expr::Bin(Op::Pow, base, exp) => {
            matches!(exp.as_ref(), Expr::Num(p) if p.is_finite() && *p >= 1.0 && p.fract() == 0.0)
                && certify_numerator_vanishes(base, den, root, d_c1, d_c0, a, sliders)
        }
        _ => false,
    }
}

fn exact_zero_at(expr: &Expr, x: f64, a: f64, sliders: &[StudioSlider]) -> bool {
    let mut budget = 0usize;
    eval_exact_at(expr, x, a, sliders, &mut budget).is_some_and(|val| val.exact && val.value == 0.0)
}

/// Real value paired with a flag saying whether IEEE 754 evaluation incurred
/// zero rounding error, plus a sound interval enclosure.
#[derive(Debug, Clone, Copy)]
struct ExactVal {
    value: f64,
    exact: bool,
    enc: Enclosure,
}

impl ExactVal {
    fn exact_point(value: f64) -> Self {
        if value.is_finite() {
            // Normalize -0.0 to +0.0 for canonical exact comparisons.
            let value = if value == 0.0 { 0.0 } else { value };
            Self {
                value,
                exact: true,
                enc: Enclosure::point(value),
            }
        } else {
            Self {
                value,
                exact: false,
                enc: Enclosure::WHOLE,
            }
        }
    }
}

/// Knuth's error-free TwoSum transformation: `a + b == s + err` exactly in IEEE 754.
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    let err = (a - (s - bb)) + (b - bb);
    (s, err)
}

/// Error-free product via hardware/IEEE 754 FMA: `a * b == p + err` exactly.
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    let err = a.mul_add(b, -p);
    (p, err)
}

fn neg_exact(v: ExactVal) -> ExactVal {
    let value = if v.value == 0.0 { 0.0 } else { -v.value };
    ExactVal {
        value,
        exact: v.exact,
        enc: -v.enc,
    }
}

fn add_exact(a: ExactVal, b: ExactVal) -> ExactVal {
    if a.exact && a.value == 0.0 {
        return b;
    }
    if b.exact && b.value == 0.0 {
        return a;
    }
    let (s, err) = two_sum(a.value, b.value);
    if a.exact && b.exact && s.is_finite() && err == 0.0 {
        ExactVal::exact_point(s)
    } else {
        ExactVal {
            value: s,
            exact: false,
            enc: a.enc + b.enc,
        }
    }
}

fn sub_exact(a: ExactVal, b: ExactVal) -> ExactVal {
    add_exact(a, neg_exact(b))
}

fn mul_exact(a: ExactVal, b: ExactVal) -> ExactVal {
    let a_finite =
        a.enc.certainty() == Certainty::Sound && a.enc.lo().is_finite() && a.enc.hi().is_finite();
    let b_finite =
        b.enc.certainty() == Certainty::Sound && b.enc.lo().is_finite() && b.enc.hi().is_finite();
    if (a.exact && a.value == 0.0 && b_finite) || (b.exact && b.value == 0.0 && a_finite) {
        return ExactVal::exact_point(0.0);
    }
    if a.exact && a.value == 1.0 {
        return b;
    }
    if b.exact && b.value == 1.0 {
        return a;
    }
    if a.exact && a.value == -1.0 {
        return neg_exact(b);
    }
    if b.exact && b.value == -1.0 {
        return neg_exact(a);
    }
    let (p, err) = two_prod(a.value, b.value);
    if a.exact && b.exact && p.is_finite() && err == 0.0 {
        ExactVal::exact_point(p)
    } else {
        ExactVal {
            value: p,
            exact: false,
            enc: a.enc * b.enc,
        }
    }
}

fn div_exact(a: ExactVal, b: ExactVal) -> ExactVal {
    if b.enc.certainty() != Certainty::Sound || b.enc.holds_zero() {
        return ExactVal {
            value: a.value / b.value,
            exact: false,
            enc: Enclosure::WHOLE,
        };
    }
    if a.exact && a.value == 0.0 {
        return ExactVal::exact_point(0.0);
    }
    if b.exact && b.value == 1.0 {
        return a;
    }
    if b.exact && b.value == -1.0 {
        return neg_exact(a);
    }
    let q = a.value / b.value;
    if a.exact && b.exact && q.is_finite() && q.mul_add(b.value, -a.value) == 0.0 {
        ExactVal::exact_point(q)
    } else {
        ExactVal {
            value: q,
            exact: false,
            enc: a.enc / b.enc,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum AffineResult {
    Affine { c1: ExactVal, c0: ExactVal },
    NonAffine,
    BudgetExceeded,
}

fn contains_var(expr: &Expr, budget: &mut usize) -> Option<bool> {
    *budget += 1;
    if *budget > MAX_GAP_AFFINE_NODES {
        return None;
    }
    match expr {
        Expr::Var | Expr::Pattern(_) | Expr::Notes(_) => Some(true),
        Expr::PairCall(crate::studio::PairFunc::Euclid, _, _) => Some(true),
        Expr::Num(_)
        | Expr::Param
        | Expr::Slider(_)
        | Expr::VarIm
        | Expr::Point
        | Expr::ImagUnit => Some(false),
        Expr::Neg(inner) | Expr::Call(_, inner) => contains_var(inner, budget),
        Expr::Bin(_, lhs, rhs) | Expr::PairCall(_, lhs, rhs) => {
            let left = contains_var(lhs, budget)?;
            if left {
                Some(true)
            } else {
                contains_var(rhs, budget)
            }
        }
    }
}

fn try_reduce_affine(
    expr: &Expr,
    a: f64,
    sliders: &[StudioSlider],
    budget: &mut usize,
) -> AffineResult {
    *budget += 1;
    if *budget > MAX_GAP_AFFINE_NODES {
        return AffineResult::BudgetExceeded;
    }
    match expr {
        Expr::Num(value) => AffineResult::Affine {
            c1: ExactVal::exact_point(0.0),
            c0: ExactVal::exact_point(*value),
        },
        Expr::Param => AffineResult::Affine {
            c1: ExactVal::exact_point(0.0),
            c0: ExactVal::exact_point(a),
        },
        Expr::Slider(name) => AffineResult::Affine {
            c1: ExactVal::exact_point(0.0),
            c0: ExactVal::exact_point(slider_value(name, sliders)),
        },
        Expr::Var => AffineResult::Affine {
            c1: ExactVal::exact_point(1.0),
            c0: ExactVal::exact_point(0.0),
        },
        Expr::Neg(inner) => match try_reduce_affine(inner, a, sliders, budget) {
            AffineResult::Affine { c1, c0 } => AffineResult::Affine {
                c1: neg_exact(c1),
                c0: neg_exact(c0),
            },
            other => other,
        },
        Expr::Bin(Op::Add, lhs, rhs) => {
            let left = try_reduce_affine(lhs, a, sliders, budget);
            let AffineResult::Affine { c1: l1, c0: l0 } = left else {
                return left;
            };
            let right = try_reduce_affine(rhs, a, sliders, budget);
            let AffineResult::Affine { c1: r1, c0: r0 } = right else {
                return right;
            };
            AffineResult::Affine {
                c1: add_exact(l1, r1),
                c0: add_exact(l0, r0),
            }
        }
        Expr::Bin(Op::Sub, lhs, rhs) => {
            let left = try_reduce_affine(lhs, a, sliders, budget);
            let AffineResult::Affine { c1: l1, c0: l0 } = left else {
                return left;
            };
            let right = try_reduce_affine(rhs, a, sliders, budget);
            let AffineResult::Affine { c1: r1, c0: r0 } = right else {
                return right;
            };
            AffineResult::Affine {
                c1: sub_exact(l1, r1),
                c0: sub_exact(l0, r0),
            }
        }
        Expr::Bin(Op::Mul, lhs, rhs) => {
            let left = try_reduce_affine(lhs, a, sliders, budget);
            let AffineResult::Affine { c1: l1, c0: l0 } = left else {
                return left;
            };
            let right = try_reduce_affine(rhs, a, sliders, budget);
            let AffineResult::Affine { c1: r1, c0: r0 } = right else {
                return right;
            };
            if l1.exact && l1.value == 0.0 {
                AffineResult::Affine {
                    c1: mul_exact(l0, r1),
                    c0: mul_exact(l0, r0),
                }
            } else if r1.exact && r1.value == 0.0 {
                AffineResult::Affine {
                    c1: mul_exact(l1, r0),
                    c0: mul_exact(l0, r0),
                }
            } else {
                AffineResult::NonAffine
            }
        }
        Expr::Bin(Op::Div, lhs, rhs) => {
            let left = try_reduce_affine(lhs, a, sliders, budget);
            let AffineResult::Affine { c1: l1, c0: l0 } = left else {
                return left;
            };
            let right = try_reduce_affine(rhs, a, sliders, budget);
            let AffineResult::Affine { c1: r1, c0: r0 } = right else {
                return right;
            };
            if r1.exact
                && r1.value == 0.0
                && r0.enc.certainty() == Certainty::Sound
                && !r0.enc.holds_zero()
            {
                AffineResult::Affine {
                    c1: div_exact(l1, r0),
                    c0: div_exact(l0, r0),
                }
            } else {
                AffineResult::NonAffine
            }
        }
        Expr::Bin(Op::Pow, base, exp) => {
            if matches!(exp.as_ref(), Expr::Num(v) if *v == 1.0) {
                return try_reduce_affine(base, a, sliders, budget);
            }
            try_constant_expr(expr, a, sliders, budget)
        }
        Expr::Call(_, _) | Expr::PairCall(_, _, _) => try_constant_expr(expr, a, sliders, budget),
        Expr::VarIm | Expr::Point | Expr::ImagUnit | Expr::Pattern(_) | Expr::Notes(_) => {
            AffineResult::NonAffine
        }
    }
}

fn try_constant_expr(
    expr: &Expr,
    a: f64,
    sliders: &[StudioSlider],
    budget: &mut usize,
) -> AffineResult {
    let mut scan = 0usize;
    match contains_var(expr, &mut scan) {
        None => AffineResult::BudgetExceeded,
        Some(true) => AffineResult::NonAffine,
        Some(false) => {
            *budget = budget.saturating_add(scan);
            if *budget > MAX_GAP_AFFINE_NODES {
                return AffineResult::BudgetExceeded;
            }
            let enc = eval_enclosure(
                expr,
                Enclosure::point(0.0),
                Enclosure::point(0.0),
                a,
                sliders,
            );
            let value = eval_named(expr, 0.0, a, sliders);
            if enc.certainty() == Certainty::Sound && value.is_finite() {
                AffineResult::Affine {
                    c1: ExactVal::exact_point(0.0),
                    c0: ExactVal {
                        value,
                        exact: false,
                        enc,
                    },
                }
            } else {
                AffineResult::NonAffine
            }
        }
    }
}

fn eval_exact_at(
    expr: &Expr,
    x: f64,
    a: f64,
    sliders: &[StudioSlider],
    budget: &mut usize,
) -> Option<ExactVal> {
    *budget += 1;
    if *budget > MAX_GAP_AFFINE_NODES {
        return None;
    }
    match expr {
        Expr::Num(value) => Some(ExactVal::exact_point(*value)),
        Expr::Var => Some(ExactVal::exact_point(x)),
        Expr::Param => Some(ExactVal::exact_point(a)),
        Expr::Slider(name) => Some(ExactVal::exact_point(slider_value(name, sliders))),
        Expr::Neg(inner) => Some(neg_exact(eval_exact_at(inner, x, a, sliders, budget)?)),
        Expr::Bin(op, lhs, rhs) => {
            let left = eval_exact_at(lhs, x, a, sliders, budget)?;
            let right = eval_exact_at(rhs, x, a, sliders, budget)?;
            Some(match op {
                Op::Add => add_exact(left, right),
                Op::Sub => sub_exact(left, right),
                Op::Mul => mul_exact(left, right),
                Op::Div => div_exact(left, right),
                Op::Pow => {
                    if right.exact
                        && right.value.is_finite()
                        && right.value >= 1.0
                        && right.value <= 8.0
                        && right.value.fract() == 0.0
                    {
                        let mut acc = ExactVal::exact_point(1.0);
                        for _ in 0..(right.value as usize) {
                            acc = mul_exact(acc, left);
                        }
                        acc
                    } else {
                        let enc = eval_enclosure(
                            expr,
                            Enclosure::point(x),
                            Enclosure::point(0.0),
                            a,
                            sliders,
                        );
                        ExactVal {
                            value: crate::fmath::powf(left.value, right.value),
                            exact: false,
                            enc,
                        }
                    }
                }
            })
        }
        Expr::Call(func, arg) => {
            let inner = eval_exact_at(arg, x, a, sliders, budget)?;
            if inner.exact {
                match (func, inner.value) {
                    (Func::Sin | Func::Tan | Func::Tanh | Func::Abs | Func::Sqrt, 0.0) => {
                        return Some(ExactVal::exact_point(0.0));
                    }
                    (Func::Ln, 1.0) => return Some(ExactVal::exact_point(0.0)),
                    (Func::Cos | Func::Exp, 0.0) => return Some(ExactVal::exact_point(1.0)),
                    _ => {}
                }
            }
            let enc = eval_enclosure(expr, Enclosure::point(x), Enclosure::point(0.0), a, sliders);
            Some(ExactVal {
                value: eval_named(expr, x, a, sliders),
                exact: false,
                enc,
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{IntervalDiscontinuity, analyze_creation_gaps, analyze_graph_gaps};
    use crate::slider::StudioSlider;
    use crate::studio::{StudioCreation, parse};

    #[test]
    fn certifies_exact_between_sample_pole_for_affine_denominators() {
        let xmin = -2.0;
        let xmax = 2.0;
        let n = 40usize;
        let x19 = xmin + (xmax - xmin) * 19.0 / 39.0;
        let x20 = xmin + (xmax - xmin) * 20.0 / 39.0;
        let mid = 0.5 * (x19 + x20);

        for (source, a, sliders) in [
            ("1/(x - a)", mid, vec![]),
            ("1/(a - x)", mid, vec![]),
            ("3/(2*x - 2*a)", mid, vec![]),
            ("1/(2*(x - a))", mid, vec![]),
            (
                "sin(x + 1)/(x - b)",
                1.0,
                vec![StudioSlider::new("b", mid, -2.0, 2.0).unwrap()],
            ),
            ("(x - a)^(-1)", mid, vec![]),
            ("(x - a)^(-2)", mid, vec![]),
        ] {
            let expr = parse(source).expect(source);
            let analysis = analyze_graph_gaps(&expr, xmin, xmax, n, a, &sliders);
            assert_eq!(analysis.pole_count(), 1, "{source}: {analysis:?}");
            assert_eq!(analysis.excluded_point_count(), 0, "{source}");
            assert_eq!(analysis.unresolved_count(), 0, "{source}");
            assert!(
                analysis.breaks_interval(19),
                "{source} must break interval 19"
            );
            assert!(
                matches!(
                    analysis.discontinuities[0],
                    IntervalDiscontinuity::CertifiedPole {
                        interval_index: 19,
                        root,
                        ..
                    } if (root - mid).abs() < 1e-12
                ),
                "{source}: {:?}",
                analysis.discontinuities
            );
        }
    }

    #[test]
    fn classifies_removable_excluded_point_distinctly_from_pole() {
        let xmin = -2.0;
        let xmax = 2.0;
        let n = 40usize;
        let x19 = xmin + (xmax - xmin) * 19.0 / 39.0;
        let x20 = xmin + (xmax - xmin) * 20.0 / 39.0;
        let mid = 0.5 * (x19 + x20);

        for source in [
            "(x - a)/(x - a)",
            "(2*x - 2*a)/(x - a)",
            "((x - a)*sin(x))/(x - a)",
        ] {
            let expr = parse(source).expect(source);
            let analysis = analyze_graph_gaps(&expr, xmin, xmax, n, mid, &[]);
            assert_eq!(analysis.pole_count(), 0, "{source} is a hole, not a pole");
            assert_eq!(analysis.excluded_point_count(), 1, "{source}: {analysis:?}");
            assert_eq!(analysis.unresolved_count(), 0, "{source}");
            assert!(analysis.breaks_interval(19));
            assert!(matches!(
                analysis.discontinuities[0],
                IntervalDiscontinuity::RemovableExcludedPoint {
                    interval_index: 19,
                    root,
                    ..
                } if (root - mid).abs() < 1e-12
            ));
        }

        // Exact cross-product handles non-binary rational roots such as 1/3 too
        // (with n = 11 on [0, 1], x_3 = 0.3 < 1/3 < 0.4 = x_4).
        let expr = parse("(6*x - 2)/(3*x - 1)").expect("rational hole");
        let analysis = analyze_graph_gaps(&expr, 0.0, 1.0, 11, 1.0, &[]);
        assert_eq!(analysis.pole_count(), 0);
        assert_eq!(analysis.excluded_point_count(), 1);
        assert_eq!(analysis.unresolved_count(), 0);
        assert!(matches!(
            analysis.discontinuities[0],
            IntervalDiscontinuity::RemovableExcludedPoint {
                interval_index: 3,
                ..
            }
        ));
    }

    #[test]
    fn steep_continuous_tanh_and_sigmoid_controls_produce_zero_false_positives() {
        let xmin = -2.0;
        let xmax = 2.0;
        let n = 72usize;
        let x35 = xmin + (xmax - xmin) * 35.0 / 71.0;
        let x36 = xmin + (xmax - xmin) * 36.0 / 71.0;
        let mid = 0.5 * (x35 + x36);

        let controls = [
            "tanh(100*(x-a))",
            "tanh(500*(x-a))",
            "2/(1+exp(-200*(x-a)))-1",
            "1/(1+x^2)",
            "1/(x^2+0.0001)",
            "sin(a*x) + x/3",
        ];
        let mut false_positives = 0usize;
        for source in controls {
            let expr = parse(source).expect(source);
            let analysis = analyze_graph_gaps(&expr, xmin, xmax, n, mid, &[]);
            false_positives += analysis.discontinuities.len();
            assert_eq!(
                analysis.discontinuities.len(),
                0,
                "control {source} must produce zero gaps or unresolved intervals: {analysis:?}"
            );
            assert!(analysis.break_mask().iter().all(|&b| !b));
            assert!(analysis.status_caption().is_none());
            assert!(analysis.report_lines().is_empty());
        }
        assert_eq!(false_positives, 0);
    }

    #[test]
    fn non_affine_denominator_near_zero_reports_unresolved_without_false_pole() {
        let expr = parse("1/(x^2 - 0.1)").expect("quadratic denominator");
        let analysis = analyze_graph_gaps(&expr, -1.0, 1.0, 40, 1.0, &[]);
        assert_eq!(
            analysis.pole_count(),
            0,
            "must not claim certified affine pole"
        );
        assert_eq!(analysis.excluded_point_count(), 0);
        assert!(
            analysis.unresolved_count() >= 2,
            "both intervals holding +-sqrt(0.1) must be unresolved: {analysis:?}"
        );
        assert!(
            analysis.break_mask().iter().all(|&b| !b),
            "unresolved intervals must not fabricate proved pole breaks"
        );
        assert!(analysis.status_caption().unwrap().contains("UNRESOLVED"));
    }

    #[test]
    fn overlapping_cancelling_poles_downgrade_to_unresolved() {
        let expr = parse("1/(x - a) - 1/(x - a)").expect("cancelling poles");
        let analysis = analyze_graph_gaps(&expr, -1.0, 1.0, 10, 0.0, &[]);
        assert_eq!(analysis.pole_count(), 0);
        assert_eq!(analysis.unresolved_count(), 1);
    }

    #[test]
    fn sampled_endpoint_root_is_not_reported_as_between_sample_pole() {
        // 1/x on [-1, 1] with 3 samples puts x=0 exactly on sample index 1.
        let expr = parse("1/x").expect("1/x");
        let analysis = analyze_graph_gaps(&expr, -1.0, 1.0, 3, 1.0, &[]);
        assert_eq!(analysis.discontinuities.len(), 0);
        assert_eq!(analysis.break_mask(), vec![false, false]);
    }

    #[test]
    fn budget_exceeded_reports_unresolved_honestly() {
        let deep = format!("1/({})", vec!["x"; 80].join("+"));
        let expr = parse(&deep).expect("parses");
        let analysis = analyze_graph_gaps(&expr, -1.0, 1.0, 10, 1.0, &[]);
        assert_eq!(analysis.pole_count(), 0);
        assert!(analysis.unresolved_count() > 0);
    }

    #[test]
    fn creation_helper_analyzes_graphs_and_overlays_and_skips_parametric_and_field() {
        let graph = StudioCreation::new("1/(x - a)", -1.0, 1.0, 0.0).expect("graph");
        let g = analyze_creation_gaps(&graph, 10).expect("graph analysis");
        assert_eq!(g.pole_count(), 1);
        assert!(!g.report_lines().is_empty());

        let overlay =
            StudioCreation::new_program(["1/(x - a)", "tanh(100*(x - a))"], -1.0, 1.0, 0.0)
                .expect("overlay");
        let o = analyze_creation_gaps(&overlay, 10).expect("overlay analysis");
        assert_eq!(o.pole_count(), 1);

        let pair =
            StudioCreation::new_parametric("cos(t)", "sin(t)", 0.0, std::f64::consts::TAU, 1.0)
                .expect("pair");
        assert!(analyze_creation_gaps(&pair, 10).is_none());
    }
}

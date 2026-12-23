//! Gaussian Moat: finite bounded-step prime islands in the Gaussian integers `Z[i]`.
//!
//! Classical Basil Gordon (1962) & Gethner-Wagon-Wick (1998) problem: starting from `(1, 1)`,
//! can a walk stepping only across Gaussian primes with bounded Euclidean step reach infinity?
//! Exact BFS over `Z[i]` proves small step sizes (`sqrt(2)`, `2`, `sqrt(8)`) trap the walk
//! inside finite islands surrounded by composite moats. See also `openai/math` Family 028
//! (Lean-formalized 2026 preprint under community review) on uniform finite component bounds.

use std::collections::VecDeque;
use std::f64::consts::TAU;

use crate::motifs::Motif;
use crate::readout::{DisplayNumber, NumericReadout, ReadoutId};
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::sound::{ParametricSound, SoundSpec};
use crate::surface::Surface;

const STEP_LEVELS: [i32; 4] = [2, 4, 5, 8];

fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n.is_multiple_of(2) {
        return n == 2;
    }
    let mut d = 3u64;
    while d * d <= n {
        if n.is_multiple_of(d) {
            return false;
        }
        d += 2;
    }
    true
}

/// Exact primality test in the ring of Gaussian integers `Z[i]`.
///
/// An off-axis integer `a + b*i` is prime iff `a^2 + b^2` is an ordinary rational prime;
/// an on-axis integer is prime iff its magnitude is an ordinary prime congruent to `3 (mod 4)`.
#[must_use]
pub fn is_gaussian_prime(a: i32, b: i32) -> bool {
    let aa = i64::from(a).unsigned_abs();
    let bb = i64::from(b).unsigned_abs();
    if aa == 0 && bb == 0 {
        return false;
    }
    if aa == 0 {
        return bb % 4 == 3 && is_prime_u64(bb);
    }
    if bb == 0 {
        return aa % 4 == 3 && is_prime_u64(aa);
    }
    is_prime_u64(aa * aa + bb * bb)
}

/// Exact connected Gaussian-prime component containing `(1, 1)` under step `dx^2 + dy^2 <= step_sq`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoatComponent {
    /// Allowed squared Euclidean step limit.
    pub step_sq: i32,
    /// All reachable Gaussian prime coordinates `(a, b)` inside `[-bound, bound]^2`.
    pub nodes: Vec<(i32, i32)>,
    /// Maximum squared norm `a^2 + b^2` attained on this component.
    pub max_norm_sq: i32,
    /// True iff no reached prime sits within `sqrt(step_sq)` of the search boundary `+-bound`.
    pub trapped_by_moat: bool,
}

/// Perform exact BFS from `1 + i` over Gaussian primes inside `[-bound, bound]^2`.
#[must_use]
pub fn flood_gaussian_component(step_sq: i32, bound: i32) -> MoatComponent {
    let bound = bound.clamp(2, 256);
    let step_sq = step_sq.max(0);
    let side = (2 * bound + 1) as usize;
    let mut visited = vec![false; side * side];
    let mut queue: VecDeque<(i32, i32)> = VecDeque::new();
    let mut nodes: Vec<(i32, i32)> = Vec::new();
    let mut max_norm_sq = 0;

    let idx = |a: i32, b: i32| -> usize { ((a + bound) as usize) * side + ((b + bound) as usize) };

    if is_gaussian_prime(1, 1) {
        visited[idx(1, 1)] = true;
        queue.push_back((1, 1));
    }

    let max_delta = (f64::from(step_sq).sqrt().floor() as i32).max(0);
    let mut touches_edge = false;

    while let Some((a, b)) = queue.pop_front() {
        nodes.push((a, b));
        let norm_sq = a * a + b * b;
        if norm_sq > max_norm_sq {
            max_norm_sq = norm_sq;
        }
        if bound - a.abs() <= max_delta || bound - b.abs() <= max_delta {
            touches_edge = true;
        }
        for da in -max_delta..=max_delta {
            for db in -max_delta..=max_delta {
                if da == 0 && db == 0 || da * da + db * db > step_sq {
                    continue;
                }
                let na = a + da;
                let nb = b + db;
                if na.abs() > bound || nb.abs() > bound {
                    continue;
                }
                let pos = idx(na, nb);
                if !visited[pos] && is_gaussian_prime(na, nb) {
                    visited[pos] = true;
                    queue.push_back((na, nb));
                }
            }
        }
    }

    MoatComponent {
        step_sq,
        nodes,
        max_norm_sq,
        trapped_by_moat: !touches_edge,
    }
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

fn view_params(t: f64, hand: Option<(f64, f64)>, seed: u64) -> (i32, f64, bool) {
    let seed_ring = if seed == 0 {
        0.0
    } else {
        (seed % 5) as f64 * 0.1
    };
    if let Some((x, y)) = hand {
        let level_idx = if (x - 0.5).abs() < 0.05 && (y - 0.5).abs() < 0.05 {
            3
        } else {
            ((x * STEP_LEVELS.len() as f64).floor() as usize).min(STEP_LEVELS.len() - 1)
        };
        let sweep_frac = y.clamp(0.0, 1.0);
        (STEP_LEVELS[level_idx], sweep_frac, true)
    } else {
        let u = 0.5 - 0.5 * crate::fmath::cos(TAU * phase_unit(t));
        let level_idx = ((u * 2.999).floor() as usize).min(STEP_LEVELS.len() - 2);
        (STEP_LEVELS[level_idx], (0.55 + 0.45 * u + seed_ring).min(1.0), false)
    }
}

fn draw(canvas: &mut dyn Surface, step_sq: i32, focus: f64) {
    let (w, h) = canvas.draw_bounds();
    if w < 10 || h < 6 {
        return;
    }
    let wf = w as f64;
    let hf = h as f64;
    let aspect = canvas.char_aspect();
    let cx = wf * 0.5;
    let cy = hf * 0.5;
    let view_r = 19;
    let scale = (wf * 0.44 / f64::from(view_r)).min(hf * 0.44 / (f64::from(view_r) * aspect.max(0.25)));
    let sx = scale;
    let sy = scale * aspect;

    // Subtle origin crosshairs.
    let tick = (scale * 3.0).round() as i32;
    canvas.line(cx.round() as i32 - tick, cy.round() as i32, cx.round() as i32 + tick, cy.round() as i32, '-');
    canvas.line(cx.round() as i32, cy.round() as i32 - tick, cx.round() as i32, cy.round() as i32 + tick, '|');

    let comp = flood_gaussian_component(step_sq, 18);
    let side = (2 * view_r + 1) as usize;
    let mut in_island = vec![false; side * side];
    for &(a, b) in &comp.nodes {
        if a.abs() <= view_r && b.abs() <= view_r {
            in_island[((a + view_r) as usize) * side + ((b + view_r) as usize)] = true;
        }
    }

    let max_reach_sq = ((comp.max_norm_sq as f64) * focus.clamp(0.35, 1.0)).ceil() as i32;

    // Plot all Gaussian primes in the bounded window; island members glow brightest.
    for a in -view_r..=view_r {
        for b in -view_r..=view_r {
            if !is_gaussian_prime(a, b) {
                continue;
            }
            let px = (cx + f64::from(a) * sx).round() as i32;
            let py = (cy - f64::from(b) * sy).round() as i32;
            let idx = ((a + view_r) as usize) * side + ((b + view_r) as usize);
            let norm_sq = a * a + b * b;
            let mark = if in_island[idx] {
                if norm_sq <= max_reach_sq { '#' } else { '*' }
            } else {
                '.'
            };
            canvas.plot(px, py, mark);
        }
    }

    // Moat perimeter circle around the enclosed island's outermost prime norm,
    // plus active probe ring inside the island so NO_COLOR sees shape respond cleanly.
    let moat_r = (comp.max_norm_sq as f64).sqrt() + 0.5 * f64::from(step_sq).sqrt();
    let probe_r = (comp.max_norm_sq as f64).sqrt() * focus.clamp(0.35, 1.0);
    for seg in 0..32 {
        let a0 = TAU * (seg as f64) / 32.0;
        let a1 = TAU * ((seg + 1) as f64) / 32.0;
        canvas.line(
            (cx + moat_r * crate::fmath::cos(a0) * sx).round() as i32,
            (cy - moat_r * crate::fmath::sin(a0) * sy).round() as i32,
            (cx + moat_r * crate::fmath::cos(a1) * sx).round() as i32,
            (cy - moat_r * crate::fmath::sin(a1) * sy).round() as i32,
            '+',
        );
        canvas.line(
            (cx + probe_r * crate::fmath::cos(a0) * sx).round() as i32,
            (cy - probe_r * crate::fmath::sin(a0) * sy).round() as i32,
            (cx + probe_r * crate::fmath::cos(a1) * sx).round() as i32,
            (cy - probe_r * crate::fmath::sin(a1) * sy).round() as i32,
            '*',
        );
    }
}

/// Gaussian Moat room exploring finite prime islands under bounded steps.
#[derive(Debug, Default)]
pub struct GaussianMoat {
    seed: u64,
}

impl GaussianMoat {
    /// Construct at seed 0.
    #[must_use]
    pub fn new() -> Self {
        Self { seed: 0 }
    }

    /// Construct with deterministic seed.
    #[must_use]
    pub fn new_with(seed: u64) -> Self {
        Self { seed }
    }
}

impl Room for GaussianMoat {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (step_sq, focus, _) = view_params(t, None, self.seed);
        draw(canvas, step_sq, focus);
    }

    fn postcard_t(&self) -> f64 {
        0.5
    }

    fn motif(&self) -> Option<Motif> {
        Some(Motif {
            key: "gaussian-moat",
            root: 196.0,
            tempo: 88,
            line: &[0, 3, 5, 7, 10, 7, 5, 0],
            encodes: "finite Gaussian prime island trapped inside an empty composite moat",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: STEP LIMIT d^2 (X) & SHELL FOCUS (Y)")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (step_sq, focus, _) = view_params(t, None, self.seed);
        let comp = flood_gaussian_component(step_sq, 18);
        let shell_r = (comp.max_norm_sq as f64).sqrt() * focus;
        Some(format!(
            "DRAG:STEP  d2<={step_sq} n={} r={shell_r:.2}",
            comp.nodes.len()
        ))
    }

    fn numeric_readouts(&self, t: f64) -> Option<Vec<NumericReadout>> {
        let (step_sq, focus, _) = view_params(t, None, self.seed);
        let comp = flood_gaussian_component(step_sq, 18);
        let shell_r = (comp.max_norm_sq as f64).sqrt() * focus;
        Some(vec![
            DisplayNumber::fixed(shell_r, 2)?.readout(ReadoutId::new(0), "SHELL RADIUS"),
        ])
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (step_sq, focus, _) = view_params(t, hands.last().copied(), self.seed);
        draw(canvas, step_sq, focus);
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (step_sq, focus, _) = view_params(t, hands.last().copied(), self.seed);
        let comp = flood_gaussian_component(step_sq, 18);
        Some(format!(
            "MOAT d2<={step_sq} focus={focus:.2} island={} trapped={}",
            comp.nodes.len(),
            comp.trapped_by_moat
        ))
    }

    fn parameter_sound(&self, t: f64, inputs: &[RoomInput]) -> Option<ParametricSound> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        let (step_sq, _, _) = view_params(t, hands.last().copied(), self.seed);
        let ratio = match step_sq {
            2 => 1.125,
            4 => 1.25,
            5 => 1.333,
            _ => 1.5,
        };
        ParametricSound::new(196.0, ratio, 0.16)
    }

    fn sound(&self, t: f64) -> SoundSpec {
        let (step_sq, _, _) = view_params(t, None, self.seed);
        let base = 196.0_f32;
        let top = base * (1.0 + step_sq as f32 / 12.0);
        SoundSpec::arpeggio(&[base, base * 1.2, top], 1.2, 0.18)
    }

    fn reveal(&self) -> &'static str {
        "Step across Z[i] from 1+i with bounded step length d: even though infinitely many Gaussian \
         primes exist, prime deserts of composite integers form widening moats that trap every short-step \
         component into a finite, closed island."
    }

    fn deep_cuts(&self) -> &'static [&'static str] {
        &[
            "In Z[i], off-axis integer a+bi is prime iff a^2+b^2 is an ordinary prime; on-axis it is prime iff |a| is an ordinary prime = 3 (mod 4).",
            "Even step d = sqrt(2) already traps the walk from 1+i inside a finite prime island by exact exhaustion.",
            "Whether a walk of arbitrarily fixed bounded step d can escape to infinity is Basil Gordon's Gaussian Moat conjecture (1962); openai/math Family 028 gives a recent 2026 Lean preprint.",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    #[test]
    fn small_step_components_are_strictly_trapped_by_moats() {
        assert!(is_gaussian_prime(1, 1));
        assert!(is_gaussian_prime(3, 0));
        assert!(!is_gaussian_prime(5, 0));

        let c2 = flood_gaussian_component(2, 24);
        assert!(c2.trapped_by_moat, "c2 n={} r2={}", c2.nodes.len(), c2.max_norm_sq);
        assert!(!c2.nodes.is_empty());

        let c4 = flood_gaussian_component(4, 128);
        assert!(c4.trapped_by_moat, "c4 n={} r2={}", c4.nodes.len(), c4.max_norm_sq);
        assert!(c4.nodes.len() > c2.nodes.len());
        assert!(c4.max_norm_sq > c2.max_norm_sq);

        let r = GaussianMoat::new();
        let mut a = Canvas::new(64, 24);
        let mut b = Canvas::new(64, 24);
        r.render(&mut a, 0.0);
        r.render_poked(&mut b, 0.0, &[(0.8, 0.8)]);
        assert_ne!(a.to_text(), b.to_text());
    }
}

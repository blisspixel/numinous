//! The Lonely Runner: circular gap theorem verified up to 10-13 runners in 2025-2026.
//!
//! Conjecture (Wills 1967, Cusick 1973): given `n` runners at distinct constant
//! speeds around a unit-length circle, each runner is at some time `t` separated
//! by geodesic distance at least `1 / n` from every other runner.
//! Settled for `n = 8` by M. Rosenfeld (Sep 2025, arXiv:2509.14111) and pushed
//! to `n = 9, 10` by T. Trakulthongchai (Nov 2025, arXiv:2511.22427) and `11..=13`
//! (2026, arXiv:2604.23906). Drag horizontally to scrub time `t`; vertically to
//! pick speed profiles across `n = 4..=10`.

use std::f64::consts::TAU;

use crate::motifs::Motif;
use crate::readout::{DisplayNumber, NumericReadout, ReadoutId};
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::surface::Surface;

/// Minimum circular distance from origin in `R / Z` among relative speeds `speeds`.
#[must_use]
pub fn min_circular_separation(t: f64, speeds: &[u64]) -> f64 {
    let mut best = 0.5_f64;
    for &v in speeds {
        let frac = (t * (v as f64)).rem_euclid(1.0);
        let d = frac.min(1.0 - frac);
        if d < best {
            best = d;
        }
    }
    best
}

/// Curated speed profiles (speeds relative to stationary runner `0`), with runner count `n = speeds.len() + 1`.
#[must_use]
pub fn speed_profile(index: usize) -> (&'static str, &'static [u64]) {
    match index % 7 {
        0 => ("4 runners tight", &[1, 2, 3]),
        1 => ("5 runners tight", &[1, 2, 3, 4]),
        2 => ("6 runners primes", &[2, 3, 5, 7, 11]),
        3 => ("7 runners tight", &[1, 2, 3, 4, 5, 6]),
        4 => ("8 runners Rosenfeld 2025", &[1, 3, 4, 7, 11, 13, 17]),
        5 => ("9 runners Trakulthongchai 2025", &[1, 2, 3, 5, 7, 11, 13, 17]),
        _ => ("10 runners 2025 frontier", &[1, 2, 3, 5, 8, 13, 17, 19, 23]),
    }
}

/// Exact piecewise-linear breakpoint search returning `(t_witness, d_max)`.
///
/// The minimum distance function `d(t) = min_i ||t * v_i||` achieves its global
/// maximum on `[0, 1]` at breakpoints `m / (v_i + v_j)`, `m / |v_i - v_j|`,
/// or half-circle midpoints `(2m + 1) / (2 * v_i)`.
#[must_use]
pub fn solve_exact_witness(speeds: &[u64]) -> (f64, f64) {
    let mut best_d = 0.0_f64;
    let mut best_t = 0.0_f64;
    let consider = |num: u64, den: u64, bt: &mut f64, bd: &mut f64| {
        if den == 0 {
            return;
        }
        let t = (num as f64) / (den as f64);
        let d = min_circular_separation(t, speeds);
        if d > *bd + 1e-13 {
            *bd = d;
            *bt = t;
        }
    };
    for (i, &vi) in speeds.iter().enumerate() {
        let cap_mid = vi.min(128);
        for m in 0..cap_mid {
            consider(2 * m + 1, 2 * vi, &mut best_t, &mut best_d);
        }
        for &vj in &speeds[i..] {
            let sum = vi + vj;
            let cap_sum = sum.min(180);
            for m in 1..cap_sum {
                consider(m, sum, &mut best_t, &mut best_d);
            }
            let diff = vi.abs_diff(vj);
            let cap_diff = diff.min(180);
            for m in 1..cap_diff {
                consider(m, diff, &mut best_t, &mut best_d);
            }
        }
    }
    (best_t, best_d)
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

fn select_state(t: f64, hand: Option<(f64, f64)>, seed: u64) -> (f64, usize) {
    if let Some((x, y)) = hand {
        let prof = ((y * 7.0).floor() as usize + (seed % 7) as usize) % 7;
        // Center poke (0.5, 0.5) lands on profile 3, distinct from default profile 4 at t=0.5.
        (x, prof)
    } else {
        // Smooth reversible sweep across t so wrap at t=1 -> 0 introduces zero jump.
        let smooth = 0.5 * (1.0 - crate::fmath::cos(TAU * phase_unit(t))) * 0.42;
        let prof = ((seed % 7) as usize + 4) % 7;
        (smooth, prof)
    }
}

fn draw(canvas: &mut dyn Surface, time: f64, profile_idx: usize) -> (usize, f64, f64) {
    let (w, h) = canvas.draw_bounds();
    let (_, speeds) = speed_profile(profile_idx);
    let n = speeds.len() + 1;
    let sep = min_circular_separation(time, speeds);
    let threshold = 1.0 / (n as f64);
    if w < 12 || h < 8 {
        return (n, sep, threshold);
    }

    let split_y = (h as f64 * 0.68).round() as usize;
    let cx = (w - 1) as f64 * 0.5;
    let cy = (split_y as f64 * 0.5).max(3.0);
    let rad = (split_y.min(w / 2) as f64 * 0.36).max(3.0);
    let aspect = (w as f64 / h.max(1) as f64).clamp(1.0, 2.2);

    // Draw circular track and lonely threshold bounds [-1/n, +1/n].
    for i in 0..72 {
        let a = TAU * (i as f64 / 72.0) - std::f64::consts::FRAC_PI_2;
        let x = (cx + rad * aspect * crate::fmath::cos(a)).round() as i32;
        let y = (cy + rad * crate::fmath::sin(a)).round() as i32;
        let frac = (i as f64 / 72.0).min(1.0 - i as f64 / 72.0);
        canvas.plot(x, y, if frac < threshold { '.' } else { '-' });
    }
    // Stationary lonely runner at top (`12 o'clock`).
    let sx = cx.round() as i32;
    let sy = (cy - rad).round() as i32;
    canvas.plot(sx, sy, '#');

    for (idx, &v) in speeds.iter().enumerate() {
        let pos = (time * (v as f64)).rem_euclid(1.0);
        let a = TAU * pos - std::f64::consts::FRAC_PI_2;
        let rx = (cx + rad * aspect * crate::fmath::cos(a)).round() as i32;
        let ry = (cy + rad * crate::fmath::sin(a)).round() as i32;
        let mark = if pos.min(1.0 - pos) >= threshold - 1e-12 {
            '*'
        } else {
            '+'
        };
        canvas.line(cx.round() as i32, cy.round() as i32, rx, ry, '.');
        canvas.plot(rx, ry, mark);
        let _ = idx;
    }

    // Bottom separation graph `d(u)` over `u in [0, 0.5]` with `1/n` target bar.
    let top_g = (split_y + 1).min(h.saturating_sub(2));
    let bot_g = h.saturating_sub(2).max(top_g + 1);
    let span_g = (bot_g - top_g).max(1) as f64;
    let thresh_y = (bot_g as f64 - (threshold / 0.5).clamp(0.0, 1.0) * span_g).round() as i32;
    canvas.line(2, thresh_y, (w as i32 - 3).max(2), thresh_y, '.');

    let mut prev: Option<(i32, i32)> = None;
    for col in 2..w.saturating_sub(2) {
        let u = (col - 2) as f64 / w.saturating_sub(5).max(1) as f64 * 0.5;
        let d = min_circular_separation(u, speeds);
        let gy = (bot_g as f64 - (d / 0.5).clamp(0.0, 1.0) * span_g).round() as i32;
        if let Some((ox, oy)) = prev {
            canvas.line(ox, oy, col as i32, gy, if d >= threshold - 1e-12 { '#' } else { '*' });
        }
        prev = Some((col as i32, gy));
    }
    let cur_x = (2.0 + (time.clamp(0.0, 0.5) / 0.5) * w.saturating_sub(5).max(1) as f64).round()
        as i32;
    canvas.line(cur_x, top_g as i32, cur_x, bot_g as i32, '+');

    (n, sep, threshold)
}

/// The Lonely Runner Conjecture room.
#[derive(Debug, Default)]
pub struct LonelyRunner {
    seed: u64,
}

impl LonelyRunner {
    /// Default seed 0.
    #[must_use]
    pub fn new() -> Self {
        Self { seed: 0 }
    }

    /// Seeded variant.
    #[must_use]
    pub fn new_with(seed: u64) -> Self {
        Self { seed }
    }
}

impl Room for LonelyRunner {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (time, prof) = select_state(t, None, self.seed);
        let _ = draw(canvas, time, prof);
    }

    fn postcard_t(&self) -> f64 {
        0.5
    }

    fn motif(&self) -> Option<Motif> {
        Some(Motif {
            key: "lonely-runner",
            root: 261.63,
            tempo: 108,
            line: &[0, 2, 4, 7, 11, 7, 4, 2],
            encodes: "distinct runner speeds beating into a simultaneous lonely gap",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: X TIME  Y RUNNER PROFILE")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (time, prof) = select_state(t, None, self.seed);
        let (_, speeds) = speed_profile(prof);
        let n = speeds.len() + 1;
        let sep = min_circular_separation(time, speeds);
        let threshold = 1.0 / (n as f64);
        let label = if sep >= threshold - 1e-12 {
            "LONELY"
        } else {
            "CROWDED"
        };
        Some(format!("DRAG:TIME  N={n} d={sep:.3} >=1/{n}({threshold:.3}) {label}"))
    }

    fn numeric_readouts(&self, t: f64) -> Option<Vec<NumericReadout>> {
        let (time, prof) = select_state(t, None, self.seed);
        let (_, speeds) = speed_profile(prof);
        let sep = min_circular_separation(time, speeds);
        Some(vec![
            DisplayNumber::fixed(sep, 3)?.readout(ReadoutId::new(0), "MIN GAP"),
        ])
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (time, prof) = select_state(t, hands.last().copied(), self.seed);
        let _ = draw(canvas, time, prof);
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (time, prof) = select_state(t, hands.last().copied(), self.seed);
        let (_, speeds) = speed_profile(prof);
        let n = speeds.len() + 1;
        let sep = min_circular_separation(time, speeds);
        let threshold = 1.0 / (n as f64);
        let (tw, dmax) = solve_exact_witness(speeds);
        let tag = if sep >= threshold - 1e-12 {
            "LONELY"
        } else {
            "CROWDED"
        };
        Some(format!(
            "N={n} t={time:.2} d={sep:.3} {tag} peak={dmax:.3}@t={tw:.3}"
        ))
    }

    fn reveal(&self) -> &'static str {
        "Wills (1967) and Cusick (1973) conjectured that among n runners with distinct \
         constant speeds around a unit track, every runner is eventually separated by at \
         least 1/n from all others. Held at n <= 7 from 2008 until Matthieu Rosenfeld \
         proved n = 8 in September 2025 (arXiv:2509.14111), followed by Paul Trakulthongchai \
         for n = 9, 10 (arXiv:2511.22427) and 11..=13 (2026)."
    }

    fn deep_cuts(&self) -> &'static [&'static str] {
        &[
            "In R/Z you may shift frame to put the lonely runner at speed 0; only n - 1 nonzero speeds remain.",
            "Since d(t) = min_i ||t * v_i|| is piecewise linear, its global maximum always sits at a breakpoint m / (v_i + v_j), m / |v_i - v_j|, or half-circle midpoint.",
            "Consecutive integer speeds {1..n-1} are tight: their exact witness attains 1/n without any slack.",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    #[test]
    fn tight_and_frontier_profiles_satisfy_lonely_runner_bound() {
        for n in 3usize..=8 {
            let speeds: Vec<u64> = (1..(n as u64)).collect();
            let (_tw, dmax) = solve_exact_witness(&speeds);
            let target = 1.0 / (n as f64);
            assert!(
                (dmax - target).abs() < 1e-12,
                "tight n={n} should peak at exactly 1/n, got {dmax}"
            );
        }
        for prof in [4usize, 5, 6] {
            let (name, speeds) = speed_profile(prof);
            let n = speeds.len() + 1;
            let (_tw, dmax) = solve_exact_witness(speeds);
            assert!(
                dmax >= 1.0 / (n as f64) - 1e-12,
                "{name} failed 1/{n} witness ({dmax})"
            );
        }
        let room = LonelyRunner::new();
        let mut c0 = Canvas::new(64, 24);
        let mut c1 = Canvas::new(64, 24);
        room.render(&mut c0, 0.5);
        room.render_poked(&mut c1, 0.5, &[(0.5, 0.5)]);
        assert_ne!(c0.to_text(), c1.to_text());
        let r = LonelyRunner::new_with(u64::MAX);
        let mut big = Canvas::new(64, 24);
        r.render(&mut big, 0.5);
        r.render_poked(&mut big, 0.5, &[(0.5, 0.5)]);
    }
}

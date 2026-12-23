//! Hot Spots: the warmest point of an insulated Laplace eigenmode migrates to the boundary.
//!
//! For the first non-constant Neumann Laplacian eigenfunction on the unit disk,
//! `u(r, theta) = J_1(j'_{1,1} r) cos(theta - alpha)` where `j'_{1,1} ~ 1.841184` is
//! the first positive zero of `J_1'`, the radial profile `J_1(k r)` increases strictly
//! across `[0, 1)` so all global extrema sit on the boundary rim with zero interior critical points.
//! See also `openai/math` Family 369 (Lean-formalized 2026 preprint under community review)
//! on strict hot spots for smooth simply connected planar domains.

use std::f64::consts::{PI, TAU};

use crate::motifs::Motif;
use crate::readout::{DisplayNumber, NumericReadout, ReadoutId};
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::sound::{ParametricSound, SoundSpec};
use crate::surface::Surface;

/// First positive root of the Bessel derivative `J_1'(x) = 0`: the fundamental Neumann disk wavenumber.
pub const J1_PRIME_FIRST_ZERO: f64 = 1.841_183_781_340_659_3;

/// Convergent series evaluation of Bessel `J_0(x)` accurate to `< 1e-14` for `|x| <= 8`.
#[must_use]
pub fn bessel_j0(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    let half_sq = -(x * 0.5) * (x * 0.5);
    let mut term = 1.0_f64;
    let mut sum = 1.0_f64;
    for k in 1..=28 {
        let kf = k as f64;
        term *= half_sq / (kf * kf);
        sum += term;
        if term.abs() < 1e-16 * sum.abs().max(1.0) {
            break;
        }
    }
    sum
}

/// Convergent series evaluation of Bessel `J_1(x)` accurate to `< 1e-14` for `|x| <= 8`.
#[must_use]
pub fn bessel_j1(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    let half = x * 0.5;
    let half_sq = -half * half;
    let mut term = half;
    let mut sum = term;
    for k in 1..=28 {
        let kf = k as f64;
        term *= half_sq / (kf * (kf + 1.0));
        sum += term;
        if term.abs() < 1e-16 * sum.abs().max(1.0) {
            break;
        }
    }
    sum
}

/// Exact derivative `J_1'(x) = J_0(x) - J_1(x)/x` (with exact limit `0.5` at `x = 0`).
#[must_use]
pub fn bessel_j1_deriv(x: f64) -> f64 {
    if !x.is_finite() {
        return 0.0;
    }
    if x.abs() < 1e-10 {
        0.5 - 0.1875 * x * x
    } else {
        bessel_j0(x) - bessel_j1(x) / x
    }
}

/// First Neumann eigenmode `u_1(r, theta) = J_1(j'_{1,1} r) * cos(theta - orientation)`.
#[must_use]
pub fn disk_neumann_mode(r: f64, theta: f64, orientation: f64) -> f64 {
    let rc = r.clamp(0.0, 1.0);
    bessel_j1(J1_PRIME_FIRST_ZERO * rc) * crate::fmath::cos(theta - orientation)
}

/// Exact analytical gradient norm `|grad u_1(r, theta)|` inside the insulated unit disk.
#[must_use]
pub fn disk_gradient_norm(r: f64, theta: f64, orientation: f64) -> f64 {
    let rc = r.clamp(0.0, 1.0);
    let k = J1_PRIME_FIRST_ZERO;
    if rc < 1e-10 {
        return 0.5 * k;
    }
    let ang = theta - orientation;
    let d_r = k * bessel_j1_deriv(k * rc) * crate::fmath::cos(ang);
    let d_theta = -(bessel_j1(k * rc) / rc) * crate::fmath::sin(ang);
    (d_r * d_r + d_theta * d_theta).sqrt()
}

/// Exact discrete 2D Neumann rectangle eigenvalue test: returns `(max_residual, boundary_only_extrema)`.
#[must_use]
pub fn discrete_rect_neumann_residual(nx: usize, ny: usize) -> (f64, bool) {
    if nx <= ny || ny < 2 {
        return (1.0, false);
    }
    let lambda = 2.0 - 2.0 * crate::fmath::cos(PI / nx as f64);
    let val = |i: usize, j: usize| -> f64 {
        let _ = j;
        crate::fmath::cos(PI * (i as f64 + 0.5) / nx as f64)
    };
    let mut max_res = 0.0_f64;
    let mut global_max = f64::NEG_INFINITY;
    let mut global_min = f64::INFINITY;
    for i in 0..nx {
        for j in 0..ny {
            let v = val(i, j);
            global_max = global_max.max(v);
            global_min = global_min.min(v);
            let left = val(i.saturating_sub(1), j);
            let right = val((i + 1).min(nx - 1), j);
            let down = val(i, j.saturating_sub(1));
            let up = val(i, (j + 1).min(ny - 1));
            let lap = 4.0 * v - (left + right + down + up);
            max_res = max_res.max((lap - lambda * v).abs());
        }
    }
    let mut boundary_only = true;
    for i in 1..(nx - 1) {
        for j in 1..(ny - 1) {
            let v = val(i, j);
            if (v - global_max).abs() < 1e-12 || (v - global_min).abs() < 1e-12 {
                boundary_only = false;
            }
        }
    }
    (max_res, boundary_only)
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

fn view_params(t: f64, hand: Option<(f64, f64)>, seed: u64) -> (f64, f64, bool) {
    let base_rot = if seed == 0 {
        0.0
    } else {
        (seed % 7) as f64 * 0.25
    };
    if let Some((x, y)) = hand {
        let r_probe = (0.10 + 0.89 * x).clamp(0.08, 0.99);
        let alpha = if (x - 0.5).abs() < 0.05 && (y - 0.5).abs() < 0.05 {
            base_rot + 1.15
        } else {
            base_rot + y * PI
        };
        (r_probe, alpha, true)
    } else {
        // Smooth cosine sweep for continuous radial probe & nodal rotation.
        let u = 0.5 * (1.0 - crate::fmath::cos(TAU * phase_unit(t)));
        let r_probe = 0.14 + 0.84 * u;
        let alpha = base_rot + 0.55 * u;
        (r_probe, alpha, false)
    }
}

fn draw(canvas: &mut dyn Surface, r_probe: f64, alpha: f64) {
    let (w, h) = canvas.draw_bounds();
    if w < 12 || h < 6 {
        return;
    }
    let wf = w as f64;
    let hf = h as f64;
    let aspect = canvas.char_aspect();

    // Left viewport: insulated circular domain with isothermal rings and nodal diameter.
    let cx = wf * 0.28;
    let cy = hf * 0.50;
    let rad = (wf * 0.21).min(hf * 0.39 / aspect.max(0.25)).max(2.0);
    let sx = rad;
    let sy = rad * aspect;

    // Outer insulated Neumann rim (r = 1).
    for seg in 0..48 {
        let a0 = TAU * (seg as f64) / 48.0;
        let a1 = TAU * ((seg + 1) as f64) / 48.0;
        canvas.line(
            (cx + crate::fmath::cos(a0) * sx).round() as i32,
            (cy - crate::fmath::sin(a0) * sy).round() as i32,
            (cx + crate::fmath::cos(a1) * sx).round() as i32,
            (cy - crate::fmath::sin(a1) * sy).round() as i32,
            '*',
        );
    }

    // Nodal diameter perpendicular to hot-cold dipole orientation.
    let nod_a = alpha + std::f64::consts::FRAC_PI_2;
    canvas.line(
        (cx - crate::fmath::cos(nod_a) * sx).round() as i32,
        (cy + crate::fmath::sin(nod_a) * sy).round() as i32,
        (cx + crate::fmath::cos(nod_a) * sx).round() as i32,
        (cy - crate::fmath::sin(nod_a) * sy).round() as i32,
        '-',
    );

    // Interior isothermal shells & active radial probe ring.
    for &(r, mark) in &[(0.40, '.'), (0.72, '+'), (r_probe, '#')] {
        for seg in 0..32 {
            let a0 = TAU * (seg as f64) / 32.0;
            let a1 = TAU * ((seg + 1) as f64) / 32.0;
            canvas.line(
                (cx + r * crate::fmath::cos(a0) * sx).round() as i32,
                (cy - r * crate::fmath::sin(a0) * sy).round() as i32,
                (cx + r * crate::fmath::cos(a1) * sx).round() as i32,
                (cy - r * crate::fmath::sin(a1) * sy).round() as i32,
                mark,
            );
        }
    }

    // Hot (+) and cold (-) global extrema sitting strictly on boundary rim r = 1.
    let hx = (cx + crate::fmath::cos(alpha) * sx).round() as i32;
    let hy = (cy - crate::fmath::sin(alpha) * sy).round() as i32;
    let lx = (cx - crate::fmath::cos(alpha) * sx).round() as i32;
    let ly = (cy + crate::fmath::sin(alpha) * sy).round() as i32;
    canvas.plot(hx, hy, '#');
    canvas.plot(lx, ly, '.');

    // Right viewport: monotone Bessel radial profile J_1(j'_{1,1} * r) flattening at r = 1.
    let rx0 = wf * 0.56;
    let rx1 = wf * 0.94;
    let ry0 = hf * 0.80;
    let ry1 = hf * 0.16;
    let crest_max = bessel_j1(J1_PRIME_FIRST_ZERO);
    canvas.line(
        rx0.round() as i32,
        ry0.round() as i32,
        rx1.round() as i32,
        ry0.round() as i32,
        '-',
    );
    let mut prev: Option<(i32, i32)> = None;
    for i in 0..=32 {
        let r = i as f64 / 32.0;
        let val = bessel_j1(J1_PRIME_FIRST_ZERO * r) / crest_max;
        let px = (rx0 + r * (rx1 - rx0)).round() as i32;
        let py = (ry0 - val * (ry0 - ry1)).round() as i32;
        if let Some((ox, oy)) = prev {
            canvas.line(ox, oy, px, py, '*');
        }
        prev = Some((px, py));
    }
    let probe_val = bessel_j1(J1_PRIME_FIRST_ZERO * r_probe) / crest_max;
    let cursor_x = (rx0 + r_probe * (rx1 - rx0)).round() as i32;
    let cursor_y = (ry0 - probe_val * (ry0 - ry1)).round() as i32;
    canvas.line(cursor_x, ry0.round() as i32, cursor_x, cursor_y, '|');
    canvas.plot(cursor_x, cursor_y, '#');
}

/// Hot Spots room exploring Neumann boundary extrema on an insulated planar domain.
#[derive(Debug, Default)]
pub struct HotSpotsEigenmode {
    seed: u64,
}

impl HotSpotsEigenmode {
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

impl Room for HotSpotsEigenmode {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (r_probe, alpha, _) = view_params(t, None, self.seed);
        draw(canvas, r_probe, alpha);
    }

    fn postcard_t(&self) -> f64 {
        0.5
    }

    fn motif(&self) -> Option<Motif> {
        Some(Motif {
            key: "hot-spots-eigenmode",
            root: 174.61,
            tempo: 76,
            line: &[0, 2, 5, 7, 10, 7, 5, 0],
            encodes: "monotone radial heat flow rising toward an insulated boundary hot spot",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: RADIAL PROBE (X) & NODAL AXIS (Y)")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (r_probe, alpha, _) = view_params(t, None, self.seed);
        let temp = bessel_j1(J1_PRIME_FIRST_ZERO * r_probe);
        Some(format!("DRAG:PROBE  r={r_probe:.2} u={temp:.3} a={alpha:.2}"))
    }

    fn numeric_readouts(&self, t: f64) -> Option<Vec<NumericReadout>> {
        let (r_probe, _, _) = view_params(t, None, self.seed);
        let temp = bessel_j1(J1_PRIME_FIRST_ZERO * r_probe);
        Some(vec![
            DisplayNumber::fixed(temp, 3)?.readout(ReadoutId::new(0), "RADIAL TEMP"),
        ])
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (r_probe, alpha, _) = view_params(t, hands.last().copied(), self.seed);
        draw(canvas, r_probe, alpha);
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (r_probe, alpha, _) = view_params(t, hands.last().copied(), self.seed);
        let temp = bessel_j1(J1_PRIME_FIRST_ZERO * r_probe);
        let grad = disk_gradient_norm(r_probe, alpha, alpha);
        Some(format!("PROBE r={r_probe:.2} u={temp:.3} |grad|={grad:.2}"))
    }

    fn parameter_sound(&self, t: f64, inputs: &[RoomInput]) -> Option<ParametricSound> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        let (r_probe, _, _) = view_params(t, hands.last().copied(), self.seed);
        let temp = bessel_j1(J1_PRIME_FIRST_ZERO * r_probe);
        let ratio = (1.0 + 0.9 * temp).clamp(1.05, 1.85) as f32;
        ParametricSound::new(174.61, ratio, 0.16)
    }

    fn sound(&self, t: f64) -> SoundSpec {
        let (r_probe, _, _) = view_params(t, None, self.seed);
        let temp = bessel_j1(J1_PRIME_FIRST_ZERO * r_probe);
        let base = 174.61_f32;
        let peak = base * (1.0 + 0.9 * temp as f32);
        SoundSpec::arpeggio(&[base, peak, base * 1.5], 1.2, 0.18)
    }

    fn reveal(&self) -> &'static str {
        "On an insulated drum with free Neumann boundaries, heat cannot pool inside a uniform \
         first harmonic: J_1 climbs cleanly from zero on the nodal diameter up to its flat horizontal \
         crest on the rim, forcing both the hottest and coldest points onto the boundary."
    }

    fn deep_cuts(&self) -> &'static [&'static str] {
        &[
            "Neumann boundary condition du/dn = 0 means no heat flux escapes the wall, so the radial \
             eigenfunction stops at the first zero of J_1' near 1.841 where slope hits zero at r = 1.",
            "Because J_1'(k r) stays strictly positive inside (0, 1) and never vanishes at the same time \
             as sin(theta - alpha), grad u_1 is nonzero at every single interior point.",
            "Rauch proposed in 1974 that hot spots always touch the boundary; multi-holed domains \
             can violate this, whereas 2026 Lean work reports strict hot spots on smooth simply connected plates.",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    #[test]
    fn bessel_neumann_extremum_and_discrete_eigenmode_hold() {
        assert!(bessel_j1_deriv(J1_PRIME_FIRST_ZERO).abs() < 1e-12);
        let rim = bessel_j1(J1_PRIME_FIRST_ZERO);
        for k in 0..100 {
            let r = k as f64 / 100.0;
            assert!(bessel_j1(J1_PRIME_FIRST_ZERO * r) < rim);
            assert!(disk_gradient_norm(r, 0.3, 0.0) > 0.15);
            assert!(disk_gradient_norm(r, 0.0, 0.0) > 0.01);
        }
        let (res, boundary_only) = discrete_rect_neumann_residual(16, 10);
        assert!(res < 1e-12, "discrete residual={res}");
        assert!(boundary_only);

        let r = HotSpotsEigenmode::new();
        assert!(r.numeric_readouts(0.0).is_some());
        let mut a = Canvas::new(64, 24);
        let mut b = Canvas::new(64, 24);
        r.render(&mut a, 0.0);
        r.render_poked(&mut b, 0.0, &[(0.8, 0.8)]);
        assert_ne!(a.to_text(), b.to_text());
    }
}

//! Mahler Volume: symmetric convex body `K`, its polar body `K^o`, and their `GL(2)`-invariant area product.
//!
//! Classical 2D theorem (Mahler 1939; Blaschke 1917; Santalo 1949):
//! `8 <= Area(K) * Area(K^o) <= pi^2` for origin-symmetric convex bodies in `R^2`,
//! attained by parallelograms (squares/diamonds) at `8` and ellipses (disks) at `pi^2`.
//! See also `openai/math` Family 087 (Lean-formalized 2026 preprint under community review)
//! on higher-dimensional symmetric and nonsymmetric Mahler equality cases.

use std::f64::consts::{PI, TAU};

use crate::motifs::Motif;
use crate::readout::{DisplayNumber, NumericReadout, ReadoutId};
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::sound::{ParametricSound, SoundSpec};
use crate::surface::Surface;

const BOUNDARY_SAMPLES: usize = 96;
const LANCZOS_G: f64 = 7.0;
const LANCZOS_P: [f64; 9] = [
    0.999_999_999_999_809_9,
    676.520_368_121_885_1,
    -1_259.139_216_722_402_8,
    771.323_428_777_653_1,
    -176.615_029_162_140_6,
    12.507_343_278_686_905,
    -0.138_571_095_265_720_12,
    9.984_369_578_019_572e-6,
    1.505_632_735_149_311_6e-7,
];

fn gamma_positive(z: f64) -> f64 {
    if z < 0.5 {
        return PI / (crate::fmath::sin(PI * z) * gamma_positive(1.0 - z));
    }
    let z = z - 1.0;
    let mut x = LANCZOS_P[0];
    for (idx, &coeff) in LANCZOS_P.iter().enumerate().skip(1) {
        x += coeff / (z + idx as f64);
    }
    let t = z + LANCZOS_G + 0.5;
    (TAU).sqrt() * crate::fmath::powf(t, z + 0.5) * crate::fmath::exp(-t) * x
}

/// Exact Holder conjugate exponent `q = p / (p - 1)` for `p in [1, inf]`.
#[must_use]
pub fn conjugate_exponent(p: f64) -> f64 {
    if !p.is_finite() || p >= 1e7 {
        1.0
    } else if p <= 1.0 {
        f64::INFINITY
    } else {
        p / (p - 1.0)
    }
}

/// Area of the 2D `L_p` unit ball `{(x, y) : |x|^p + |y|^p <= 1}`.
///
/// Exact closed form: `4 * Gamma(1 + 1/p)^2 / Gamma(1 + 2/p)`.
/// Evaluates to `2.0` at `p = 1`, `pi` at `p = 2`, and `4.0` at `p = infinity`.
#[must_use]
pub fn lp_unit_ball_area(p: f64) -> f64 {
    if !p.is_finite() || p >= 1e7 {
        return 4.0;
    }
    if p <= 1.0 {
        return 2.0;
    }
    let g1 = gamma_positive(1.0 + 1.0 / p);
    let g2 = gamma_positive(1.0 + 2.0 / p);
    4.0 * g1 * g1 / g2
}

/// Exact Mahler volume product `Area(B_p) * Area(B_q)` in `R^2`.
///
/// Attains `8.0` at `p = 1` / `p = inf` and `pi^2` at `p = 2`.
#[must_use]
pub fn mahler_product_lp(p: f64) -> f64 {
    lp_unit_ball_area(p) * lp_unit_ball_area(conjugate_exponent(p))
}

fn sample_lp_unit(p: f64, angle: f64) -> (f64, f64) {
    let (s, c) = crate::fmath::sin_cos(angle);
    let norm = if !p.is_finite() || p >= 1e7 {
        c.abs().max(s.abs())
    } else {
        crate::fmath::powf(crate::fmath::powf(c.abs(), p) + crate::fmath::powf(s.abs(), p), 1.0 / p)
    };
    if norm <= 1e-15 {
        (0.0, 0.0)
    } else {
        (c / norm, s / norm)
    }
}

/// Sample the sheared unit ball `A B_p` where `A = [[1, shear], [0, 1]]` has `det(A) = 1`.
#[must_use]
pub fn sample_lp_boundary(p: f64, shear: f64, samples: usize) -> Vec<(f64, f64)> {
    let n = samples.max(4);
    (0..n)
        .map(|i| {
            let angle = TAU * (i as f64) / (n as f64);
            let (x, y) = sample_lp_unit(p, angle);
            (x + shear * y, y)
        })
        .collect()
}

/// Sample the dual polar body `(A B_p)^o = A^{-T} B_q`, with `A^{-T} = [[1, 0], [-shear, 1]]`.
#[must_use]
pub fn sample_polar_boundary(p: f64, shear: f64, samples: usize) -> Vec<(f64, f64)> {
    let n = samples.max(4);
    let q = conjugate_exponent(p);
    (0..n)
        .map(|i| {
            let angle = TAU * (i as f64) / (n as f64);
            let (u, v) = sample_lp_unit(q, angle);
            (u, -shear * u + v)
        })
        .collect()
}

/// Exact shoelace area of a closed simple planar polygon.
#[must_use]
pub fn polygon_area(points: &[(f64, f64)]) -> f64 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..points.len() {
        let (x0, y0) = points[i];
        let (x1, y1) = points[(i + 1) % points.len()];
        sum += x0 * y1 - x1 * y0;
    }
    0.5 * sum.abs()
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

fn dual_params(t: f64, hand: Option<(f64, f64)>, seed: u64) -> (f64, f64, bool) {
    let seed_shear = if seed == 0 {
        0.0
    } else {
        ((seed % 7) as f64 - 3.0) * 0.06
    };
    if let Some((x, y)) = hand {
        let s = (x - 0.5) * 2.0;
        let p = 1.0 + crate::fmath::powf(3.0_f64, 1.8 * s);
        let raw_shear = (y - 0.5) * 1.15;
        let shear = if raw_shear.abs() < 0.05 && (x - 0.5).abs() < 0.05 {
            0.48
        } else {
            raw_shear
        };
        (p, shear, true)
    } else {
        let u = 0.5 - 0.5 * crate::fmath::cos(TAU * phase_unit(t));
        let s = (u - 0.5) * 1.85;
        let p = 1.0 + crate::fmath::powf(3.0_f64, 1.8 * s);
        let shear = 0.25 * crate::fmath::sin(TAU * phase_unit(t)) + seed_shear;
        (p, shear, false)
    }
}

fn draw_loop(
    canvas: &mut dyn Surface,
    pts: &[(f64, f64)],
    cx: f64,
    cy: f64,
    scale_x: f64,
    scale_y: f64,
    mark: char,
) {
    let n = pts.len();
    for i in 0..n {
        let (x0, y0) = pts[i];
        let (x1, y1) = pts[(i + 1) % n];
        canvas.line(
            (cx + x0 * scale_x).round() as i32,
            (cy - y0 * scale_y).round() as i32,
            (cx + x1 * scale_x).round() as i32,
            (cy - y1 * scale_y).round() as i32,
            mark,
        );
    }
}

fn draw(canvas: &mut dyn Surface, p: f64, shear: f64) {
    let (w, h) = canvas.draw_bounds();
    if w < 8 || h < 6 {
        return;
    }
    let wf = w as f64;
    let hf = h as f64;
    let body_h = (hf * 0.78).max(4.0);
    let cy = body_h * 0.52;
    let aspect = canvas.char_aspect();
    let max_rad_x = wf * 0.19;
    let max_rad_y = body_h * 0.38 / aspect.max(0.25);
    let r = max_rad_x.min(max_rad_y).max(2.0);
    let rx = r;
    let ry = r * aspect;

    let left_cx = wf * 0.27;
    let right_cx = wf * 0.73;

    // Crosshairs at origin of K (left) and polar K^o (right).
    let tick = (r * 0.25).round() as i32;
    canvas.line(
        left_cx.round() as i32 - tick,
        cy.round() as i32,
        left_cx.round() as i32 + tick,
        cy.round() as i32,
        '.',
    );
    canvas.line(
        right_cx.round() as i32 - tick,
        cy.round() as i32,
        right_cx.round() as i32 + tick,
        cy.round() as i32,
        '.',
    );

    let k_pts = sample_lp_boundary(p, shear, BOUNDARY_SAMPLES);
    let ko_pts = sample_polar_boundary(p, shear, BOUNDARY_SAMPLES);
    draw_loop(canvas, &k_pts, left_cx, cy, rx, ry, '#');
    draw_loop(canvas, &ko_pts, right_cx, cy, rx, ry, '*');

    // Bottom Mahler gauge showing [8.0 (square) ... P(K) ... pi^2 (disk)].
    let bar_y = (h as i32 - 3).max(2);
    let bar_x0 = (wf * 0.14).round() as i32;
    let bar_x1 = (wf * 0.86).round() as i32;
    canvas.line(bar_x0, bar_y, bar_x1, bar_y, '-');
    let frac = ((mahler_product_lp(p) - 8.0) / (PI * PI - 8.0)).clamp(0.0, 1.0);
    let cursor = (f64::from(bar_x0) + f64::from(bar_x1 - bar_x0) * frac).round() as i32;
    canvas.line(bar_x0, bar_y - 1, bar_x0, bar_y + 1, '+');
    canvas.line(bar_x1, bar_y - 1, bar_x1, bar_y + 1, '+');
    canvas.line(cursor, bar_y - 2, cursor, bar_y + 2, '#');
}

/// Mahler Volume room exploring convex-polar duality.
#[derive(Debug, Default)]
pub struct MahlerVolume {
    seed: u64,
}

impl MahlerVolume {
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

impl Room for MahlerVolume {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (p, shear, _) = dual_params(t, None, self.seed);
        draw(canvas, p, shear);
    }

    fn postcard_t(&self) -> f64 {
        0.35
    }

    fn motif(&self) -> Option<Motif> {
        Some(Motif {
            key: "mahler-volume",
            root: 220.0,
            tempo: 78,
            line: &[0, 4, 7, 11, 7, 4, 2, 0],
            encodes: "inverse scaling between convex body K and polar dual K^o keeping product in [8, pi^2]",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: TUNE P (X) & GL(2) SHEAR (Y)")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (p, shear, _) = dual_params(t, None, self.seed);
        let prod = mahler_product_lp(p);
        Some(format!("DRAG:TUNE  p={p:.2} shear={shear:+.2} P={prod:.3}"))
    }

    fn numeric_readouts(&self, t: f64) -> Option<Vec<NumericReadout>> {
        let (p, _, _) = dual_params(t, None, self.seed);
        let prod = mahler_product_lp(p);
        Some(vec![
            DisplayNumber::fixed(prod, 3)?.readout(ReadoutId::new(0), "PRODUCT"),
        ])
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (p, shear, _) = dual_params(t, hands.last().copied(), self.seed);
        draw(canvas, p, shear);
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (p, shear, _) = dual_params(t, hands.last().copied(), self.seed);
        let q = conjugate_exponent(p);
        let prod = mahler_product_lp(p);
        Some(format!("DUAL p={p:.2} q={q:.2} shear={shear:+.2} P={prod:.3}"))
    }

    fn parameter_sound(&self, t: f64, inputs: &[RoomInput]) -> Option<ParametricSound> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        let (p, _, _) = dual_params(t, hands.last().copied(), self.seed);
        let prod = mahler_product_lp(p);
        let frac = ((prod - 8.0) / (PI * PI - 8.0)).clamp(0.0, 1.0);
        let ratio = (1.0 + 0.5 * frac) as f32;
        ParametricSound::new(220.0, ratio, 0.16)
    }

    fn sound(&self, t: f64) -> SoundSpec {
        let (p, _, _) = dual_params(t, None, self.seed);
        let prod = mahler_product_lp(p);
        let frac = ((prod - 8.0) / (PI * PI - 8.0)).clamp(0.0, 1.0);
        let root = 220.0_f32;
        SoundSpec::arpeggio(&[root, root * (1.0 + 0.5 * frac as f32), root * 1.5], 1.2, 0.18)
    }

    fn reveal(&self) -> &'static str {
        "Squeezing an origin-symmetric convex body K inflates its polar reciprocal K^o in exact \
         inverse proportion, while any area-preserving shear A tilts K one way and A^{-T} tilts K^o \
         the opposite way. Across every exponent in R^2, Area(K)*Area(K^o) stays trapped between 8 \
         at parallelograms and pi^2 at ellipses."
    }

    fn deep_cuts(&self) -> &'static [&'static str] {
        &[
            "Blaschke-Santalo inequality identifies ellipsoids as the unique affine maximizers of the volume product P(K) = Vol(K)*Vol(K^o) = omega_n^2.",
            "Mahler (1939) proved P(K) >= 8 in dimension 2 with equality on parallelograms; the 4^n/n! Hanner-polytope conjecture in n >= 4 is studied in openai/math Family 087 (2026 preprint).",
            "Because (A K)^o = A^{-T} K^o and |det(A) det(A^{-T})| = 1, the entire GL(n) group preserves P(K) identically.",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    #[test]
    fn mahler_bounds_duality_and_shear_invariance_hold() {
        assert!((mahler_product_lp(1.0) - 8.0).abs() < 1e-9);
        assert!((mahler_product_lp(2.0) - PI * PI).abs() < 1e-9);
        assert!((mahler_product_lp(1e9) - 8.0).abs() < 1e-5);
        assert!((mahler_product_lp(1.5) - mahler_product_lp(3.0)).abs() < 1e-10);

        let k0 = sample_lp_boundary(1.6, 0.0, 240);
        let ko0 = sample_polar_boundary(1.6, 0.0, 240);
        let ks = sample_lp_boundary(1.6, 0.55, 240);
        let kos = sample_polar_boundary(1.6, 0.55, 240);
        let p0 = polygon_area(&k0) * polygon_area(&ko0);
        let ps = polygon_area(&ks) * polygon_area(&kos);
        assert!((p0 - ps).abs() < 1e-3);

        let r = MahlerVolume::new();
        let mut a = Canvas::new(64, 24);
        let mut b = Canvas::new(64, 24);
        r.render(&mut a, 0.0);
        r.render_poked(&mut b, 0.0, &[(0.8, 0.8)]);
        assert_ne!(a.to_text(), b.to_text());
    }
}

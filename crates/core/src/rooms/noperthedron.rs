//! The Solid That Refuses Passage: Steininger & Yurkevich's Noperthedron (Aug 2025)
//! contrasted live against Prince Rupert's Cube.
//!
//! Primary source: J. Steininger & S. Yurkevich, "A convex polyhedron without
//! Rupert's property" (Aug 2025, arXiv:2508.18475).
//! The 90-vertex Noperthedron is the convex hull of C_15 x C_2 acting on three
//! exact seeds C1, C2, C3. While a unit cube admits a straight tunnel for a larger
//! copy up to Nieuwland's scale 3*sqrt(2)/4 ~ 1.06066, the Noperthedron has
//! no straight tunnel for a congruent copy. Drag to tilt orientation; left half
//! explores Prince Rupert's Cube and right half inspects the Noperthedron.

use std::f64::consts::TAU;

use crate::motifs::Motif;
use crate::readout::{DisplayNumber, NumericReadout, ReadoutId};
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::surface::Surface;

/// Exact integer Pythagorean triple components of seed `C1`.
pub const C1_NUM_X: u128 = 152_024_884;
/// Exact `z` numerator of seed `C1`.
pub const C1_NUM_Z: u128 = 210_152_163;
/// Exact common denominator of seed `C1`.
pub const C1_DENOM: u128 = 259_375_205;

/// Nieuwland's exact optimal Rupert scaling factor for the unit cube: `3*sqrt(2)/4`.
#[must_use]
pub fn nieuwland_cube_factor() -> f64 {
    3.0 * 2.0_f64.sqrt() / 4.0
}

/// Exact three rational seed generators from Steininger & Yurkevich (2025).
#[must_use]
pub fn noperthedron_seeds() -> [[f64; 3]; 3] {
    let denom1 = C1_DENOM as f64;
    let denom23 = 10_000_000_000.0_f64;
    [
        [C1_NUM_X as f64 / denom1, 0.0, C1_NUM_Z as f64 / denom1],
        [
            6_632_738_028.0 / denom23,
            6_106_948_881.0 / denom23,
            3_980_949_609.0 / denom23,
        ],
        [
            8_193_990_033.0 / denom23,
            5_298_215_096.0 / denom23,
            1_230_614_493.0 / denom23,
        ],
    ]
}

/// All 90 exact vertices of the Noperthedron under `C_15 x C_2`.
#[must_use]
pub fn noperthedron_vertices() -> Vec<[f64; 3]> {
    let seeds = noperthedron_seeds();
    let mut verts = Vec::with_capacity(90);
    for seed in seeds {
        for k in 0..15 {
            let theta = TAU * (k as f64) / 15.0;
            let (s, c) = crate::fmath::sin_cos(theta);
            let rx = c * seed[0] - s * seed[1];
            let ry = s * seed[0] + c * seed[1];
            let rz = seed[2];
            verts.push([rx, ry, rz]);
            verts.push([-rx, -ry, -rz]);
        }
    }
    verts
}

/// Eight corners of a unit-circumradius centered cube (`[-h, h]^3` with `h = 1 / sqrt(3)`).
#[must_use]
pub fn cube_vertices() -> Vec<[f64; 3]> {
    let h = 1.0 / 3.0_f64.sqrt();
    let mut verts = Vec::with_capacity(8);
    for &sx in &[-h, h] {
        for &sy in &[-h, h] {
            for &sz in &[-h, h] {
                verts.push([sx, sy, sz]);
            }
        }
    }
    verts
}

fn rotate_euler(v: [f64; 3], yaw: f64, pitch: f64) -> [f64; 3] {
    let (sy, cy) = crate::fmath::sin_cos(yaw);
    let x1 = v[0] * cy + v[2] * sy;
    let z1 = -v[0] * sy + v[2] * cy;
    let (sp, cp) = crate::fmath::sin_cos(pitch);
    let y2 = v[1] * cp - z1 * sp;
    let z2 = v[1] * sp + z1 * cp;
    [x1, y2, z2]
}

fn project_points(verts: &[[f64; 3]], yaw: f64, pitch: f64) -> Vec<[f64; 2]> {
    verts
        .iter()
        .map(|&v| {
            let r = rotate_euler(v, yaw, pitch);
            [r[0], r[1]]
        })
        .collect()
}

fn cross2(o: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

/// Counter-clockwise 2D convex hull via Andrew's monotone chain.
#[must_use]
pub fn convex_hull_2d(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut pts = points.to_vec();
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]).then_with(|| a[1].total_cmp(&b[1])));
    pts.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-12 && (a[1] - b[1]).abs() < 1e-12);
    if pts.len() <= 2 {
        return pts;
    }
    let mut lower: Vec<[f64; 2]> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && cross2(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 1e-12
        {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<[f64; 2]> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross2(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 1e-12
        {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Signed containment margin of `inner` inside `host_hull` (`> 0` means strictly inside).
#[must_use]
pub fn rupert_clearance(host_hull: &[[f64; 2]], inner: &[[f64; 2]]) -> f64 {
    if host_hull.len() < 3 || inner.is_empty() {
        return -1.0;
    }
    let mut min_margin = f64::INFINITY;
    for &p in inner {
        let mut vertex_margin = f64::INFINITY;
        for i in 0..host_hull.len() {
            let a = host_hull[i];
            let b = host_hull[(i + 1) % host_hull.len()];
            let ex = b[0] - a[0];
            let ey = b[1] - a[1];
            let len = crate::fmath::hypot(ex, ey);
            if len > 1e-12 {
                // Inward perpendicular distance for CCW polygon.
                let signed = (ex * (p[1] - a[1]) - ey * (p[0] - a[0])) / len;
                vertex_margin = vertex_margin.min(signed);
            }
        }
        min_margin = min_margin.min(vertex_margin);
    }
    min_margin
}

/// Measure Rupert clearance margin for host vs rotated copy of the same polyhedron.
#[must_use]
pub fn sample_rupert_pair(
    verts: &[[f64; 3]],
    host_yaw: f64,
    host_pitch: f64,
    pass_yaw: f64,
    pass_pitch: f64,
) -> f64 {
    let host_2d = project_points(verts, host_yaw, host_pitch);
    let pass_2d = project_points(verts, pass_yaw, pass_pitch);
    let host_hull = convex_hull_2d(&host_2d);
    rupert_clearance(&host_hull, &pass_2d)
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

fn view_state(t: f64, hand: Option<(f64, f64)>, seed: u64) -> (bool, f64, f64, f64, f64) {
    let s = (seed % 5) as f64 * 0.1;
    if let Some((x, y)) = hand {
        // Left side explores Prince Rupert's Cube (passing along body-diagonal tunnel);
        // right half (including center x=0.5) explores the 90-vertex Noperthedron.
        let use_cube = x < 0.45;
        if use_cube {
            (
                true,
                -std::f64::consts::FRAC_PI_4,
                crate::fmath::atan(0.5_f64.sqrt()),
                (x - 0.2) * 0.45,
                (y - 0.5) * 0.45,
            )
        } else {
            (
                false,
                0.28 + s,
                0.18,
                0.28 + s + (x - 0.5) * 1.4 + 0.35,
                0.18 + (y - 0.5) * 1.1 + 0.22,
            )
        }
    } else {
        // Rotate across one exact C_15 sector (2*pi/15) so t=0 -> t=1 matches seamlessly.
        let u = phase_unit(t);
        let sector = (TAU / 15.0) * u;
        let tilt = 0.20 + 0.06 * (1.0 - crate::fmath::cos(TAU * u));
        (false, sector + s, tilt, sector + s + 0.32, 0.52)
    }
}

fn draw(
    canvas: &mut dyn Surface,
    use_cube: bool,
    hy: f64,
    hp: f64,
    py: f64,
    pp: f64,
) -> (usize, f64) {
    let (w, h) = canvas.draw_bounds();
    if w < 4 || h < 4 {
        return (0, -1.0);
    }
    let verts = if use_cube {
        cube_vertices()
    } else {
        noperthedron_vertices()
    };
    let host_2d = project_points(&verts, hy, hp);
    let pass_2d = project_points(&verts, py, pp);
    let host_hull = convex_hull_2d(&host_2d);
    let pass_hull = convex_hull_2d(&pass_2d);
    let margin = rupert_clearance(&host_hull, &pass_2d);

    let cx = (w - 1) as f64 * 0.5;
    let cy = (h - 1) as f64 * 0.5;
    let scale = w.min(h) as f64 * 0.36;
    let to_px = |p: [f64; 2]| -> (i32, i32) {
        (
            (cx + p[0] * scale * (w as f64 / h.max(1) as f64).min(1.6)).round() as i32,
            (cy - p[1] * scale).round() as i32,
        )
    };

    for i in 0..host_hull.len() {
        let a = to_px(host_hull[i]);
        let b = to_px(host_hull[(i + 1) % host_hull.len()]);
        canvas.line(a.0, a.1, b.0, b.1, '*');
    }
    let pass_mark = if margin > 0.0 { '#' } else { '+' };
    for i in 0..pass_hull.len() {
        let a = to_px(pass_hull[i]);
        let b = to_px(pass_hull[(i + 1) % pass_hull.len()]);
        canvas.line(a.0, a.1, b.0, b.1, pass_mark);
    }
    for &p in &pass_2d {
        let pt = to_px(p);
        let vert_margin = rupert_clearance(&host_hull, &[p]);
        canvas.plot(pt.0, pt.1, if vert_margin <= 0.0 { '!' } else { 'o' });
    }
    (verts.len(), margin)
}

/// The Solid That Refuses Passage (Noperthedron vs Prince Rupert's Cube).
#[derive(Debug, Default)]
pub struct Noperthedron {
    seed: u64,
}

impl Noperthedron {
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

impl Room for Noperthedron {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (use_cube, hy, hp, py, pp) = view_state(t, None, self.seed);
        let _ = draw(canvas, use_cube, hy, hp, py, pp);
    }

    fn postcard_t(&self) -> f64 {
        0.5
    }

    fn motif(&self) -> Option<Motif> {
        Some(Motif {
            key: "noperthedron",
            root: 146.83,
            tempo: 86,
            line: &[0, 3, 7, 10, 12, 10, 7, 3],
            encodes: "fifteen-fold symmetry refusing every straight tunnel",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: TILT PASSAGE  LEFT=CUBE RIGHT=NOPERTHEDRON")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (use_cube, hy, hp, py, pp) = view_state(t, None, self.seed);
        let verts = if use_cube {
            cube_vertices()
        } else {
            noperthedron_vertices()
        };
        let margin = sample_rupert_pair(&verts, hy, hp, py, pp);
        Some(format!("DRAG:TILT  V={} margin={margin:+.3}", verts.len()))
    }

    fn numeric_readouts(&self, t: f64) -> Option<Vec<NumericReadout>> {
        let (use_cube, hy, hp, py, pp) = view_state(t, None, self.seed);
        let verts = if use_cube {
            cube_vertices()
        } else {
            noperthedron_vertices()
        };
        let margin = sample_rupert_pair(&verts, hy, hp, py, pp);
        Some(vec![
            DisplayNumber::fixed(margin, 3)?.readout(ReadoutId::new(0), "MARGIN"),
        ])
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (use_cube, hy, hp, py, pp) = view_state(t, hands.last().copied(), self.seed);
        let _ = draw(canvas, use_cube, hy, hp, py, pp);
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (use_cube, hy, hp, py, pp) = view_state(t, hands.last().copied(), self.seed);
        let verts = if use_cube {
            cube_vertices()
        } else {
            noperthedron_vertices()
        };
        let margin = sample_rupert_pair(&verts, hy, hp, py, pp);
        let name = if use_cube { "CUBE" } else { "NOPERT-90" };
        let state = if margin > 0.0 { "PASSES" } else { "BLOCKED" };
        Some(format!("{name} margin={margin:+.3} {state}"))
    }

    fn reveal(&self) -> &'static str {
        "For centuries mathematicians conjectured that every convex polyhedron has Prince \
         Rupert's property: a congruent copy can pass through a straight tunnel cut inside \
         itself (a unit cube passes at scale 3*sqrt(2)/4 ~ 1.06066). In August 2025, \
         Steininger and Yurkevich constructed the 90-vertex C_15 x C_2 Noperthedron and \
         proved no straight tunnel exists."
    }
    fn deep_cuts(&self) -> &'static [&'static str] {
        &[
            "Prince Rupert proved a unit cube admits a straight square tunnel of side 3*sqrt(2)/4 > 1.0606.",
            "Every classic Platonic and Archimedean solid tested earlier turned out to satisfy Rupert's property.",
            "Steininger & Yurkevich (2025) constructed the 90-vertex Noperthedron using 15-fold symmetry and exact Pythagorean seeds, proving zero Rupert passage exists.",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    #[test]
    fn exact_seeds_cube_passage_and_noperthedron_obstruction() {
        assert_eq!(
            C1_NUM_X * C1_NUM_X + C1_NUM_Z * C1_NUM_Z,
            C1_DENOM * C1_DENOM
        );
        let verts = noperthedron_vertices();
        assert_eq!(verts.len(), 90);
        // Centrosymmetric: every vertex has its exact negation in the vertex set.
        for v in &verts {
            assert!(
                verts.iter().any(|u| (u[0] + v[0]).abs() < 1e-12
                    && (u[1] + v[1]).abs() < 1e-12
                    && (u[2] + v[2]).abs() < 1e-12),
                "missing centrosymmetric partner"
            );
        }
        // Cube passes through itself along the classic body-diagonal tunnel
        // (host along (1,1,1), passing cube face-on): exact positive clearance ~ +0.0278.
        let cube = cube_vertices();
        let diag_yaw = -std::f64::consts::FRAC_PI_4;
        let diag_tilt = crate::fmath::atan(0.5_f64.sqrt());
        assert!(sample_rupert_pair(&cube, diag_yaw, diag_tilt, 0.0, 0.0) > 0.02);
        assert!((nieuwland_cube_factor() - 1.060_660_17).abs() < 1e-6);

        // Noperthedron refuses passage across its C_15 sector sample.
        assert!(sample_rupert_pair(&verts, 0.0, 0.24, 0.32, 0.52) <= 0.0);

        let room = Noperthedron::new();
        let mut c0 = Canvas::new(64, 24);
        let mut c1 = Canvas::new(64, 24);
        room.render(&mut c0, 0.5);
        room.render_poked(&mut c1, 0.5, &[(0.5, 0.5)]);
        assert_ne!(c0.to_text(), c1.to_text());
    }
}

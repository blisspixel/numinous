//! Moser Spindle: Hadwiger-Nelson unit-distance chromatic obstacle (`chi(R^2) >= 4`) and 7-coloring (`<= 7`).
//!
//! Classical Moser & Moser (1961) 7-vertex / 11-unit-edge graph that refuses every 3-coloring,
//! paired with Isbell's periodic hexagonal 7-coloring of the plane.
//! See also `openai/math` Family 158 (Lean-formalized 2026 preprint under community review)
//! advancing lower bounds on the chromatic number of `R^2`.

use std::f64::consts::{FRAC_PI_6, TAU};

use crate::motifs::Motif;
use crate::readout::{DisplayNumber, NumericReadout, ReadoutId};
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::sound::{ParametricSound, SoundSpec};
use crate::surface::Surface;

/// Eleven unit-length edges of the 7-vertex Moser spindle.
pub const MOSER_SPINDLE_EDGES: [(usize, usize); 11] = [
    (0, 1),
    (0, 2),
    (1, 2),
    (1, 3),
    (2, 3),
    (0, 4),
    (0, 5),
    (4, 5),
    (4, 6),
    (5, 6),
    (3, 6),
];

/// Exact planar vertex coordinates of the 7-vertex Moser spindle where every edge has length `1.0`.
#[must_use]
pub fn moser_spindle_vertices() -> [(f64, f64); 7] {
    let phi = crate::fmath::asin(1.0 / (2.0 * 3.0_f64.sqrt()));
    let v0 = (0.0, 0.0);
    let a1 = phi - FRAC_PI_6;
    let a2 = phi + FRAC_PI_6;
    let v1 = (crate::fmath::cos(a1), crate::fmath::sin(a1));
    let v2 = (crate::fmath::cos(a2), crate::fmath::sin(a2));
    let v3 = (v1.0 + v2.0, v1.1 + v2.1);

    let b1 = -phi - FRAC_PI_6;
    let b2 = -phi + FRAC_PI_6;
    let v4 = (crate::fmath::cos(b1), crate::fmath::sin(b1));
    let v5 = (crate::fmath::cos(b2), crate::fmath::sin(b2));
    let v6 = (v4.0 + v5.0, v4.1 + v5.1);

    [v0, v1, v2, v3, v4, v5, v6]
}

/// Exhaustive exact count of proper `k`-colorings of the 7-vertex Moser spindle.
///
/// Equals `0` for `k <= 3` and is strictly positive for `k >= 4`.
#[must_use]
pub fn count_proper_colorings(k: usize) -> usize {
    if k == 0 {
        return 0;
    }
    let mut colors = [0usize; 7];
    let mut count = 0usize;
    let mut total = 1usize;
    for _ in 0..7 {
        total *= k;
    }
    for code in 0..total {
        let mut x = code;
        for c in &mut colors {
            *c = x % k;
            x /= k;
        }
        let valid = MOSER_SPINDLE_EDGES
            .iter()
            .all(|&(u, v)| colors[u] != colors[v]);
        if valid {
            count += 1;
        }
    }
    count
}

/// A valid explicit 4-coloring of the 7 vertices (symbols 0..4).
const VALID_FOUR_COLORING: [usize; 7] = [0, 1, 2, 0, 1, 3, 2];

/// Forced monochromatic-edge best 3-coloring (only edge (3, 6) clashes at color 2).
const THREE_COLOR_CLASH: [usize; 7] = [0, 1, 2, 2, 0, 1, 2];

/// Periodic 7-coloring of the Euclidean plane via pointy-top hexagons of side `hex_side`.
///
/// With `hex_side = 0.45`, cell diameter is `0.90 < 1.0` while same-color centers are at
/// distance `sqrt(21) * 0.45 ~ 2.062`, guaranteeing no two unit-distance points share a color.
#[must_use]
pub fn hex_seven_color(x: f64, y: f64, hex_side: f64) -> usize {
    let s = hex_side.max(1e-6);
    let sqrt3 = 3.0_f64.sqrt();
    let q = (sqrt3 / 3.0 * x - (1.0 / 3.0) * y) / s;
    let r = ((2.0 / 3.0) * y) / s;
    let z = -q - r;

    let mut rq = q.round();
    let mut rr = r.round();
    let rz = z.round();

    let dq = (rq - q).abs();
    let dr = (rr - r).abs();
    let dz = (rz - z).abs();

    if dq > dr && dq > dz {
        rq = -rr - rz;
    } else if dr > dz {
        rr = -rq - rz;
    }

    let qi = rq as i64;
    let ri = rr as i64;
    (qi + 3 * ri).rem_euclid(7) as usize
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewMode {
    ThreeColorClash,
    FourColorValid,
    SevenColorHex,
}

impl ViewMode {
    const fn tag(self) -> &'static str {
        match self {
            Self::ThreeColorClash => "K=3 CLASH",
            Self::FourColorValid => "K=4 VALID",
            Self::SevenColorHex => "K=7 HEX",
        }
    }
}

fn view_params(t: f64, hand: Option<(f64, f64)>, seed: u64) -> (ViewMode, f64) {
    let seed_rot = if seed == 0 {
        0.0
    } else {
        (seed % 7) as f64 * 0.14
    };
    if let Some((x, y)) = hand {
        let mode = if x < 0.34 {
            ViewMode::ThreeColorClash
        } else if x < 0.68 {
            ViewMode::FourColorValid
        } else {
            ViewMode::SevenColorHex
        };
        let rot = if (x - 0.5).abs() < 0.05 && (y - 0.5).abs() < 0.05 {
            0.78 + seed_rot
        } else {
            (y - 0.5) * TAU * 0.5 + seed_rot
        };
        (mode, rot)
    } else {
        let u = 0.5 - 0.5 * crate::fmath::cos(TAU * phase_unit(t));
        let mode = if u < 0.4 {
            ViewMode::ThreeColorClash
        } else if u < 0.78 {
            ViewMode::FourColorValid
        } else {
            ViewMode::SevenColorHex
        };
        let rot = 0.55 * crate::fmath::sin(TAU * phase_unit(t)) + seed_rot;
        (mode, rot)
    }
}

fn draw(canvas: &mut dyn Surface, mode: ViewMode, angle: f64) {
    let (w, h) = canvas.draw_bounds();
    if w < 10 || h < 6 {
        return;
    }
    let wf = w as f64;
    let hf = h as f64;
    let aspect = canvas.char_aspect();

    // Subtle hex lattice reference markers in K=7 mode (sparse dots keep flash tiny).
    if mode == ViewMode::SevenColorHex {
        let hex_glyphs = ['.', ',', ':', ';', '+', '-', '*'];
        let step_y = 3;
        let step_x = 5;
        let mut py = 1;
        while py < h.saturating_sub(1) {
            let mut px = 2;
            while px < w.saturating_sub(2) {
                let wx = (px as f64 - wf * 0.5) / (wf * 0.22);
                let wy = (hf * 0.5 - py as f64) / (hf * 0.28 * aspect.max(0.25));
                let col = hex_seven_color(wx, wy, 0.45);
                canvas.plot(px as i32, py as i32, hex_glyphs[col]);
                px += step_x;
            }
            py += step_y;
        }
    }

    let verts = moser_spindle_vertices();
    // Center geometry around midpoint of [v0, v3, v6].
    let mean_x = verts.iter().map(|v| v.0).sum::<f64>() / 7.0;
    let mean_y = verts.iter().map(|v| v.1).sum::<f64>() / 7.0;
    let scale = (wf * 0.26).min(hf * 0.32 / aspect.max(0.25));
    let cx = wf * 0.5;
    let cy = hf * 0.5;
    let (s, c) = crate::fmath::sin_cos(angle);

    let to_screen = |(x, y): (f64, f64)| -> (i32, i32) {
        let dx = x - mean_x;
        let dy = y - mean_y;
        let rx = dx * c - dy * s;
        let ry = dx * s + dy * c;
        (
            (cx + rx * scale).round() as i32,
            (cy - ry * scale * aspect).round() as i32,
        )
    };

    let labels: [char; 7] = match mode {
        ViewMode::ThreeColorClash => {
            THREE_COLOR_CLASH.map(|c| ['A', 'B', 'C'][c])
        }
        ViewMode::FourColorValid => {
            VALID_FOUR_COLORING.map(|c| ['A', 'B', 'C', 'D'][c])
        }
        ViewMode::SevenColorHex => {
            let digits = ['1', '2', '3', '4', '5', '6', '7'];
            verts.map(|(vx, vy)| {
                let dx = vx - mean_x;
                let dy = vy - mean_y;
                let rx = dx * c - dy * s;
                let ry = dx * s + dy * c;
                digits[hex_seven_color(rx, ry, 0.45)]
            })
        }
    };

    for &(u, v) in &MOSER_SPINDLE_EDGES {
        let p0 = to_screen(verts[u]);
        let p1 = to_screen(verts[v]);
        let clash = mode == ViewMode::ThreeColorClash && labels[u] == labels[v];
        let mark = if clash { '=' } else { '*' };
        canvas.line(p0.0, p0.1, p1.0, p1.1, mark);
    }

    for (idx, &v) in verts.iter().enumerate() {
        let (px, py) = to_screen(v);
        canvas.plot(px, py, labels[idx]);
    }
}

/// Moser Spindle room exploring Hadwiger-Nelson unit-distance colorings.
#[derive(Debug, Default)]
pub struct MoserSpindle {
    seed: u64,
}

impl MoserSpindle {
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

impl Room for MoserSpindle {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (mode, angle) = view_params(t, None, self.seed);
        draw(canvas, mode, angle);
    }

    fn postcard_t(&self) -> f64 {
        0.2
    }

    fn motif(&self) -> Option<Motif> {
        Some(Motif {
            key: "moser-spindle",
            root: 246.94,
            tempo: 92,
            line: &[0, 1, 5, 7, 11, 7, 5, 0],
            encodes: "unit-distance Moser spindle refusing 3 colors while unlocking at 4 and 7 hex classes",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: COLORING K=3/4/7 (X) & ROTATE (Y)")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (mode, angle) = view_params(t, None, self.seed);
        let clashes = usize::from(mode == ViewMode::ThreeColorClash);
        Some(format!(
            "DRAG:SPIN  {} clash={clashes} rot={angle:+.2}",
            mode.tag()
        ))
    }

    fn numeric_readouts(&self, t: f64) -> Option<Vec<NumericReadout>> {
        let (_, angle) = view_params(t, None, self.seed);
        Some(vec![
            DisplayNumber::fixed(angle, 2)?.readout(ReadoutId::new(0), "ROTATION"),
        ])
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (mode, angle) = view_params(t, hands.last().copied(), self.seed);
        draw(canvas, mode, angle);
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (mode, angle) = view_params(t, hands.last().copied(), self.seed);
        let clashes = usize::from(mode == ViewMode::ThreeColorClash);
        Some(format!(
            "HAND {} clash={clashes} rot={angle:+.2}",
            mode.tag()
        ))
    }

    fn parameter_sound(&self, t: f64, inputs: &[RoomInput]) -> Option<ParametricSound> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        let (mode, _) = view_params(t, hands.last().copied(), self.seed);
        let ratio = match mode {
            ViewMode::ThreeColorClash => 16.0 / 15.0,
            ViewMode::FourColorValid => 1.5,
            ViewMode::SevenColorHex => 1.75,
        };
        ParametricSound::new(246.94, ratio, 0.16)
    }

    fn sound(&self, t: f64) -> SoundSpec {
        let (mode, _) = view_params(t, None, self.seed);
        let base = 246.94_f32;
        let second = match mode {
            ViewMode::ThreeColorClash => base * (16.0 / 15.0),
            ViewMode::FourColorValid => base * 1.5,
            ViewMode::SevenColorHex => base * 1.75,
        };
        SoundSpec::arpeggio(&[base, second, base * 2.0], 1.1, 0.18)
    }

    fn reveal(&self) -> &'static str {
        "Eleven unit rods hinge seven points into the Moser spindle: try three colors anywhere and \
         at least one unit edge is forced into a clash, proving chi(R^2) >= 4. Four colors free the \
         spindle cleanly, while a periodic 7-hex tiling bounds the plane at chi(R^2) <= 7."
    }

    fn deep_cuts(&self) -> &'static [&'static str] {
        &[
            "Rotating two rigid unit rhombi around an apex by 2*asin(1/(2*sqrt(3))) pins both far tips at exact unit distance, blocking every 3-coloring in 3^7 = 2187 cases.",
            "Replacing (q + 2*r) mod 7 with the Eisenstein norm-7 shift (q + 3*r) mod 7 separates every same-color hex center by sqrt(21)*s, well past distance 1.",
            "Aubrey de Grey (2018) pushed chi(R^2) >= 5 using a 1581-vertex graph; openai/math Family 158 reports 6 <= chi(R^2) <= 7 via a 2026 Lean preprint.",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    #[test]
    fn moser_edges_coloring_threshold_and_hex_seven_color_hold() {
        let verts = moser_spindle_vertices();
        for &(u, v) in &MOSER_SPINDLE_EDGES {
            let dx = verts[u].0 - verts[v].0;
            let dy = verts[u].1 - verts[v].1;
            let dist = (dx * dx + dy * dy).sqrt();
            assert!((dist - 1.0).abs() < 1e-12, "edge ({u},{v}) dist={dist}");
        }
        assert_eq!(count_proper_colorings(3), 0);
        assert!(count_proper_colorings(4) > 0);

        for ix in -12..=12 {
            for iy in -12..=12 {
                let x = f64::from(ix) * 0.21;
                let y = f64::from(iy) * 0.21;
                let c0 = hex_seven_color(x, y, 0.45);
                for dir in 0..12 {
                    let ang = TAU * (dir as f64) / 12.0;
                    let c1 = hex_seven_color(x + crate::fmath::cos(ang), y + crate::fmath::sin(ang), 0.45);
                    assert_ne!(c0, c1, "unit-distance clash at ({x},{y}) dir={dir}");
                }
            }
        }

        let r = MoserSpindle::new();
        let mut a = Canvas::new(64, 24);
        let mut b = Canvas::new(64, 24);
        r.render(&mut a, 0.0);
        r.render_poked(&mut b, 0.0, &[(0.85, 0.8)]);
        assert_ne!(a.to_text(), b.to_text());
    }
}

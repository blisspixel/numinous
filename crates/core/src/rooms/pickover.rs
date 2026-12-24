//! Pickover attractor: nested trig map with a characteristic swirl.
//!
//! x' = sin(a y) - z cos(b x); y' = z sin(c x) - cos(d y); z' = sin(x).
//! Projected to xy. See `docs/ROOMS.md`.

use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::surface::Surface;

const ITERS: usize = 24_000;

fn step([x, y, z]: [f64; 3], [a, b, c, d]: [f64; 4]) -> [f64; 3] {
    [
        crate::fmath::sin(a * y) - z * crate::fmath::cos(b * x),
        z * crate::fmath::sin(c * x) - crate::fmath::cos(d * y),
        crate::fmath::sin(x),
    ]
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

fn params(t: f64, hand: Option<(f64, f64)>, seed: u64) -> (f64, f64, f64, f64) {
    // Gallery basin: classic a,b with positive c,d. Negative c,d collapse to a
    // tiny periodic freckle (tens of unique cells instead of thousands).
    let s = if seed == 0 {
        0.0
    } else {
        (seed % 5) as f64 * 0.015
    };
    let _ = phase_unit(t);
    // The hand's b band sits lower than the tour's. Around b = 2.45 a sideways
    // drag crosses thin windows where the figure drops out and comes back.
    let (da, db) = if let Some((x, y)) = hand {
        ((x - 0.5) * 0.18, (y - 0.5) * 0.22 - 0.05)
    } else {
        (0.0, 0.0)
    };
    (
        (-0.76 + da + s).clamp(-0.9, -0.55),
        (2.45 + db).clamp(2.2, 2.7),
        1.253,
        1.5,
    )
}

fn draw_iters(canvas: &mut dyn Surface, a: f64, b: f64, c: f64, d: f64, iters: usize) {
    let (width, height) = canvas.draw_bounds();
    if width == 0 || height == 0 {
        return;
    }
    let mut x = 0.1_f64;
    let mut y = 0.1_f64;
    let mut z = 0.1_f64;
    // Since z' = sin(x), |z| <= 1. The two other coordinates are sums of
    // terms bounded by one, so every iterate lies in [-2, 2] on both axes.
    // Keep that viewport fixed: fitting each orbit to its own extrema makes
    // a nearly periodic orbit swell into a bright plate as the parameters move.
    let mx = width as f64 * 0.05;
    let my = height as f64 * 0.05;
    let iw = (width as f64 - 2.0 * mx).max(1.0);
    let ih = (height as f64 - 2.0 * my).max(1.0);
    for i in 0..iters {
        [x, y, z] = step([x, y, z], [a, b, c, d]);
        let u = (x + 2.0) / 4.0;
        let v = (y + 2.0) / 4.0;
        let ix = (mx + u * iw).round() as i32;
        let iy = (my + (1.0 - v) * ih).round() as i32;
        let ch = if i % 10 == 0 { '#' } else { '*' };
        canvas.plot(ix, iy, ch);
        if i % 2 == 0 {
            canvas.plot(ix + 1, iy, ch);
        }
        if i % 4 == 0 {
            canvas.plot(ix, iy + 1, '.');
        }
    }
}

fn draw(canvas: &mut dyn Surface, a: f64, b: f64, c: f64, d: f64) {
    draw_iters(canvas, a, b, c, d, ITERS);
}

/// Pickover attractor room.
#[derive(Debug, Default)]
pub struct Pickover {
    seed: u64,
}

impl Pickover {
    /// Create the room with default seed (0).
    #[must_use]
    pub fn new() -> Self {
        Self { seed: 0 }
    }
    /// Create with variation seed.
    #[must_use]
    pub fn new_with(seed: u64) -> Self {
        Self { seed }
    }
}

impl Room for Pickover {

    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (a, b, c, d) = params(t, None, self.seed);
        let iters = 1_200 + (phase_unit(t) * (ITERS - 1_200) as f64).round() as usize;
        draw_iters(canvas, a, b, c, d, iters);
    }

    fn postcard_t(&self) -> f64 {
        0.4
    }

    fn motif(&self) -> Option<crate::motifs::Motif> {
        Some(crate::motifs::Motif {
            key: "pickover",
            root: 277.18,
            tempo: 100,
            line: &[0, 4, 8, 12, 8, 4, 14, 8],
            encodes: "nested sin and cos with a z-memory",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: TUNE A AND B")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (a, b, _c, _d) = params(t, None, self.seed);
        Some(format!("a={a:.2}  b={b:.2}  DRAG:TUNE"))
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (a, b, c, d) = params(t, hands.last().copied(), self.seed);
        draw(canvas, a, b, c, d);
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (a, b, c, d) = params(t, hands.last().copied(), self.seed);
        let mut x = 0.1_f64;
        let mut y = 0.1_f64;
        let mut z = 0.1_f64;
        for _ in 0..40 {
            [x, y, z] = step([x, y, z], [a, b, c, d]);
            if !x.is_finite() || !y.is_finite() || x.abs() > 50.0 || y.abs() > 50.0 {
                return Some(format!("a={a:.2} b={b:.2}  span=0  div"));
            }
        }
        let mut min_x = x;
        let mut max_x = x;
        let mut min_y = y;
        let mut max_y = y;
        for _ in 0..500 {
            let [nx, ny, nz] = step([x, y, z], [a, b, c, d]);
            if !nx.is_finite() || !ny.is_finite() || nx.abs() > 50.0 || ny.abs() > 50.0 {
                break;
            }
            x = nx;
            y = ny;
            z = nz;
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let span = ((max_x - min_x) * (max_y - min_y)).max(0.0).sqrt();
        Some(format!("a={a:.2} b={b:.2}  span={span:.2}"))
    }

    fn reveal(&self) -> &'static str {
        "Clifford Pickover popularized nested trigonometric maps that produce \
         swirling strange attractors in three dimensions. This room projects the \
         orbit and lets the hand retune the leading coefficients."
    }
}

#[cfg(test)]
mod tests {
    use super::Pickover;
    use crate::canvas::Canvas;
    use crate::room::{Room, RoomInput};

    #[test]
    fn status_invites() {
        let s = Pickover::new().status(0.3).unwrap();
        assert!(s.contains("DRAG") || s.contains("TUNE"));
        assert!(s.chars().count() <= 56);
    }

    #[test]
    fn tune_changes() {
        let r = Pickover::new();
        let o = r.status(0.3).unwrap();
        let a = r
            .status_input(
                0.3,
                &[RoomInput::PointerDown {
                    x: 0.1,
                    y: 0.9,
                    t: 0.0,
                }],
            )
            .unwrap();
        assert_ne!(o, a);
    }

    #[test]
    fn render_ink() {
        let mut c = Canvas::new(80, 56);
        Pickover::new().render(&mut c, 0.4);
        assert!(c.ink_count() > 80, "the postcard must show a visible orbit");
        for t in [0.0, 0.35, 0.4, 0.5, 0.55, 0.9] {
            let mut large = Canvas::new(120, 70);
            Pickover::new().render(&mut large, t);
            assert!(large.ink_count() > 150, "t={t}: the orbit is missing");
        }
    }

    #[test]
    fn motif_ok() {
        assert!(Pickover::new().motif().unwrap().line.len() >= 6);
    }

    #[test]
    fn the_projection_uses_the_maps_fixed_bounds() {
        #[derive(Default)]
        struct FirstMark(Option<(i32, i32)>);
        impl crate::surface::Surface for FirstMark {
            fn width(&self) -> usize { 120 }
            fn height(&self) -> usize { 70 }
            fn plot(&mut self, x: i32, y: i32, _: char) {
                self.0.get_or_insert((x, y));
            }
        }
        // Substitution into the published map at a=-0.76 and b=2.45 gives
        // (-0.172940591, -0.976273839) for the first iterate of (0.1,0.1,0.1).
        // It belongs at (55,50) in the fixed [-2,2] view, independently of
        // the extrema that the remaining orbit happens to visit.
        let mut first = FirstMark::default();
        Pickover::new().render(&mut first, 0.5);
        assert_eq!(first.0, Some((55, 50)));

        // The bounds are invariant, including the corners and every seed
        // variation's parameter tour, rather than fitted to one screenshot.
        for seed in 0..5 {
            for phase in 0..=20 {
                let (a, b, c, d) = super::params(phase as f64 / 20.0, None, seed);
                for x in [-2.0, -1.0, 0.0, 1.0, 2.0] {
                    for y in [-2.0, -1.0, 0.0, 1.0, 2.0] {
                        for z in [-1.0, 0.0, 1.0] {
                            let [nx, ny, nz] = super::step([x, y, z], [a,b,c,d]);
                            assert!(nx.abs() <= 2.0 && ny.abs() <= 2.0 && nz.abs() <= 1.0);
                        }
                    }
                }
            }
        }
    }
}

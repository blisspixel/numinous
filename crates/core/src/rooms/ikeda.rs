//! Ikeda map: complex dissipative chaos from laser optics.
//!
//! z_{n+1} = a + b z_n exp(i (c - d/(1+|z|^2))).
//! See `docs/ROOMS.md`.

use super::phase_plane::PhasePlane;
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::surface::Surface;

const ITERS: usize = 7_000;

/// One window for the classic island and the large orbits a hand can reach.
/// Fitting each frame to its own extrema magnified the compact island until
/// it filled the raster.
const VIEW_MIN: (f64, f64) = (-1.80, -2.95);
const VIEW_MAX: (f64, f64) = (6.80, 7.45);

/// The first half of the full walk alternates a large orbit with a compact
/// island. Linux measured 4 general flashes per second at 4x in Vector and
/// Modern from that alternation. Walking the compact half through u=1 still
/// measured 6 general flashes per second at 8x in every era, and a walk that
/// reached u=0.58 still measured a raw rate of 3 at 8x. The automatic tour
/// stays in the classic neighborhood, where those rates are zero.
const STABLE_PHASE_START: f64 = 0.5;
const STABLE_PHASE_END: f64 = 0.55;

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

fn params(t: f64, hand: Option<(f64, f64)>, seed: u64) -> (f64, f64) {
    let s = if seed == 0 {
        0.0
    } else {
        (seed % 5) as f64 * 0.01
    };
    // Classic a=1.0, b=0.9, c=0.4, d=6
    if let Some((x, y)) = hand {
        (0.6 + x * 0.6 + s, 0.7 + y * 0.25)
    } else {
        let u = STABLE_PHASE_START
            + phase_unit(t) * (STABLE_PHASE_END - STABLE_PHASE_START);
        (0.9 + u * 0.2 + s, 0.85 + (1.0 - u) * 0.1)
    }
}

fn orbit(a: f64, b: f64) -> Vec<(f64, f64)> {
    let c = 0.4;
    let d = 6.0;
    let mut x: f64 = 0.1;
    let mut y: f64 = 0.1;
    for _ in 0..40 {
        let r2 = x * x + y * y;
        let phase = c - d / (1.0 + r2);
        let (st, ct) = crate::fmath::sin_cos(phase);
        let nx = a + b * (x * ct - y * st);
        let ny = b * (x * st + y * ct);
        if !nx.is_finite() || !ny.is_finite() {
            return Vec::new();
        }
        x = nx;
        y = ny;
    }
    let mut pts = Vec::with_capacity(ITERS);
    for _ in 0..ITERS {
        let r2 = x * x + y * y;
        let phase = c - d / (1.0 + r2);
        let (st, ct) = crate::fmath::sin_cos(phase);
        let nx = a + b * (x * ct - y * st);
        let ny = b * (x * st + y * ct);
        if !nx.is_finite() || !ny.is_finite() {
            break;
        }
        x = nx;
        y = ny;
        pts.push((x, y));
    }
    pts
}

fn draw(canvas: &mut dyn Surface, a: f64, b: f64) {
    let (width, height) = canvas.draw_bounds();
    if width == 0 || height == 0 {
        return;
    }
    let pts = orbit(a, b);
    let Some(plane) = PhasePlane::fit(canvas, [VIEW_MIN, VIEW_MAX].into_iter()) else {
        return;
    };
    for (i, &(px, py)) in pts.iter().enumerate() {
        let (ix, iy) = plane.point(px, py);
        let ch = if i % 11 == 0 { '#' } else { '*' };
        canvas.plot(ix, iy, ch);
    }
}

/// Ikeda map room.
#[derive(Debug, Default)]
pub struct Ikeda {
    seed: u64,
}

impl Ikeda {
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

impl Room for Ikeda {

    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (a, b) = params(t, None, self.seed);
        draw(canvas, a, b);
    }

    fn postcard_t(&self) -> f64 {
        0.5
    }

    fn motif(&self) -> Option<crate::motifs::Motif> {
        Some(crate::motifs::Motif {
            key: "ikeda",
            root: 293.66,
            tempo: 102,
            line: &[0, 4, 8, 11, 8, 4, 14, 8],
            encodes: "phase twist from intensity in a complex map",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: TUNE A AND B")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (a, b) = params(t, None, self.seed);
        Some(format!("a={a:.2}  b={b:.2}  DRAG:TUNE"))
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (a, b) = params(t, hands.last().copied(), self.seed);
        draw(canvas, a, b);
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (a, b) = params(t, hands.last().copied(), self.seed);
        let c = 0.4;
        let d = 6.0;
        let mut x = 0.1_f64;
        let mut y = 0.1_f64;
        for _ in 0..40 {
            let r2 = x * x + y * y;
            let phase = c - d / (1.0 + r2);
            let (st, ct) = crate::fmath::sin_cos(phase);
            let nx = a + b * (x * ct - y * st);
            let ny = b * (x * st + y * ct);
            x = nx;
            y = ny;
            if !x.is_finite() || !y.is_finite() || x.abs() > 50.0 || y.abs() > 50.0 {
                return Some(format!("a={a:.2} b={b:.2}  span=0  div"));
            }
        }
        let mut min_x = x;
        let mut max_x = x;
        let mut min_y = y;
        let mut max_y = y;
        for _ in 0..400 {
            let r2 = x * x + y * y;
            let phase = c - d / (1.0 + r2);
            let (st, ct) = crate::fmath::sin_cos(phase);
            let nx = a + b * (x * ct - y * st);
            let ny = b * (x * st + y * ct);
            if !nx.is_finite() || !ny.is_finite() || nx.abs() > 50.0 || ny.abs() > 50.0 {
                break;
            }
            x = nx;
            y = ny;
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let span = ((max_x - min_x) * (max_y - min_y)).max(0.0).sqrt();
        Some(format!("a={a:.2} b={b:.2}  span={span:.2}"))
    }

    fn reveal(&self) -> &'static str {
        "The Ikeda map models a laser pulse in a ring cavity: each pass multiplies \
         by a complex phase that depends on intensity. At high b it folds into a \
         curly strange attractor; low b collapses toward a fixed point."
    }
}

#[cfg(test)]
mod tests {
    use super::Ikeda;
    use crate::canvas::Canvas;
    use crate::room::{Room, RoomInput};

    #[test]
    fn status_invites() {
        let s = Ikeda::new().status(0.3).unwrap();
        assert!(s.contains("DRAG") || s.contains("TUNE"));
        assert!(s.chars().count() <= 56);
    }

    #[test]
    fn tune_changes() {
        let r = Ikeda::new();
        let o = r.status(0.3).unwrap();
        let a = r
            .status_input(
                0.3,
                &[RoomInput::PointerDown {
                    x: 0.85,
                    y: 0.2,
                    t: 0.0,
                }],
            )
            .unwrap();
        assert_ne!(o, a);
    }

    #[test]
    fn render_ink() {
        let mut c = Canvas::new(40, 28);
        Ikeda::new().render(&mut c, 0.5);
        assert!(c.ink_count() > 20);
    }

    #[test]
    fn motif_ok() {
        assert!(Ikeda::new().motif().unwrap().line.len() >= 6);
    }

    #[test]
    fn the_automatic_tour_stays_inside_the_fixed_window() {
        for i in 0..=32 {
            let t = i as f64 / 32.0;
            let (a, b) = super::params(t, None, 0);
            let pts = super::orbit(a, b);
            assert_eq!(
                pts.len(),
                super::ITERS,
                "t={t} a={a:.3} b={b:.3} left the map"
            );
            for (x, y) in pts {
                assert!(
                    (super::VIEW_MIN.0..=super::VIEW_MAX.0).contains(&x)
                        && (super::VIEW_MIN.1..=super::VIEW_MAX.1).contains(&y),
                    "t={t} a={a:.3} b={b:.3} left the window at ({x}, {y})"
                );
            }
        }
    }
}

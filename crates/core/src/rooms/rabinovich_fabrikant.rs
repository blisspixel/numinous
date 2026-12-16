//! Rabinovich-Fabrikant equations: continuous chaos with cubic terms.
//!
//! Projected to xy. See `docs/ROOMS.md`.

use super::phase_plane::PhasePlane;
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::surface::Surface;

/// The automatic tour stops here. Past this phase the flow leaves any bounded
/// window, and a step one tenth this size agrees. Fitting the escape used to
/// fill the raster. At the end of this phase gamma is in the classic gallery
/// neighborhood.
const BOUNDED_PHASE: f64 = 0.55;

/// Orbits on the bounded end of the tour stay inside this window.
const VIEW_MIN: (f64, f64) = (-2.05, -0.45);
const VIEW_MAX: (f64, f64) = (-0.20, 2.65);

const STEPS: usize = 6_000;
const DT: f64 = 0.01;
/// A coordinate past this bound has left the attractor. Stop before it is drawn.
const ESCAPE: f64 = 50.0;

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
    // Classic gallery often uses gamma≈0.87, alpha≈1.1. Hand must leave that
    // neighborhood far enough that the projection is not a re-raster.
    let s = if seed == 0 {
        0.0
    } else {
        (seed % 5) as f64 * 0.015
    };
    if let Some((x, y)) = hand {
        (
            (0.25 + x * 0.95 + s).clamp(0.2, 1.25),
            (0.85 + y * 0.5).clamp(0.8, 1.4),
        )
    } else {
        let u = phase_unit(t) * BOUNDED_PHASE;
        (
            (0.7 + u * 0.35 + s).clamp(0.65, 1.1),
            (1.05 + (1.0 - u) * 0.15).clamp(0.95, 1.25),
        )
    }
}

fn field([x, y, z]: [f64; 3], g: f64, alpha: f64) -> [f64; 3] {
    [
        y * (z - 1.0 + x * x) + g * x,
        x * (3.0 * z + 1.0 - x * x) + g * y,
        -2.0 * z * (alpha + x * y),
    ]
}

fn integrate(g: f64, alpha: f64) -> Vec<(f64, f64, f64)> {
    let mut state = [-1.0, 0.0, 0.5];
    let mut out = Vec::with_capacity(STEPS);
    for _ in 0..STEPS {
        state = crate::numerics::rk4(state, DT, |sample| field(sample, g, alpha));
        let [x, y, z] = state;
        if !x.is_finite()
            || !y.is_finite()
            || !z.is_finite()
            || x.abs() > ESCAPE
            || y.abs() > ESCAPE
            || z.abs() > ESCAPE
        {
            break;
        }
        out.push((x, y, z));
    }
    out
}

fn draw(canvas: &mut dyn Surface, pts: &[(f64, f64, f64)]) {
    let (width, height) = canvas.draw_bounds();
    if width == 0 || height == 0 || pts.len() < 2 {
        return;
    }
    let Some(plane) = PhasePlane::fit(canvas, [VIEW_MIN, VIEW_MAX].into_iter()) else {
        return;
    };
    let mut prev: Option<(i32, i32)> = None;
    for (i, &(x, y, z)) in pts.iter().enumerate() {
        let (px, py) = plane.point(x, y);
        if let Some(o) = prev {
            let ch = if z > 0.5 {
                '#'
            } else if i % 5 == 0 {
                '+'
            } else {
                '*'
            };
            canvas.line(o.0, o.1, px, py, ch);
        }
        prev = Some((px, py));
    }
}

/// Rabinovich-Fabrikant room.
#[derive(Debug, Default)]
pub struct RabinovichFabrikant {
    seed: u64,
}

impl RabinovichFabrikant {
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

impl Room for RabinovichFabrikant {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (g, a) = params(t, None, self.seed);
        draw(canvas, &integrate(g, a));
    }

    fn postcard_t(&self) -> f64 {
        0.45
    }

    fn motif(&self) -> Option<crate::motifs::Motif> {
        Some(crate::motifs::Motif {
            key: "rab fab",
            root: 164.81,
            tempo: 102,
            line: &[0, 5, 3, 8, 12, 8, 3, 5],
            encodes: "cubic plasma chaos folding a continuous flow",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: TUNE GAMMA")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (g, _) = params(t, None, self.seed);
        Some(format!("gamma={g:.2}  DRAG:TUNE"))
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (g, a) = params(t, hands.last().copied(), self.seed);
        draw(canvas, &integrate(g, a));
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (g, alpha) = params(t, hands.last().copied(), self.seed);
        let pts = integrate(g, alpha);
        if pts.len() < STEPS {
            return Some(format!("g={g:.2}  span=0  div"));
        }
        let settled = &pts[200..];
        let mut min_x = f64::MAX;
        let mut max_x = f64::MIN;
        let mut min_y = f64::MAX;
        let mut max_y = f64::MIN;
        for &(x, y, _) in settled {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let span = ((max_x - min_x) * (max_y - min_y)).max(0.0).sqrt();
        Some(format!("g={g:.2}  span={span:.2}"))
    }

    fn reveal(&self) -> &'static str {
        "Rabinovich and Fabrikant proposed a cubic system modeling modulational \
         instability. For classic parameters the flow produces a strange \
         attractor with rich lobes; gamma steers the dissipation."
    }
}

#[cfg(test)]
mod tests {
    use super::RabinovichFabrikant;
    use crate::canvas::Canvas;
    use crate::room::{Room, RoomInput};

    #[test]
    fn status_invites() {
        let s = RabinovichFabrikant::new().status(0.3).unwrap();
        assert!(s.contains("DRAG") || s.contains("TUNE"));
        assert!(s.chars().count() <= 56);
    }

    #[test]
    fn tune_changes() {
        let r = RabinovichFabrikant::new();
        let o = r.status(0.3).unwrap();
        let a = r
            .status_input(
                0.3,
                &[RoomInput::PointerDown {
                    x: 0.9,
                    y: 0.5,
                    t: 0.0,
                }],
            )
            .unwrap();
        assert_ne!(o, a);
    }

    #[test]
    fn render_ink() {
        let mut c = Canvas::new(40, 28);
        RabinovichFabrikant::new().render(&mut c, 0.5);
        assert!(c.ink_count() > 10);
    }

    #[test]
    fn motif_ok() {
        assert!(RabinovichFabrikant::new().motif().unwrap().line.len() >= 6);
    }

    #[test]
    fn the_automatic_tour_stays_inside_the_fixed_window() {
        let (end_gamma, _) = super::params(1.0, None, 0);
        assert!(
            end_gamma >= 0.87,
            "the tour must reach the classic gamma neighborhood, got {end_gamma}"
        );
        for i in 0..=16 {
            let t = i as f64 / 16.0;
            let (g, alpha) = super::params(t, None, 0);
            let pts = super::integrate(g, alpha);
            assert!(
                pts.len() >= 5_000,
                "t={t} g={g:.3} alpha={alpha:.3} left the integrator early ({})",
                pts.len()
            );
            for &(x, y, _) in &pts {
                assert!(
                    (super::VIEW_MIN.0..=super::VIEW_MAX.0).contains(&x)
                        && (super::VIEW_MIN.1..=super::VIEW_MAX.1).contains(&y),
                    "t={t} left the window at ({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn a_finer_step_agrees_the_tour_stays_bounded() {
        for t in [0.0, 1.0] {
            let (g, alpha) = super::params(t, None, 0);
            let mut state = [-1.0, 0.0, 0.5];
            let dt = super::DT / 10.0;
            for _ in 0..(super::STEPS * 10) {
                state = crate::numerics::rk4(state, dt, |sample| super::field(sample, g, alpha));
                let [x, y, z] = state;
                assert!(
                    x.is_finite()
                        && y.is_finite()
                        && z.is_finite()
                        && x.abs() <= super::ESCAPE
                        && y.abs() <= super::ESCAPE
                        && z.abs() <= super::ESCAPE,
                    "t={t} left on the finer step at ({x}, {y}, {z})"
                );
                assert!(
                    (super::VIEW_MIN.0..=super::VIEW_MAX.0).contains(&x)
                        && (super::VIEW_MIN.1..=super::VIEW_MAX.1).contains(&y),
                    "t={t} finer step left the window at ({x}, {y})"
                );
            }
        }
    }
}

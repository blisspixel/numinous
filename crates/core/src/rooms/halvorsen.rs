//! A finite Halvorsen launch beside a reference orbit in a symmetry-axis view.
//!
//! x' = -a x - 4 y - 4 z - y^2 (cyclic). See `docs/ROOMS.md`.

use super::phase_plane::PhasePlane;
use super::{latest_hand, phase_unit};
use crate::room::{Room, RoomInput};
use crate::surface::Surface;
use std::sync::OnceLock;

const START: [f64; 3] = [-1.48, -1.51, 2.04];
const REFERENCE_A: f64 = 1.27;
const DT: f64 = 0.01;
const STATE_LIMIT: f64 = 25.0;

#[derive(Clone, Copy)]
struct Experiment {
    a: f64,
    steps: usize,
}

impl Experiment {
    fn new(t: f64, hand: Option<(f64, f64)>, seed: u64) -> Self {
        let offset = (seed % 5) as f64 * 0.02;
        let (a, steps) = match hand {
            Some((x, y)) => (1.0 + x * 0.8 + offset, 200 + (400.0 * y).round() as usize),
            None => (1.4 + phase_unit(t) * 0.4 + offset, 400),
        };
        Self { a, steps }
    }

    fn trace(self, mut visit: impl FnMut(usize, [f64; 3])) -> Reading {
        let mut state = START;
        let mut lo = [state[0], state[1]];
        let mut hi = lo;
        let mut retained = 0;
        visit(0, state);
        for step in 1..=self.steps {
            state = crate::numerics::rk4(state, DT, |p| flow(self.a, p));
            if !state
                .iter()
                .all(|v| v.is_finite() && v.abs() <= STATE_LIMIT)
            {
                break;
            }
            for axis in 0..2 {
                lo[axis] = lo[axis].min(state[axis]);
                hi[axis] = hi[axis].max(state[axis]);
            }
            retained = step;
            visit(step, state);
        }
        Reading {
            span: ((hi[0] - lo[0]) * (hi[1] - lo[1])).sqrt(),
            elapsed: retained as f64 * DT,
            limited: retained < self.steps,
        }
    }
}

struct Reading {
    span: f64,
    elapsed: f64,
    limited: bool,
}

fn flow(a: f64, [x, y, z]: [f64; 3]) -> [f64; 3] {
    [
        -a * x - 4.0 * y - 4.0 * z - y * y,
        -a * y - 4.0 * z - 4.0 * x - z * z,
        -a * z - 4.0 * x - 4.0 * y - x * x,
    ]
}

// Looking down (1,1,1) makes a cyclic change of coordinates a 120-degree turn.
fn project([x, y, z]: [f64; 3]) -> (f64, f64) {
    ((x - y) / 2.0_f64.sqrt(), (x + y - 2.0 * z) / 6.0_f64.sqrt())
}

fn reference() -> &'static [(f64, f64)] {
    static POINTS: OnceLock<Vec<(f64, f64)>> = OnceLock::new();
    POINTS.get_or_init(|| {
        let mut points = Vec::new();
        let reference = Experiment {
            a: REFERENCE_A,
            steps: 8_000,
        };
        reference.trace(|i, state| {
            if i >= 1_000 && i.is_multiple_of(8) {
                points.push(project(state));
            }
        });
        points
    })
}

fn draw(canvas: &mut dyn Surface, experiment: Experiment) {
    // The same world rectangle contains all three wings of the reference.
    let Some(plane) = PhasePlane::fit(canvas, [(-12.0, -14.0), (12.0, 9.0)].into_iter()) else {
        return;
    };
    for &(x, y) in reference() {
        let (px, py) = plane.point(x, y);
        canvas.plot(px, py, '.');
    }
    let mut previous = None;
    experiment.trace(|_, state| {
        let (x, y) = project(state);
        let next = plane.point(x, y);
        if let Some((px, py)) = previous
            && next != (px, py)
        {
            canvas.line(px, py, next.0, next.1, '*');
        }
        previous = Some(next);
    });
    if let Some((x, y)) = previous {
        let radius = (canvas.draw_bounds().1 / 85).min(3) as i32;
        canvas.line(x - radius, y, x + radius, y, 'o');
        canvas.line(x, y - radius, x, y + radius, 'o');
    }
}

/// Halvorsen attractor room.
#[derive(Debug, Default)]
pub struct Halvorsen {
    seed: u64,
}

impl Halvorsen {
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

impl Room for Halvorsen {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        draw(canvas, Experiment::new(t, None, self.seed));
    }

    fn postcard_t(&self) -> f64 {
        0.5
    }

    fn motif(&self) -> Option<crate::motifs::Motif> {
        Some(crate::motifs::Motif {
            key: "halvorsen",
            root: 220.0,
            tempo: 98,
            line: &[0, 4, 7, 11, 7, 4, 12, 4],
            encodes: "cyclic quadratic damping into a strange cloud",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: TUNE A AND TIME")
    }

    fn status(&self, t: f64) -> Option<String> {
        let a = Experiment::new(t, None, self.seed).a;
        Some(format!("a={a:.2}  dots: reference  DRAG:TUNE"))
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        draw(canvas, Experiment::new(t, latest_hand(pokes), self.seed));
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let Some(hand) = latest_hand(&crate::pokes_from_inputs(inputs)) else {
            return self.status(t);
        };
        let experiment = Experiment::new(t, Some(hand), self.seed);
        let reading = experiment.trace(|_, _| {});
        let outcome = if reading.limited { "  state limit" } else { "" };
        Some(format!(
            "a={:.2}  span={:.2}  time={:.2}{outcome}",
            experiment.a, reading.span, reading.elapsed
        ))
    }

    fn reveal(&self) -> &'static str {
        "The dots sample one orbit at damping a=1.27. The bright thread starts \
         from the same point. Drag sideways to change its damping and down to \
         follow it longer. Try tracing the three wings. Cycling x, y and z \
         turns this view by a third of a full turn. Span is the square root \
         of the area of the thread's x-y bounding box."
    }
}

#[cfg(test)]
mod tests {
    use super::Halvorsen;
    use crate::canvas::Canvas;
    use crate::room::{Room, RoomInput};

    #[test]
    fn cycling_coordinates_rotates_the_view_and_commutes_with_the_flow() {
        let rotate = |[x, y, z]: [f64; 3]| [y, z, x];
        let start = super::START;
        let expected = rotate(super::flow(1.27, start));
        let actual = super::flow(1.27, rotate(start));
        for (a, b) in actual.into_iter().zip(expected) {
            assert!((a - b).abs() < 1e-12);
        }
        let (x, y) = super::project(start);
        let (u, v) = super::project(rotate(start));
        let radius_sq = x * x + y * y;
        assert!((u * u + v * v - radius_sq).abs() < 1e-12);
        assert!((x * u + y * v + 0.5 * radius_sq).abs() < 1e-12);
    }

    #[test]
    fn finite_launch_agrees_with_step_refinement_and_reports_its_actual_extent() {
        let experiment = super::Experiment {
            a: 1.27,
            steps: 100,
        };
        let mut trajectory = Vec::new();
        let reading = experiment.trace(|_, state| trajectory.push(state));
        let mut refined = super::START;
        for _ in 0..400 {
            refined =
                crate::numerics::rk4(refined, super::DT / 4.0, |p| super::flow(experiment.a, p));
        }
        for (a, b) in trajectory.last().unwrap().iter().zip(refined) {
            assert!((a - b).abs() < 0.0001);
        }
        let width = |axis: usize| {
            let (lo, hi) = trajectory
                .iter()
                .map(|p| p[axis])
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                    (lo.min(v), hi.max(v))
                });
            hi - lo
        };
        assert_eq!(reading.span, (width(0) * width(1)).sqrt());
        assert_eq!(reading.elapsed, 1.0);
        assert!(!reading.limited);
    }

    #[test]
    fn deeper_hand_extends_the_same_launch_and_low_damping_stops_at_the_guard() {
        let launch = |y| {
            let mut states = Vec::new();
            let reading =
                super::Experiment::new(0.0, Some((0.5, y)), 0).trace(|_, point| states.push(point));
            assert!(!reading.limited);
            states
        };
        let short = launch(0.0);
        let long = launch(1.0);
        assert!(long.len() > short.len() && long.starts_with(&short));
        let weak = super::Experiment::new(0.0, Some((0.0, 1.0)), 0)
            .trace(|_, point| assert!(point.iter().all(|v| v.abs() <= super::STATE_LIMIT)));
        assert!(weak.limited);
        assert!((2.0..2.2).contains(&weak.elapsed));
        assert!(super::reference().len() > 800);
    }

    #[test]
    fn status_invites() {
        let s = Halvorsen::new().status(0.3).unwrap();
        assert!(s.contains("DRAG") || s.contains("TUNE"));
        assert!(s.chars().count() <= 56);
    }

    #[test]
    fn tune_changes() {
        let r = Halvorsen::new();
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
        Halvorsen::new().render(&mut c, 0.5);
        assert!(c.ink_count() > 20);
    }

    #[test]
    fn motif_ok() {
        assert!(Halvorsen::new().motif().unwrap().line.len() >= 6);
    }
}

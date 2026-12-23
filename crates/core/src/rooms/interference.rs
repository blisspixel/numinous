//! Two-source interference: Young's double-slit pattern on a line screen.
//!
//! Drag horizontally for source spacing and vertically for screen distance.

use super::{latest_hand, phase_unit};
use crate::room::{Room, RoomInput};
use crate::surface::Surface;

const DETECTOR_X: f64 = 0.75;

#[derive(Clone, Copy)]
struct Experiment {
    d: f64,
    wavelength: f64,
    distance: f64,
}

impl Experiment {
    fn new(t: f64, hand: Option<(f64, f64)>, seed: u64) -> Self {
        let offset = (seed % 5) as f64 * 0.02;
        let (d, distance) = match hand {
            Some((x, y)) => (0.05 + x * 0.4 + offset, 0.25 + 0.65 * y),
            None => (0.08 + phase_unit(t) * 0.3 + offset, 0.575),
        };
        Self {
            d,
            wavelength: 0.08 + (seed % 4) as f64 * 0.005,
            distance,
        }
    }

    fn sources(self) -> [f64; 2] {
        [0.5 - self.d * 0.5, 0.5 + self.d * 0.5]
    }

    fn paths(self, x: f64) -> [f64; 2] {
        self.sources().map(|s| crate::fmath::hypot(x - s, self.distance))
    }

    // Equal in-phase amplitudes, normalized to the central maximum. Distances
    // are exact for the line screen. The angular far-field approximation is
    // used only in the handheld fringe-spacing readout.
    fn intensity(self, x: f64) -> f64 {
        let [r1, r2] = self.paths(x);
        let phase = std::f64::consts::TAU * (r1 - r2) / self.wavelength;
        0.5 * (1.0 + crate::fmath::cos(phase))
    }
}

fn detector_mark(canvas: &mut dyn Surface, (x, y): (i32, i32), radius: i32) {
    canvas.line(x - radius, y - radius, x + radius, y + radius, 'X');
    canvas.line(x - radius, y + radius, x + radius, y - radius, 'X');
}

fn draw(canvas: &mut dyn Surface, experiment: Experiment) {
    let (width, height) = canvas.draw_bounds();
    if width == 0 || height == 0 {
        return;
    }
    let w = (width - 1) as f64;
    let h = (height - 1) as f64;
    let left = (0.06 * w).round() as i32;
    let right = (0.94 * w).round() as i32;
    let span = f64::from(right - left);
    let column = |x: f64| left + (x * span).round() as i32;
    let sources_y = (0.09 * h).round() as i32;
    let screen_y = ((0.12 + 0.34 * experiment.distance) * h).round() as i32;
    let detector = column(DETECTOR_X);
    let sources = experiment.sources().map(column);
    canvas.line(left, screen_y, right, screen_y, '-');
    let radius = (0.014 * h).round().clamp(0.0, 3.0) as i32;
    let paths = experiment.paths(DETECTOR_X);
    for (source, length) in sources.into_iter().zip(paths) {
        canvas.line(source, sources_y, detector, screen_y, '+');
        for n in 1..=(length / experiment.wavelength).floor() as u32 {
            let fraction = f64::from(n) * experiment.wavelength / length;
            let x = f64::from(source) + fraction * f64::from(detector - source);
            let y = f64::from(sources_y) + fraction * f64::from(screen_y - sources_y);
            canvas.line(
                x.round() as i32,
                y.round() as i32 - radius,
                x.round() as i32,
                y.round() as i32 + radius,
                '#',
            );
        }
    }
    for source in sources {
        canvas.line(source - radius, sources_y, source + radius, sources_y, 'o');
        canvas.line(source, sources_y - radius, source, sources_y + radius, 'o');
    }
    detector_mark(canvas, (detector, screen_y), radius);

    let bottom = (0.85 * h).round() as i32;
    let film_y = (0.90 * h).round() as i32;
    let film_height = (0.025 * h).round().clamp(1.0, 8.0) as i32;
    canvas.line(left, bottom, right, bottom, '-');
    let mut previous = None;
    for px in left..=right {
        // Sample the marked detector at its exact physical coordinate even
        // when its screen column was rounded on a small text surface.
        let x = if px == detector {
            DETECTOR_X
        } else {
            f64::from(px - left) / span.max(1.0)
        };
        let i = experiment.intensity(x);
        let py = bottom - (0.39 * h * i).round() as i32;
        if let Some(last_y) = previous {
            canvas.line(px - 1, last_y, px, py, '*');
        }
        previous = Some(py);
        let mark = if i > 0.75 {
            '#'
        } else if i > 0.45 {
            '*'
        } else if i > 0.2 {
            '+'
        } else if i > 0.05 {
            '.'
        } else {
            ' '
        };
        for row in film_y..film_y + film_height {
            canvas.plot(px, row, mark);
        }
    }
    let i = experiment.intensity(DETECTOR_X);
    detector_mark(
        canvas,
        (detector, bottom - (0.39 * h * i).round() as i32),
        radius,
    );
}

/// Two-source interference room.
#[derive(Debug, Default)]
pub struct Interference {
    seed: u64,
}

impl Interference {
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

impl Room for Interference {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        draw(canvas, Experiment::new(t, None, self.seed));
    }

    fn postcard_t(&self) -> f64 {
        0.5
    }

    fn motif(&self) -> Option<crate::motifs::Motif> {
        Some(crate::motifs::Motif {
            key: "interference",
            root: 587.33,
            tempo: 76,
            line: &[0, 5, 0, 7, 0, 12, 0, 7],
            encodes: "path difference decides bright and dark",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: MOVE SOURCES AND SCREEN")
    }

    fn status(&self, t: f64) -> Option<String> {
        let d = Experiment::new(t, None, self.seed).d;
        Some(format!("d={d:.2}  o sources  X detector  DRAG:D"))
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        draw(canvas, Experiment::new(t, latest_hand(pokes), self.seed));
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let Some(hand) = latest_hand(&crate::pokes_from_inputs(inputs)) else {
            return self.status(t);
        };
        let experiment = Experiment::new(t, Some(hand), self.seed);
        let fringe = experiment.wavelength / experiment.d;
        let intensity = experiment.intensity(DETECTOR_X);
        Some(format!(
            "d={:.2}  lam={:.3}  fr~{fringe:.2}  L={:.2}  I={intensity:.2}",
            experiment.d, experiment.wavelength, experiment.distance
        ))
    }

    fn reveal(&self) -> &'static str {
        "Slide sideways to spread two equal wave sources (o). Drag down to move \
         their screen away. Each tick marks a wavelength on the way to the \
         detector (X). Its reading sits on the brightness curve above the \
         fringe strip. A whole wavelength of path difference gives a peak, \
         an odd half wavelength gives darkness. Divide wavelength by source \
         spacing to get fr~, the far-field spacing in sin(theta)."
    }
}

#[cfg(test)]
mod tests {
    use super::Interference;
    use crate::canvas::Canvas;
    use crate::room::{Room, RoomInput};

    #[test]
    fn equal_paths_and_odd_half_wavelengths_have_opposite_brightness() {
        let base = super::Experiment::new(0.0, Some((0.8, 0.4)), 7);
        assert_eq!(base.intensity(0.5), 1.0);
        for x in [0.0, 0.1, 0.34, 0.5] {
            assert!((base.intensity(x) - base.intensity(1.0 - x)).abs() < 1e-12);
        }
        let x = super::DETECTOR_X;
        let [a, b] = base.sources();
        let difference = (crate::fmath::hypot(x - a, base.distance) - crate::fmath::hypot(x - b, base.distance)).abs();
        let bright = super::Experiment {
            wavelength: difference,
            ..base
        };
        let dark = super::Experiment {
            wavelength: 2.0 * difference,
            ..base
        };
        assert!((bright.intensity(x) - 1.0).abs() < 1e-12);
        assert!(dark.intensity(x) < 1e-12);
    }

    #[test]
    fn repeated_samples_hold_the_pattern_and_screen_distance_is_independent_of_spacing() {
        let room = Interference::new_with(7);
        let fixed = RoomInput::PointerDown {
            x: 0.6,
            y: 0.2,
            t: 0.0,
        };
        let again = RoomInput::PointerMove {
            x: 0.6,
            y: 0.2,
            t: 0.7,
        };
        let farther = RoomInput::PointerMove {
            x: 0.6,
            y: 0.9,
            t: 0.7,
        };
        let view = |inputs: &[RoomInput]| {
            let mut canvas = Canvas::new(72, 32);
            room.render_input(&mut canvas, 0.4, inputs);
            canvas.to_text()
        };
        assert_eq!(view(&[fixed]), view(&[fixed, again]));
        assert_ne!(view(&[fixed]), view(&[fixed, farther]));
        let near = room.status_input(0.0, &[fixed]).unwrap();
        let far = room.status_input(0.0, &[fixed, farther]).unwrap();
        assert_eq!(near.split("L=").next(), far.split("L=").next());
        assert_ne!(near, far);
        assert!(near.starts_with("d=0.33  lam=0.095"));
    }

    #[test]
    fn the_same_detector_is_marked_on_the_screen_and_its_measured_curve() {
        let room = Interference::new();
        let mut canvas = Canvas::new(101, 101);
        let input = RoomInput::PointerDown {
            x: 0.6,
            y: 0.4,
            t: 0.0,
        };
        room.render_input(&mut canvas, 0.0, &[input]);
        // These coordinates give d=0.29 and L=0.51. The paths to x=0.75
        // differ by 0.1244 units to four decimals, nearly 1.5 wavelengths.
        assert_eq!(canvas.cell(37, 9), Some('o'));
        assert_eq!(canvas.cell(63, 9), Some('o'));
        assert_eq!(canvas.cell(72, 29), Some('X'));
        assert_eq!(canvas.cell(72, 84), Some('X'));
        assert!(
            room.status_input(0.0, &[input])
                .unwrap()
                .ends_with("I=0.03")
        );
    }

    #[test]
    fn status_invites() {
        let s = Interference::new().status(0.3).unwrap();
        assert!(s.contains("DRAG") || s.contains("fringe"));
        assert!(s.chars().count() <= 56);
    }

    #[test]
    fn spacing_changes() {
        let r = Interference::new();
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
    fn postcard_has_ink() {
        let mut c = Canvas::new(48, 24);
        Interference::new().render(&mut c, 0.5);
        assert!(c.ink_count() > 0);
    }
}

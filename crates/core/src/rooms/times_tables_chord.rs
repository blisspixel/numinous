//! A caller-paced falsification game. Both marks trace the same closed curve.
//! Only one remains a third of the way along the selected chord.

use super::{
    OUTLINE_STEPS, PI, Surface, TAU, mandelbrot_main_cardioid, plate_radius, times_table_envelope,
    to_pixel,
};
use crate::rng::SplitMix64;

type Point = (f64, f64);
const OFFSET: usize = OUTLINE_STEPS / 8;

/// Optional actions after the Times Tables connection has been revealed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChordAction {
    /// Start another comparison or return to the ordinary dial.
    Toggle,
    /// Step one chord backward.
    Back,
    /// Step one chord forward.
    Forward,
    /// Pick the cross.
    Cross,
    /// Pick the open square.
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Trial {
    index: usize,
    cross_is_contact: bool,
    choice: Option<bool>,
}

struct Witness {
    start: Point,
    end: Point,
    contact: Point,
    shifted: Point,
    complex: Point,
}

fn angle(index: usize) -> f64 {
    (index % OUTLINE_STEPS) as f64 * TAU / OUTLINE_STEPS as f64
}

fn circle(t: f64) -> Point {
    (crate::fmath::cos(t), crate::fmath::sin(t))
}

impl Trial {
    pub(super) fn new(seed: u64) -> Self {
        let mut rng = SplitMix64::new(seed);
        Self {
            index: rng.below(OUTLINE_STEPS as u64) as usize,
            cross_is_contact: rng.below(2) == 0,
            choice: None,
        }
    }

    fn witness(self) -> Witness {
        let t = angle(self.index);
        Witness {
            start: circle(t),
            end: circle(2.0 * t),
            contact: times_table_envelope(t),
            shifted: times_table_envelope(angle(self.index + OFFSET)),
            complex: mandelbrot_main_cardioid(t + PI),
        }
    }

    pub(super) fn act(&mut self, action: ChordAction) {
        match action {
            ChordAction::Back => self.index = (self.index + OUTLINE_STEPS - 1) % OUTLINE_STEPS,
            ChordAction::Forward => self.index = (self.index + 1) % OUTLINE_STEPS,
            ChordAction::Cross | ChordAction::Square => {
                self.choice.get_or_insert(action == ChordAction::Cross);
            }
            ChordAction::Toggle => {}
        }
    }

    pub(super) fn status(self) -> String {
        let special = match self.index {
            0 => "P=Q",
            n if n == OUTLINE_STEPS / 2 => "CUSP",
            _ => "",
        };
        let Some(cross) = self.choice else {
            return format!("STAYS? 1=+ 2=BOX  , . STEP  3 BACK {special}")
                .trim_end()
                .to_string();
        };
        let outcome = if cross == self.cross_is_contact {
            "YES"
        } else {
            "MISS"
        };
        let mark = if self.cross_is_contact { "+" } else { "BOX" };
        let (x, y) = self.witness().complex;
        let where_on_chord = if special.is_empty() { "1/3" } else { special };
        format!("{outcome} {mark} {where_on_chord} C={x:.3},{y:.3} 3 BACK")
    }

    pub(super) fn draw(self, canvas: &mut dyn Surface) {
        let (w, h) = (canvas.width() as f64, canvas.height() as f64);
        if w < 2.0 || h < 2.0 {
            return;
        }
        let aspect = canvas.char_aspect();
        let radius = plate_radius(w, h, aspect);
        // Rotate every point together so P starts at the top, like the dial.
        // The presentation shift used in the reveal never enters this frame.
        let px = |(x, y): Point| to_pixel(w / 2.0, h / 2.0, radius, aspect, (y, -x));
        let mut last = px(times_table_envelope(0.0));
        for index in 1..=OUTLINE_STEPS {
            let next = px(times_table_envelope(angle(index)));
            canvas.line(last.0, last.1, next.0, next.1, '.');
            last = next;
        }
        let witness = self.witness();
        let a = px(witness.start);
        let b = px(witness.end);
        canvas.line(a.0, a.1, b.0, b.1, '*');
        let (cross, square) = if self.cross_is_contact {
            (px(witness.contact), px(witness.shifted))
        } else {
            (px(witness.shifted), px(witness.contact))
        };
        let r = (radius * 0.045).round().clamp(1.0, 12.0) as i32;
        let (x, y) = cross;
        canvas.line(x - r, y, x + r, y, '#');
        canvas.line(x, y - r, x, y + r, '#');
        let (x, y) = square;
        for side in [-r, r] {
            canvas.line(x - r, y + side, x + r, y + side, '#');
            canvas.line(x + side, y - r, x + side, y + r, '#');
        }
        if self.choice.is_some() {
            let (x, y) = px(witness.contact);
            canvas.plot(x, y, '@');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{canvas::Canvas, fmath, photosensitivity, raster::Raster};

    fn residual(start: Point, end: Point, point: Point) -> f64 {
        let d = (end.0 - start.0, end.1 - start.1);
        ((point.0 - start.0) * d.1 - (point.1 - start.1) * d.0).abs() / fmath::hypot(d.0, d.1)
    }

    #[test]
    fn contact_follows_the_line_and_the_complex_frame() {
        let mut worst = 0.0_f64;
        let mut trial = Trial::new(0);
        let mut misses = [0; 10];
        for i in 0..OUTLINE_STEPS {
            trial.index = i;
            let w = trial.witness();
            let t = angle(i);
            assert!((w.complex.0 + 0.75 * w.contact.0).abs() < 1e-12);
            assert!((w.complex.1 + 0.75 * w.contact.1).abs() < 1e-12);
            assert_eq!(
                w.shifted,
                times_table_envelope(angle((i + OFFSET) % OUTLINE_STEPS))
            );
            if i == 0 {
                assert_eq!(w.start, w.end);
                assert!(trial.status().contains("P=Q"));
                continue;
            }
            worst = worst.max(residual(w.start, w.end, w.contact));
            let d = (w.end.0 - w.start.0, w.end.1 - w.start.1);
            let fraction = ((w.contact.0 - w.start.0) * d.0 + (w.contact.1 - w.start.1) * d.1)
                / (d.0 * d.0 + d.1 * d.1);
            assert!((fraction - 1.0 / 3.0).abs() < 1e-12);
            if i == OUTLINE_STEPS / 2 {
                assert!(trial.status().contains("CUSP"));
                continue;
            }
            // The envelope derivative is parallel to the chord at regular contacts.
            let tangent = (-(w.start.1 + w.end.1), w.start.0 + w.end.0);
            let turn = (tangent.0 * d.1 - tangent.1 * d.0).abs()
                / (fmath::hypot(tangent.0, tangent.1) * fmath::hypot(d.0, d.1));
            assert!(turn < 1e-12);
            for (offset, count) in misses.iter_mut().enumerate() {
                let point = times_table_envelope(t + angle(OFFSET + offset));
                if residual(w.start, w.end, point) > 0.01 {
                    *count += 1;
                }
            }
        }
        assert!(worst < 1e-12);
        assert!(misses.iter().all(|&count| count > 100));
        println!("max chord residual {worst:e}, clear misses {misses:?}");
    }

    #[test]
    fn choice_is_sticky_and_neither_shape_is_always_right() {
        let mut seen = [false; 2];
        for seed in 0..20 {
            let mut trial = Trial::new(seed);
            seen[usize::from(trial.cross_is_contact)] = true;
            let original = trial;
            for _ in 0..OUTLINE_STEPS {
                trial.act(ChordAction::Back);
            }
            assert_eq!(trial, original);
            trial.act(ChordAction::Forward);
            trial.act(ChordAction::Back);
            assert_eq!(trial, original);
            let mut a = Canvas::new(96, 48);
            let mut b = Canvas::new(96, 48);
            trial.draw(&mut a);
            trial.draw(&mut b);
            assert_eq!(a.to_text(), b.to_text());
            assert!(a.to_text().contains('#'));
            trial.act(ChordAction::Cross);
            let result = trial.status();
            assert_eq!(result.starts_with("YES"), trial.cross_is_contact);
            let p = trial.witness().contact;
            let expected = format!("C={:.3},{:.3}", -0.75 * p.0, -0.75 * p.1);
            // Near zero, independently rounded coordinates can differ in the sign of zero.
            assert!(
                result
                    .replace("-0.000", "0.000")
                    .contains(&expected.replace("-0.000", "0.000"))
            );
            trial.act(ChordAction::Square);
            assert_eq!(trial.status(), result);
        }
        assert_eq!(seen, [true, true]);
    }

    #[test]
    fn full_sweep_inside_the_machine_flash_budget() {
        let mut trial = Trial::new(6);
        let mut light = Vec::new();
        let mut red = Vec::new();
        for _ in 0..OUTLINE_STEPS {
            let mut plate = Raster::new(160, 120);
            trial.draw(&mut plate);
            let frame = plate.to_rgba();
            light.push(photosensitivity::frame_luminance(&frame));
            red.push(photosensitivity::frame_red_state(&frame));
            trial.act(ChordAction::Forward);
        }
        assert!(photosensitivity::within_budget(&light, 60.0));
        assert!(photosensitivity::within_red_budget(&red, 60.0));
    }
}

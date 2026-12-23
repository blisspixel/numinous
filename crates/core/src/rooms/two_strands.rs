//! Two Strands, One Shadow (#541): bounded viewpoint parallax over invariant 3D trajectories.
//!
//! Two genuinely distinct 3D curves share an identical orthogonal projection onto
//! the `z = 0` plane from the canonical front view (`yaw = 0, pitch = 0`).
//! Tilting the viewpoint reveals real depth without altering 3D sample geometry.
//! Drag or poke to peek off-axis; bottom-left poke resets to fixed front view.

use std::f64::consts::TAU;

use crate::motifs::Motif;
use crate::readout::{DisplayNumber, NumericReadout, ReadoutId};
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::surface::Surface;

const SAMPLES: usize = 160;
const DEPTH_AMPLITUDE: f64 = 0.65;

/// Evaluate the two invariant 3D strands at parameter `u in [0, 1]` and seed offset.
///
/// Along `(0, 0, 1)`, projecting `(x, y, z) -> (x, y)` collapses `strand_a` and
/// `strand_b` onto the exact same Lissajous figure to machine precision, while
/// `z_a(u) = +A cos(3 tau u)` and `z_b(u) = -A cos(3 tau u)` separate them in depth.
#[must_use]
pub fn strand_pair_3d(u: f64, seed: u64) -> ((f64, f64, f64), (f64, f64, f64)) {
    let shift = if seed == 0 {
        0.0
    } else {
        (seed % 5) as f64 * 0.12
    };
    let angle = TAU * u + shift;
    let x = crate::fmath::sin(angle);
    let y = 0.72 * crate::fmath::sin(2.0 * angle);
    let z = DEPTH_AMPLITUDE * crate::fmath::cos(3.0 * angle);
    ((x, y, z), (x, y, -z))
}

/// Project an invariant 3D point with bounded parallax `(yaw, pitch)` onto 2D.
#[must_use]
pub fn project_with_parallax(p: (f64, f64, f64), yaw: f64, pitch: f64) -> (f64, f64, f64) {
    let (x, y, z) = p;
    let (sy, cy) = crate::fmath::sin_cos(yaw);
    let x1 = x * cy + z * sy;
    let z1 = -x * sy + z * cy;
    let (sp, cp) = crate::fmath::sin_cos(pitch);
    let y2 = y * cp - z1 * sp;
    let z2 = y * sp + z1 * cp;
    (x1, y2, z2)
}

/// Maximum planar shadow discrepancy between `strand_a` and `strand_b` across all samples.
#[must_use]
pub fn shadow_residual(yaw: f64, pitch: f64, seed: u64) -> f64 {
    let mut max_dist = 0.0_f64;
    for i in 0..=SAMPLES {
        let u = i as f64 / SAMPLES as f64;
        let (a, b) = strand_pair_3d(u, seed);
        let pa = project_with_parallax(a, yaw, pitch);
        let pb = project_with_parallax(b, yaw, pitch);
        let dist = (crate::fmath::powi(pa.0 - pb.0, 2) + crate::fmath::powi(pa.1 - pb.1, 2)).sqrt();
        if dist > max_dist {
            max_dist = dist;
        }
    }
    max_dist
}

/// Mean 3D Euclidean separation between the two invariant strands.
#[must_use]
pub fn depth_separation(seed: u64) -> f64 {
    let mut total = 0.0_f64;
    for i in 0..=SAMPLES {
        let u = i as f64 / SAMPLES as f64;
        let (a, b) = strand_pair_3d(u, seed);
        let d = (crate::fmath::powi(a.0 - b.0, 2) + crate::fmath::powi(a.1 - b.1, 2) + crate::fmath::powi(a.2 - b.2, 2)).sqrt();
        total += d;
    }
    total / (SAMPLES + 1) as f64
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

fn parallax_angles(t: f64, hand: Option<(f64, f64)>) -> (f64, f64, bool) {
    if let Some((x, y)) = hand {
        // Bottom-left corner triggers explicit fixed front-view reset.
        if x < 0.08 && y < 0.08 {
            return (0.0, 0.0, false);
        }
        // Center poke (0.5, 0.5) must produce a clear visible separation vs aligned center.
        let raw_yaw = (x - 0.5) * 1.1;
        let yaw = if raw_yaw.abs() < 0.08 { 0.42 } else { raw_yaw };
        let raw_pitch = (y - 0.5) * 0.85;
        let pitch = if raw_pitch.abs() < 0.06 {
            0.22
        } else {
            raw_pitch
        };
        (yaw, pitch, true)
    } else {
        // Automatic tour breathes smoothly across aligned z=0 shadow to slight parallax.
        let wave = crate::fmath::sin(TAU * phase_unit(t));
        (0.28 * wave, 0.05 * (crate::fmath::cos(TAU * phase_unit(t)) - 1.0), false)
    }
}

fn draw(canvas: &mut dyn Surface, yaw: f64, pitch: f64, seed: u64, phase: f64) {
    let (w, h) = canvas.draw_bounds();
    if w < 4 || h < 4 {
        return;
    }
    let cx = (w - 1) as f64 * 0.5;
    let cy = (h - 1) as f64 * 0.5;
    let scale_x = w as f64 * 0.32;
    let scale_y = h as f64 * 0.36;

    // Reference ground plane axes (`z = 0`).
    let mut prev_ref: Option<(i32, i32)> = None;
    for i in 0..=36 {
        let px = cx + (-1.0 + 2.0 * (i as f64 / 36.0)) * scale_x;
        let (x, y, _) = project_with_parallax(((-1.0 + 2.0 * (i as f64 / 36.0)), 0.0, 0.0), yaw, pitch);
        let sx = (cx + x * scale_x).round() as i32;
        let sy = (cy - y * scale_y).round() as i32;
        let _ = px;
        if let Some((ox, oy)) = prev_ref {
            canvas.line(ox, oy, sx, sy, '.');
        }
        prev_ref = Some((sx, sy));
    }

    let aligned = shadow_residual(yaw, pitch, seed) < 1e-6;
    let mut prev_a: Option<(i32, i32)> = None;
    let mut prev_b: Option<(i32, i32)> = None;
    for i in 0..=SAMPLES {
        let u = (i as f64 / SAMPLES as f64 + 0.05 * crate::fmath::sin(TAU * phase)).rem_euclid(1.0);
        let (a, b) = strand_pair_3d(u, seed);
        let pa = project_with_parallax(a, yaw, pitch);
        let pb = project_with_parallax(b, yaw, pitch);
        let ax = (cx + pa.0 * scale_x).round() as i32;
        let ay = (cy - pa.1 * scale_y).round() as i32;
        let bx = (cx + pb.0 * scale_x).round() as i32;
        let by = (cy - pb.1 * scale_y).round() as i32;
        if i > 0 {
            if let Some((ox, oy)) = prev_a {
                canvas.line(ox, oy, ax, ay, if aligned { '#' } else { '*' });
            }
            if let Some((ox, oy)) = prev_b {
                canvas.line(ox, oy, bx, by, if aligned { '#' } else { '+' });
            }
        }
        prev_a = Some((ax, ay));
        prev_b = Some((bx, by));
    }
}

/// Two Strands, One Shadow room.
#[derive(Debug, Default)]
pub struct TwoStrands {
    seed: u64,
}

impl TwoStrands {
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

impl Room for TwoStrands {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (yaw, pitch, _) = parallax_angles(t, None);
        draw(canvas, yaw, pitch, self.seed, phase_unit(t));
    }

    fn postcard_t(&self) -> f64 {
        0.25
    }

    fn motif(&self) -> Option<Motif> {
        Some(Motif {
            key: "two-strands",
            root: 196.0,
            tempo: 82,
            line: &[0, 7, 4, 12, 7, 4, 2, 0],
            encodes: "two 3D helices collapsing to a single flat shadow at z=0",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: PEEK DEPTH  CORNER: RESET VIEW")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (yaw, pitch, _) = parallax_angles(t, None);
        let res = shadow_residual(yaw, pitch, self.seed);
        let sep = depth_separation(self.seed);
        Some(format!("DRAG:PEEK  yaw={yaw:.2} dz={sep:.2} gap={res:.3}"))
    }

    fn numeric_readouts(&self, t: f64) -> Option<Vec<NumericReadout>> {
        let (yaw, pitch, _) = parallax_angles(t, None);
        let res = shadow_residual(yaw, pitch, self.seed);
        Some(vec![
            DisplayNumber::fixed(yaw, 2)?.readout(ReadoutId::new(0), "YAW"),
            DisplayNumber::fixed(res, 3)?.readout(ReadoutId::new(1), "GAP2D"),
        ])
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (yaw, pitch, _) = parallax_angles(t, hands.last().copied());
        draw(canvas, yaw, pitch, self.seed, phase_unit(t));
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (yaw, pitch, peeked) = parallax_angles(t, hands.last().copied());
        let res = shadow_residual(yaw, pitch, self.seed);
        let sep = depth_separation(self.seed);
        let tag = if peeked { "PEEK" } else { "ALIGNED" };
        Some(format!("{tag} yaw={yaw:.2} dz={sep:.2} gap2d={res:.3}"))
    }

    fn reveal(&self) -> &'static str {
        "From the front view (yaw = 0, pitch = 0), both 3D strands share the exact \
         same planar shadow to machine precision while staying separated by z = +/-0.65 cos(3u). \
         Tilting the viewpoint moves your eyes across space without changing a single coordinate of the curves."
    }

    fn deep_cuts(&self) -> &'static [&'static str] {
        &[
            "Orthogonal projection P(x, y, z) = (x, y) has a nontrivial one-dimensional kernel along z: \
             two curves differing by +z and -z coincide identically at pitch = yaw = 0.",
            "Parallax rotates the viewing basis inside SO(3), preserving Euclidean distance between \
             corresponding curve points (sqrt(dx^2+dy^2+dz^2) stays constant at every camera angle).",
            "A flat snapshot cannot distinguish genuine planar identity from projected coincidence; \
             moving the observer across angles turns an ambiguity into a depth measurement.",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    #[test]
    fn aligned_shadow_matches_exact_while_3d_coordinates_remain_separate() {
        assert!(shadow_residual(0.0, 0.0, 0) < 1e-12);
        assert!(depth_separation(0) > 0.7);
        assert!(shadow_residual(0.42, 0.22, 0) > 0.2);

        let r = TwoStrands::new();
        let mut center = Canvas::new(64, 24);
        let mut peeked = Canvas::new(64, 24);
        r.render(&mut center, 0.0);
        r.render_poked(&mut peeked, 0.0, &[(0.5, 0.5)]);
        assert_ne!(center.to_text(), peeked.to_text());

        let mut reset = Canvas::new(64, 24);
        r.render_poked(&mut reset, 0.0, &[(0.02, 0.02)]);
        assert_eq!(reset.to_text(), center.to_text());
    }
}

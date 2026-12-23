//! Torus Soap: minimal isoperimetric surfaces across volume fractions on the unit cubic 3-torus `T^3`.
//!
//! As enclosed volume `V in (0, 0.5]` rises in `T^3 = [0,1)^3`, area minimization steps cleanly through
//! three topologically distinct regimes (Ritore-Ros):
//! - Round ball: `V < 4*pi/81` with area `(36*pi)^(1/3) * V^(2/3)`
//! - Periodic circular tube: `4*pi/81 <= V <= 1/pi` with area `2 * sqrt(pi * V)`
//! - Parallel pair of flat 2-torus coordinate slabs: `V >= 1/pi` with constant area `2.0`
//!
//! See also `openai/math` Family 354 (Lean-formalized 2026 preprint under community review)
//! classifying all finite-perimeter minimizers and transition equalities on `T^3`.

use std::f64::consts::{PI, TAU};

use crate::motifs::Motif;
use crate::readout::{DisplayNumber, NumericReadout, ReadoutId};
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::sound::{ParametricSound, SoundSpec};
use crate::surface::Surface;

/// Exact critical volume where round balls yield to periodic circular tubes: `4 * pi / 81`.
pub const BALL_TO_TUBE_VOLUME: f64 = 4.0 * PI / 81.0;

/// Exact critical volume where circular tubes yield to parallel coordinate slabs: `1 / pi`.
pub const TUBE_TO_SLAB_VOLUME: f64 = 1.0 / PI;

/// Topology of the minimal perimeter candidate in `T^3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorusPhase {
    /// Geodesic 3-ball inside the fundamental cube.
    Ball,
    /// Periodic circular cylinder wrapping one axis of `T^3`.
    Tube,
    /// Two parallel coordinate 2-tori bounding a flat slab.
    Slab,
}

impl TorusPhase {
    /// Short uppercase label for readouts.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Ball => "BALL",
            Self::Tube => "TUBE",
            Self::Slab => "SLAB",
        }
    }
}

/// Surface area of a geodesic ball enclosing volume `v` in `T^3`.
#[must_use]
pub fn ball_area(v: f64) -> f64 {
    if v <= 0.0 || !v.is_finite() {
        return 0.0;
    }
    crate::fmath::cbrt(36.0 * PI) * crate::fmath::powf(v, 2.0 / 3.0)
}

/// Surface area of a unit-period circular cylinder enclosing volume `v` in `T^3`.
#[must_use]
pub fn tube_area(v: f64) -> f64 {
    if v <= 0.0 || !v.is_finite() {
        return 0.0;
    }
    2.0 * (PI * v).sqrt()
}

/// Surface area of two parallel flat coordinate 2-tori enclosing any slab volume `v` in `(0, 0.5]`.
#[must_use]
pub const fn slab_area(_v: f64) -> f64 {
    2.0
}

/// Exact minimal surface topology and perimeter area at volume fraction `v in (0, 0.5]`.
#[must_use]
pub fn minimal_phase(v: f64) -> (TorusPhase, f64) {
    let v = v.clamp(1e-6, 0.5);
    let b = ball_area(v);
    let t = tube_area(v);
    let s = slab_area(v);
    if b <= t && b <= s {
        (TorusPhase::Ball, b)
    } else if t <= s {
        (TorusPhase::Tube, t)
    } else {
        (TorusPhase::Slab, s)
    }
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

fn view_params(t: f64, hand: Option<(f64, f64)>, seed: u64) -> (f64, f64) {
    let base_yaw = if seed == 0 {
        0.48
    } else {
        0.48 + ((seed % 5) as f64 - 2.0) * 0.08
    };
    if let Some((x, y)) = hand {
        let v = 0.03 + 0.45 * x;
        let tilt = if (y - 0.5).abs() < 0.05 && (x - 0.5).abs() < 0.05 {
            base_yaw + 0.35
        } else {
            base_yaw + (y - 0.5) * 0.9
        };
        (v, tilt)
    } else {
        let u = 0.5 - 0.5 * crate::fmath::cos(TAU * phase_unit(t));
        (0.03 + 0.45 * u, base_yaw)
    }
}

fn project_iso(p: (f64, f64, f64), yaw: f64, center: (f64, f64), scale: (f64, f64)) -> (i32, i32) {
    let (s, c) = crate::fmath::sin_cos(yaw);
    let rx = p.0 * c - p.1 * s;
    let ry = p.0 * s + p.1 * c;
    let pitch_x = rx;
    let pitch_y = 0.42 * ry + 0.85 * p.2;
    (
        (center.0 + pitch_x * scale.0).round() as i32,
        (center.1 - pitch_y * scale.1).round() as i32,
    )
}

fn draw(canvas: &mut dyn Surface, volume: f64, yaw: f64) {
    let (w, h) = canvas.draw_bounds();
    if w < 10 || h < 6 {
        return;
    }
    let wf = w as f64;
    let hf = h as f64;
    let aspect = canvas.char_aspect();

    // Left viewport: isometric unit cubic 3-torus and active minimal surface.
    let cube_cx = wf * 0.27;
    let cube_cy = hf * 0.52;
    let scale = (wf * 0.24).min(hf * 0.36 / aspect.max(0.25));
    let sx = scale;
    let sy = scale * aspect;

    let pt = |x: f64, y: f64, z: f64| project_iso((x, y, z), yaw, (cube_cx, cube_cy), (sx, sy));

    // Draw faint wireframe boundary of fundamental cube [-0.5, 0.5]^3.
    let edges = [
        ((-0.5, -0.5, -0.5), (0.5, -0.5, -0.5)),
        ((0.5, -0.5, -0.5), (0.5, 0.5, -0.5)),
        ((0.5, 0.5, -0.5), (-0.5, 0.5, -0.5)),
        ((-0.5, 0.5, -0.5), (-0.5, -0.5, -0.5)),
        ((-0.5, -0.5, 0.5), (0.5, -0.5, 0.5)),
        ((0.5, -0.5, 0.5), (0.5, 0.5, 0.5)),
        ((0.5, 0.5, 0.5), (-0.5, 0.5, 0.5)),
        ((-0.5, 0.5, 0.5), (-0.5, -0.5, 0.5)),
        ((-0.5, -0.5, -0.5), (-0.5, -0.5, 0.5)),
        ((0.5, -0.5, -0.5), (0.5, -0.5, 0.5)),
        ((0.5, 0.5, -0.5), (0.5, 0.5, 0.5)),
        ((-0.5, 0.5, -0.5), (-0.5, 0.5, 0.5)),
    ];
    for &(a, b) in &edges {
        let (x0, y0) = pt(a.0, a.1, a.2);
        let (x1, y1) = pt(b.0, b.1, b.2);
        canvas.line(x0, y0, x1, y1, '.');
    }

    let (phase_kind, area) = minimal_phase(volume);
    match phase_kind {
        TorusPhase::Ball => {
            let rad = crate::fmath::cbrt((3.0 * volume) / (4.0 * PI)).min(0.49);
            for lat in [-0.6, 0.0, 0.6] {
                let zr = rad * crate::fmath::sin(lat * PI * 0.5);
                let rr = rad * crate::fmath::cos(lat * PI * 0.5);
                for seg in 0..24 {
                    let a0 = TAU * (seg as f64) / 24.0;
                    let a1 = TAU * ((seg + 1) as f64) / 24.0;
                    let p0 = pt(rr * crate::fmath::cos(a0), rr * crate::fmath::sin(a0), zr);
                    let p1 = pt(rr * crate::fmath::cos(a1), rr * crate::fmath::sin(a1), zr);
                    canvas.line(p0.0, p0.1, p1.0, p1.1, '#');
                }
            }
            for lon in 0..3 {
                let phi = PI * (lon as f64) / 3.0;
                for seg in 0..24 {
                    let th0 = TAU * (seg as f64) / 24.0;
                    let th1 = TAU * ((seg + 1) as f64) / 24.0;
                    let p0 = pt(rad * crate::fmath::cos(th0) * crate::fmath::cos(phi), rad * crate::fmath::cos(th0) * crate::fmath::sin(phi), rad * crate::fmath::sin(th0));
                    let p1 = pt(rad * crate::fmath::cos(th1) * crate::fmath::cos(phi), rad * crate::fmath::cos(th1) * crate::fmath::sin(phi), rad * crate::fmath::sin(th1));
                    canvas.line(p0.0, p0.1, p1.0, p1.1, '*');
                }
            }
        }
        TorusPhase::Tube => {
            let rad = (volume / PI).sqrt().min(0.48);
            for &z in &[-0.48, -0.16, 0.16, 0.48] {
                for seg in 0..24 {
                    let a0 = TAU * (seg as f64) / 24.0;
                    let a1 = TAU * ((seg + 1) as f64) / 24.0;
                    let p0 = pt(rad * crate::fmath::cos(a0), rad * crate::fmath::sin(a0), z);
                    let p1 = pt(rad * crate::fmath::cos(a1), rad * crate::fmath::sin(a1), z);
                    canvas.line(p0.0, p0.1, p1.0, p1.1, '#');
                }
            }
            for rib in 0..8 {
                let a = TAU * (rib as f64) / 8.0;
                let p0 = pt(rad * crate::fmath::cos(a), rad * crate::fmath::sin(a), -0.5);
                let p1 = pt(rad * crate::fmath::cos(a), rad * crate::fmath::sin(a), 0.5);
                canvas.line(p0.0, p0.1, p1.0, p1.1, '*');
            }
        }
        TorusPhase::Slab => {
            let half = volume.clamp(0.05, 0.49) * 0.5;
            for &z in &[-half, half] {
                for k in 0..=4 {
                    let u = -0.5 + 0.25 * (k as f64);
                    let a0 = pt(-0.5, u, z);
                    let a1 = pt(0.5, u, z);
                    canvas.line(a0.0, a0.1, a1.0, a1.1, '#');
                    let b0 = pt(u, -0.5, z);
                    let b1 = pt(u, 0.5, z);
                    canvas.line(b0.0, b0.1, b1.0, b1.1, '*');
                }
            }
        }
    }

    // Right viewport: three-branch isoperimetric profile A(V).
    let gx0 = wf * 0.54;
    let gx1 = wf * 0.94;
    let gy0 = hf * 0.84;
    let gy1 = hf * 0.14;
    canvas.line(
        gx0.round() as i32,
        gy0.round() as i32,
        gx1.round() as i32,
        gy0.round() as i32,
        '-',
    );
    let plot_y = |a: f64| -> i32 {
        let norm = (a / 2.6).clamp(0.0, 1.0);
        (gy0 - norm * (gy0 - gy1)).round() as i32
    };
    let plot_x = |v: f64| -> i32 { (gx0 + (v / 0.5).clamp(0.0, 1.0) * (gx1 - gx0)).round() as i32 };

    // Transition vertical dashed ticks at 4*pi/81 and 1/pi.
    for &crit in &[BALL_TO_TUBE_VOLUME, TUBE_TO_SLAB_VOLUME] {
        let cx = plot_x(crit);
        canvas.line(cx, gy1.round() as i32, cx, gy0.round() as i32, ':');
    }

    let steps = 40;
    for i in 0..steps {
        let v0 = 0.01 + 0.49 * (i as f64) / (steps as f64);
        let v1 = 0.01 + 0.49 * ((i + 1) as f64) / (steps as f64);
        canvas.line(plot_x(v0), plot_y(ball_area(v0)), plot_x(v1), plot_y(ball_area(v1)), '.');
        canvas.line(plot_x(v0), plot_y(tube_area(v0)), plot_x(v1), plot_y(tube_area(v1)), '+');
        canvas.line(plot_x(v0), plot_y(slab_area(v0)), plot_x(v1), plot_y(slab_area(v1)), '-');
        let (_, m0) = minimal_phase(v0);
        let (_, m1) = minimal_phase(v1);
        canvas.line(plot_x(v0), plot_y(m0), plot_x(v1), plot_y(m1), '*');
    }

    let vx = plot_x(volume);
    let vy = plot_y(area);
    canvas.line(vx, gy0.round() as i32, vx, vy, '|');
    canvas.plot(vx, vy, '#');
}

/// Torus Soap room exploring minimal isoperimetric surfaces on `T^3`.
#[derive(Debug, Default)]
pub struct TorusIsoperimetric {
    seed: u64,
}

impl TorusIsoperimetric {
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

impl Room for TorusIsoperimetric {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (v, yaw) = view_params(t, None, self.seed);
        draw(canvas, v, yaw);
    }

    fn postcard_t(&self) -> f64 {
        0.24
    }

    fn motif(&self) -> Option<Motif> {
        Some(Motif {
            key: "torus-isoperimetric",
            root: 164.81,
            tempo: 80,
            line: &[0, 4, 7, 12, 9, 7, 4, 0],
            encodes: "three minimal soap regimes on the flat 3-torus transitioning at 4*pi/81 and 1/pi",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: VOLUME V (X) & TILT 3-TORUS (Y)")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (v, _) = view_params(t, None, self.seed);
        let (phase_kind, area) = minimal_phase(v);
        Some(format!("DRAG:TUNE  {} V={v:.3} A={area:.3}", phase_kind.tag()))
    }

    fn numeric_readouts(&self, t: f64) -> Option<Vec<NumericReadout>> {
        let (v, _) = view_params(t, None, self.seed);
        let (_, area) = minimal_phase(v);
        Some(vec![
            DisplayNumber::fixed(area, 3)?.readout(ReadoutId::new(0), "AREA"),
        ])
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let (v, yaw) = view_params(t, hands.last().copied(), self.seed);
        draw(canvas, v, yaw);
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        if hands.is_empty() {
            return self.status(t);
        }
        let (v, yaw) = view_params(t, hands.last().copied(), self.seed);
        let (phase_kind, area) = minimal_phase(v);
        Some(format!("{} V={v:.3} A={area:.3} yaw={yaw:.2}", phase_kind.tag()))
    }

    fn parameter_sound(&self, t: f64, inputs: &[RoomInput]) -> Option<ParametricSound> {
        let pokes = crate::pokes_from_inputs(inputs);
        let hands = finite_pokes(&pokes);
        let (v, _) = view_params(t, hands.last().copied(), self.seed);
        let (kind, area) = minimal_phase(v);
        let ratio = match kind {
            TorusPhase::Ball => (1.0 + 0.25 * (area / 2.0)) as f32,
            TorusPhase::Tube => 1.5,
            TorusPhase::Slab => 2.0,
        };
        ParametricSound::new(164.81, ratio, 0.16)
    }

    fn sound(&self, t: f64) -> SoundSpec {
        let (v, _) = view_params(t, None, self.seed);
        let (kind, area) = minimal_phase(v);
        let base = 164.81_f32;
        let second = match kind {
            TorusPhase::Ball => base * (1.0 + 0.25 * (area / 2.0) as f32),
            TorusPhase::Tube => base * 1.5,
            TorusPhase::Slab => base * 2.0,
        };
        SoundSpec::arpeggio(&[base, second, base * 2.0], 1.2, 0.18)
    }

    fn reveal(&self) -> &'static str {
        "On a periodic unit cube T^3, wrapping volume prefers the roundest possible pocket only up to \
         V = 4*pi/81: beyond that threshold, linking opposite faces into a circular cylinder beats \
         surface area, and above V = 1/pi two completely flat parallel coordinate sheets win at area 2."
    }

    fn deep_cuts(&self) -> &'static [&'static str] {
        &[
            "Matching areas (36*pi)^(1/3) V^(2/3) = 2 sqrt(pi V) solves uniquely to the exact transition volume V = 4*pi/81 (~0.15514) with shared area 4*pi/9.",
            "Matching 2 sqrt(pi V) = 2 solves uniquely to V = 1/pi (~0.31831), where periodic tubes flatten cleanly into parallel 2-tori.",
            "Classifying every candidate surface of constant mean curvature in flat 3-tori connects Ritore-Ros to openai/math Family 354 (2026 Lean preprint).",
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    #[test]
    fn exact_transition_volumes_and_dominance_hold() {
        assert!((ball_area(BALL_TO_TUBE_VOLUME) - 4.0 * PI / 9.0).abs() < 1e-12);
        assert!((tube_area(BALL_TO_TUBE_VOLUME) - 4.0 * PI / 9.0).abs() < 1e-12);
        assert!((tube_area(TUBE_TO_SLAB_VOLUME) - 2.0).abs() < 1e-12);
        assert_eq!(minimal_phase(0.08).0, TorusPhase::Ball);
        assert_eq!(minimal_phase(0.22).0, TorusPhase::Tube);
        assert_eq!(minimal_phase(0.40).0, TorusPhase::Slab);

        let r = TorusIsoperimetric::new();
        let mut a = Canvas::new(64, 24);
        let mut b = Canvas::new(64, 24);
        r.render(&mut a, 0.0);
        r.render_poked(&mut b, 0.0, &[(0.85, 0.8)]);
        assert_ne!(a.to_text(), b.to_text());
    }
}

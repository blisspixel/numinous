//! Two Strands, One Shadow (#541): bounded viewpoint parallax over invariant 3D trajectories.
//!
//! Two genuinely distinct 3D curves share an identical orthogonal projection onto
//! the `z = 0` plane from the canonical front view (`vx = 0, vy = 0`).
//! Shifting the off-axis viewpoint reveals real depth while keeping the `z = 0`
//! focal frame pinned and leaving every 3D curve coordinate unchanged.
//!
//! Controls (`render_input`):
//! - Pointer drag / poke or `a`/`d`/`w`/`s` (`h`/`j`/`k`/`l`): bounded off-axis peek
//! - `0` or `r` (or bottom-left poke): reset to fixed aligned front view
//! - `1` / `2`: static orthogonal `X-Z` / `Y-Z` depth slices (no movement required)
//! - `v`: toggle between off-axis frustum shear and ordinary SO(3) rotation baseline
//! - `p`: freeze phase (reduced-motion safe toggle) while keeping discrete peeks and slices live

use std::f64::consts::TAU;

use crate::canvas::Canvas;
use crate::motifs::Motif;
use crate::motion::Motion;
use crate::readout::{DisplayNumber, NumericReadout, ReadoutId};
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::surface::Surface;

const SAMPLES: usize = 160;
const DEPTH_AMPLITUDE: f64 = 0.65;
const KEY_STEP: f64 = 0.18;
const FOCAL_CORNERS: [(f64, f64, f64); 4] = [
    (-1.0, -0.72, 0.0),
    (1.0, -0.72, 0.0),
    (1.0, 0.72, 0.0),
    (-1.0, 0.72, 0.0),
];

/// Maximum bounded off-axis eye/frustum shear offset along X and Y.
pub const MAX_VIEW_OFFSET: f64 = 0.65;

/// Provenance label distinguishing deterministic synthetic viewpoints from any sensor input.
pub const SYNTHETIC_VIEWPOINT_LABEL: &str = "deterministic-synthetic-viewpoint";

/// Depth ordering between `strand_a` and `strand_b` at one sample along the viewing axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrandOrder {
    /// `strand_a` lies strictly nearer to the observer than `strand_b`.
    StrandAInFront,
    /// `strand_b` lies strictly nearer to the observer than `strand_a`.
    StrandBInFront,
    /// Both strands share the same depth within floating-point tolerance (`|z_a - z_b| < 1e-9`).
    Coplanar,
}

/// Projection mode for comparing off-axis depth parallax against ordinary rotate and slice baselines.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewMode {
    /// True off-axis frustum shear `(x - vx*z, y - vy*z, z)` keeping the `z = 0` plane pinned.
    OffAxisParallax {
        /// Horizontal off-axis eye offset, clamped to `[-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET]`.
        vx: f64,
        /// Vertical off-axis eye offset, clamped to `[-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET]`.
        vy: f64,
    },
    /// Ordinary rigid SO(3) rotation baseline `(yaw, pitch)` where the `z = 0` frame also rotates.
    RotateBaseline {
        /// Horizontal rotation angle in radians.
        yaw: f64,
        /// Vertical rotation angle in radians.
        pitch: f64,
    },
    /// Static orthogonal `X-Z` elevation slice `(x, z, y)` requiring zero motion.
    SliceXz,
    /// Static orthogonal `Y-Z` profile slice `(z, y, x)` requiring zero motion.
    SliceYz,
}

/// Named, deterministic view states replayable across App, CLI, and MCP without a camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamedViewState {
    /// Aligned canonical front projection (`vx = 0, vy = 0`) where both strands cast one shadow.
    Center,
    /// Bounded off-axis left peek (`vx = -0.36, vy = 0.0`).
    PeekLeft,
    /// Bounded off-axis right peek (`vx = +0.36, vy = 0.0`).
    PeekRight,
    /// Bounded off-axis upward peek (`vx = 0.0, vy = +0.36`).
    PeekUp,
    /// Ordinary rigid rotation baseline (`yaw = 0.36, pitch = 0.18`).
    RotateSide,
    /// Static orthogonal `X-Z` elevation slice.
    SliceXz,
    /// Static orthogonal `Y-Z` profile slice.
    SliceYz,
}

impl NamedViewState {
    /// All named comparison states in canonical order.
    pub const ALL: [Self; 7] = [
        Self::Center,
        Self::PeekLeft,
        Self::PeekRight,
        Self::PeekUp,
        Self::RotateSide,
        Self::SliceXz,
        Self::SliceYz,
    ];

    /// Stable machine-readable state name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Center => "center",
            Self::PeekLeft => "peek-left",
            Self::PeekRight => "peek-right",
            Self::PeekUp => "peek-up",
            Self::RotateSide => "rotate-side",
            Self::SliceXz => "slice-xz",
            Self::SliceYz => "slice-yz",
        }
    }

    /// Parse a named state identifier (case-insensitive).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "center" => Some(Self::Center),
            "peek-left" => Some(Self::PeekLeft),
            "peek-right" => Some(Self::PeekRight),
            "peek-up" => Some(Self::PeekUp),
            "rotate-side" => Some(Self::RotateSide),
            "slice-xz" => Some(Self::SliceXz),
            "slice-yz" => Some(Self::SliceYz),
            _ => None,
        }
    }

    /// Exact [`ViewMode`] corresponding to this named state.
    #[must_use]
    pub const fn view_mode(self) -> ViewMode {
        match self {
            Self::Center => ViewMode::OffAxisParallax { vx: 0.0, vy: 0.0 },
            Self::PeekLeft => ViewMode::OffAxisParallax {
                vx: -2.0 * KEY_STEP,
                vy: 0.0,
            },
            Self::PeekRight => ViewMode::OffAxisParallax {
                vx: 2.0 * KEY_STEP,
                vy: 0.0,
            },
            Self::PeekUp => ViewMode::OffAxisParallax {
                vx: 0.0,
                vy: 2.0 * KEY_STEP,
            },
            Self::RotateSide => ViewMode::RotateBaseline {
                yaw: 2.0 * KEY_STEP,
                pitch: KEY_STEP,
            },
            Self::SliceXz => ViewMode::SliceXz,
            Self::SliceYz => ViewMode::SliceYz,
        }
    }

    /// Replayable keyboard [`RoomInput`] sequence that reaches this exact named state.
    #[must_use]
    pub fn to_inputs(self) -> Vec<RoomInput> {
        match self {
            Self::Center => vec![RoomInput::Key { ch: '0' }],
            Self::PeekLeft => vec![
                RoomInput::Key { ch: '0' },
                RoomInput::Key { ch: 'a' },
                RoomInput::Key { ch: 'a' },
            ],
            Self::PeekRight => vec![
                RoomInput::Key { ch: '0' },
                RoomInput::Key { ch: 'd' },
                RoomInput::Key { ch: 'd' },
            ],
            Self::PeekUp => vec![
                RoomInput::Key { ch: '0' },
                RoomInput::Key { ch: 'w' },
                RoomInput::Key { ch: 'w' },
            ],
            Self::RotateSide => vec![
                RoomInput::Key { ch: '0' },
                RoomInput::Key { ch: 'd' },
                RoomInput::Key { ch: 'd' },
                RoomInput::Key { ch: 'w' },
                RoomInput::Key { ch: 'v' },
            ],
            Self::SliceXz => vec![RoomInput::Key { ch: '1' }],
            Self::SliceYz => vec![RoomInput::Key { ch: '2' }],
        }
    }
}

/// Exact per-sample depth and screen disparity measurement for one parameter `u`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DepthSample {
    /// Curve parameter `u in [0, 1]`.
    pub u: f64,
    /// Invariant 3D point on `strand_a`.
    pub strand_a: (f64, f64, f64),
    /// Invariant 3D point on `strand_b`.
    pub strand_b: (f64, f64, f64),
    /// Projected coordinates `(sx, sy, depth)` for `strand_a`.
    pub proj_a: (f64, f64, f64),
    /// Projected coordinates `(sx, sy, depth)` for `strand_b`.
    pub proj_b: (f64, f64, f64),
    /// Signed planar disparity `proj_a.0 - proj_b.0` along screen X.
    pub disparity_x: f64,
    /// Signed planar disparity `proj_a.1 - proj_b.1` along screen Y.
    pub disparity_y: f64,
    /// Planar screen Euclidean separation between the two projected strands.
    pub disparity_2d: f64,
    /// Invariant 3D Euclidean separation between `strand_a` and `strand_b`.
    pub separation_3d: f64,
    /// Which strand lies in front along the current viewing axis.
    pub front_strand: StrandOrder,
}

/// Quantitative comparison row for one named view state under frozen time and lighting.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewModeSummary {
    /// Stable named state identifier.
    pub name: &'static str,
    /// Provenance label (always [`SYNTHETIC_VIEWPOINT_LABEL`]).
    pub provenance: &'static str,
    /// Active projection mode.
    pub mode: ViewMode,
    /// Maximum drift of the four `z = 0` focal frame corners from canonical center.
    pub focal_frame_drift: f64,
    /// Maximum planar screen separation between the two strands across all samples.
    pub max_disparity_2d: f64,
    /// Mean 3D Euclidean separation between the two invariant strands.
    pub mean_separation_3d: f64,
    /// Maximum coordinate error between raw and view-inspected 3D strand samples (must be 0.0).
    pub sample_invariant_max_err: f64,
    /// Number of genuine front/back depth crossings along the curve.
    pub depth_order_flips: usize,
    /// Count of projected strand endpoints clipped outside the surface bounds.
    pub clipped_sample_count: usize,
    /// Non-blank ASCII cells rendered on the reference surface.
    pub visible_ink_cells: usize,
    /// Exact 3D coordinate reference string at the peak-depth sample (`u = 0.0`).
    pub coordinate_ref: String,
}

/// Full deterministic comparison report across off-axis parallax, rotation, and static slices.
#[derive(Debug, Clone, PartialEq)]
pub struct ParallaxComparisonReport {
    /// Frozen room phase used across every view state.
    pub frozen_phase: f64,
    /// Deterministic seed used across every view state.
    pub seed: u64,
    /// Motion preference active for the report.
    pub motion: Motion,
    /// Comparison surface width in cells.
    pub width: usize,
    /// Comparison surface height in cells.
    pub height: usize,
    /// Whether reduced-motion held the un-poked frame completely static across phases while
    /// preserving discrete peek and slice readability.
    pub reduced_motion_static_complete: bool,
    /// Ordered summaries for all [`NamedViewState::ALL`] views.
    pub views: Vec<ViewModeSummary>,
}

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
        let dist =
            (crate::fmath::powi(pa.0 - pb.0, 2) + crate::fmath::powi(pa.1 - pb.1, 2)).sqrt();
        if dist > max_dist {
            max_dist = dist;
        }
    }
    max_dist
}

/// Project an invariant 3D point via bounded off-axis frustum shear `(vx, vy)`
/// keeping the `z = 0` focal plane identically fixed.
#[must_use]
pub fn project_frustum_shear(p: (f64, f64, f64), vx: f64, vy: f64) -> (f64, f64, f64) {
    let vx = if vx.is_finite() {
        vx.clamp(-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET)
    } else {
        0.0
    };
    let vy = if vy.is_finite() {
        vy.clamp(-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET)
    } else {
        0.0
    };
    (p.0 - vx * p.2, p.1 - vy * p.2, p.2)
}

/// Project a 3D point using any [`ViewMode`] without mutating its modeled coordinates.
#[must_use]
pub fn project_view_mode(p: (f64, f64, f64), mode: ViewMode) -> (f64, f64, f64) {
    match mode {
        ViewMode::OffAxisParallax { vx, vy } => project_frustum_shear(p, vx, vy),
        ViewMode::RotateBaseline { yaw, pitch } => {
            let y = if yaw.is_finite() {
                yaw.clamp(-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET)
            } else {
                0.0
            };
            let pt = if pitch.is_finite() {
                pitch.clamp(-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET)
            } else {
                0.0
            };
            project_with_parallax(p, y, pt)
        }
        ViewMode::SliceXz => (p.0, p.2, p.1),
        ViewMode::SliceYz => (p.2, p.1, p.0),
    }
}

/// Maximum planar shadow discrepancy between `strand_a` and `strand_b` under
/// bounded off-axis frustum shear `(vx, vy)`.
#[must_use]
pub fn frustum_shadow_residual(vx: f64, vy: f64, seed: u64) -> f64 {
    view_mode_residual(ViewMode::OffAxisParallax { vx, vy }, seed)
}

/// Maximum planar screen separation between `strand_a` and `strand_b` for any [`ViewMode`].
#[must_use]
pub fn view_mode_residual(mode: ViewMode, seed: u64) -> f64 {
    let mut max_dist = 0.0_f64;
    for i in 0..=SAMPLES {
        let u = i as f64 / SAMPLES as f64;
        let sample = depth_layer_disparity(mode, u, seed);
        if sample.disparity_2d > max_dist {
            max_dist = sample.disparity_2d;
        }
    }
    max_dist
}

/// Exact depth-layer disparity and ordering between `strand_a` and `strand_b` at `u`.
#[must_use]
pub fn depth_layer_disparity(mode: ViewMode, u: f64, seed: u64) -> DepthSample {
    let (a, b) = strand_pair_3d(u, seed);
    let pa = project_view_mode(a, mode);
    let pb = project_view_mode(b, mode);
    let disparity_x = pa.0 - pb.0;
    let disparity_y = pa.1 - pb.1;
    let disparity_2d =
        (crate::fmath::powi(disparity_x, 2) + crate::fmath::powi(disparity_y, 2)).sqrt();
    let separation_3d = (crate::fmath::powi(a.0 - b.0, 2)
        + crate::fmath::powi(a.1 - b.1, 2)
        + crate::fmath::powi(a.2 - b.2, 2))
    .sqrt();
    let depth_diff = pa.2 - pb.2;
    let front_strand = if depth_diff > 1e-9 {
        StrandOrder::StrandAInFront
    } else if depth_diff < -1e-9 {
        StrandOrder::StrandBInFront
    } else {
        StrandOrder::Coplanar
    };
    DepthSample {
        u,
        strand_a: a,
        strand_b: b,
        proj_a: pa,
        proj_b: pb,
        disparity_x,
        disparity_y,
        disparity_2d,
        separation_3d,
        front_strand,
    }
}

/// Maximum planar drift of the four `z = 0` focal frame corners under `mode`.
///
/// For any [`ViewMode::OffAxisParallax`], this is identically `0.0`, proving the
/// screen-plane frame remains pinned. For non-zero [`ViewMode::RotateBaseline`],
/// the frame itself foreshortens and drifts strictly above zero.
#[must_use]
pub fn focal_frame_drift(mode: ViewMode) -> f64 {
    let mut max_drift = 0.0_f64;
    for corner in FOCAL_CORNERS {
        let p = project_view_mode(corner, mode);
        let d = (crate::fmath::powi(p.0 - corner.0, 2) + crate::fmath::powi(p.1 - corner.1, 2))
            .sqrt();
        if d > max_drift {
            max_drift = d;
        }
    }
    max_drift
}

/// Human- and agent-readable exact 3D coordinate reference at curve parameter `u`.
#[must_use]
pub fn coordinate_reference(u: f64, seed: u64) -> String {
    let (a, b) = strand_pair_3d(u, seed);
    format!(
        "u={u:.2} A=({:.2},{:.2},{:+.2}) B=({:.2},{:.2},{:+.2}) dz={:.2}",
        a.0,
        a.1,
        a.2,
        b.0,
        b.1,
        b.2,
        (a.2 - b.2).abs()
    )
}

/// Mean 3D Euclidean separation between the two invariant strands.
#[must_use]
pub fn depth_separation(seed: u64) -> f64 {
    let mut total = 0.0_f64;
    for i in 0..=SAMPLES {
        let u = i as f64 / SAMPLES as f64;
        let (a, b) = strand_pair_3d(u, seed);
        let d = (crate::fmath::powi(a.0 - b.0, 2)
            + crate::fmath::powi(a.1 - b.1, 2)
            + crate::fmath::powi(a.2 - b.2, 2))
        .sqrt();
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
        (
            0.28 * wave,
            0.05 * (crate::fmath::cos(TAU * phase_unit(t)) - 1.0),
            false,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct InputViewState {
    mode: ViewMode,
    freeze_phase: bool,
}

fn view_state_from_inputs(inputs: &[RoomInput]) -> Option<InputViewState> {
    let mut active = false;
    let mut vx = 0.0_f64;
    let mut vy = 0.0_f64;
    let mut use_rotate = false;
    let mut slice: Option<ViewMode> = None;
    let mut freeze_phase = false;

    for input in inputs {
        match *input {
            RoomInput::PointerDown { x, y, .. } | RoomInput::PointerMove { x, y, .. }
                if x.is_finite() && y.is_finite() =>
            {
                let cx = x.clamp(0.0, 1.0);
                let cy = y.clamp(0.0, 1.0);
                slice = None;
                if cx < 0.08 && cy < 0.08 {
                    vx = 0.0;
                    vy = 0.0;
                    use_rotate = false;
                } else {
                    let raw_vx = (cx - 0.5) * (2.0 * MAX_VIEW_OFFSET);
                    let raw_vy = (cy - 0.5) * (2.0 * MAX_VIEW_OFFSET);
                    if raw_vx.abs() < 0.05 && raw_vy.abs() < 0.05 {
                        vx = 0.42;
                        vy = 0.22;
                    } else {
                        vx = raw_vx.clamp(-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET);
                        vy = raw_vy.clamp(-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET);
                    }
                }
                active = true;
            }
            RoomInput::Key { ch, .. } => {
                let mut handled = true;
                match ch {
                    'a' | 'A' | 'h' | 'H' => {
                        slice = None;
                        vx = (vx - KEY_STEP).clamp(-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET);
                    }
                    'd' | 'D' | 'l' | 'L' => {
                        slice = None;
                        vx = (vx + KEY_STEP).clamp(-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET);
                    }
                    'w' | 'W' | 'k' | 'K' => {
                        slice = None;
                        vy = (vy + KEY_STEP).clamp(-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET);
                    }
                    's' | 'S' | 'j' | 'J' => {
                        slice = None;
                        vy = (vy - KEY_STEP).clamp(-MAX_VIEW_OFFSET, MAX_VIEW_OFFSET);
                    }
                    '0' | 'r' | 'R' => {
                        vx = 0.0;
                        vy = 0.0;
                        use_rotate = false;
                        slice = None;
                    }
                    '1' => {
                        slice = Some(ViewMode::SliceXz);
                    }
                    '2' => {
                        slice = Some(ViewMode::SliceYz);
                    }
                    'v' | 'V' => {
                        slice = None;
                        use_rotate = !use_rotate;
                    }
                    'p' | 'P' => {
                        freeze_phase = !freeze_phase;
                    }
                    _ => handled = false,
                }
                if handled {
                    active = true;
                }
            }
            RoomInput::PointerUp { .. }
            | RoomInput::PointerCancel
            | RoomInput::PointerDown { .. }
            | RoomInput::PointerMove { .. }
            | RoomInput::Wheel { .. } => {}
        }
    }

    if !active {
        return None;
    }
    let mode = if let Some(s) = slice {
        s
    } else if use_rotate {
        ViewMode::RotateBaseline { yaw: vx, pitch: vy }
    } else {
        ViewMode::OffAxisParallax { vx, vy }
    };
    Some(InputViewState { mode, freeze_phase })
}

fn draw_projected<F>(
    canvas: &mut dyn Surface,
    seed: u64,
    phase: f64,
    aligned: bool,
    depth_ordered: bool,
    project: F,
) where
    F: Fn((f64, f64, f64)) -> (f64, f64, f64),
{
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
        let (x, y, _) = project((-1.0 + 2.0 * (i as f64 / 36.0), 0.0, 0.0));
        let sx = (cx + x * scale_x).round() as i32;
        let sy = (cy - y * scale_y).round() as i32;
        if let Some((ox, oy)) = prev_ref {
            canvas.line(ox, oy, sx, sy, '.');
        }
        prev_ref = Some((sx, sy));
    }

    let mut prev_a: Option<(i32, i32)> = None;
    let mut prev_b: Option<(i32, i32)> = None;
    for i in 0..=SAMPLES {
        let u =
            (i as f64 / SAMPLES as f64 + 0.05 * crate::fmath::sin(TAU * phase)).rem_euclid(1.0);
        let (a, b) = strand_pair_3d(u, seed);
        let pa = project(a);
        let pb = project(b);
        let ax = (cx + pa.0 * scale_x).round() as i32;
        let ay = (cy - pa.1 * scale_y).round() as i32;
        let bx = (cx + pb.0 * scale_x).round() as i32;
        let by = (cy - pb.1 * scale_y).round() as i32;
        if i > 0 {
            let mark_a = if aligned { '#' } else { '*' };
            let mark_b = if aligned { '#' } else { '+' };
            if depth_ordered && !aligned && pa.2 > pb.2 {
                // Painter's rule: farther strand first, nearer strand on top.
                if let Some((ox, oy)) = prev_b {
                    canvas.line(ox, oy, bx, by, mark_b);
                }
                if let Some((ox, oy)) = prev_a {
                    canvas.line(ox, oy, ax, ay, mark_a);
                }
            } else {
                if let Some((ox, oy)) = prev_a {
                    canvas.line(ox, oy, ax, ay, mark_a);
                }
                if let Some((ox, oy)) = prev_b {
                    canvas.line(ox, oy, bx, by, mark_b);
                }
            }
        }
        prev_a = Some((ax, ay));
        prev_b = Some((bx, by));
    }
}

fn count_clipped_samples(mode: ViewMode, seed: u64, phase: f64, w: usize, h: usize) -> usize {
    if w < 4 || h < 4 {
        return (SAMPLES + 1) * 2;
    }
    let cx = (w - 1) as f64 * 0.5;
    let cy = (h - 1) as f64 * 0.5;
    let scale_x = w as f64 * 0.32;
    let scale_y = h as f64 * 0.36;
    let wi = w as i32;
    let hi = h as i32;
    let mut clipped = 0usize;
    for i in 0..=SAMPLES {
        let u =
            (i as f64 / SAMPLES as f64 + 0.05 * crate::fmath::sin(TAU * phase)).rem_euclid(1.0);
        let (a, b) = strand_pair_3d(u, seed);
        for p in [project_view_mode(a, mode), project_view_mode(b, mode)] {
            let sx = (cx + p.0 * scale_x).round() as i32;
            let sy = (cy - p.1 * scale_y).round() as i32;
            if sx < 0 || sx >= wi || sy < 0 || sy >= hi {
                clipped += 1;
            }
        }
    }
    clipped
}

fn draw(canvas: &mut dyn Surface, yaw: f64, pitch: f64, seed: u64, phase: f64) {
    let aligned = shadow_residual(yaw, pitch, seed) < 1e-6;
    draw_projected(canvas, seed, phase, aligned, false, |p| {
        project_with_parallax(p, yaw, pitch)
    });
}

/// Render a specific [`ViewMode`] with frozen `phase`, deterministic `seed`, and depth-ordered occlusion.
pub fn render_view_mode(
    canvas: &mut dyn Surface,
    mode: ViewMode,
    seed: u64,
    phase: f64,
) {
    let aligned = view_mode_residual(mode, seed) < 1e-6;
    let depth_ordered = !matches!(mode, ViewMode::OffAxisParallax { vx, vy } if vx == 0.0 && vy == 0.0);
    draw_projected(canvas, seed, phase_unit(phase), aligned, depth_ordered, |p| {
        project_view_mode(p, mode)
    });
}

/// Run the controlled comparison across all [`NamedViewState::ALL`] views at identical frozen time.
///
/// Freezes the orbit at `frozen_phase`, verifies that 3D sample geometry is invariant
/// across every view mode, measures focal-plane drift, planar disparity, depth-order
/// crossings, surface clipping, and reduced-motion static completeness.
#[must_use]
pub fn compare_view_modes(
    seed: u64,
    frozen_phase: f64,
    width: usize,
    height: usize,
    motion: Motion,
) -> ParallaxComparisonReport {
    let phase = if motion.animates() {
        phase_unit(frozen_phase)
    } else {
        0.0
    };
    let baseline_samples: Vec<_> = (0..=SAMPLES)
        .map(|i| strand_pair_3d(i as f64 / SAMPLES as f64, seed))
        .collect();
    let mean_sep = depth_separation(seed);
    let coord_ref = coordinate_reference(0.0, seed);
    let mut views = Vec::with_capacity(NamedViewState::ALL.len());

    for named in NamedViewState::ALL {
        let mode = named.view_mode();
        let mut max_disp = 0.0_f64;
        let mut max_inv_err = 0.0_f64;
        let mut flips = 0usize;
        let mut prev_order: Option<StrandOrder> = None;

        for (i, &(base_a, base_b)) in baseline_samples.iter().enumerate() {
            let u = i as f64 / SAMPLES as f64;
            let sample = depth_layer_disparity(mode, u, seed);
            if sample.disparity_2d > max_disp {
                max_disp = sample.disparity_2d;
            }
            let err_a = (sample.strand_a.0 - base_a.0)
                .abs()
                .max((sample.strand_a.1 - base_a.1).abs())
                .max((sample.strand_a.2 - base_a.2).abs());
            let err_b = (sample.strand_b.0 - base_b.0)
                .abs()
                .max((sample.strand_b.1 - base_b.1).abs())
                .max((sample.strand_b.2 - base_b.2).abs());
            max_inv_err = max_inv_err.max(err_a).max(err_b);
            if sample.front_strand != StrandOrder::Coplanar {
                if let Some(prev) = prev_order
                    && prev != sample.front_strand
                {
                    flips += 1;
                }
                prev_order = Some(sample.front_strand);
            }
        }

        let mut canvas = Canvas::new(width, height);
        render_view_mode(&mut canvas, mode, seed, phase);
        let visible_ink_cells = canvas
            .to_text()
            .chars()
            .filter(|&c| !c.is_whitespace())
            .count();
        let clipped_sample_count = count_clipped_samples(mode, seed, phase, width, height);

        views.push(ViewModeSummary {
            name: named.name(),
            provenance: SYNTHETIC_VIEWPOINT_LABEL,
            mode,
            focal_frame_drift: focal_frame_drift(mode),
            max_disparity_2d: max_disp,
            mean_separation_3d: mean_sep,
            sample_invariant_max_err: max_inv_err,
            depth_order_flips: flips,
            clipped_sample_count,
            visible_ink_cells,
            coordinate_ref: coord_ref.clone(),
        });
    }

    // Verify reduced-motion holds un-poked rendering completely still across phases
    // while discrete peek and slice presets remain immediately accessible.
    let room = TwoStrands::new_with(seed);
    let mut rm_a = Canvas::new(width, height);
    let mut rm_b = Canvas::new(width, height);
    let mut rm_slice = Canvas::new(width, height);
    room.render_with_motion(&mut rm_a, 0.0, &[], Motion::Reduced);
    room.render_with_motion(&mut rm_b, 0.45, &[], Motion::Reduced);
    room.render_with_motion(
        &mut rm_slice,
        0.45,
        &NamedViewState::SliceXz.to_inputs(),
        Motion::Reduced,
    );
    let reduced_motion_static_complete =
        rm_a.to_text() == rm_b.to_text() && rm_slice.to_text() != rm_a.to_text();

    ParallaxComparisonReport {
        frozen_phase: phase,
        seed,
        motion,
        width,
        height,
        reduced_motion_static_complete,
        views,
    }
}

/// Validate that a comparison report satisfies every `#541` depth-parallax invariant.
///
/// Fails closed on flat/broken off-axis parallax, focal-frame drift under off-axis shear,
/// 3D sample mutation, clipped geometry, or broken reduced-motion static completeness.
pub fn validate_comparison_report(report: &ParallaxComparisonReport) -> Result<(), String> {
    if !report.reduced_motion_static_complete {
        return Err("reduced-motion static view drifted or lost discrete slice access".into());
    }
    let find = |name: &str| {
        report
            .views
            .iter()
            .find(|v| v.name == name)
            .ok_or_else(|| format!("missing required view '{name}'"))
    };
    let center = find("center")?;
    if center.max_disparity_2d >= 1e-12 {
        return Err(format!(
            "center view must collapse to one shadow, got disparity {}",
            center.max_disparity_2d
        ));
    }
    if center.focal_frame_drift >= 1e-12 {
        return Err(format!(
            "center view focal frame drifted: {}",
            center.focal_frame_drift
        ));
    }

    for view in &report.views {
        if view.provenance != SYNTHETIC_VIEWPOINT_LABEL {
            return Err(format!(
                "view '{}' carried unexpected provenance '{}'",
                view.name, view.provenance
            ));
        }
        if view.sample_invariant_max_err > 1e-12 {
            return Err(format!(
                "view '{}' altered 3D sample coordinates by {}",
                view.name, view.sample_invariant_max_err
            ));
        }
        if view.clipped_sample_count > 0 {
            return Err(format!(
                "view '{}' clipped {} samples outside {}x{} surface",
                view.name, view.clipped_sample_count, report.width, report.height
            ));
        }
        if view.visible_ink_cells == 0 {
            return Err(format!("view '{}' rendered blank surface", view.name));
        }
    }

    for peek_name in ["peek-left", "peek-right", "peek-up"] {
        let peek = find(peek_name)?;
        if peek.focal_frame_drift >= 1e-12 {
            return Err(format!(
                "off-axis view '{peek_name}' moved z=0 focal frame by {}",
                peek.focal_frame_drift
            ));
        }
        if peek.max_disparity_2d < 0.20 {
            return Err(format!(
                "off-axis view '{peek_name}' failed to reveal depth (disparity={})",
                peek.max_disparity_2d
            ));
        }
        if peek.depth_order_flips == 0 {
            return Err(format!(
                "off-axis view '{peek_name}' lost front/back depth crossings"
            ));
        }
    }

    let rotate = find("rotate-side")?;
    if rotate.focal_frame_drift <= 0.01 {
        return Err(format!(
            "rotate-side baseline did not distinguish frame drift ({})",
            rotate.focal_frame_drift
        ));
    }
    for slice_name in ["slice-xz", "slice-yz"] {
        let slice = find(slice_name)?;
        if slice.max_disparity_2d < 1.0 {
            return Err(format!(
                "static slice '{slice_name}' failed to expose full depth separation ({})",
                slice.max_disparity_2d
            ));
        }
    }
    Ok(())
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

    /// Render this room respecting the active [`Motion`] preference.
    ///
    /// Under [`Motion::Reduced`], automatic breathing stops and the phase is held at
    /// `0.0` while discrete keyboard peeks (`a`/`d`/`w`/`s`), slices (`1`/`2`), mode
    /// toggles (`v`), and reset (`0`/`r`) remain immediately responsive.
    pub fn render_with_motion(
        &self,
        canvas: &mut dyn Surface,
        t: f64,
        inputs: &[RoomInput],
        motion: Motion,
    ) {
        let state = view_state_from_inputs(inputs);
        let phase = if !motion.animates() || state.is_some_and(|s| s.freeze_phase) {
            0.0
        } else {
            phase_unit(t)
        };
        if let Some(st) = state {
            render_view_mode(canvas, st.mode, self.seed, phase);
        } else if !motion.animates() {
            render_view_mode(
                canvas,
                ViewMode::OffAxisParallax { vx: 0.0, vy: 0.0 },
                self.seed,
                0.0,
            );
        } else {
            self.render(canvas, phase);
        }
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
        let inputs: Vec<RoomInput> = hands
            .into_iter()
            .map(|(x, y)| RoomInput::PointerDown { x, y, t })
            .collect();
        self.render_input(canvas, t, &inputs);
    }

    fn render_input(&self, canvas: &mut dyn Surface, t: f64, inputs: &[RoomInput]) {
        if let Some(st) = view_state_from_inputs(inputs) {
            let phase = if st.freeze_phase { 0.0 } else { phase_unit(t) };
            let aligned = view_mode_residual(st.mode, self.seed) < 1e-6;
            // Preserve exact pixel/mark output for pointer pokes and aligned reset;
            // enable depth-ordered occlusion on keyboard peeks, rotation, and slices.
            let has_key = inputs.iter().any(|i| matches!(i, RoomInput::Key { .. }));
            draw_projected(canvas, self.seed, phase, aligned, has_key, |p| {
                project_view_mode(p, st.mode)
            });
        } else {
            self.render(canvas, t);
        }
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        if let Some(st) = view_state_from_inputs(inputs) {
            let res = view_mode_residual(st.mode, self.seed);
            let sep = depth_separation(self.seed);
            return Some(match st.mode {
                ViewMode::OffAxisParallax { vx, vy } => {
                    let tag = if res < 1e-6 { "ALIGNED" } else { "PEEK" };
                    format!("{tag} vx={vx:.2} vy={vy:.2} dz={sep:.2} gap2d={res:.3}")
                }
                ViewMode::RotateBaseline { yaw, pitch } => {
                    let drift = focal_frame_drift(st.mode);
                    format!(
                        "ROTATE yaw={yaw:.2} pitch={pitch:.2} dz={sep:.2} gap2d={res:.3} drift={drift:.3}"
                    )
                }
                ViewMode::SliceXz => format!("SLICE-XZ dz={sep:.2} zmax=0.65 gap2d={res:.3}"),
                ViewMode::SliceYz => format!("SLICE-YZ dz={sep:.2} zmax=0.65 gap2d={res:.3}"),
            });
        }
        self.status(t)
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
            "Off-axis frustum shear P(x, y, z) = (x - vx*z, y - vy*z, z) pins the z = 0 focal frame \
             with zero drift while separating depth linearly in z, unlike SO(3) rotation which rotates the frame too.",
            "A flat snapshot cannot distinguish genuine planar identity from projected coincidence; \
             peeking off-axis or reading an X-Z/Y-Z slice turns an ambiguity into a depth measurement without altering the curves.",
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

        // z = 0 plane remains fixed under bounded frustum shear while strands separate purely by z.
        for (vx, vy) in [(-0.45, 0.0), (0.45, 0.0), (0.0, 0.45), (0.35, -0.35)] {
            assert_eq!(project_frustum_shear((0.5, 0.0, 0.0), vx, vy), (0.5, 0.0, 0.0));
            assert!(frustum_shadow_residual(vx, vy, 0) > 0.25);
        }
        assert!(frustum_shadow_residual(0.0, 0.0, 0) < 1e-12);

        // Frozen orbit at t = 0.0: underlying 3D samples & separation stay constant across views,
        // keyboard nudges separate the strands, and '0' / 'r' reset to the exact center render.
        let baseline_a: Vec<_> = (0..=SAMPLES)
            .map(|i| strand_pair_3d(i as f64 / SAMPLES as f64, 0))
            .collect();
        let mut key_left = Canvas::new(64, 24);
        let mut key_right = Canvas::new(64, 24);
        let mut key_reset = Canvas::new(64, 24);
        r.render_input(&mut key_left, 0.0, &[RoomInput::Key { ch: 'a' }]);
        r.render_input(&mut key_right, 0.0, &[RoomInput::Key { ch: 'd' }]);
        r.render_input(
            &mut key_reset,
            0.0,
            &[RoomInput::Key { ch: 'd' }, RoomInput::Key { ch: '0' }],
        );
        assert_ne!(key_left.to_text(), center.to_text());
        assert_ne!(key_right.to_text(), center.to_text());
        assert_ne!(key_left.to_text(), key_right.to_text());
        assert_eq!(key_reset.to_text(), center.to_text());
        assert_eq!(
            r.status_input(0.0, &[RoomInput::Key { ch: '0' }]).as_deref(),
            Some("ALIGNED vx=0.00 vy=0.00 dz=0.83 gap2d=0.000")
        );
        let after_a: Vec<_> = (0..=SAMPLES)
            .map(|i| strand_pair_3d(i as f64 / SAMPLES as f64, 0))
            .collect();
        assert_eq!(baseline_a, after_a);
    }

    #[test]
    fn off_axis_parallax_comparison_and_named_states_pass_all_invariants() {
        let report = compare_view_modes(0, 0.25, 64, 24, Motion::Full);
        validate_comparison_report(&report).expect("full comparison report must pass");
        assert_eq!(report.views.len(), NamedViewState::ALL.len());

        // Exact depth-layer disparity formula: delta_x = -2 * vx * z_a, delta_y = -2 * vy * z_a.
        let mode = ViewMode::OffAxisParallax { vx: 0.36, vy: -0.18 };
        for i in 0..=20 {
            let u = i as f64 / 20.0;
            let s = depth_layer_disparity(mode, u, 0);
            let expected_dx = -2.0 * 0.36 * s.strand_a.2;
            let expected_dy = -2.0 * (-0.18) * s.strand_a.2;
            assert!((s.disparity_x - expected_dx).abs() < 1e-12);
            assert!((s.disparity_y - expected_dy).abs() < 1e-12);
            assert!((s.separation_3d - (2.0 * s.strand_a.2).abs()).abs() < 1e-12);
        }

        // Genuine 2D plot control: z = 0 never fabricates depth under any off-axis offset.
        for (vx, vy) in [(-0.65, 0.0), (0.65, 0.65), (0.42, -0.36)] {
            let p2d = (0.37, -0.51, 0.0);
            assert_eq!(project_frustum_shear(p2d, vx, vy), p2d);
        }

        // Every named view state round-trips by name and replays identically through render_input.
        let room = TwoStrands::new();
        for named in NamedViewState::ALL {
            assert_eq!(NamedViewState::from_name(named.name()), Some(named));
            let mut via_mode = Canvas::new(64, 24);
            let mut via_input = Canvas::new(64, 24);
            render_view_mode(&mut via_mode, named.view_mode(), 0, 0.0);
            room.render_input(&mut via_input, 0.0, &named.to_inputs());
            assert_eq!(
                via_mode.to_text(),
                via_input.to_text(),
                "named state '{}' replay diverged",
                named.name()
            );
            let status = room
                .status_input(0.0, &named.to_inputs())
                .expect("status present");
            assert!(!status.is_empty());
        }
        assert_eq!(NamedViewState::from_name("unknown-view"), None);
    }

    #[test]
    fn reduced_motion_and_freeze_toggle_hold_still_without_hiding_depth() {
        let room = TwoStrands::new();
        let mut t0 = Canvas::new(64, 24);
        let mut t1 = Canvas::new(64, 24);
        room.render_with_motion(&mut t0, 0.0, &[], Motion::Reduced);
        room.render_with_motion(&mut t1, 0.63, &[], Motion::Reduced);
        assert_eq!(t0.to_text(), t1.to_text());

        // Discrete slice and peek inputs remain fully active under reduced motion.
        let mut xz = Canvas::new(64, 24);
        let mut yz = Canvas::new(64, 24);
        let mut peek = Canvas::new(64, 24);
        room.render_with_motion(&mut xz, 0.63, &[RoomInput::Key { ch: '1' }], Motion::Reduced);
        room.render_with_motion(&mut yz, 0.63, &[RoomInput::Key { ch: '2' }], Motion::Reduced);
        room.render_with_motion(
            &mut peek,
            0.63,
            &NamedViewState::PeekRight.to_inputs(),
            Motion::Reduced,
        );
        assert_ne!(xz.to_text(), t0.to_text());
        assert_ne!(yz.to_text(), t0.to_text());
        assert_ne!(xz.to_text(), yz.to_text());
        assert_ne!(peek.to_text(), t0.to_text());

        // Pressing 'p' freezes phase even under Motion::Full.
        let mut frozen_a = Canvas::new(64, 24);
        let mut frozen_b = Canvas::new(64, 24);
        let freeze_peek = [RoomInput::Key { ch: 'p' }, RoomInput::Key { ch: 'd' }];
        room.render_input(&mut frozen_a, 0.10, &freeze_peek);
        room.render_input(&mut frozen_b, 0.85, &freeze_peek);
        assert_eq!(frozen_a.to_text(), frozen_b.to_text());

        // Coordinate reference exposes exact 3D values with zero movement required.
        let cref = coordinate_reference(0.0, 0);
        assert!(cref.contains("z") && cref.contains("+0.65") && cref.contains("-0.65"));
    }

    #[test]
    fn planted_negative_controls_catch_flat_drifted_mutated_and_clipped_reports() {
        let base = compare_view_modes(0, 0.25, 64, 24, Motion::Reduced);
        validate_comparison_report(&base).expect("clean reduced-motion report must pass");

        // 1. Planted flat/broken parallax (disparity collapsed to 0 on peek-right).
        let mut flat = base.clone();
        flat.views
            .iter_mut()
            .find(|v| v.name == "peek-right")
            .unwrap()
            .max_disparity_2d = 0.0;
        assert!(validate_comparison_report(&flat).is_err());

        // 2. Planted rotation disguised as off-axis parallax (focal frame drifts on peek-left).
        let mut drifted = base.clone();
        drifted
            .views
            .iter_mut()
            .find(|v| v.name == "peek-left")
            .unwrap()
            .focal_frame_drift = 0.12;
        assert!(validate_comparison_report(&drifted).is_err());

        // 3. Planted 3D sample mutation across viewpoint changes.
        let mut mutated = base.clone();
        mutated.views[1].sample_invariant_max_err = 0.01;
        assert!(validate_comparison_report(&mutated).is_err());

        // 4. Planted clipped math legibility (samples clipped out of surface bounds).
        let mut clipped = base.clone();
        clipped.views[2].clipped_sample_count = 3;
        assert!(validate_comparison_report(&clipped).is_err());

        // 5. Planted reduced-motion drift failure.
        let mut rm_broken = base.clone();
        rm_broken.reduced_motion_static_complete = false;
        assert!(validate_comparison_report(&rm_broken).is_err());

        // 6. Planted biometric provenance label leak.
        let mut bio = base.clone();
        bio.views[0].provenance = "webcam-biometric";
        assert!(validate_comparison_report(&bio).is_err());

        // 7. Non-finite inputs clamp cleanly without NaN or panic.
        assert_eq!(
            project_frustum_shear((0.5, 0.25, 0.65), f64::NAN, f64::INFINITY),
            (0.5, 0.25, 0.65)
        );
        assert_eq!(
            project_view_mode(
                (0.5, 0.25, 0.65),
                ViewMode::RotateBaseline {
                    yaw: f64::NAN,
                    pitch: f64::NEG_INFINITY
                }
            ),
            (0.5, 0.25, 0.65)
        );
        assert!(count_clipped_samples(ViewMode::SliceXz, 0, 0.0, 2, 2) > 0);
    }
}

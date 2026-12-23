//! Shared bounded 2x2 and 3x3 Matrix and Eigen-Operator workbench.
//!
//! Computes exact trace, determinant, eigenvalues, real eigenvectors, 2x2 SVD
//! principal axes, stability classification, orientation, ASCII deformation
//! plots, structural sound, player prediction grading, and portable capsules.

use std::f64::consts::{PI, TAU};

use crate::canvas::Canvas;
use crate::fmath;
use crate::sha256::{digest as sha256_digest, hex as sha256_hex};
use crate::sound::{Note, SoundSpec};
use crate::surface::Surface;

/// Schema identifier for serialized Matrix Lab capsules.
pub const MATRIX_LAB_SCHEMA: &str = "numinous.matrix-lab";

/// Current schema version for Matrix Lab capsules.
pub const MATRIX_LAB_VERSION: u32 = 1;

/// Maximum permitted absolute matrix entry magnitude.
pub const MAX_MATRIX_ENTRY: f64 = 1_000_000.0;

/// Supported finite real square matrices (`2x2` or `3x3`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MatrixSpec {
    /// Two-by-two real operator `[[a, b], [c, d]]`.
    TwoByTwo([[f64; 2]; 2]),
    /// Three-by-three real operator `[[a,b,c], [d,e,f], [g,h,i]]`.
    ThreeByThree([[f64; 3]; 3]),
}

impl MatrixSpec {
    /// Matrix dimension (`2` or `3`).
    #[must_use]
    pub const fn dim(self) -> usize {
        match self {
            Self::TwoByTwo(_) => 2,
            Self::ThreeByThree(_) => 3,
        }
    }

    /// Validate all entries are finite and bounded within `[-MAX_MATRIX_ENTRY, MAX_MATRIX_ENTRY]`.
    pub fn validate(self) -> Result<Self, String> {
        let check = |v: f64| v.is_finite() && v.abs() <= MAX_MATRIX_ENTRY;
        let ok = match self {
            Self::TwoByTwo(m) => m.iter().flatten().all(|&v| check(v)),
            Self::ThreeByThree(m) => m.iter().flatten().all(|&v| check(v)),
        };
        if !ok {
            return Err(format!(
                "matrix entries must be finite and within +/-{MAX_MATRIX_ENTRY}"
            ));
        }
        Ok(self)
    }

    /// Row-major entries as a flat vector.
    #[must_use]
    pub fn entries(self) -> Vec<f64> {
        match self {
            Self::TwoByTwo(m) => vec![m[0][0], m[0][1], m[1][0], m[1][1]],
            Self::ThreeByThree(m) => m.into_iter().flatten().collect(),
        }
    }

    /// Construct from dimension (`2` or `3`) and row-major entries.
    pub fn from_row_major(dim: usize, values: &[f64]) -> Result<Self, String> {
        match dim {
            2 => {
                if values.len() != 4 {
                    return Err("2x2 matrix requires exactly 4 entries".to_string());
                }
                Self::TwoByTwo([[values[0], values[1]], [values[2], values[3]]]).validate()
            }
            3 => {
                if values.len() != 9 {
                    return Err("3x3 matrix requires exactly 9 entries".to_string());
                }
                Self::ThreeByThree([
                    [values[0], values[1], values[2]],
                    [values[3], values[4], values[5]],
                    [values[6], values[7], values[8]],
                ])
                .validate()
            }
            _ => Err(format!("matrix dimension must be 2 or 3, got {dim}")),
        }
    }
}

/// Complex eigenvalue `re + i * im`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eigenvalue {
    /// Real part.
    pub re: f64,
    /// Imaginary part (`0.0` when real).
    pub im: f64,
}

/// Linear flow / operator stability classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StabilityKind {
    /// All eigenvalues strictly negative real parts and real (`2x2`).
    Sink,
    /// All eigenvalues strictly positive real parts and real (`2x2`).
    Source,
    /// Real eigenvalues of opposite sign (`2x2`).
    Saddle,
    /// Purely imaginary conjugate pair (`2x2`).
    Center,
    /// Complex conjugate pair with negative real part (`2x2`).
    SpiralSink,
    /// Complex conjugate pair with positive real part (`2x2`).
    SpiralSource,
    /// Zero determinant or zero real eigenvalue.
    Degenerate,
    /// Strictly contracting 3D flow (all real parts < 0).
    Contracting3D,
    /// Strictly expanding 3D flow (all real parts > 0).
    Expanding3D,
    /// Mixed stability signs or neutral directions (`3x3`).
    Mixed3D,
}

impl StabilityKind {
    /// Canonical lowercase identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sink => "sink",
            Self::Source => "source",
            Self::Saddle => "saddle",
            Self::Center => "center",
            Self::SpiralSink => "spiral_sink",
            Self::SpiralSource => "spiral_source",
            Self::Degenerate => "degenerate",
            Self::Contracting3D => "3d_stable",
            Self::Expanding3D => "3d_unstable",
            Self::Mixed3D => "3d_mixed",
        }
    }

    /// Parse stability string case-insensitively.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "sink" => Some(Self::Sink),
            "source" => Some(Self::Source),
            "saddle" => Some(Self::Saddle),
            "center" => Some(Self::Center),
            "spiral_sink" | "spiral-sink" => Some(Self::SpiralSink),
            "spiral_source" | "spiral-source" => Some(Self::SpiralSource),
            "degenerate" | "singular" => Some(Self::Degenerate),
            "3d_stable" | "contracting" => Some(Self::Contracting3D),
            "3d_unstable" | "expanding" => Some(Self::Expanding3D),
            "3d_mixed" | "mixed" => Some(Self::Mixed3D),
            _ => None,
        }
    }
}

/// Orientation behavior under the linear map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrientationKind {
    /// Positive determinant (preserves orientation).
    Preserving,
    /// Negative determinant (reverses orientation).
    Reversing,
    /// Zero determinant (collapses dimension).
    Singular,
}

impl OrientationKind {
    /// Canonical identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Preserving => "preserving",
            Self::Reversing => "reversing",
            Self::Singular => "singular",
        }
    }
}

/// Principal axes and singular values for a `2x2` linear operator `M`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Svd2x2 {
    /// Major singular value (`sigma_1 >= sigma_2 >= 0`).
    pub sigma1: f64,
    /// Minor singular value.
    pub sigma2: f64,
    /// Rotation angle of the right singular frame in radians.
    pub right_angle: f64,
    /// Image of the first principal unit axis (`sigma_1 * u_1`).
    pub axis1: [f64; 2],
    /// Image of the second principal unit axis (`sigma_2 * u_2`).
    pub axis2: [f64; 2],
}

/// Complete numerical and structural analysis of a bounded matrix operator.
#[derive(Debug, Clone, PartialEq)]
pub struct MatrixAnalysis {
    /// Source specification.
    pub spec: MatrixSpec,
    /// Matrix trace.
    pub trace: f64,
    /// Matrix determinant.
    pub determinant: f64,
    /// Eigenvalues sorted by descending real part.
    pub eigenvalues: Vec<Eigenvalue>,
    /// Real unit eigenvectors associated with real eigenvalues.
    pub real_eigenvectors: Vec<Vec<f64>>,
    /// Exact SVD decomposition when `spec` is `2x2`.
    pub svd2: Option<Svd2x2>,
    /// Operator stability classification.
    pub stability: StabilityKind,
    /// Volume orientation classification.
    pub orientation: OrientationKind,
    /// Canonical SHA-256 capsule digest.
    pub digest: String,
}

/// Outcome of grading a player's eigen-operator predictions.
#[derive(Debug, Clone, PartialEq)]
pub struct MatrixPredictionGrade {
    /// Absolute trace error, if predicted.
    pub trace_error: Option<f64>,
    /// Absolute determinant error, if predicted.
    pub determinant_error: Option<f64>,
    /// Whether predicted stability matched.
    pub stability_match: Option<bool>,
    /// Aggregate numeric score in `[0.0, 100.0]`.
    pub score: f64,
}

fn unit_eigenvector_2x2(m: [[f64; 2]; 2], lambda: f64) -> [f64; 2] {
    let a = m[0][0] - lambda;
    let b = m[0][1];
    let c = m[1][0];
    let d = m[1][1] - lambda;
    let (vx, vy) = if (a * a + b * b) >= (c * c + d * d) {
        if a.abs() + b.abs() > 1e-12 {
            (-b, a)
        } else {
            (1.0, 0.0)
        }
    } else if c.abs() + d.abs() > 1e-12 {
        (-d, c)
    } else {
        (0.0, 1.0)
    };
    let n = (vx * vx + vy * vy).sqrt();
    if n > 1e-12 {
        [vx / n, vy / n]
    } else {
        [1.0, 0.0]
    }
}

fn unit_eigenvector_3x3(m: [[f64; 3]; 3], lambda: f64) -> Vec<f64> {
    let r = [
        [m[0][0] - lambda, m[0][1], m[0][2]],
        [m[1][0], m[1][1] - lambda, m[1][2]],
        [m[2][0], m[2][1], m[2][2] - lambda],
    ];
    let cross = |u: [f64; 3], v: [f64; 3]| -> [f64; 3] {
        [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]
    };
    let pairs = [(0, 1), (0, 2), (1, 2)];
    let mut best = [1.0, 0.0, 0.0];
    let mut best_norm = 0.0_f64;
    for (i, j) in pairs {
        let c = cross(r[i], r[j]);
        let norm = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
        if norm > best_norm {
            best_norm = norm;
            best = [c[0] / norm, c[1] / norm, c[2] / norm];
        }
    }
    if best_norm > 1e-10 {
        return best.to_vec();
    }
    // Rank <= 1 (e.g. scaled identity): find vector orthogonal to largest non-zero row.
    let mut row = r[0];
    for candidate in &r {
        if (candidate[0] * candidate[0] + candidate[1] * candidate[1] + candidate[2] * candidate[2])
            > (row[0] * row[0] + row[1] * row[1] + row[2] * row[2])
        {
            row = *candidate;
        }
    }
    if row[0].abs() + row[1].abs() > 1e-12 {
        let n = (row[0] * row[0] + row[1] * row[1]).sqrt();
        vec![-row[1] / n, row[0] / n, 0.0]
    } else {
        vec![1.0, 0.0, 0.0]
    }
}

fn svd_2x2(m: [[f64; 2]; 2]) -> Svd2x2 {
    let g00 = m[0][0] * m[0][0] + m[1][0] * m[1][0];
    let g01 = m[0][0] * m[0][1] + m[1][0] * m[1][1];
    let g11 = m[0][1] * m[0][1] + m[1][1] * m[1][1];
    let angle = 0.5 * fmath::atan2(2.0 * g01, g00 - g11);
    let (s, c) = fmath::sin_cos(angle);
    let v1 = [c, s];
    let v2 = [-s, c];
    let mut a1 = [
        m[0][0] * v1[0] + m[0][1] * v1[1],
        m[1][0] * v1[0] + m[1][1] * v1[1],
    ];
    let mut a2 = [
        m[0][0] * v2[0] + m[0][1] * v2[1],
        m[1][0] * v2[0] + m[1][1] * v2[1],
    ];
    let mut s1 = (a1[0] * a1[0] + a1[1] * a1[1]).sqrt();
    let mut s2 = (a2[0] * a2[0] + a2[1] * a2[1]).sqrt();
    let mut right_angle = angle;
    if s2 > s1 {
        std::mem::swap(&mut s1, &mut s2);
        std::mem::swap(&mut a1, &mut a2);
        right_angle += PI * 0.5;
    }
    Svd2x2 {
        sigma1: s1,
        sigma2: s2,
        right_angle,
        axis1: a1,
        axis2: a2,
    }
}

fn cubic_roots(b: f64, c: f64, d: f64) -> Vec<Eigenvalue> {
    // Solve lambda^3 + b*lambda^2 + c*lambda + d = 0 using depressed cubic t^3 + p*t + q = 0.
    let shift = b / 3.0;
    let p = c - b * b / 3.0;
    let q = (2.0 * b * b * b) / 27.0 - (b * c) / 3.0 + d;
    let disc = (q * q) / 4.0 + (p * p * p) / 27.0;
    let mut roots = if disc <= 1e-13 {
        let p_neg = (-p / 3.0).max(0.0);
        let r = 2.0 * p_neg.sqrt();
        if r < 1e-14 {
            vec![
                Eigenvalue {
                    re: -shift,
                    im: 0.0,
                },
                Eigenvalue {
                    re: -shift,
                    im: 0.0,
                },
                Eigenvalue {
                    re: -shift,
                    im: 0.0,
                },
            ]
        } else {
            let arg = ((-q / 2.0) / (p_neg * p_neg.sqrt())).clamp(-1.0, 1.0);
            let phi = fmath::acos(arg) / 3.0;
            (0..3)
                .map(|k| Eigenvalue {
                    re: r * fmath::cos(phi - TAU * (k as f64) / 3.0) - shift,
                    im: 0.0,
                })
                .collect()
        }
    } else {
        let s = disc.sqrt();
        let u = fmath::cbrt(-q / 2.0 + s);
        let v = fmath::cbrt(-q / 2.0 - s);
        let real_root = (u + v) - shift;
        let complex_re = -0.5 * (u + v) - shift;
        let complex_im = 0.5 * 3.0_f64.sqrt() * (u - v).abs();
        vec![
            Eigenvalue {
                re: real_root,
                im: 0.0,
            },
            Eigenvalue {
                re: complex_re,
                im: complex_im,
            },
            Eigenvalue {
                re: complex_re,
                im: -complex_im,
            },
        ]
    };
    roots.sort_by(|x, y| y.re.total_cmp(&x.re).then_with(|| y.im.total_cmp(&x.im)));
    roots
}

/// Analyze a `2x2` or `3x3` operator matrix deterministically.
pub fn analyze(spec: &MatrixSpec) -> Result<MatrixAnalysis, String> {
    let spec = spec.validate()?;
    let mut entries_key = String::new();
    for val in spec.entries() {
        entries_key.push_str(&format!("{val:.15e},"));
    }
    let digest = sha256_hex(&sha256_digest(
        format!(
            "{MATRIX_LAB_SCHEMA}:{MATRIX_LAB_VERSION}|{}|{entries_key}",
            spec.dim()
        )
        .as_bytes(),
    ));
    match spec {
        MatrixSpec::TwoByTwo(m) => {
            let trace = m[0][0] + m[1][1];
            let determinant = m[0][0] * m[1][1] - m[0][1] * m[1][0];
            let disc = trace * trace - 4.0 * determinant;
            let mut eigenvalues = if disc >= -1e-12 {
                let sq = disc.max(0.0).sqrt();
                vec![
                    Eigenvalue {
                        re: 0.5 * (trace + sq),
                        im: 0.0,
                    },
                    Eigenvalue {
                        re: 0.5 * (trace - sq),
                        im: 0.0,
                    },
                ]
            } else {
                let im = 0.5 * (-disc).sqrt();
                vec![
                    Eigenvalue {
                        re: 0.5 * trace,
                        im,
                    },
                    Eigenvalue {
                        re: 0.5 * trace,
                        im: -im,
                    },
                ]
            };
            eigenvalues.sort_by(|a, b| b.re.total_cmp(&a.re).then_with(|| b.im.total_cmp(&a.im)));
            let mut real_eigenvectors = Vec::new();
            for ev in &eigenvalues {
                if ev.im.abs() < 1e-10 {
                    real_eigenvectors.push(unit_eigenvector_2x2(m, ev.re).to_vec());
                }
            }
            let orientation = if determinant.abs() < 1e-11 {
                OrientationKind::Singular
            } else if determinant > 0.0 {
                OrientationKind::Preserving
            } else {
                OrientationKind::Reversing
            };
            let stability = if orientation == OrientationKind::Singular {
                StabilityKind::Degenerate
            } else if disc < -1e-12 {
                if trace.abs() < 1e-11 {
                    StabilityKind::Center
                } else if trace < 0.0 {
                    StabilityKind::SpiralSink
                } else {
                    StabilityKind::SpiralSource
                }
            } else if determinant < 0.0 {
                StabilityKind::Saddle
            } else if trace < 0.0 {
                StabilityKind::Sink
            } else {
                StabilityKind::Source
            };
            Ok(MatrixAnalysis {
                spec,
                trace,
                determinant,
                eigenvalues,
                real_eigenvectors,
                svd2: Some(svd_2x2(m)),
                stability,
                orientation,
                digest,
            })
        }
        MatrixSpec::ThreeByThree(m) => {
            let trace = m[0][0] + m[1][1] + m[2][2];
            let m00 = m[1][1] * m[2][2] - m[1][2] * m[2][1];
            let m11 = m[0][0] * m[2][2] - m[0][2] * m[2][0];
            let m22 = m[0][0] * m[1][1] - m[0][1] * m[1][0];
            let determinant = m[0][0] * m00 - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
                + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
            let sum_minors = m00 + m11 + m22;
            let eigenvalues = cubic_roots(-trace, sum_minors, -determinant);
            let mut real_eigenvectors = Vec::new();
            for ev in &eigenvalues {
                if ev.im.abs() < 1e-10 {
                    real_eigenvectors.push(unit_eigenvector_3x3(m, ev.re));
                }
            }
            let orientation = if determinant.abs() < 1e-11 {
                OrientationKind::Singular
            } else if determinant > 0.0 {
                OrientationKind::Preserving
            } else {
                OrientationKind::Reversing
            };
            let stability = if orientation == OrientationKind::Singular {
                StabilityKind::Degenerate
            } else if eigenvalues.iter().all(|e| e.re < -1e-11) {
                StabilityKind::Contracting3D
            } else if eigenvalues.iter().all(|e| e.re > 1e-11) {
                StabilityKind::Expanding3D
            } else {
                StabilityKind::Mixed3D
            };
            Ok(MatrixAnalysis {
                spec,
                trace,
                determinant,
                eigenvalues,
                real_eigenvectors,
                svd2: None,
                stability,
                orientation,
                digest,
            })
        }
    }
}

/// Grade player predictions against an exact [`MatrixAnalysis`].
#[must_use]
pub fn grade_prediction(
    analysis: &MatrixAnalysis,
    predicted_trace: Option<f64>,
    predicted_det: Option<f64>,
    predicted_stability: Option<StabilityKind>,
) -> MatrixPredictionGrade {
    let mut checks = 0_u32;
    let mut total_score = 0.0_f64;
    let trace_error = predicted_trace.filter(|v| v.is_finite()).map(|v| {
        checks += 1;
        let err = (v - analysis.trace).abs();
        let scale = analysis.trace.abs().max(1.0);
        total_score += (100.0 * (1.0 - (err / scale).min(1.0))).max(0.0);
        err
    });
    let determinant_error = predicted_det.filter(|v| v.is_finite()).map(|v| {
        checks += 1;
        let err = (v - analysis.determinant).abs();
        let scale = analysis.determinant.abs().max(1.0);
        total_score += (100.0 * (1.0 - (err / scale).min(1.0))).max(0.0);
        err
    });
    let stability_match = predicted_stability.map(|s| {
        checks += 1;
        let ok = s == analysis.stability;
        if ok {
            total_score += 100.0;
        }
        ok
    });
    let score = if checks == 0 {
        0.0
    } else {
        total_score / f64::from(checks)
    };
    MatrixPredictionGrade {
        trace_error,
        determinant_error,
        stability_match,
        score,
    }
}

/// Deterministic ASCII visualization of unit-circle deformation and SVD / eigen axes.
#[must_use]
pub fn render_matrix_ascii(analysis: &MatrixAnalysis, width: usize, height: usize) -> String {
    let w = width.clamp(24, 160);
    let h = height.clamp(12, 80);
    let mut canvas = Canvas::new(w, h);
    let wf = w as f64;
    let hf = h as f64;
    let cx = wf * 0.5;
    let cy = hf * 0.5;
    let aspect = canvas.char_aspect();

    let (m2, max_r) = match analysis.spec {
        MatrixSpec::TwoByTwo(m) => {
            let s1 = analysis.svd2.map_or(1.0, |s| s.sigma1).max(1.0);
            (m, s1)
        }
        MatrixSpec::ThreeByThree(m) => {
            // Project top-left 2x2 XY slice onto viewing plane.
            let m2 = [[m[0][0], m[0][1]], [m[1][0], m[1][1]]];
            let s = svd_2x2(m2).sigma1.max(1.0);
            (m2, s)
        }
    };
    let scale_x = (wf * 0.36) / max_r;
    let scale_y = (hf * 0.38) / (max_r * aspect.max(0.25));
    let scale = scale_x.min(scale_y).max(1.0);

    // Draw original unit circle (.)
    let steps = 64;
    for k in 0..steps {
        let th = TAU * (k as f64) / (steps as f64);
        let (s, c) = fmath::sin_cos(th);
        let px = (cx + c * scale).round() as i32;
        let py = (cy - s * scale * aspect).round() as i32;
        canvas.plot(px, py, '.');
    }

    // Draw transformed image ellipse (#)
    let mut prev: Option<(i32, i32)> = None;
    for k in 0..=steps {
        let th = TAU * (k as f64) / (steps as f64);
        let (s, c) = fmath::sin_cos(th);
        let tx = m2[0][0] * c + m2[0][1] * s;
        let ty = m2[1][0] * c + m2[1][1] * s;
        let px = (cx + tx * scale).round() as i32;
        let py = (cy - ty * scale * aspect).round() as i32;
        if let Some((ox, oy)) = prev {
            canvas.line(ox, oy, px, py, '#');
        }
        prev = Some((px, py));
    }

    // Draw SVD axes (*) if 2x2
    if let Some(svd) = analysis.svd2 {
        for axis in [svd.axis1, svd.axis2] {
            let px = (cx + axis[0] * scale).round() as i32;
            let py = (cy - axis[1] * scale * aspect).round() as i32;
            canvas.line(cx.round() as i32, cy.round() as i32, px, py, '*');
        }
    }
    canvas.to_text()
}

/// Deterministic structural sound derived from singular-value spread and eigenvalue stability.
#[must_use]
pub fn matrix_sound(analysis: &MatrixAnalysis) -> SoundSpec {
    let root = 220.0_f32;
    let spread = analysis.svd2.map_or_else(
        || {
            analysis
                .eigenvalues
                .first()
                .map_or(1.0, |e| e.re.abs())
                .clamp(0.5, 4.0)
        },
        |s| (s.sigma1 / s.sigma2.max(0.1)).clamp(1.0, 4.0),
    ) as f32;
    let ratio = 1.0 + 0.25 * (spread - 1.0);
    let det_shift = match analysis.orientation {
        OrientationKind::Preserving => 1.5_f32,
        OrientationKind::Reversing => 1.3333_f32,
        OrientationKind::Singular => 1.0595_f32,
    };
    SoundSpec {
        duration: 1.2,
        notes: vec![
            Note {
                freq: root,
                start: 0.0,
                dur: 1.1,
                amp: 0.16,
            },
            Note {
                freq: root * ratio,
                start: 0.15,
                dur: 0.95,
                amp: 0.14,
            },
            Note {
                freq: root * det_shift,
                start: 0.30,
                dur: 0.80,
                amp: 0.12,
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzes_rotation_shear_and_3x3_operators_accurately() {
        let shear = MatrixSpec::TwoByTwo([[1.0, 1.5], [0.0, 1.0]]);
        let a = analyze(&shear).unwrap();
        assert!((a.trace - 2.0).abs() < 1e-12);
        assert!((a.determinant - 1.0).abs() < 1e-12);
        assert_eq!(a.orientation, OrientationKind::Preserving);
        let svd = a.svd2.unwrap();
        assert!((svd.sigma1 * svd.sigma2 - 1.0).abs() < 1e-11);
        assert!(svd.sigma1 > 1.5);

        let rot = MatrixSpec::TwoByTwo([[0.0, -1.0], [1.0, 0.0]]);
        let r = analyze(&rot).unwrap();
        assert_eq!(r.stability, StabilityKind::Center);
        assert!((r.eigenvalues[0].im.abs() - 1.0).abs() < 1e-12);

        let op3 = MatrixSpec::ThreeByThree([[-2.0, 0.2, 0.0], [0.0, -1.0, 0.3], [0.0, 0.0, -0.5]]);
        let a3 = analyze(&op3).unwrap();
        assert!((a3.trace + 3.5).abs() < 1e-11);
        assert!((a3.determinant + 1.0).abs() < 1e-11);
        assert_eq!(a3.stability, StabilityKind::Contracting3D);
        assert_eq!(a3.orientation, OrientationKind::Reversing);
    }

    #[test]
    fn rejects_non_finite_renders_deterministically_and_grades_predictions() {
        assert!(
            MatrixSpec::TwoByTwo([[f64::NAN, 0.0], [0.0, 1.0]])
                .validate()
                .is_err()
        );
        let saddle = analyze(&MatrixSpec::TwoByTwo([[2.0, 0.0], [0.0, -1.0]])).unwrap();
        let grade = grade_prediction(&saddle, Some(1.0), Some(-2.0), Some(StabilityKind::Saddle));
        assert!((grade.score - 100.0).abs() < 1e-9);

        let ascii1 = render_matrix_ascii(&saddle, 48, 20);
        let ascii2 = render_matrix_ascii(&saddle, 48, 20);
        assert_eq!(ascii1, ascii2);
        assert!(ascii1.contains('#'));
        let wav = matrix_sound(&saddle).wav(8_000);
        assert_eq!(&wav[0..4], b"RIFF");
    }
}

//! GPU-native 3D flat-torus `T^3` geodesic SDF renderer (`#551`).
//!
//! Domain phase thresholds and geometry dimensions come straight from
//! [`numinous_core::rooms::torus_isoperimetric`] so CPU and GPU never fork
//! transition math.

use bytemuck::{Pod, Zeroable};
use numinous_core::rooms::torus_isoperimetric::{TorusPhase, minimal_phase};
use wgpu::util::DeviceExt;

use crate::{
    FrameLayout, GpuContext, RenderError, capture_device_errors, ensure_frame_buffers,
    submit_compute_readback,
};

const SDF_WGSL: &str = include_str!("sdf.wgsl");

/// GPU uniform payload matching `crates/gpu/src/sdf.wgsl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct TorusSdfUniforms {
    /// Output width in pixels.
    pub width: u32,
    /// Output height in pixels.
    pub height: u32,
    /// Active phase id (`0` = Ball, `1` = Tube, `2` = Slab).
    pub phase_id: u32,
    /// ABI alignment padding.
    pub _pad0: u32,
    /// Enclosed torus volume fraction in `(0, 0.5]`.
    pub volume: f32,
    /// Phase radius (`Ball`/`Tube`) or half-thickness (`Slab`).
    pub radius_or_half: f32,
    /// Normalized animation phase in `[0, 1)`.
    pub phase_t: f32,
    /// ABI alignment padding.
    pub _pad1: f32,
}

/// Derive validated SDF uniforms directly from [`minimal_phase`] in `numinous-core`.
///
/// # Errors
/// Returns [`RenderError::InvalidDimensions`] for unsupported frame sizes or
/// [`RenderError::DeviceLimit`] for non-finite or out-of-range volume/time.
pub fn torus_sdf_uniforms(
    volume: f64,
    time: f64,
    width: u32,
    height: u32,
) -> Result<TorusSdfUniforms, RenderError> {
    if !crate::frame_size_supported(width as usize, height as usize) {
        return Err(RenderError::InvalidDimensions { width, height });
    }
    if !volume.is_finite() || volume <= 0.0 || volume > 0.5 || !time.is_finite() {
        return Err(RenderError::DeviceLimit(
            "finite torus volume in (0, 0.5] and finite time",
        ));
    }
    let (phase, _) = minimal_phase(volume);
    let (phase_id, radius_or_half) = match phase {
        TorusPhase::Ball => (
            0u32,
            numinous_core::fmath::cbrt((3.0 * volume) / (4.0 * std::f64::consts::PI)) as f32,
        ),
        TorusPhase::Tube => (1u32, (volume / std::f64::consts::PI).sqrt() as f32),
        TorusPhase::Slab => (2u32, (0.5 * volume) as f32),
    };
    Ok(TorusSdfUniforms {
        width,
        height,
        phase_id,
        _pad0: 0,
        volume: volume as f32,
        radius_or_half,
        phase_t: time.rem_euclid(1.0) as f32,
        _pad1: 0.0,
    })
}

fn fract_vec3(p: [f32; 3]) -> [f32; 3] {
    [
        p[0] - p[0].floor(),
        p[1] - p[1].floor(),
        p[2] - p[2].floor(),
    ]
}

fn vec3_len(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn vec3_norm(v: [f32; 3]) -> [f32; 3] {
    let l = vec3_len(v);
    if l > 1e-6 {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}

fn periodic_sdf(p: [f32; 3], u: &TorusSdfUniforms) -> f32 {
    let q = fract_vec3([p[0] + 0.5, p[1] + 0.5, p[2] + 0.5]);
    let c = [q[0] - 0.5, q[1] - 0.5, q[2] - 0.5];
    match u.phase_id {
        0 => vec3_len(c) - u.radius_or_half,
        1 => (c[0] * c[0] + c[1] * c[1]).sqrt() - u.radius_or_half,
        _ => c[2].abs() - u.radius_or_half,
    }
}

fn estimate_normal(p: [f32; 3], u: &TorusSdfUniforms) -> [f32; 3] {
    let eps = 0.0025_f32;
    let dx = periodic_sdf([p[0] + eps, p[1], p[2]], u) - periodic_sdf([p[0] - eps, p[1], p[2]], u);
    let dy = periodic_sdf([p[0], p[1] + eps, p[2]], u) - periodic_sdf([p[0], p[1] - eps, p[2]], u);
    let dz = periodic_sdf([p[0], p[1], p[2] + eps], u) - periodic_sdf([p[0], p[1], p[2] - eps], u);
    vec3_norm([dx, dy, dz])
}

/// Deterministic CPU reference matching `crates/gpu/src/sdf.wgsl` pixel for pixel.
///
/// # Errors
/// Returns [`RenderError`] on invalid dimensions or non-finite torus parameters.
pub fn cpu_reference_frame(
    volume: f64,
    time: f64,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, RenderError> {
    let u = torus_sdf_uniforms(volume, time, width, height)?;
    let pixel_count = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or(RenderError::HostAllocation)?;
    let mut out = Vec::new();
    out.try_reserve_exact(pixel_count)
        .map_err(|_| RenderError::HostAllocation)?;

    let yaw = 0.08_f32 * numinous_core::fmath::sin_f32(std::f32::consts::TAU * u.phase_t);
    let cy = numinous_core::fmath::cos_f32(yaw);
    let syw = numinous_core::fmath::sin_f32(yaw);
    let ro = [-1.35 * syw, 0.14_f32, -1.35 * cy];
    let light = vec3_norm([0.45, 0.72, -0.52]);
    let albedo = match u.phase_id {
        0 => [0.28_f32, 0.74, 0.86],
        1 => [0.84_f32, 0.70, 0.34],
        _ => [0.54_f32, 0.82, 0.58],
    };
    let aspect = width as f32 / height as f32;

    for y in 0..height {
        let sy = (0.5 - (y as f32 + 0.5) / height as f32) * 2.0;
        for x in 0..width {
            let sx = ((x as f32 + 0.5) / width as f32 - 0.5) * 2.0 * aspect;
            let base_rd = vec3_norm([sx, sy, 1.75]);
            let rd = vec3_norm([
                base_rd[0] * cy - base_rd[2] * syw,
                base_rd[1],
                base_rd[0] * syw + base_rd[2] * cy,
            ]);
            let mut t = 0.0_f32;
            let mut hit = false;
            for _ in 0..36 {
                let p = [ro[0] + rd[0] * t, ro[1] + rd[1] * t, ro[2] + rd[2] * t];
                let d = periodic_sdf(p, &u);
                if d < 0.003 {
                    hit = true;
                    break;
                }
                t += (d * 0.85).max(0.004);
                if t > 4.5 {
                    break;
                }
            }
            let mut color = [12.0_f32 / 255.0, 16.0 / 255.0, 28.0 / 255.0];
            if hit {
                let p = [ro[0] + rd[0] * t, ro[1] + rd[1] * t, ro[2] + rd[2] * t];
                let n = estimate_normal(p, &u);
                let diff = (n[0] * light[0] + n[1] * light[1] + n[2] * light[2]).max(0.0);
                let fog = numinous_core::fmath::exp_f32(-0.18 * t);
                let shade = 0.28 + 0.72 * diff;
                for i in 0..3 {
                    let lit = albedo[i] * shade;
                    color[i] = color[i] + (lit - color[i]) * fog;
                }
            }
            let r = (color[0].clamp(0.0, 1.0) * 255.0).round() as u8;
            let g = (color[1].clamp(0.0, 1.0) * 255.0).round() as u8;
            let b = (color[2].clamp(0.0, 1.0) * 255.0).round() as u8;
            out.extend_from_slice(&[r, g, b, 255]);
        }
    }
    Ok(out)
}

/// Persistent GPU compute renderer for periodic `T^3` minimal-surface SDFs.
pub struct TorusSdfRenderer {
    context: GpuContext,
    pipeline: wgpu::ComputePipeline,
    buffers: Option<(u32, u32, wgpu::Buffer, wgpu::Buffer)>,
}

impl TorusSdfRenderer {
    /// Acquire an adaptive [`GpuContext`] and compile the `sdf.wgsl` pipeline.
    ///
    /// # Errors
    /// Returns an error string if no compatible graphics adapter is available.
    pub fn new() -> Result<Self, String> {
        Ok(Self::from_context(GpuContext::new()?))
    }

    /// Build the pipeline on an existing [`GpuContext`].
    #[must_use]
    pub fn from_context(context: GpuContext) -> Self {
        let module = context
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("torus-sdf"),
                source: wgpu::ShaderSource::Wgsl(SDF_WGSL.into()),
            });
        let pipeline = context
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("torus-sdf"),
                layout: None,
                module: &module,
                entry_point: Some("main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                cache: None,
            });
        Self {
            context,
            pipeline,
            buffers: None,
        }
    }

    /// Render one periodic `T^3` SDF frame into RGBA bytes (`width * height * 4`).
    ///
    /// # Errors
    /// Returns [`RenderError`] if dimensions/parameters are invalid or GPU dispatch fails.
    pub fn render_torus_sdf(
        &mut self,
        volume: f64,
        time: f64,
        width: u32,
        height: u32,
    ) -> Result<Vec<u8>, RenderError> {
        let uniforms = torus_sdf_uniforms(volume, time, width, height)?;
        let device = self.context.device.clone();
        let layout = FrameLayout::validate(width, height, &device.limits())?;
        capture_device_errors(&device, || {
            ensure_frame_buffers(
                &device,
                &mut self.buffers,
                width,
                height,
                layout,
                "torus-sdf-output",
                "torus-sdf-readback",
            )?;
            let Some((_, _, storage_buf, read_buf)) = &self.buffers else {
                return Err(RenderError::HostAllocation);
            };
            let uniform_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("torus-sdf-uniforms"),
                contents: bytemuck::bytes_of(&uniforms),
                usage: wgpu::BufferUsages::UNIFORM,
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("torus-sdf-bind"),
                layout: &self.pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform_buf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: storage_buf.as_entire_binding(),
                    },
                ],
            });
            submit_compute_readback(
                &device,
                &self.context.queue,
                &self.pipeline,
                &bind_group,
                storage_buf,
                read_buf,
                layout,
                "torus-sdf",
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use numinous_core::photosensitivity::{
        MAX_FLASHES_PER_SECOND, frame_luminance, frame_red_state, peak_flashes_per_second,
        peak_red_flashes_per_second,
    };
    use numinous_core::rooms::torus_isoperimetric::{
        BALL_TO_TUBE_VOLUME, TUBE_TO_SLAB_VOLUME, TorusPhase, minimal_phase,
    };

    #[test]
    fn uniforms_match_core_phase_transitions_and_reject_invalid_inputs() {
        for v in [
            0.05,
            BALL_TO_TUBE_VOLUME - 1e-4,
            BALL_TO_TUBE_VOLUME,
            0.22,
            TUBE_TO_SLAB_VOLUME,
            0.45,
        ] {
            let (expected_phase, _) = minimal_phase(v);
            let expected_id = match expected_phase {
                TorusPhase::Ball => 0,
                TorusPhase::Tube => 1,
                TorusPhase::Slab => 2,
            };
            let u = torus_sdf_uniforms(v, 0.25, 64, 48).expect("valid torus params");
            assert_eq!(u.phase_id, expected_id, "phase mismatch at volume {v}");
        }
        assert!(matches!(
            torus_sdf_uniforms(0.0, 0.0, 64, 48),
            Err(RenderError::DeviceLimit(_))
        ));
        assert!(matches!(
            torus_sdf_uniforms(f64::NAN, 0.0, 64, 48),
            Err(RenderError::DeviceLimit(_))
        ));
        assert!(matches!(
            torus_sdf_uniforms(0.2, 0.0, 0, 48),
            Err(RenderError::InvalidDimensions { .. })
        ));
    }

    #[test]
    fn wgsl_and_cpu_reference_frames_cover_all_three_phases_within_8x_flash_budget() {
        assert!(SDF_WGSL.contains("@workgroup_size(8, 8)"));
        assert!(SDF_WGSL.contains("fn periodic_sdf("));

        for (v, expected_phase) in [(0.08, 0u32), (0.24, 1u32), (0.42, 2u32)] {
            assert_eq!(
                torus_sdf_uniforms(v, 0.0, 48, 36).unwrap().phase_id,
                expected_phase
            );
            let mut lums = Vec::new();
            let mut reds = Vec::new();
            // 8x tour: ROOM_CYCLES_PER_SECOND * MAX_TIME_SCALE (2.4 cycles/s) at APP_FRAMES_PER_SECOND (60 FPS).
            for step in 0..60 {
                let t = (step as f64 / numinous_core::APP_FRAMES_PER_SECOND)
                    * numinous_core::ROOM_CYCLES_PER_SECOND
                    * numinous_core::MAX_TIME_SCALE;
                let frame = cpu_reference_frame(v, t, 48, 36).expect("cpu sdf frame");
                assert_eq!(frame.len(), 48 * 36 * 4);
                lums.push(frame_luminance(&frame));
                reds.push(frame_red_state(&frame));
            }
            let lum_peak = peak_flashes_per_second(&lums, 60.0);
            let min_lum = lums.iter().copied().fold(f64::INFINITY, f64::min);
            let max_lum = lums.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            assert!(
                lum_peak <= MAX_FLASHES_PER_SECOND,
                "volume {v} general flash rate {lum_peak}/s exceeded budget (range {min_lum:.4}..{max_lum:.4})"
            );
            let red_peak = peak_red_flashes_per_second(&reds, 60.0);
            assert!(
                red_peak <= MAX_FLASHES_PER_SECOND,
                "volume {v} red flash rate {red_peak}/s exceeded budget"
            );
        }

        // Verify optional live GPU pipeline parity if an adapter exists on this host.
        if let Ok(mut renderer) = TorusSdfRenderer::new() {
            for v in [0.08, 0.24, 0.42] {
                let gpu = renderer
                    .render_torus_sdf(v, 0.15, 64, 48)
                    .expect("gpu sdf frame");
                let cpu = cpu_reference_frame(v, 0.15, 64, 48).expect("cpu reference");
                assert_eq!(gpu.len(), cpu.len());
                let max_channel_diff = gpu
                    .iter()
                    .zip(&cpu)
                    .map(|(&a, &b)| a.abs_diff(b))
                    .max()
                    .unwrap_or(0);
                assert!(
                    max_channel_diff <= 2,
                    "GPU/CPU SDF drift at volume {v}: {max_channel_diff}"
                );
            }
        }
    }
}

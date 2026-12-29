//! Offline emissive-art ablation measurement runner (#570).
//!
//! Evaluates frozen representative rooms (`times-tables`, `mandelbrot`, `lorenz`)
//! across ordered visual layers on both the deterministic CPU software halo and
//! the feature-gated GPU `SensoryPostRenderer` (at 1080p and 1440p), emitting a
//! structured JSON receipt to stdout.

use numinous_gpu::ablation::{
    EmissiveTreatment, REPRESENTATIVE_ROOMS, SoftwarePostProcessor, evaluate_ablation_suite,
    render_room_rgba,
};
use numinous_gpu::{PostConfig, SensoryPostRenderer};
use serde::Serialize;
use std::time::Instant;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AblationReceipt {
    schema: &'static str,
    schema_version: u32,
    adapter: Option<String>,
    backend: Option<String>,
    device_type: Option<String>,
    gpu_post_default_enabled: bool,
    flash_loop_resolution: [usize; 2],
    treatments: Vec<SerializedTreatment>,
    high_res_timings: Vec<HighResTiming>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SerializedTreatment {
    room_id: &'static str,
    clock_t: f64,
    treatment: &'static str,
    stage_dark_floor: f64,
    secondary_luminance: f64,
    peak_luminance: f64,
    crossing_contrast_ratio: f64,
    secondary_retention_ratio: f64,
    monochrome_order_preserved: bool,
    all_eras_valid: bool,
    whole_general_flash_rate: f64,
    whole_red_flash_rate: f64,
    regional_general_flash_rate: f64,
    regional_red_flash_rate: f64,
    within_flash_budget: bool,
    cpu_p50_ms: f64,
    cpu_p95_ms: f64,
    buffer_bytes: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HighResTiming {
    room_id: &'static str,
    width: u32,
    height: u32,
    treatment: &'static str,
    cpu_p50_ms: f64,
    cpu_p95_ms: f64,
    gpu_wall_p50_ms: Option<f64>,
    gpu_wall_p95_ms: Option<f64>,
    gpu_device_p50_ms: Option<f64>,
    cpu_buffer_bytes: usize,
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

fn percentile(mut values: Vec<f64>, fraction: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    if values.is_empty() {
        return 0.0;
    }
    let idx = ((values.len() - 1) as f64 * fraction).round() as usize;
    round3(values[idx.min(values.len() - 1)])
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let suite = evaluate_ablation_suite(240, 140, 65)?;
    let treatments: Vec<SerializedTreatment> = suite
        .into_iter()
        .map(|r| SerializedTreatment {
            within_flash_budget: r.within_flash_budget(),
            room_id: r.room_id,
            clock_t: r.clock_t,
            treatment: r.treatment,
            stage_dark_floor: round3(r.stage_dark_floor),
            secondary_luminance: round3(r.secondary_luminance),
            peak_luminance: round3(r.peak_luminance),
            crossing_contrast_ratio: round3(r.crossing_contrast_ratio),
            secondary_retention_ratio: round3(r.secondary_retention_ratio),
            monochrome_order_preserved: r.monochrome_order_preserved,
            all_eras_valid: r.all_eras_valid,
            whole_general_flash_rate: round3(r.whole_general_flash_rate),
            whole_red_flash_rate: round3(r.whole_red_flash_rate),
            regional_general_flash_rate: round3(r.regional_general_flash_rate),
            regional_red_flash_rate: round3(r.regional_red_flash_rate),
            cpu_p50_ms: round3(r.cpu_p50_ms),
            cpu_p95_ms: round3(r.cpu_p95_ms),
            buffer_bytes: r.buffer_bytes,
        })
        .collect();

    let mut gpu = SensoryPostRenderer::new().ok();
    let adapter = gpu.as_ref().map(|g| g.adapter_name().to_string());
    let backend = gpu.as_ref().map(|g| g.backend().to_string());
    let device_type = gpu
        .as_ref()
        .map(|g| g.adapter_info().device_type().to_string());

    let mut cpu_proc = SoftwarePostProcessor::new();
    let mut high_res_timings = Vec::new();
    let gpu_brackets = [
        (EmissiveTreatment::ToneMapOnly, PostConfig::tone_map_only()),
        (EmissiveTreatment::CurrentPost, PostConfig::baseline()),
        (
            EmissiveTreatment::SelectiveEmissive,
            PostConfig::selective_emissive(),
        ),
        (EmissiveTreatment::TightHalo, PostConfig::tight_halo()),
    ];

    let (room_id, clock_t) = REPRESENTATIVE_ROOMS[0];
    for (width, height) in [(1920u32, 1080u32), (2560u32, 1440u32)] {
        let source = render_room_rgba(room_id, width as usize, height as usize, clock_t)
            .ok_or("failed to render frozen high-res room")?;
        for (treatment, gpu_cfg) in gpu_brackets {
            let cpu_cfg = treatment.config(room_id).expect("non-baseline config");
            let _ = cpu_proc.process_rgba(width, height, &source, cpu_cfg)?;
            let mut cpu_samples = Vec::with_capacity(5);
            for _ in 0..5 {
                let t0 = Instant::now();
                let _ = cpu_proc.process_rgba(width, height, &source, cpu_cfg)?;
                cpu_samples.push(t0.elapsed().as_secs_f64() * 1_000.0);
            }
            let (gpu_wall_p50_ms, gpu_wall_p95_ms, gpu_device_p50_ms) =
                if let Some(renderer) = gpu.as_mut() {
                    let _ = renderer.process_rgba_with_config(width, height, &source, gpu_cfg)?;
                    let mut wall = Vec::with_capacity(5);
                    let mut dev = Vec::with_capacity(5);
                    for _ in 0..5 {
                        let t0 = Instant::now();
                        let frame =
                            renderer.process_rgba_with_config(width, height, &source, gpu_cfg)?;
                        wall.push(t0.elapsed().as_secs_f64() * 1_000.0);
                        if let Some(ms) = frame.gpu_time_ms {
                            dev.push(ms);
                        }
                    }
                    (
                        Some(percentile(wall.clone(), 0.50)),
                        Some(percentile(wall, 0.95)),
                        (!dev.is_empty()).then(|| percentile(dev, 0.50)),
                    )
                } else {
                    (None, None, None)
                };
            high_res_timings.push(HighResTiming {
                room_id,
                width,
                height,
                treatment: treatment.name(),
                cpu_p50_ms: percentile(cpu_samples.clone(), 0.50),
                cpu_p95_ms: percentile(cpu_samples, 0.95),
                gpu_wall_p50_ms,
                gpu_wall_p95_ms,
                gpu_device_p50_ms,
                cpu_buffer_bytes: cpu_proc.buffer_bytes(),
            });
        }
    }

    let receipt = AblationReceipt {
        schema: "numinous.emissive-ablation",
        schema_version: 1,
        adapter,
        backend,
        device_type,
        gpu_post_default_enabled: false,
        flash_loop_resolution: [240, 140],
        treatments,
        high_res_timings,
    };
    println!("{}", serde_json::to_string_pretty(&receipt)?);
    Ok(())
}

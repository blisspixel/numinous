//! Offline emissive-art ablation harness (#570).
//!
//! Provides deterministic, zero-new-dependency CPU reference treatments,
//! bounded frame-time phosphor persistence for moving traces, and objective
//! contrast, monochrome-ordering, and WCAG 2.3.1 photosensitivity checks on
//! frozen representative rooms (`times-tables`, `mandelbrot`, `lorenz`).
//!
//! This module does not alter default rendering, approved goldens, room
//! mathematics, or the disabled-by-default `gpu-post` feature gate.

use numinous_core::fmath::{exp_f32, powf_f32};
use numinous_core::photosensitivity::{
    MAX_FLASHES_PER_SECOND, frame_luminance, frame_red_state, peak_flashes_per_second,
    peak_red_flashes_per_second, regional::RegionalFlashCapture, relative_luminance,
};
use numinous_core::{APP_FRAMES_PER_SECOND, Era, ROOM_CYCLES_PER_SECOND, Raster, room_by_id};
use std::time::Instant;

const TONE_MAP_MAX: f32 = 4.0;
const TONE_MAP_STEPS: usize = 4096;

/// Frozen representative room and clock states for the #570 ablation matrix.
pub const REPRESENTATIVE_ROOMS: [(&str, f64); 3] = [
    ("times-tables", 0.25),
    ("mandelbrot", 0.10),
    ("lorenz", 0.35),
];

/// Restrained per-wing color grade applied last in controlled ablations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WingGrade {
    /// No color grade (identity).
    None,
    /// Subtle cool cyan tint within +/- 4% per channel.
    CoolGeometry,
    /// Subtle warm amber tint within +/- 4% per channel.
    WarmDynamics,
}

impl WingGrade {
    /// Channel multipliers `(r, g, b)` applied after tone mapping.
    #[must_use]
    pub const fn multipliers(self) -> [f32; 3] {
        match self {
            Self::None => [1.0, 1.0, 1.0],
            Self::CoolGeometry => [0.97, 1.01, 1.03],
            Self::WarmDynamics => [1.03, 1.01, 0.96],
        }
    }

    /// Stable machine-readable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::CoolGeometry => "cool-geometry",
            Self::WarmDynamics => "warm-dynamics",
        }
    }
}

/// Ordered one-variable visual treatments compared in the #570 ablation study.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmissiveTreatment {
    /// Unmodified deterministic CPU `Raster` output.
    CpuBaseline,
    /// Linearize and exponential tone map with bloom disabled (`bloom_strength = 0.0`).
    ToneMapOnly,
    /// Software mirror of current `post.wgsl` (`threshold=0.72, bloom=0.78, exposure=1.08`).
    CurrentPost,
    /// Selective emissive mask and tighter halo preserving secondary marks and dark stage.
    SelectiveEmissive,
    /// Narrower extent bracket (`blur_radius_scale = 0.50`) on selective emissive marks.
    TightHalo,
    /// `SelectiveEmissive` plus a subtle per-wing color grade compared against ungraded output.
    WingGraded,
}

impl EmissiveTreatment {
    /// Every ablation treatment in ordered progression.
    pub const ALL: [Self; 6] = [
        Self::CpuBaseline,
        Self::ToneMapOnly,
        Self::CurrentPost,
        Self::SelectiveEmissive,
        Self::TightHalo,
        Self::WingGraded,
    ];

    /// Stable machine-readable identifier.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CpuBaseline => "cpu-baseline",
            Self::ToneMapOnly => "tone-map-only",
            Self::CurrentPost => "current-post",
            Self::SelectiveEmissive => "selective-emissive",
            Self::TightHalo => "tight-halo",
            Self::WingGraded => "wing-graded",
        }
    }

    /// Parameter configuration for this treatment (`None` for unmodified `CpuBaseline`).
    #[must_use]
    pub const fn config(self, room_id: &str) -> Option<SoftwarePostConfig> {
        match self {
            Self::CpuBaseline => None,
            Self::ToneMapOnly => Some(SoftwarePostConfig {
                threshold: 0.72,
                bloom_strength: 0.0,
                exposure: 1.08,
                blur_radius_scale: 1.0,
                selective_floor: 0.0,
                wing_grade: WingGrade::None,
            }),
            Self::CurrentPost => Some(SoftwarePostConfig {
                threshold: 0.72,
                bloom_strength: 0.78,
                exposure: 1.08,
                blur_radius_scale: 1.0,
                selective_floor: 0.0,
                wing_grade: WingGrade::None,
            }),
            Self::SelectiveEmissive => Some(SoftwarePostConfig {
                threshold: 0.82,
                bloom_strength: 0.52,
                exposure: 1.05,
                blur_radius_scale: 0.65,
                selective_floor: 0.35,
                wing_grade: WingGrade::None,
            }),
            Self::TightHalo => Some(SoftwarePostConfig {
                threshold: 0.86,
                bloom_strength: 0.42,
                exposure: 1.04,
                blur_radius_scale: 0.50,
                selective_floor: 0.40,
                wing_grade: WingGrade::None,
            }),
            Self::WingGraded => {
                let grade = if matches!(room_id.as_bytes().first(), Some(&b'l')) {
                    WingGrade::WarmDynamics
                } else {
                    WingGrade::CoolGeometry
                };
                Some(SoftwarePostConfig {
                    threshold: 0.82,
                    bloom_strength: 0.52,
                    exposure: 1.05,
                    blur_radius_scale: 0.65,
                    selective_floor: 0.35,
                    wing_grade: grade,
                })
            }
        }
    }
}

/// Parameters controlling [`SoftwarePostProcessor`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoftwarePostConfig {
    /// Linear luminance threshold above which bright pixels enter the halo pass.
    pub threshold: f32,
    /// Additive bloom multiplier (`0.0` disables bloom).
    pub bloom_strength: f32,
    /// Linear exposure gain before exponential tone mapping.
    pub exposure: f32,
    /// Multiplier on separable blur tap radius (`1.0` = baseline extent).
    pub blur_radius_scale: f32,
    /// Optional selective emissive floor (`0.0` disables selective masking).
    pub selective_floor: f32,
    /// Optional subtle wing grade applied last.
    pub wing_grade: WingGrade,
}

#[derive(Clone, Copy)]
struct SamplePair {
    low: usize,
    high: usize,
    fraction: f32,
}

/// Deterministic single-threaded CPU reference for half-resolution bright-pass
/// halo, separable blur, exponential tone mapping, and optional wing grade.
pub struct SoftwarePostProcessor {
    width: u32,
    height: u32,
    half_width: usize,
    half_height: usize,
    linear: Vec<[f32; 3]>,
    bright: Vec<[f32; 3]>,
    horizontal: Vec<[f32; 3]>,
    bloom: Vec<[f32; 3]>,
    output: Vec<u8>,
    decode: [f32; 256],
    tone_map: Vec<u8>,
    x_samples: Vec<SamplePair>,
    y_samples: Vec<SamplePair>,
}

impl Default for SoftwarePostProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl SoftwarePostProcessor {
    /// Construct a reusable software post-processor with precomputed sRGB and
    /// exponential tone-map lookup tables using `numinous_core::fmath`.
    #[must_use]
    pub fn new() -> Self {
        let decode = std::array::from_fn(|index| srgb_to_linear(index as f32 / 255.0));
        let tone_map = (0..=TONE_MAP_STEPS)
            .map(|index| {
                let hdr = index as f32 * TONE_MAP_MAX / TONE_MAP_STEPS as f32;
                let mapped = 1.0 - exp_f32(-hdr);
                (linear_to_srgb(mapped) * 255.0).round() as u8
            })
            .collect();
        Self {
            width: 0,
            height: 0,
            half_width: 0,
            half_height: 0,
            linear: Vec::new(),
            bright: Vec::new(),
            horizontal: Vec::new(),
            bloom: Vec::new(),
            output: Vec::new(),
            decode,
            tone_map,
            x_samples: Vec::new(),
            y_samples: Vec::new(),
        }
    }

    /// Approximate heap bytes held by reusable intermediate buffers at the active size.
    #[must_use]
    pub fn buffer_bytes(&self) -> usize {
        let rgb_bytes = std::mem::size_of::<[f32; 3]>();
        (self.linear.capacity()
            + self.bright.capacity()
            + self.horizontal.capacity()
            + self.bloom.capacity())
            * rgb_bytes
            + self.output.capacity()
            + self.tone_map.capacity()
    }

    /// Process one tightly packed sRGB RGBA frame under `config`.
    ///
    /// # Errors
    /// Returns an error if dimensions are zero, overflow, or do not match `rgba.len()`.
    pub fn process_rgba(
        &mut self,
        width: u32,
        height: u32,
        rgba: &[u8],
        config: SoftwarePostConfig,
    ) -> Result<&[u8], String> {
        let pixel_count = width
            .checked_mul(height)
            .and_then(|pixels| usize::try_from(pixels).ok())
            .ok_or_else(|| "software post dimensions overflow".to_string())?;
        let expected = pixel_count
            .checked_mul(4)
            .ok_or_else(|| "software post byte length overflows".to_string())?;
        if width == 0 || height == 0 || rgba.len() != expected {
            return Err(format!(
                "software post requires nonempty {width}x{height} RGBA ({expected} bytes, got {})",
                rgba.len()
            ));
        }
        self.resize(width, height, pixel_count);
        let linear_gain = 1.25 * config.exposure;
        for (dst, src) in self.linear.iter_mut().zip(rgba.as_chunks::<4>().0) {
            *dst = [
                self.decode[src[0] as usize] * linear_gain,
                self.decode[src[1] as usize] * linear_gain,
                self.decode[src[2] as usize] * linear_gain,
            ];
        }

        if config.bloom_strength > 0.0 {
            self.extract_bright_pass(config);
            blur_separable(
                &self.bright,
                &mut self.horizontal,
                self.half_width,
                self.half_height,
                true,
                config.blur_radius_scale,
            );
            blur_separable(
                &self.horizontal,
                &mut self.bloom,
                self.half_width,
                self.half_height,
                false,
                config.blur_radius_scale,
            );
        } else {
            self.bloom.fill([0.0; 3]);
        }

        self.composite(config);
        Ok(&self.output)
    }

    fn resize(&mut self, width: u32, height: u32, pixel_count: usize) {
        if self.width == width && self.height == height {
            return;
        }
        self.width = width;
        self.height = height;
        self.half_width = width.div_ceil(2) as usize;
        self.half_height = height.div_ceil(2) as usize;
        let half_pixels = self.half_width * self.half_height;
        self.linear.resize(pixel_count, [0.0; 3]);
        self.bright.resize(half_pixels, [0.0; 3]);
        self.horizontal.resize(half_pixels, [0.0; 3]);
        self.bloom.resize(half_pixels, [0.0; 3]);
        self.output.resize(pixel_count * 4, 0);
        self.x_samples = sample_pairs(width as usize, self.half_width);
        self.y_samples = sample_pairs(height as usize, self.half_height);
    }

    fn extract_bright_pass(&mut self, config: SoftwarePostConfig) {
        let width = self.width as usize;
        let height = self.height as usize;
        let span = (config.threshold - config.selective_floor).max(0.0001);
        for half_y in 0..self.half_height {
            for half_x in 0..self.half_width {
                let mut color = [0.0f32; 3];
                let mut count = 0.0f32;
                for y in half_y * 2..(half_y * 2 + 2).min(height) {
                    for x in half_x * 2..(half_x * 2 + 2).min(width) {
                        let pixel = self.linear[y * width + x];
                        color[0] += pixel[0];
                        color[1] += pixel[1];
                        color[2] += pixel[2];
                        count += 1.0;
                    }
                }
                for channel in &mut color {
                    *channel /= count;
                }
                let luminance = color[0] * 0.2126 + color[1] * 0.7152 + color[2] * 0.0722;
                let mask = if config.selective_floor > 0.0 {
                    ((luminance - config.selective_floor) / span).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let contribution = (luminance - config.threshold).max(0.0) / luminance.max(0.0001);
                let scale = contribution * mask;
                self.bright[half_y * self.half_width + half_x] =
                    [color[0] * scale, color[1] * scale, color[2] * scale];
            }
        }
    }

    fn composite(&mut self, config: SoftwarePostConfig) {
        let width = self.width as usize;
        let half_width = self.half_width;
        let grade = config.wing_grade.multipliers();
        for (y, y_sample) in self.y_samples.iter().copied().enumerate() {
            for (x, x_sample) in self.x_samples.iter().copied().enumerate() {
                let glow = if config.bloom_strength > 0.0 {
                    let top = lerp_color(
                        self.bloom[y_sample.low * half_width + x_sample.low],
                        self.bloom[y_sample.low * half_width + x_sample.high],
                        x_sample.fraction,
                    );
                    let bottom = lerp_color(
                        self.bloom[y_sample.high * half_width + x_sample.low],
                        self.bloom[y_sample.high * half_width + x_sample.high],
                        x_sample.fraction,
                    );
                    lerp_color(top, bottom, y_sample.fraction)
                } else {
                    [0.0; 3]
                };
                let source = self.linear[y * width + x];
                let offset = (y * width + x) * 4;
                for channel in 0..3 {
                    let hdr = (source[channel] + glow[channel] * config.bloom_strength)
                        * config.exposure
                        * grade[channel];
                    let index = ((hdr.clamp(0.0, TONE_MAP_MAX) / TONE_MAP_MAX)
                        * TONE_MAP_STEPS as f32)
                        .round() as usize;
                    self.output[offset + channel] = self.tone_map[index];
                }
                self.output[offset + 3] = 255;
            }
        }
    }
}

/// Reason a bounded phosphor persistence buffer must immediately clear to zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersistenceResetReason {
    /// Active room changed.
    RoomChange,
    /// Room parameter or dial jumped discontinuously.
    ParameterJump,
    /// Simulation playback paused.
    Paused,
    /// Reduced-motion still mode requested.
    ReducedMotionStill,
}

/// Bounded frame-time-controlled phosphor persistence for moving traces only.
///
/// Decays strictly as `exp(-dt / tau)` with an explicit ceiling preventing
/// whiteout and immediate zero-carryover [`BoundedPersistence::reset`] on room
/// changes, parameter jumps, pause, and reduced-motion still frames. This
/// buffer operates strictly on rendered display RGBA pixels and never feeds
/// back into computed room mathematics.
pub struct BoundedPersistence {
    width: u32,
    height: u32,
    tau_seconds: f32,
    trail_mix: f32,
    trail_ceiling: f32,
    history: Vec<f32>,
    output: Vec<u8>,
    last_reset: Option<PersistenceResetReason>,
}

impl BoundedPersistence {
    /// Create a bounded persistence buffer with decay time constant `tau_seconds`.
    #[must_use]
    pub fn new(tau_seconds: f32, trail_mix: f32) -> Self {
        Self {
            width: 0,
            height: 0,
            tau_seconds: tau_seconds.clamp(0.02, 2.0),
            trail_mix: trail_mix.clamp(0.0, 0.85),
            trail_ceiling: 235.0,
            history: Vec::new(),
            output: Vec::new(),
            last_reset: None,
        }
    }

    /// Immediately clear all retained trail energy.
    pub fn reset(&mut self, reason: PersistenceResetReason) {
        self.history.fill(0.0);
        self.last_reset = Some(reason);
    }

    /// The most recent reset reason recorded, if any.
    #[must_use]
    pub const fn last_reset(&self) -> Option<PersistenceResetReason> {
        self.last_reset
    }

    /// Total retained trail energy across all channels (zero immediately after [`Self::reset`]).
    #[must_use]
    pub fn retained_energy(&self) -> f64 {
        self.history.iter().map(|&v| f64::from(v)).sum()
    }

    /// Step the persistence display buffer forward by `dt_seconds` for one RGBA frame.
    ///
    /// When `reduced_motion_or_paused` is true, retained history resets immediately
    /// and the frame passes through unmodified.
    ///
    /// # Errors
    /// Returns an error when `rgba.len()` does not match `width * height * 4`.
    pub fn step_rgba(
        &mut self,
        width: u32,
        height: u32,
        rgba: &[u8],
        dt_seconds: f32,
        reduced_motion_or_paused: bool,
    ) -> Result<&[u8], String> {
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|p| p.checked_mul(4))
            .ok_or_else(|| "persistence dimensions overflow".to_string())?;
        if width == 0 || height == 0 || rgba.len() != expected {
            return Err("persistence input size mismatch".to_string());
        }
        if self.width != width || self.height != height {
            self.width = width;
            self.height = height;
            self.history.clear();
            self.history.resize(expected, 0.0);
            self.output.resize(expected, 0);
        }
        if reduced_motion_or_paused {
            self.reset(PersistenceResetReason::ReducedMotionStill);
            self.output.copy_from_slice(rgba);
            return Ok(&self.output);
        }

        let clamped_dt = dt_seconds.clamp(0.0, 0.25);
        let decay = exp_f32(-clamped_dt / self.tau_seconds).clamp(0.0, 0.92);
        let stage = numinous_core::palette::STAGE;
        for pixel_idx in 0..(width as usize * height as usize) {
            let base = pixel_idx * 4;
            for c in 0..3 {
                let stage_floor = f32::from(stage[c]);
                let current_above = (f32::from(rgba[base + c]) - stage_floor).max(0.0);
                let decayed = self.history[base + c] * decay;
                let next_hist = current_above.max(decayed);
                self.history[base + c] = next_hist;
                let displayed = (stage_floor + current_above.max(decayed * self.trail_mix))
                    .min(self.trail_ceiling.max(f32::from(rgba[base + c])));
                self.output[base + c] = displayed.round().clamp(0.0, 255.0) as u8;
            }
            self.output[base + 3] = 255;
        }
        Ok(&self.output)
    }
}

/// Measured contrast, monochrome-order, Era, flash, and timing metrics for one room/treatment.
#[derive(Debug, Clone)]
pub struct TreatmentReport {
    /// Frozen catalog room id.
    pub room_id: &'static str,
    /// Frozen clock value `t`.
    pub clock_t: f64,
    /// Ablation treatment name.
    pub treatment: &'static str,
    /// Mean relative luminance of near-black stage background pixels.
    pub stage_dark_floor: f64,
    /// Mean relative luminance of secondary mathematical marks (`0.08..0.45` source luminance).
    pub secondary_luminance: f64,
    /// 99th-percentile bright crossing / peak relative luminance.
    pub peak_luminance: f64,
    /// Ratio `(peak + 0.05) / (secondary + 0.05)` measuring crossing clarity over secondary marks.
    pub crossing_contrast_ratio: f64,
    /// Ratio of treated secondary luminance to unmodified CPU baseline secondary luminance.
    pub secondary_retention_ratio: f64,
    /// Whether `Era::Phosphor` monochrome output preserves strict `stage < secondary < peak` order.
    pub monochrome_order_preserved: bool,
    /// Whether all four visual Eras render non-blank with bounded dark stage.
    pub all_eras_valid: bool,
    /// Peak whole-frame general flash rate (flashes/sec) across a deterministic 16-frame loop.
    pub whole_general_flash_rate: f64,
    /// Peak whole-frame red flash rate (flashes/sec).
    pub whole_red_flash_rate: f64,
    /// Peak regional general flash rate (flashes/sec).
    pub regional_general_flash_rate: f64,
    /// Peak regional red flash rate (flashes/sec).
    pub regional_red_flash_rate: f64,
    /// Median CPU wall time per frame (ms).
    pub cpu_p50_ms: f64,
    /// 95th-percentile CPU wall time per frame (ms).
    pub cpu_p95_ms: f64,
    /// Reusable buffer footprint in bytes.
    pub buffer_bytes: usize,
}

impl TreatmentReport {
    /// Whether whole-frame and regional flash rates stay within WCAG `MAX_FLASHES_PER_SECOND`.
    #[must_use]
    pub fn within_flash_budget(&self) -> bool {
        self.whole_general_flash_rate <= MAX_FLASHES_PER_SECOND
            && self.whole_red_flash_rate <= MAX_FLASHES_PER_SECOND
            && self.regional_general_flash_rate <= MAX_FLASHES_PER_SECOND
            && self.regional_red_flash_rate <= MAX_FLASHES_PER_SECOND
    }
}

/// Render a room deterministically into tightly packed RGBA at `width x height`.
#[must_use]
pub fn render_room_rgba(room_id: &str, width: usize, height: usize, t: f64) -> Option<Vec<u8>> {
    let room = room_by_id(room_id)?;
    let mut raster = Raster::new(width, height);
    room.render(&mut raster, t);
    Some(raster.to_rgba())
}

/// Evaluate all six ordered treatments on one frozen room (`width x height`) including
/// contrast, secondary-mark retention, `Era::Phosphor` monochrome order, all four Eras,
/// and a deterministic 16-frame whole-frame + regional flash loop.
///
/// # Errors
/// Returns an error if `room_id` is unknown or software processing fails.
pub fn evaluate_room_ablation(
    room_id: &'static str,
    clock_t: f64,
    width: usize,
    height: usize,
    loop_frames: usize,
) -> Result<Vec<TreatmentReport>, String> {
    let base_rgba = render_room_rgba(room_id, width, height, clock_t)
        .ok_or_else(|| format!("unknown room id: {room_id}"))?;
    let masks = classify_source_pixels(&base_rgba);
    let baseline_metrics = measure_luminance_bands(&base_rgba, &masks);
    let baseline_secondary = baseline_metrics.secondary_lum.max(1e-6);

    let loop_count = loop_frames.max(8);
    let fps = APP_FRAMES_PER_SECOND;
    let cycle = (APP_FRAMES_PER_SECOND / ROOM_CYCLES_PER_SECOND) as usize;
    let base_loop: Vec<Vec<u8>> = (0..loop_count)
        .map(|i| {
            let t = (clock_t + (i as f64) / (cycle as f64)) % 1.0;
            render_room_rgba(room_id, width, height, t).expect("validated room id")
        })
        .collect();

    let mut processor = SoftwarePostProcessor::new();
    let mut reports = Vec::with_capacity(EmissiveTreatment::ALL.len());

    for treatment in EmissiveTreatment::ALL {
        let mut timings_ms = Vec::with_capacity(loop_count);
        let mut whole_lum = Vec::with_capacity(loop_count);
        let mut whole_red = Vec::with_capacity(loop_count);
        let mut regional = RegionalFlashCapture::new(width, height)
            .ok_or_else(|| "invalid regional flash capture dimensions".to_string())?;

        let mut treated_primary = Vec::new();
        for (idx, frame) in base_loop.iter().enumerate() {
            let started = Instant::now();
            let rendered: Vec<u8> = match treatment.config(room_id) {
                None => frame.clone(),
                Some(cfg) => processor
                    .process_rgba(width as u32, height as u32, frame, cfg)?
                    .to_vec(),
            };
            timings_ms.push(started.elapsed().as_secs_f64() * 1_000.0);
            whole_lum.push(frame_luminance(&rendered));
            whole_red.push(frame_red_state(&rendered));
            let _ = regional.push(&rendered);
            if idx == 0 {
                treated_primary = rendered;
            }
        }

        let bands = measure_luminance_bands(&treated_primary, &masks);
        let crossing_contrast_ratio = (bands.peak_lum + 0.05) / (bands.secondary_lum + 0.05);
        let secondary_retention_ratio = bands.secondary_lum / baseline_secondary;

        let mut phosphor_frame = treated_primary.clone();
        Era::Phosphor.apply(&mut phosphor_frame, width, height);
        let mono_bands = measure_luminance_bands(&phosphor_frame, &masks);
        let monochrome_order_preserved = mono_bands.stage_lum < mono_bands.secondary_lum
            && mono_bands.secondary_lum < mono_bands.peak_lum;

        let mut all_eras_valid = true;
        for era in Era::ALL {
            let mut era_frame = treated_primary.clone();
            era.apply(&mut era_frame, width, height);
            let era_bands = measure_luminance_bands(&era_frame, &masks);
            if era_bands.peak_lum <= era_bands.stage_lum || era_bands.stage_lum > 0.12 {
                all_eras_valid = false;
            }
        }

        let whole_general_flash_rate = peak_flashes_per_second(&whole_lum, fps);
        let whole_red_flash_rate = peak_red_flashes_per_second(&whole_red, fps);
        let (regional_general_flash_rate, regional_red_flash_rate) =
            if let Some(peaks) = regional.timeline_peaks(fps as usize) {
                (peaks.general.rate as f64, peaks.red.rate as f64)
            } else {
                let mut max_g = 0.0f64;
                let mut max_r = 0.0f64;
                for (_, w_lum, w_red) in regional.windows() {
                    max_g = max_g.max(peak_flashes_per_second(w_lum, fps));
                    max_r = max_r.max(peak_red_flashes_per_second(w_red, fps));
                }
                (max_g, max_r)
            };

        timings_ms.sort_by(f64::total_cmp);
        let cpu_p50_ms = percentile(&timings_ms, 0.50);
        let cpu_p95_ms = percentile(&timings_ms, 0.95);

        reports.push(TreatmentReport {
            room_id,
            clock_t,
            treatment: treatment.name(),
            stage_dark_floor: bands.stage_lum,
            secondary_luminance: bands.secondary_lum,
            peak_luminance: bands.peak_lum,
            crossing_contrast_ratio,
            secondary_retention_ratio,
            monochrome_order_preserved,
            all_eras_valid,
            whole_general_flash_rate,
            whole_red_flash_rate,
            regional_general_flash_rate,
            regional_red_flash_rate,
            cpu_p50_ms,
            cpu_p95_ms,
            buffer_bytes: if treatment == EmissiveTreatment::CpuBaseline {
                0
            } else {
                processor.buffer_bytes()
            },
        });
    }

    Ok(reports)
}

/// Evaluate the full frozen three-room matrix (`times-tables`, `mandelbrot`, `lorenz`).
///
/// # Errors
/// Returns an error if any room or treatment fails evaluation.
pub fn evaluate_ablation_suite(
    width: usize,
    height: usize,
    loop_frames: usize,
) -> Result<Vec<TreatmentReport>, String> {
    let mut all = Vec::with_capacity(REPRESENTATIVE_ROOMS.len() * EmissiveTreatment::ALL.len());
    for (room_id, clock_t) in REPRESENTATIVE_ROOMS {
        all.extend(evaluate_room_ablation(
            room_id,
            clock_t,
            width,
            height,
            loop_frames,
        )?);
    }
    Ok(all)
}

struct PixelBands {
    stage_indices: Vec<usize>,
    secondary_indices: Vec<usize>,
    peak_indices: Vec<usize>,
}

struct LuminanceBands {
    stage_lum: f64,
    secondary_lum: f64,
    peak_lum: f64,
}

fn classify_source_pixels(rgba: &[u8]) -> PixelBands {
    let pixel_count = rgba.len() / 4;
    let mut stage_indices = Vec::new();
    let mut lit: Vec<(usize, f64)> = Vec::new();
    for i in 0..pixel_count {
        let base = i * 4;
        let lum = relative_luminance(rgba[base], rgba[base + 1], rgba[base + 2]);
        if lum < 0.015 {
            stage_indices.push(i);
        } else {
            lit.push((i, lum));
        }
    }
    lit.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut secondary_indices = Vec::new();
    let mut peak_indices = Vec::new();
    if !lit.is_empty() {
        let sec_end = (lit.len() * 7 / 10).max(1);
        let peak_start = (lit.len() * 92 / 100).min(lit.len() - 1);
        for &(idx, _) in &lit[..sec_end] {
            secondary_indices.push(idx);
        }
        for &(idx, _) in &lit[peak_start..] {
            peak_indices.push(idx);
        }
    }
    PixelBands {
        stage_indices,
        secondary_indices,
        peak_indices,
    }
}

fn measure_luminance_bands(rgba: &[u8], bands: &PixelBands) -> LuminanceBands {
    let mean_of = |indices: &[usize]| -> f64 {
        if indices.is_empty() {
            return 0.0;
        }
        let sum: f64 = indices
            .iter()
            .map(|&idx| {
                let base = idx * 4;
                relative_luminance(rgba[base], rgba[base + 1], rgba[base + 2])
            })
            .sum();
        sum / indices.len() as f64
    };
    LuminanceBands {
        stage_lum: mean_of(&bands.stage_indices),
        secondary_lum: mean_of(&bands.secondary_indices),
        peak_lum: mean_of(&bands.peak_indices),
    }
}

fn blur_separable(
    source: &[[f32; 3]],
    destination: &mut [[f32; 3]],
    width: usize,
    height: usize,
    horizontal: bool,
    radius_scale: f32,
) {
    const BASE_OFFSETS: [f32; 5] = [-3.230_769, -1.384_615, 0.0, 1.384_615, 3.230_769];
    const WEIGHTS: [f32; 5] = [0.070_270, 0.316_216, 0.227_027, 0.316_216, 0.070_270];
    let offsets: [isize; 5] = BASE_OFFSETS.map(|o| (o * radius_scale).round() as isize);
    for y in 0..height {
        for x in 0..width {
            let mut acc = [0.0f32; 3];
            for (offset, weight) in offsets.into_iter().zip(WEIGHTS) {
                let sx = if horizontal {
                    x.saturating_add_signed(offset).min(width - 1)
                } else {
                    x
                };
                let sy = if horizontal {
                    y
                } else {
                    y.saturating_add_signed(offset).min(height - 1)
                };
                let sample = source[sy * width + sx];
                acc[0] += sample[0] * weight;
                acc[1] += sample[1] * weight;
                acc[2] += sample[2] * weight;
            }
            destination[y * width + x] = acc;
        }
    }
}

fn sample_pairs(full: usize, half: usize) -> Vec<SamplePair> {
    (0..full)
        .map(|index| {
            let position = ((index as f32 + 0.5) * half as f32 / full as f32 - 0.5)
                .clamp(0.0, (half - 1) as f32);
            let low = position.floor() as usize;
            let high = (low + 1).min(half - 1);
            SamplePair {
                low,
                high,
                fraction: position - low as f32,
            }
        })
        .collect()
}

fn lerp_color(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn srgb_to_linear(value: f32) -> f32 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        powf_f32((value + 0.055) / 1.055, 2.4)
    }
}

fn linear_to_srgb(value: f32) -> f32 {
    let clamped = value.clamp(0.0, 1.0);
    if clamped <= 0.003_130_8 {
        clamped * 12.92
    } else {
        1.055 * powf_f32(clamped, 1.0 / 2.4) - 0.055
    }
}

fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() - 1) as f64 * fraction).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::{
        BoundedPersistence, EmissiveTreatment, PersistenceResetReason, REPRESENTATIVE_ROOMS,
        SoftwarePostProcessor, evaluate_ablation_suite, render_room_rgba,
    };

    #[test]
    fn representative_three_room_ablation_preserves_order_eras_and_flash_budget() {
        let reports = evaluate_ablation_suite(160, 100, 16).expect("ablation suite");
        assert_eq!(
            reports.len(),
            REPRESENTATIVE_ROOMS.len() * EmissiveTreatment::ALL.len()
        );
        for report in &reports {
            assert!(
                report.stage_dark_floor < 0.05,
                "{}/{}: dark stage lifted to {:.4}",
                report.room_id,
                report.treatment,
                report.stage_dark_floor
            );
            assert!(
                report.monochrome_order_preserved,
                "{}/{}: Phosphor monochrome ordering failed",
                report.room_id, report.treatment
            );
            assert!(
                report.all_eras_valid,
                "{}/{}: one or more Eras failed dark-stage/signal check",
                report.room_id, report.treatment
            );
            assert!(
                report.within_flash_budget(),
                "{}/{}: exceeded flash budget (whole g={:.2} r={:.2}, regional g={:.2} r={:.2})",
                report.room_id,
                report.treatment,
                report.whole_general_flash_rate,
                report.whole_red_flash_rate,
                report.regional_general_flash_rate,
                report.regional_red_flash_rate,
            );
            assert!(
                report.secondary_retention_ratio >= 0.70,
                "{}/{}: secondary marks erased (retention={:.3})",
                report.room_id,
                report.treatment,
                report.secondary_retention_ratio
            );
            let min_contrast = if report.room_id == "times-tables" {
                1.25
            } else {
                1.05
            };
            assert!(
                report.crossing_contrast_ratio > min_contrast,
                "{}/{}: crossings lost contrast ({:.3} <= {:.2})",
                report.room_id,
                report.treatment,
                report.crossing_contrast_ratio,
                min_contrast
            );
        }
    }

    #[test]
    fn one_variable_treatments_differ_deterministically_from_tone_map_only() {
        let base = render_room_rgba("times-tables", 160, 100, 0.25).expect("times-tables");
        let mut proc_a = SoftwarePostProcessor::new();
        let mut proc_b = SoftwarePostProcessor::new();

        let tone_only = proc_a
            .process_rgba(
                160,
                100,
                &base,
                EmissiveTreatment::ToneMapOnly
                    .config("times-tables")
                    .unwrap(),
            )
            .unwrap()
            .to_vec();
        let current = proc_a
            .process_rgba(
                160,
                100,
                &base,
                EmissiveTreatment::CurrentPost
                    .config("times-tables")
                    .unwrap(),
            )
            .unwrap()
            .to_vec();
        let selective_1 = proc_a
            .process_rgba(
                160,
                100,
                &base,
                EmissiveTreatment::SelectiveEmissive
                    .config("times-tables")
                    .unwrap(),
            )
            .unwrap()
            .to_vec();
        let selective_2 = proc_b
            .process_rgba(
                160,
                100,
                &base,
                EmissiveTreatment::SelectiveEmissive
                    .config("times-tables")
                    .unwrap(),
            )
            .unwrap()
            .to_vec();

        assert_eq!(
            selective_1, selective_2,
            "software halo must be deterministic"
        );
        assert_ne!(
            tone_only, current,
            "bloom must measurably differ from tone-map-only"
        );
        assert_ne!(
            current, selective_1,
            "selective emissive mask must measurably differ from unmasked bloom"
        );
        assert!(proc_a.buffer_bytes() > 0);
    }

    #[test]
    fn bounded_persistence_decays_monotonically_and_resets_cleanly_on_moving_traces() {
        let frame_0 = render_room_rgba("lorenz", 120, 80, 0.10).expect("lorenz t0");
        let frame_1 = render_room_rgba("lorenz", 120, 80, 0.14).expect("lorenz t1");
        let blank_stage = {
            let mut f = vec![0u8; 120 * 80 * 4];
            for px in f.as_chunks_mut::<4>().0 {
                px[0] = numinous_core::palette::STAGE[0];
                px[1] = numinous_core::palette::STAGE[1];
                px[2] = numinous_core::palette::STAGE[2];
                px[3] = 255;
            }
            f
        };

        let mut persistence = BoundedPersistence::new(0.25, 0.65);
        let out_0 = persistence
            .step_rgba(120, 80, &frame_0, 1.0 / 60.0, false)
            .unwrap()
            .to_vec();
        let energy_after_f0 = persistence.retained_energy();
        assert!(energy_after_f0 > 0.0);

        let _ = persistence
            .step_rgba(120, 80, &frame_1, 1.0 / 60.0, false)
            .unwrap();
        let out_decay_1 = persistence
            .step_rgba(120, 80, &blank_stage, 0.10, false)
            .unwrap()
            .to_vec();
        let energy_decay_1 = persistence.retained_energy();
        let _ = persistence
            .step_rgba(120, 80, &blank_stage, 0.10, false)
            .unwrap();
        let energy_decay_2 = persistence.retained_energy();
        assert!(
            energy_decay_2 < energy_decay_1,
            "persistence energy must decay strictly with dt"
        );
        assert_ne!(
            out_decay_1, blank_stage,
            "moving trace leaves visible bounded tail before reset"
        );

        // Room jump, parameter jump, pause, and reduced-motion still clear all trail energy.
        for reason in [
            PersistenceResetReason::RoomChange,
            PersistenceResetReason::ParameterJump,
            PersistenceResetReason::Paused,
            PersistenceResetReason::ReducedMotionStill,
        ] {
            persistence.reset(reason);
            assert_eq!(persistence.last_reset(), Some(reason));
            assert_eq!(persistence.retained_energy(), 0.0);
        }

        // Reduced-motion / paused mode passes input through untouched with zero carryover.
        let _ = persistence
            .step_rgba(120, 80, &frame_0, 1.0 / 60.0, false)
            .unwrap();
        assert!(persistence.retained_energy() > 0.0);
        let still = persistence
            .step_rgba(120, 80, &frame_1, 1.0 / 60.0, true)
            .unwrap()
            .to_vec();
        assert_eq!(still, frame_1);
        assert_eq!(persistence.retained_energy(), 0.0);

        // Confirm moving trace math state itself was untouched (re-render matches original).
        let frame_0_again = render_room_rgba("lorenz", 120, 80, 0.10).expect("lorenz t0 again");
        assert_eq!(frame_0, frame_0_again);
        assert_eq!(out_0.len(), frame_0.len());
    }

    #[test]
    fn double_pendulum_trace_also_passes_selective_ablation() {
        let reports =
            super::evaluate_room_ablation("double-pendulum", 0.30, 160, 100, 16).expect("pendulum");
        for report in &reports {
            assert!(report.within_flash_budget());
            assert!(report.monochrome_order_preserved);
            assert!(report.all_eras_valid);
        }
    }
}

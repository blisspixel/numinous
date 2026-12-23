//! Modular two-node Studio signal patching between rooms.
//!
//! Composes existing room `numeric_readouts` streams into a bounded affine
//! scaler driving a target room phase `[0, 1)` deterministically while enforcing
//! the 60 FPS photosensitivity and regional flash budget across coupled frames.

use crate::canvas::Canvas;
use crate::motion::APP_FRAMES_PER_SECOND;
use crate::photosensitivity::{
    MAX_FLASHES_PER_SECOND, frame_luminance, peak_flashes_per_second, within_budget,
};
use crate::raster::Raster;
use crate::registry::room_by_id;
use crate::sha256::{digest as sha256_digest, hex as sha256_hex};

/// Schema identifier for Studio signal patch capsules.
pub const STUDIO_PATCH_SCHEMA: &str = "numinous.studio-patch";

/// Schema version for Studio signal patch capsules.
pub const STUDIO_PATCH_VERSION: u32 = 1;

/// Maximum number of frames evaluated in one bounded patch trajectory.
pub const MAX_PATCH_FRAMES: usize = 120;

/// Bounded affine two-node signal patch: `source_room` readout -> `gain * x + bias` -> `target_room` phase.
#[derive(Debug, Clone, PartialEq)]
pub struct StudioPatch {
    /// Catalog source room carrying at least one finite numeric readout.
    pub source_room: String,
    /// Catalog target room driven by the scaled phase.
    pub target_room: String,
    /// Bounded finite affine multiplier.
    pub gain: f64,
    /// Bounded finite affine offset.
    pub bias: f64,
    /// Frame count across one patch sweep (`1..=120`).
    pub frames: usize,
    /// Target render width in columns/pixels.
    pub width: usize,
    /// Target render height in rows/pixels.
    pub height: usize,
}

impl StudioPatch {
    /// Validate bounds and finite numeric patch parameters.
    pub fn validate(&self) -> Result<(), String> {
        if !self.gain.is_finite() || self.gain.abs() > 10_000.0 {
            return Err("patch gain must be finite and within +/-10000".to_string());
        }
        if !self.bias.is_finite() || self.bias.abs() > 10_000.0 {
            return Err("patch bias must be finite and within +/-10000".to_string());
        }
        if self.frames == 0 || self.frames > MAX_PATCH_FRAMES {
            return Err(format!("patch frames must be in 1..={MAX_PATCH_FRAMES}"));
        }
        if !(16..=160).contains(&self.width) || !(8..=64).contains(&self.height) {
            return Err("patch dimensions must be width 16..=160 and height 8..=64".to_string());
        }
        Ok(())
    }
}

/// Result of deterministically evaluating one [`StudioPatch`].
#[derive(Debug, Clone, PartialEq)]
pub struct StudioPatchResult {
    /// Schema identifier (`numinous.studio-patch`).
    pub schema: &'static str,
    /// Schema version (`1`).
    pub schema_version: u32,
    /// Source room identifier.
    pub source_room: String,
    /// Target room identifier.
    pub target_room: String,
    /// Affine gain applied to the source readout.
    pub gain: f64,
    /// Affine bias added after scaling.
    pub bias: f64,
    /// Sampled source readout value at each frame.
    pub source_readouts: Vec<f64>,
    /// Clamped target phase `[0.0, 0.999]` driven at each frame.
    pub target_phases: Vec<f64>,
    /// Peak general flashes per second measured at 60 FPS across the trajectory.
    pub peak_flashes_per_second: f64,
    /// Whether peak flashing stayed within WCAG `MAX_FLASHES_PER_SECOND` (`3.0`).
    pub within_flash_budget: bool,
    /// Final ASCII render of the target room at the terminal patched phase.
    pub final_ascii: String,
    /// Canonical lowercase hex SHA-256 capsule digest.
    pub digest: String,
}

/// Evaluate a two-node modular signal patch deterministically.
pub fn evaluate_patch(patch: &StudioPatch) -> Result<StudioPatchResult, String> {
    patch.validate()?;
    let source = room_by_id(&patch.source_room)
        .ok_or_else(|| format!("unknown source room '{}'", patch.source_room))?;
    let target = room_by_id(&patch.target_room)
        .ok_or_else(|| format!("unknown target room '{}'", patch.target_room))?;

    let mut source_readouts = Vec::with_capacity(patch.frames);
    let mut target_phases = Vec::with_capacity(patch.frames);
    let mut lum_series = Vec::with_capacity(patch.frames);
    let accent = target.meta().accent;

    for idx in 0..patch.frames {
        let src_t = (idx as f64 / patch.frames.max(1) as f64).clamp(0.0, 0.999);
        let readout = source
            .numeric_readouts(src_t)
            .and_then(|list| list.into_iter().next())
            .map(|r| r.value())
            .filter(|v| v.is_finite())
            .ok_or_else(|| {
                format!(
                    "source room '{}' produced no finite numeric readout at t={src_t:.3}",
                    patch.source_room
                )
            })?;
        let target_t = (patch.gain * readout + patch.bias).clamp(0.0, 0.999);
        source_readouts.push(readout);
        target_phases.push(target_t);

        let mut raster = Raster::with_accent(patch.width, patch.height, accent);
        target.render(&mut raster, target_t);
        lum_series.push(frame_luminance(&raster.to_rgba()));
    }

    let final_phase = *target_phases.last().unwrap_or(&0.0);
    let mut ascii = Canvas::new(patch.width, patch.height);
    target.render(&mut ascii, final_phase);
    let final_ascii = ascii.to_text();

    let peak = peak_flashes_per_second(&lum_series, APP_FRAMES_PER_SECOND);
    let ok = within_budget(&lum_series, APP_FRAMES_PER_SECOND) && peak <= MAX_FLASHES_PER_SECOND;

    let payload = format!(
        "{STUDIO_PATCH_SCHEMA}:{STUDIO_PATCH_VERSION}|{}|{}|{:.12e}|{:.12e}|{}|{}x{}|{final_phase:.12e}",
        patch.source_room,
        patch.target_room,
        patch.gain,
        patch.bias,
        patch.frames,
        patch.width,
        patch.height,
    );
    let digest = sha256_hex(&sha256_digest(payload.as_bytes()));

    Ok(StudioPatchResult {
        schema: STUDIO_PATCH_SCHEMA,
        schema_version: STUDIO_PATCH_VERSION,
        source_room: source.meta().id.to_string(),
        target_room: target.meta().id.to_string(),
        gain: patch.gain,
        bias: patch.bias,
        source_readouts,
        target_phases,
        peak_flashes_per_second: peak,
        within_flash_budget: ok,
        final_ascii,
        digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coupled_patch_replays_bit_for_bit_and_respects_flash_budget() {
        let patch = StudioPatch {
            source_room: "hot-spots-eigenmode".to_string(),
            target_room: "times-tables".to_string(),
            gain: 0.45,
            bias: 0.1,
            frames: 24,
            width: 48,
            height: 24,
        };
        let a = evaluate_patch(&patch).unwrap();
        let b = evaluate_patch(&patch).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.source_readouts.len(), 24);
        assert_eq!(a.target_phases.len(), 24);
        assert!(a.within_flash_budget);
    }

    #[test]
    fn patch_rejects_bad_rooms_and_unbounded_parameters() {
        assert!(
            evaluate_patch(&StudioPatch {
                source_room: "logistic-map".to_string(),
                target_room: "times-tables".to_string(),
                gain: 0.5,
                bias: 0.1,
                frames: 8,
                width: 48,
                height: 24,
            })
            .is_err()
        );
        assert!(
            evaluate_patch(&StudioPatch {
                source_room: "missing-room".to_string(),
                target_room: "times-tables".to_string(),
                gain: 1.0,
                bias: 0.0,
                frames: 8,
                width: 48,
                height: 24,
            })
            .is_err()
        );
        assert!(
            evaluate_patch(&StudioPatch {
                source_room: "logistic-map".to_string(),
                target_room: "times-tables".to_string(),
                gain: f64::NAN,
                bias: 0.0,
                frames: 8,
                width: 48,
                height: 24,
            })
            .is_err()
        );
    }
}

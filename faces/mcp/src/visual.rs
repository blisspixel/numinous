//! Opt-in PNG image attachments for visual MCP tools (`#542`).
//!
//! ASCII remains the default representation on every tool so text-only and
//! token-conscious clients never pay image bytes unless they pass `"image": true`.

use numinous_core::{Raster, counted};
use serde_json::{Value, json};

use super::audible::{attach, base64, base64_len};

/// Default PNG width in pixels when `image: true` is requested.
pub(super) const DEFAULT_IMAGE_WIDTH: usize = 480;

/// Default PNG height in pixels when `image: true` is requested.
pub(super) const DEFAULT_IMAGE_HEIGHT: usize = 360;

/// Maximum encoded base64 payload size accepted for an inline MCP image block.
pub(super) const MAX_WIRE_IMAGE_BYTES: usize = 1_500_000;

/// Whether the caller explicitly requested an inline PNG attachment.
pub(super) fn requested(arguments: &Value) -> Result<bool, String> {
    match arguments.get("image") {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(wanted)) => Ok(*wanted),
        Some(_) => Err("Argument 'image' must be true or false.".to_string()),
    }
}

/// Opt-in PNG image attachment decision, mirroring [`super::audible::Wav`].
#[derive(Debug)]
pub(super) enum Png {
    NotRequested,
    Attached { block: Value, descriptor: Value },
    Omitted { descriptor: Value },
}

impl Png {
    /// Validate `image`, and when true render `accent` at `DEFAULT_IMAGE_WIDTH` x
    /// `DEFAULT_IMAGE_HEIGHT` into an RGBA PNG within `MAX_WIRE_IMAGE_BYTES`.
    pub(super) fn requested_from_raster(
        arguments: &Value,
        accent: [u8; 3],
        render: impl FnOnce(&mut Raster) -> Result<(), String>,
    ) -> Result<Self, String> {
        if !requested(arguments)? {
            return Ok(Self::NotRequested);
        }
        let mut raster = Raster::with_accent(DEFAULT_IMAGE_WIDTH, DEFAULT_IMAGE_HEIGHT, accent);
        render(&mut raster)?;
        let png_bytes = encode_rgba_png(&raster)?;
        let encoded_len = base64_len(png_bytes.len());
        if encoded_len > MAX_WIRE_IMAGE_BYTES {
            let message = format!(
                "PNG omitted: the {DEFAULT_IMAGE_WIDTH}x{DEFAULT_IMAGE_HEIGHT} image would encode to {}, above the {MAX_WIRE_IMAGE_BYTES} byte attachment limit. The ASCII picture and structured result remain available in this reply.",
                counted(encoded_len, "byte")
            );
            return Ok(Self::Omitted {
                descriptor: json!({
                    "reason": "encoded_size_limit",
                    "width": DEFAULT_IMAGE_WIDTH,
                    "height": DEFAULT_IMAGE_HEIGHT,
                    "requestedEncodedBytes": encoded_len,
                    "limitEncodedBytes": MAX_WIRE_IMAGE_BYTES,
                    "message": message,
                }),
            });
        }
        let encoded = base64(&png_bytes);
        let descriptor = json!({
            "mimeType": "image/png",
            "width": DEFAULT_IMAGE_WIDTH,
            "height": DEFAULT_IMAGE_HEIGHT,
            "encodedBytes": encoded.len(),
        });
        Ok(Self::Attached {
            block: json!({
                "type": "image",
                "data": encoded,
                "mimeType": "image/png",
            }),
            descriptor,
        })
    }

    pub(super) fn is_attached(&self) -> bool {
        matches!(self, Self::Attached { .. })
    }

    pub(super) fn descriptor(&self) -> Value {
        match self {
            Self::Attached { descriptor, .. } => descriptor.clone(),
            _ => Value::Null,
        }
    }

    pub(super) fn omission(&self) -> Value {
        match self {
            Self::Omitted { descriptor } => descriptor.clone(),
            _ => Value::Null,
        }
    }

    pub(super) fn notice(&self) -> Option<&str> {
        match self {
            Self::Omitted { descriptor } => descriptor["message"].as_str(),
            _ => None,
        }
    }

    pub(super) fn write_structured_fields(&self, structured: &mut Value) {
        if let Self::Attached { descriptor, .. } = self {
            structured["image"] = descriptor.clone();
        } else if let Self::Omitted { descriptor } = self {
            structured["imageOmission"] = descriptor.clone();
        }
    }

    pub(super) fn attach(self, result: Value) -> Value {
        match self {
            Self::Attached { block, .. } => attach(result, block),
            _ => result,
        }
    }
}

fn encode_rgba_png(raster: &Raster) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(
            &mut out,
            DEFAULT_IMAGE_WIDTH as u32,
            DEFAULT_IMAGE_HEIGHT as u32,
        );
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("PNG encoder header failed: {e}"))?;
        let rgba = raster.to_rgba();
        writer
            .write_image_data(&rgba)
            .map_err(|e| format!("PNG encoder write failed: {e}"))?;
    }
    Ok(out)
}

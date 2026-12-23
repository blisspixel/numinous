//! Bounded read-only MCP projection for the Matrix & Eigen-Operator workbench (`#553`).

use numinous_core::{
    MatrixSpec, StabilityKind, analyze_matrix, grade_matrix_prediction, matrix_sound,
    render_matrix_ascii,
};
use serde_json::{Value, json};

use super::{tool_error, tool_structured};

pub(super) fn catalog_entry() -> Value {
    json!({
        "name": "matrix_lab",
        "title": "Matrix and Eigen-Operator Workbench",
        "description": "Analyze a bounded 2x2 or 3x3 real linear operator: exact trace, determinant, eigenvalues, real eigenvectors, 2x2 SVD singular values and principal axes, stability classification, orientation, ASCII deformation plot, sound signature, and player prediction grading.",
        "annotations": {
            "readOnlyHint": true,
            "destructiveHint": false,
            "idempotentHint": true,
            "openWorldHint": false
        },
        "inputSchema": {
            "type": "object",
            "properties": {
                "dim": {
                    "type": "integer",
                    "enum": [2, 3],
                    "default": 2,
                    "description": "Operator dimension: 2 (default, 4 entries) or 3 (9 entries)."
                },
                "entries": {
                    "type": "array",
                    "minItems": 4,
                    "maxItems": 9,
                    "items": { "type": "number" },
                    "description": "Row-major finite matrix entries (4 numbers for 2x2, 9 numbers for 3x3)."
                },
                "predicted_trace": { "type": "number", "description": "Optional predicted trace to grade." },
                "predicted_det": { "type": "number", "description": "Optional predicted determinant to grade." },
                "predicted_stability": {
                    "type": "string",
                    "enum": ["sink", "source", "saddle", "center", "spiral_sink", "spiral_source", "degenerate", "3d_stable", "3d_unstable", "3d_mixed"],
                    "description": "Optional predicted stability regime to grade."
                },
                "width": { "type": "integer", "minimum": 24, "maximum": 160, "default": 56, "description": "ASCII deformation canvas width in columns." },
                "height": { "type": "integer", "minimum": 12, "maximum": 80, "default": 24, "description": "ASCII deformation canvas height in rows." }
            },
            "required": ["entries"],
            "additionalProperties": false
        },
        "outputSchema": {
            "type": "object",
            "properties": {
                "schema": { "type": "string" },
                "schemaVersion": { "type": "integer" },
                "dim": { "type": "integer" },
                "entries": { "type": "array", "items": { "type": "number" } },
                "trace": { "type": "number" },
                "determinant": { "type": "number" },
                "eigenvalues": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": { "re": { "type": "number" }, "im": { "type": "number" } },
                        "required": ["re", "im"],
                        "additionalProperties": false
                    }
                },
                "realEigenvectors": { "type": "array", "items": { "type": "array", "items": { "type": "number" } } },
                "stability": { "type": "string" },
                "orientation": { "type": "string" },
                "digest": { "type": "string" },
                "soundNotes": { "type": "integer" },
                "render": { "type": "string" },
                "grade": {
                    "type": "object",
                    "properties": { "score": { "type": "number" } }
                },
                "svd2": { "type": "object" },
                "next": {
                    "type": "object",
                    "properties": {
                        "tool": { "type": "string", "enum": ["matrix_lab"] },
                        "arguments": { "type": "object" }
                    },
                    "required": ["tool", "arguments"]
                }
            },
            "required": ["schema", "schemaVersion", "dim", "entries", "trace", "determinant", "eigenvalues", "realEigenvectors", "stability", "orientation", "digest", "soundNotes", "render", "next"]
        }
    })
}

pub(super) fn tool(args: &Value) -> Value {
    let dim = match args.get("dim") {
        None => 2,
        Some(v) => match v.as_u64().and_then(|n| usize::try_from(n).ok()) {
            Some(d) => d,
            None => return tool_error("Matrix 'dim' must be 2 or 3."),
        },
    };
    let Some(raw_entries) = args.get("entries").and_then(Value::as_array) else {
        return tool_error("Missing required array argument 'entries'.");
    };
    if raw_entries.len() > 9 {
        return tool_error("Matrix 'entries' accepts at most 9 numbers.");
    }
    let mut entries = Vec::with_capacity(raw_entries.len());
    for item in raw_entries {
        let Some(num) = item.as_f64().filter(|v| v.is_finite()) else {
            return tool_error("Every matrix entry must be a finite number.");
        };
        entries.push(num);
    }
    let spec = match MatrixSpec::from_row_major(dim, &entries) {
        Ok(spec) => spec,
        Err(err) => return tool_error(&err),
    };
    let analysis = match analyze_matrix(&spec) {
        Ok(analysis) => analysis,
        Err(err) => return tool_error(&err),
    };
    let width = match args.get("width") {
        None => 56,
        Some(v) => match v.as_u64().and_then(|n| usize::try_from(n).ok()) {
            Some(w) if (24..=160).contains(&w) => w,
            _ => return tool_error("Matrix canvas width must be an integer in 24..=160."),
        },
    };
    let height = match args.get("height") {
        None => 24,
        Some(v) => match v.as_u64().and_then(|n| usize::try_from(n).ok()) {
            Some(h) if (12..=80).contains(&h) => h,
            _ => return tool_error("Matrix canvas height must be an integer in 12..=80."),
        },
    };
    let ascii = render_matrix_ascii(&analysis, width, height);
    let sound = matrix_sound(&analysis);

    let pred_trace = match args.get("predicted_trace") {
        None => None,
        Some(v) => match v.as_f64().filter(|n| n.is_finite()) {
            Some(n) => Some(n),
            None => return tool_error("'predicted_trace' must be a finite number."),
        },
    };
    let pred_det = match args.get("predicted_det") {
        None => None,
        Some(v) => match v.as_f64().filter(|n| n.is_finite()) {
            Some(n) => Some(n),
            None => return tool_error("'predicted_det' must be a finite number."),
        },
    };
    let pred_stab = match args.get("predicted_stability") {
        None => None,
        Some(v) => match v.as_str().and_then(StabilityKind::parse) {
            Some(s) => Some(s),
            None => return tool_error("Unknown 'predicted_stability' value."),
        },
    };
    let grade = if pred_trace.is_some() || pred_det.is_some() || pred_stab.is_some() {
        Some(grade_matrix_prediction(
            &analysis, pred_trace, pred_det, pred_stab,
        ))
    } else {
        None
    };

    let mut nudged = analysis.spec.entries();
    if let Some(first) = nudged.first_mut() {
        *first = if (*first + 0.25).abs() <= numinous_core::MAX_MATRIX_ENTRY {
            *first + 0.25
        } else {
            *first - 0.25
        };
    }

    let mut structured = json!({
        "schema": numinous_core::MATRIX_LAB_SCHEMA,
        "schemaVersion": numinous_core::MATRIX_LAB_VERSION,
        "dim": analysis.spec.dim(),
        "entries": analysis.spec.entries(),
        "trace": analysis.trace,
        "determinant": analysis.determinant,
        "eigenvalues": analysis.eigenvalues.iter().map(|e| json!({"re": e.re, "im": e.im})).collect::<Vec<_>>(),
        "realEigenvectors": analysis.real_eigenvectors,
        "stability": analysis.stability.as_str(),
        "orientation": analysis.orientation.as_str(),
        "digest": analysis.digest,
        "soundNotes": sound.notes.len(),
        "render": ascii,
        "next": {
            "tool": "matrix_lab",
            "arguments": {
                "dim": analysis.spec.dim(),
                "entries": nudged,
            }
        }
    });
    if let Some(svd) = analysis.svd2 {
        structured["svd2"] = json!({
            "sigma1": svd.sigma1,
            "sigma2": svd.sigma2,
            "rightAngleRad": svd.right_angle,
            "axis1": svd.axis1,
            "axis2": svd.axis2,
        });
    }
    if let Some(ref g) = grade {
        structured["grade"] = json!({
            "traceError": g.trace_error,
            "determinantError": g.determinant_error,
            "stabilityMatch": g.stability_match,
            "score": g.score,
        });
    }
    let summary = format!(
        "Matrix {}x{} | tr={:.4} | det={:.4} | stability={} | orientation={} | digest={}\n\n{ascii}",
        analysis.spec.dim(),
        analysis.spec.dim(),
        analysis.trace,
        analysis.determinant,
        analysis.stability.as_str(),
        analysis.orientation.as_str(),
        &analysis.digest[..12],
    );
    tool_structured(&summary, structured)
}

//! CLI mathematical oracle, matrix, conjecture, patch, and gesture-score reports.

use super::{terminal_safe, to_pretty};

/// Verify all consolidated mathematical oracles against live core code.
pub(super) fn oracles_report(as_json: bool) -> Result<String, String> {
    let results = numinous_core::oracles::run_all_oracles();
    let total = results.len();
    let passed = results.iter().filter(|item| item.passed).count();
    let all_passed = passed == total;
    let output = if as_json {
        let entries: Vec<serde_json::Value> = results
            .iter()
            .map(|item| {
                serde_json::json!({
                    "id": item.id,
                    "target": item.target,
                    "invariant": item.invariant,
                    "citation": item.citation,
                    "detail": item.detail,
                    "passed": item.passed,
                })
            })
            .collect();
        let witnesses: Vec<serde_json::Value> = numinous_core::default_interval_witnesses()
            .into_iter()
            .map(|w| {
                serde_json::json!({
                    "schema": w.schema,
                    "schemaVersion": w.schema_version,
                    "id": w.id,
                    "system": w.system,
                    "parameters": w.parameters,
                    "initialX": [w.initial_x.lo, w.initial_x.hi],
                    "initialY": [w.initial_y.lo, w.initial_y.hi],
                    "finalX": [w.final_x.lo, w.final_x.hi],
                    "finalY": [w.final_y.lo, w.final_y.hi],
                    "divergenceStep": w.divergence_step,
                    "maxSteps": w.max_steps,
                    "threshold": w.threshold,
                    "finalWidth": w.final_width,
                    "diverged": w.diverged,
                    "scopeNote": w.scope_note,
                    "citations": w.citations,
                    "leanStatement": w.lean_statement(),
                    "digest": w.digest,
                })
            })
            .collect();
        let payload = serde_json::json!({
            "allPassed": all_passed,
            "passedCount": passed,
            "totalCount": total,
            "oracles": entries,
            "intervalWitnesses": witnesses,
        });
        format!("{}\n", to_pretty(&payload))
    } else {
        numinous_core::oracles::format_oracle_receipt(&results)
    };
    if all_passed { Ok(output) } else { Err(output) }
}

pub(super) fn matrix_report(
    dim: usize,
    raw_entries: &str,
    pred_trace: Option<f64>,
    pred_det: Option<f64>,
    pred_stability: Option<&str>,
    as_json: bool,
) -> Result<String, String> {
    let raw_tokens: Vec<&str> = raw_entries
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .take(10)
        .collect();
    if raw_tokens.len() > 9 {
        return Err("matrix expects at most 9 entries (2x2 or 3x3)".to_string());
    }
    let entries: Vec<f64> = raw_tokens
        .into_iter()
        .map(|s| {
            s.parse::<f64>()
                .map_err(|_| format!("invalid float '{}'", terminal_safe(s)))
        })
        .collect::<Result<_, _>>()?;
    if pred_trace.is_some_and(|v| !v.is_finite()) || pred_det.is_some_and(|v| !v.is_finite()) {
        return Err("predicted trace and determinant must be finite".to_string());
    }
    let spec = numinous_core::MatrixSpec::from_row_major(dim, &entries)?;
    let analysis = numinous_core::analyze_matrix(&spec)?;
    let stab = pred_stability.and_then(numinous_core::StabilityKind::parse);
    if let Some(raw_stability) = pred_stability
        && stab.is_none()
    {
        return Err(format!(
            "unknown stability regime '{}'",
            terminal_safe(raw_stability)
        ));
    }
    let grade = if pred_trace.is_some() || pred_det.is_some() || stab.is_some() {
        Some(numinous_core::grade_matrix_prediction(
            &analysis, pred_trace, pred_det, stab,
        ))
    } else {
        None
    };
    let ascii = numinous_core::render_matrix_ascii(&analysis, 56, 24);
    let sound = numinous_core::matrix_sound(&analysis);
    if as_json {
        let payload = serde_json::json!({
            "schema": numinous_core::MATRIX_LAB_SCHEMA,
            "schemaVersion": numinous_core::MATRIX_LAB_VERSION,
            "dim": analysis.spec.dim(),
            "entries": analysis.spec.entries(),
            "trace": analysis.trace,
            "determinant": analysis.determinant,
            "eigenvalues": analysis.eigenvalues.iter().map(|e| serde_json::json!({"re": e.re, "im": e.im})).collect::<Vec<_>>(),
            "realEigenvectors": analysis.real_eigenvectors,
            "stability": analysis.stability.as_str(),
            "orientation": analysis.orientation.as_str(),
            "digest": analysis.digest,
            "soundNotes": sound.notes.len(),
            "grade": grade.as_ref().map(|g| serde_json::json!({
                "traceError": g.trace_error,
                "determinantError": g.determinant_error,
                "stabilityMatch": g.stability_match,
                "score": g.score,
            })),
            "render": ascii,
        });
        Ok(format!("{}\n", to_pretty(&payload)))
    } else {
        Ok(format!(
            "Matrix {}x{} | tr={:.4} | det={:.4} | stability={} | orientation={} | digest={}\n\n{ascii}",
            analysis.spec.dim(),
            analysis.spec.dim(),
            analysis.trace,
            analysis.determinant,
            analysis.stability.as_str(),
            analysis.orientation.as_str(),
            &analysis.digest[..12],
        ))
    }
}

pub(super) fn conjecture_report(
    family: &str,
    input: &str,
    as_json: bool,
) -> Result<String, String> {
    match family {
        "lonely-runner" => {
            let raw_tokens: Vec<&str> = input
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .take(numinous_core::MAX_LONELY_RUNNERS + 1)
                .collect();
            let speeds: Vec<u64> = raw_tokens
                .into_iter()
                .map(|s| {
                    s.parse::<u64>()
                        .map_err(|_| format!("invalid integer speed '{}'", terminal_safe(s)))
                })
                .collect::<Result<_, _>>()?;
            let eval = numinous_core::evaluate_lonely_runner(&speeds)?;
            if as_json {
                let payload = serde_json::json!({
                    "schema": eval.schema,
                    "schemaVersion": eval.schema_version,
                    "family": "lonely-runner",
                    "epistemicScope": eval.epistemic_scope,
                    "speeds": eval.speeds,
                    "totalRunners": eval.total_runners,
                    "threshold": eval.threshold,
                    "witnessT": eval.witness_t,
                    "minSeparation": eval.min_separation,
                    "margin": eval.margin,
                    "holds": eval.holds,
                    "digest": eval.digest,
                    "render": eval.ascii_render,
                });
                Ok(format!("{}\n", to_pretty(&payload)))
            } else {
                Ok(format!(
                    "Lonely Runner ({} runners) | min_sep={:.6} | holds={} | scope={} | digest={}\n\n{}",
                    eval.total_runners,
                    eval.min_separation,
                    eval.holds,
                    eval.epistemic_scope,
                    &eval.digest[..12],
                    eval.ascii_render,
                ))
            }
        }
        "littlewood" => {
            let raw_tokens: Vec<&str> = input
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .take(numinous_core::MAX_LITTLEWOOD_LEN + 1)
                .collect();
            let coeffs: Vec<i8> = raw_tokens
                .into_iter()
                .map(|s| {
                    s.parse::<i8>()
                        .map_err(|_| format!("invalid coefficient '{}'", terminal_safe(s)))
                })
                .collect::<Result<_, _>>()?;
            let eval = numinous_core::evaluate_littlewood(&coeffs)?;
            if as_json {
                let payload = serde_json::json!({
                    "schema": eval.schema,
                    "schemaVersion": eval.schema_version,
                    "family": "littlewood",
                    "epistemicScope": eval.epistemic_scope,
                    "coeffs": eval.coeffs,
                    "length": eval.length,
                    "crestFactor": eval.crest_factor,
                    "meritFactor": eval.merit_factor,
                    "maxSidelobe": eval.max_sidelobe,
                    "digest": eval.digest,
                    "render": eval.ascii_render,
                });
                Ok(format!("{}\n", to_pretty(&payload)))
            } else {
                Ok(format!(
                    "Littlewood (N={}) | crest={:.4} | merit={:.4} | sidelobe={} | scope={} | digest={}\n\n{}",
                    eval.length,
                    eval.crest_factor,
                    eval.merit_factor,
                    eval.max_sidelobe,
                    eval.epistemic_scope,
                    &eval.digest[..12],
                    eval.ascii_render,
                ))
            }
        }
        other => Err(format!(
            "unknown conjecture family '{}'",
            terminal_safe(other)
        )),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn patch_report(
    source: &str,
    target: &str,
    gain: f64,
    bias: f64,
    frames: usize,
    width: usize,
    height: usize,
    as_json: bool,
) -> Result<String, String> {
    let patch = numinous_core::StudioPatch {
        source_room: source.to_string(),
        target_room: target.to_string(),
        gain,
        bias,
        frames,
        width,
        height,
    };
    let res = numinous_core::evaluate_patch(&patch)?;
    if as_json {
        let payload = serde_json::json!({
            "schema": res.schema,
            "schemaVersion": res.schema_version,
            "sourceRoom": res.source_room,
            "targetRoom": res.target_room,
            "gain": res.gain,
            "bias": res.bias,
            "sourceReadouts": res.source_readouts,
            "targetPhases": res.target_phases,
            "peakFlashesPerSecond": res.peak_flashes_per_second,
            "withinFlashBudget": res.within_flash_budget,
            "digest": res.digest,
            "render": res.final_ascii,
        });
        Ok(format!("{}\n", to_pretty(&payload)))
    } else {
        Ok(format!(
            "Patch {} -> {} | gain={:.3} bias={:.3} | within_flash_budget={} ({:.2}/s) | digest={}\n\n{}",
            res.source_room,
            res.target_room,
            res.gain,
            res.bias,
            res.within_flash_budget,
            res.peak_flashes_per_second,
            &res.digest[..12],
            res.final_ascii,
        ))
    }
}

fn parse_timeline_pacing(raw: &str) -> Result<numinous_core::TimelinePacing, String> {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("original") {
        return Ok(numinous_core::TimelinePacing::Original);
    }
    if trimmed.eq_ignore_ascii_case("even") {
        return Ok(numinous_core::TimelinePacing::Even);
    }
    if let Some(rest) = trimmed.strip_prefix("tempo:") {
        let factor: f64 = rest.trim().parse().map_err(|_| {
            format!(
                "invalid tempo factor '{}'; expected finite 0.25..=4.0",
                terminal_safe(rest)
            )
        })?;
        let pacing = numinous_core::TimelinePacing::Tempo(factor);
        pacing.label()?;
        return Ok(pacing);
    }
    Err(format!(
        "unknown pacing '{}'; expected original, even, or tempo:<factor>",
        terminal_safe(trimmed)
    ))
}

pub(super) fn score_report(
    room: &str,
    total_frames: u16,
    frame: u16,
    variation: u64,
    fixture: Option<&str>,
    pacing_str: &str,
    as_json: bool,
) -> Result<String, String> {
    let pacing = parse_timeline_pacing(pacing_str)?;
    let score = match fixture {
        Some(name) if name.trim().eq_ignore_ascii_case("times-tables") => {
            if room != "times-tables" {
                return Err("fixture 'times-tables' requires --room times-tables".to_string());
            }
            numinous_core::GestureScore::times_tables_showcase()
        }
        Some(other) => {
            return Err(format!(
                "unknown fixture '{}'; supported fixtures: times-tables",
                terminal_safe(other)
            ));
        }
        None => {
            let events = vec![
                numinous_core::ScoreEvent {
                    frame: 0,
                    input: numinous_core::RoomInput::PointerDown {
                        x: 0.25,
                        y: 0.35,
                        t: 0.1,
                    },
                },
                numinous_core::ScoreEvent {
                    frame: total_frames / 2,
                    input: numinous_core::RoomInput::PointerMove {
                        x: 0.75,
                        y: 0.65,
                        t: 0.5,
                    },
                },
            ];
            numinous_core::GestureScore::new(
                room,
                variation,
                total_frames,
                events,
                None,
                None,
                None,
            )?
        }
    };
    let salient = score.salient_changes();
    let (rendered, cursor) = score.render_frame_paced(frame, 64, 24, pacing)?;
    if as_json {
        let markers: Vec<serde_json::Value> = salient
            .iter()
            .map(|m| {
                serde_json::json!({
                    "index": m.index,
                    "frame": m.frame,
                    "phase": m.phase,
                    "label": m.label,
                    "detail": m.detail,
                })
            })
            .collect();
        let payload = serde_json::json!({
            "schema": score.schema,
            "schemaVersion": score.schema_version,
            "room": score.room_id,
            "totalFrames": score.total_frames,
            "frame": rendered.frame,
            "mappedFrame": cursor.mapped_frame,
            "phase": rendered.phase,
            "pacing": cursor.pacing,
            "activeEvents": cursor.active_events,
            "status": cursor.status,
            "salientChanges": markers,
            "digest": score.digest,
            "frameDigest": rendered.frame_digest,
            "noteCount": rendered.note_count,
            "render": rendered.ascii,
        });
        Ok(format!("{}\n", to_pretty(&payload)))
    } else {
        let marker_line = salient
            .iter()
            .map(|m| format!("{}@f{}:{}", m.label, m.frame, m.detail))
            .collect::<Vec<_>>()
            .join(" | ");
        Ok(format!(
            "GestureScore {} | frame {}/{} (mapped={}, pacing={}, t={:.3}, active={}) | digest={} | frameDigest={}\nMarkers: {}\n\n{}",
            score.room_id,
            rendered.frame,
            score.total_frames,
            cursor.mapped_frame,
            cursor.pacing,
            rendered.phase,
            cursor.active_events,
            &score.digest[..12],
            &rendered.frame_digest[..12],
            marker_line,
            rendered.ascii,
        ))
    }
}

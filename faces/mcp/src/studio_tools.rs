//! MCP projection for Formula Jam and portable Studio creations.
//!
//! Parsing, evaluation, rendering, melody construction, capsule identity, and
//! lineage remain in core. This module owns the MCP-facing argument boundary,
//! portable result shape, optional audio attachment, and encounter receipt.

use serde_json::{Value, json};

use crate::encounter::{
    issue_receipt, receipt_json, request as encounter_request,
    sing_action as encounter_sing_action, sing_action_json, sing_result as encounter_sing_result,
};
use crate::{
    MAX_TOOL_HEIGHT, MAX_TOOL_WIDTH, audible, note_name, tool_error, tool_structured, visual,
};

const STUDIO_IMAGE_ACCENT: [u8; 3] = [72, 198, 228];

fn attach_studio_image(
    args: &Value,
    creation: &numinous_core::StudioCreation,
    header: &mut String,
    structured: &mut Value,
) -> Result<visual::Png, String> {
    let png = visual::Png::requested_from_raster(args, STUDIO_IMAGE_ACCENT, |raster| {
        creation.render_surface(raster)
    })?;
    png.write_structured_fields(structured);
    if let Some(notice) = png.notice() {
        header.push('\n');
        header.push_str(notice);
    }
    Ok(png)
}

/// Formula Jam discovery and still plots scoped to the active server profile.
pub(super) fn plot_expression_tool_for_profile(args: &Value, allow_creation_next: bool) -> Value {
    let list_recipes = args.get("list_recipes").and_then(Value::as_bool) == Some(true);
    let list_experiments = args.get("list_experiments").and_then(Value::as_bool) == Some(true);
    if list_recipes && list_experiments {
        return tool_error(
            "list_recipes and list_experiments are different banks. Pass one of them.",
        );
    }
    if list_experiments {
        let family = args.get("family").and_then(Value::as_str);
        let listed = match numinous_core::studio_experiments_in(family) {
            Ok(listed) => listed,
            Err(error) => return tool_error(&error),
        };
        let experiments: Vec<Value> = listed
            .iter()
            .map(|experiment| {
                if allow_creation_next {
                    json!({
                        "id": experiment.id,
                        "family": experiment.family,
                        "title": experiment.title,
                        "invitation": experiment.invitation,
                        "next": {
                            "tool": "open_creation",
                            "arguments": { "capsule": experiment.id },
                        }
                    })
                } else {
                    json!({
                        "id": experiment.id,
                        "family": experiment.family,
                        "title": experiment.title,
                        "invitation": experiment.invitation,
                    })
                }
            })
            .collect();
        let lines: Vec<String> = listed
            .iter()
            .map(|experiment| {
                format!(
                    "  {}: {} [{}]",
                    experiment.id, experiment.title, experiment.family
                )
            })
            .collect();
        let heading = match family {
            Some(name) => format!("Studio experiments in {name}"),
            None => "Studio experiments".to_string(),
        };
        let door_note = if allow_creation_next {
            "Follow next to open one; no host file."
        } else {
            "Experiment ids open with open_creation in the full catalog."
        };
        return tool_structured(
            &format!(
                "{heading} ({}). {door_note}\n{}",
                experiments.len(),
                lines.join("\n")
            ),
            json!({
                "discovery": "experiments",
                "family": family,
                "experimentCount": experiments.len(),
                "experiments": experiments,
                "valid": true
            }),
        );
    }
    if args.get("family").is_some() {
        return tool_error("family requires list_experiments true.");
    }
    if list_recipes {
        let recipes: Vec<Value> = numinous_core::STUDIO_RECIPES
            .iter()
            .enumerate()
            .map(|(i, source)| json!({ "index": i, "expr": source }))
            .collect();
        let lines: Vec<String> = numinous_core::STUDIO_RECIPES
            .iter()
            .enumerate()
            .map(|(i, source)| format!("  {i}: {source}"))
            .collect();
        return tool_structured(
            &format!(
                "Formula Jam curated recipes ({}):\n{}",
                numinous_core::studio_recipe_count(),
                lines.join("\n")
            ),
            json!({
                "discovery": "list",
                "recipeCount": numinous_core::studio_recipe_count(),
                "recipes": recipes,
                "valid": true
            }),
        );
    }

    let has_expr = args.get("expr").and_then(Value::as_str).is_some();
    let has_x_expr = args.get("x_expr").and_then(Value::as_str).is_some();
    let has_y_expr = args.get("y_expr").and_then(Value::as_str).is_some();
    if has_x_expr != has_y_expr {
        return tool_error("A parametric plot needs both x_expr and y_expr.");
    }
    let has_parametric = has_x_expr && has_y_expr;
    let has_ymin = args.get("ymin").is_some();
    let has_ymax = args.get("ymax").is_some();
    if has_ymin != has_ymax {
        return tool_error("A field plot needs both ymin and ymax.");
    }
    let reading = match args.get("reading").and_then(Value::as_str) {
        None => None,
        Some(value) => match numinous_core::FieldReading::parse(value) {
            Some(reading) => Some(reading),
            None => {
                return tool_error("Argument 'reading' must be phase, height, or zero.");
            }
        },
    };
    let field_vocab = args
        .get("expr")
        .and_then(Value::as_str)
        .and_then(|source| numinous_core::parse_field(source).ok())
        .is_some_and(|expression| numinous_core::uses_field_vocabulary(&expression));
    let is_field = has_ymin || reading.is_some() || field_vocab;
    if is_field && has_parametric {
        return tool_error("A field plot uses expr, not x_expr and y_expr.");
    }
    let has_recipe = args.get("recipe").is_some();
    let has_seed = args.get("seed").is_some();
    let has_auto_step = args.get("auto_step").is_some();
    let mode_count = usize::from(has_expr)
        + usize::from(has_parametric)
        + usize::from(has_recipe)
        + usize::from(has_seed);
    if mode_count != 1 {
        return tool_error(
            "Provide exactly one of: expr (graph), x_expr with y_expr (parametric), recipe (index), or seed (random bank). Use list_recipes true to inspect the bank.",
        );
    }
    if has_auto_step && !has_seed {
        return tool_error("auto_step requires seed (stateless Auto walk over the curated bank).");
    }

    if is_field {
        if has_recipe || has_seed {
            return tool_error("A field plot is typed; omit recipe and seed.");
        }
        if args.get("tmin").is_some() || args.get("tmax").is_some() {
            return tool_error("A field plot uses xmin, xmax, ymin, and ymax, not tmin and tmax.");
        }
        let Some(source) = args.get("expr").and_then(Value::as_str) else {
            return tool_error("A field plot needs expr.");
        };
        let reading = reading.unwrap_or_default();
        let xmin = args
            .get("xmin")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_FIELD_MIN);
        let xmax = args
            .get("xmax")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_FIELD_MAX);
        let ymin = args
            .get("ymin")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_FIELD_MIN);
        let ymax = args
            .get("ymax")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_FIELD_MAX);
        let a = args
            .get("a")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_STUDIO_PARAMETER);
        let mut request = match numinous_core::FieldRequest::new(
            source,
            Some(reading),
            Some(xmin),
            Some(xmax),
            Some(ymin),
            Some(ymax),
            Some(a),
            None,
            None,
            Some(0.5),
        ) {
            Ok(request) => request,
            Err(error) => return tool_error(&error.to_string()),
        };
        match parse_sliders(args) {
            Ok(sliders) if sliders.is_empty() => {}
            Ok(sliders) => match request.with_sliders(sliders) {
                Ok(bound) => request = bound,
                Err(error) => return tool_error(&error.to_string()),
            },
            Err(error) => return tool_error(&error),
        }
        if let Err(message) = visual::requested(args) {
            return tool_error(&message);
        }
        let plate = match request.execute() {
            Ok(plate) => plate,
            Err(error) => return tool_error(&error.to_string()),
        };
        let mut structured = json!({
            "kind": "field",
            "expression": source,
            "discovery": "manual",
            "a": a,
            "xmin": xmin,
            "xmax": xmax,
            "ymin": ymin,
            "ymax": ymax,
            "reading": reading.name(),
            "drawn": {
                "xmin": plate.x_bounds.0,
                "xmax": plate.x_bounds.1,
                "ymin": plate.y_bounds.0,
                "ymax": plate.y_bounds.1,
            },
            "field": {
                "reading": plate.reading.name(),
                "complete": plate.is_complete(),
                "unresolved": plate.unresolved,
                "undefined": plate.undefined,
            },
            "width": plate.size.0,
            "height": plate.size.1,
            "valid": true,
            "plot": plate.text
        });
        if !request.sliders().is_empty() {
            structured["sliders"] = sliders_json(request.sliders());
        }
        if allow_creation_next {
            structured["next"] = save_creation_next(with_slider_args(
                json!({
                    "expr": source,
                    "xmin": xmin,
                    "xmax": xmax,
                    "ymin": ymin,
                    "ymax": ymax,
                    "reading": reading.name(),
                    "a": a,
                }),
                request.sliders(),
            ));
        }
        let mut creation = match numinous_core::StudioCreation::new_field(
            source, xmin, xmax, ymin, ymax, a, reading,
        ) {
            Ok(creation) => creation,
            Err(error) => return tool_error(&error),
        };
        if !request.sliders().is_empty()
            && let Ok(bound) = creation.clone().with_sliders(request.sliders().to_vec())
        {
            creation = bound;
        }
        let mut header = format!(
            "f = {source}    reading {}    x in [{xmin:.3}, {xmax:.3}]    y in [{ymin:.3}, {ymax:.3}]\n{}",
            reading.name(),
            reading.legend(),
        );
        let png = match attach_studio_image(args, &creation, &mut header, &mut structured) {
            Ok(png) => png,
            Err(message) => return tool_error(&message),
        };
        return png.attach(tool_structured(
            &format!("{header}\n\n{}", plate.text),
            structured,
        ));
    }

    if has_parametric {
        if args.get("xmin").is_some() || args.get("xmax").is_some() {
            return tool_error("A parametric plot uses tmin and tmax, not xmin and xmax.");
        }
        let x_source = args
            .get("x_expr")
            .and_then(Value::as_str)
            .expect("x expression present");
        let y_source = args
            .get("y_expr")
            .and_then(Value::as_str)
            .expect("y expression present");
        let tmin = args
            .get("tmin")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_STUDIO_XMIN);
        let tmax = args
            .get("tmax")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_STUDIO_XMAX);
        let a = args
            .get("a")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_STUDIO_PARAMETER);
        let mut creation = match numinous_core::StudioCreation::new_parametric(
            x_source, y_source, tmin, tmax, a,
        ) {
            Ok(creation) => creation,
            Err(error) => return tool_error(&error),
        };
        match parse_sliders(args) {
            Ok(sliders) if sliders.is_empty() => {}
            Ok(sliders) => match creation.with_sliders(sliders) {
                Ok(bound) => creation = bound,
                Err(error) => return tool_error(&error),
            },
            Err(error) => return tool_error(&error),
        }
        let result = match creation.plot_text(
            numinous_core::DEFAULT_PLOT_WIDTH,
            numinous_core::DEFAULT_PLOT_HEIGHT,
        ) {
            Ok(result) => result,
            Err(error) => return tool_error(&error),
        };
        let mut structured = json!({
            "kind": "parametric",
            "xExpression": x_source,
            "yExpression": y_source,
            "discovery": "manual",
            "a": a,
            "tmin": tmin,
            "tmax": tmax,
            "xmin": result.xmin,
            "xmax": result.xmax,
            "ymin": result.ymin,
            "ymax": result.ymax,
            "width": numinous_core::DEFAULT_PLOT_WIDTH,
            "height": numinous_core::DEFAULT_PLOT_HEIGHT,
            "valid": true,
            "plot": result.text
        });
        if !creation.sliders().is_empty() {
            structured["sliders"] = sliders_json(creation.sliders());
        }
        if allow_creation_next {
            structured["next"] = save_creation_next(with_slider_args(
                json!({
                    "x_expr": x_source,
                    "y_expr": y_source,
                    "tmin": tmin,
                    "tmax": tmax,
                    "a": a,
                }),
                creation.sliders(),
            ));
        }
        let mut header = format!(
            "x(t) = {x_source}    y(t) = {y_source}\nt in [{tmin:.3}, {tmax:.3}]    x in [{:.3}, {:.3}]    y in [{:.3}, {:.3}]\nDiscovery: manual",
            result.xmin, result.xmax, result.ymin, result.ymax,
        );
        let png = match attach_studio_image(args, &creation, &mut header, &mut structured) {
            Ok(png) => png,
            Err(message) => return tool_error(&message),
        };
        return png.attach(tool_structured(
            &format!("{header}\n\n{}", result.text),
            structured,
        ));
    }
    if args.get("tmin").is_some() || args.get("tmax").is_some() {
        return tool_error("tmin and tmax are only valid with x_expr and y_expr.");
    }

    if has_expr
        && args
            .get("expr")
            .and_then(Value::as_str)
            .is_some_and(|source| source.contains('&'))
    {
        let source = args.get("expr").and_then(Value::as_str).expect("expr");
        let xmin = args
            .get("xmin")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_STUDIO_XMIN);
        let xmax = args
            .get("xmax")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_STUDIO_XMAX);
        let a = args
            .get("a")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_STUDIO_PARAMETER);
        let parts: Vec<String> = source
            .split('&')
            .map(|part| part.trim().to_string())
            .collect();
        let mut creation = match numinous_core::StudioCreation::new_program(parts, xmin, xmax, a) {
            Ok(creation) => creation,
            Err(error) => return tool_error(&error),
        };
        match parse_sliders(args) {
            Ok(sliders) if sliders.is_empty() => {}
            Ok(sliders) => match creation.with_sliders(sliders) {
                Ok(bound) => creation = bound,
                Err(error) => return tool_error(&error),
            },
            Err(error) => return tool_error(&error),
        }
        let result = match creation.plot_text(
            numinous_core::DEFAULT_PLOT_WIDTH,
            numinous_core::DEFAULT_PLOT_HEIGHT,
        ) {
            Ok(result) => result,
            Err(error) => return tool_error(&error),
        };
        let mut structured = json!({
            "kind": "program",
            "expression": source,
            "expressions": creation.graph_sources(),
            "discovery": "manual",
            "a": a,
            "xmin": xmin,
            "xmax": xmax,
            "ymin": result.ymin,
            "ymax": result.ymax,
            "width": numinous_core::DEFAULT_PLOT_WIDTH,
            "height": numinous_core::DEFAULT_PLOT_HEIGHT,
            "valid": true,
            "plot": result.text
        });
        let gaps =
            numinous_core::analyze_creation_gaps(&creation, numinous_core::DEFAULT_PLOT_WIDTH);
        if let Some(gaps) = &gaps {
            structured["gaps"] = gaps_json(gaps);
        }
        if !creation.sliders().is_empty() {
            structured["sliders"] = sliders_json(creation.sliders());
        }
        attach_pattern(&mut structured, &creation);
        if allow_creation_next {
            structured["next"] = save_creation_next(with_slider_args(
                json!({
                    "expr": source,
                    "xmin": xmin,
                    "xmax": xmax,
                    "a": a,
                }),
                creation.sliders(),
            ));
        }
        let mut header = format!(
            "y = {source}    x in [{xmin:.3}, {xmax:.3}]    y in [{:.3}, {:.3}]\nDiscovery: manual",
            result.ymin, result.ymax
        );
        if let Some(gaps) = &gaps
            && gaps.has_findings()
        {
            header.push('\n');
            header.push_str(&gaps.report_lines().join("\n"));
        }
        let png = match attach_studio_image(args, &creation, &mut header, &mut structured) {
            Ok(png) => png,
            Err(message) => return tool_error(&message),
        };
        let summary = format!("{header}\n\n{}", result.text);
        return png.attach(tool_structured(&summary, structured));
    }

    let source = if has_expr {
        numinous_core::PlotSource::Manual(
            args.get("expr")
                .and_then(Value::as_str)
                .expect("expr present")
                .to_string(),
        )
    } else if has_recipe {
        let Some(index) = args.get("recipe").and_then(Value::as_u64) else {
            return tool_error("Argument 'recipe' must be a non-negative integer.");
        };
        numinous_core::PlotSource::Recipe(index)
    } else {
        let Some(seed) = args.get("seed").and_then(Value::as_u64) else {
            return tool_error("Argument 'seed' must be a non-negative integer.");
        };
        let step = args.get("auto_step").and_then(Value::as_u64).unwrap_or(0);
        numinous_core::PlotSource::Seeded {
            seed,
            auto_step: has_auto_step.then_some(step),
        }
    };

    if let Err(message) = visual::requested(args) {
        return tool_error(&message);
    }
    let mut request = match numinous_core::PlotRequest::new(
        source,
        args.get("xmin").and_then(Value::as_f64),
        args.get("xmax").and_then(Value::as_f64),
        args.get("a").and_then(Value::as_f64),
        None,
        None,
    ) {
        Ok(request) => request,
        Err(error) => return tool_error(&error.to_string()),
    };
    match parse_sliders(args) {
        Ok(sliders) if sliders.is_empty() => {}
        Ok(sliders) => match request.with_sliders(sliders) {
            Ok(bound) => request = bound,
            Err(error) => return tool_error(&error.to_string()),
        },
        Err(error) => return tool_error(&error),
    }
    match request.execute() {
        Ok(result) => {
            let expr = request.source();
            let discovery = request.discovery().as_str();
            let xmin = request.xmin();
            let xmax = request.xmax();
            let a = request.parameter();
            let mut header = format!(
                "y = {expr}    x in [{xmin:.3}, {xmax:.3}]    y in [{:.3}, {:.3}]\nDiscovery: {discovery}",
                result.ymin, result.ymax
            );
            let mut structured = json!({
                "kind": "graph",
                "expression": expr,
                "discovery": discovery,
                "recipeIndex": request.recipe_index(),
                "recipeCount": numinous_core::studio_recipe_count(),
                "a": a,
                "xmin": xmin,
                "xmax": xmax,
                "ymin": result.ymin,
                "ymax": result.ymax,
                "width": request.width(),
                "height": request.height(),
                "valid": true,
                "plot": result.text
            });
            if !request.sliders().is_empty() {
                structured["sliders"] = sliders_json(request.sliders());
            }
            let png = if let Ok(creation) = numinous_core::StudioCreation::new(expr, xmin, xmax, a)
            {
                let creation = creation
                    .clone()
                    .with_sliders(request.sliders().to_vec())
                    .unwrap_or(creation);
                attach_pattern(&mut structured, &creation);
                if let Some(gaps) = numinous_core::analyze_creation_gaps(&creation, request.width())
                {
                    structured["gaps"] = gaps_json(&gaps);
                    if gaps.has_findings() {
                        header.push('\n');
                        header.push_str(&gaps.report_lines().join("\n"));
                    }
                }
                match attach_studio_image(args, &creation, &mut header, &mut structured) {
                    Ok(png) => png,
                    Err(message) => return tool_error(&message),
                }
            } else {
                visual::Png::NotRequested
            };
            let summary = format!("{header}\n\n{}", result.text);
            if allow_creation_next {
                structured["next"] = save_creation_next(with_slider_args(
                    json!({
                        "expr": expr,
                        "xmin": xmin,
                        "xmax": xmax,
                        "a": a,
                    }),
                    request.sliders(),
                ));
            }
            png.attach(tool_structured(&summary, structured))
        }
        Err(numinous_core::StudioRequestError::Undefined) => {
            tool_error("Nothing to plot: the function is undefined across this range.")
        }
        Err(error) => tool_error(&error.to_string()),
    }
}

/// Build a portable Studio capsule without granting the MCP face filesystem
/// access. The complete `.num` document and native link travel in the result.
pub(super) fn save_creation_tool(args: &Value) -> Value {
    let credit = match studio_credit(args) {
        Ok(credit) => credit,
        Err(error) => return tool_error(error),
    };
    let source = args.get("expr").and_then(Value::as_str);
    let x_source = args.get("x_expr").and_then(Value::as_str);
    let y_source = args.get("y_expr").and_then(Value::as_str);
    if x_source.is_some() != y_source.is_some() {
        return tool_error("A parametric creation needs both x_expr and y_expr.");
    }
    if usize::from(source.is_some()) + usize::from(x_source.is_some()) != 1 {
        return tool_error(
            "Provide expr for a graph or field, or x_expr with y_expr for a parametric pair.",
        );
    }
    let has_ymin = args.get("ymin").is_some();
    let has_ymax = args.get("ymax").is_some();
    if has_ymin != has_ymax {
        return tool_error("A field creation needs both ymin and ymax.");
    }
    let reading = match args.get("reading").and_then(Value::as_str) {
        None => None,
        Some(value) => match numinous_core::FieldReading::parse(value) {
            Some(reading) => Some(reading),
            None => {
                return tool_error("Argument 'reading' must be phase, height, or zero.");
            }
        },
    };
    let field_vocab = source
        .and_then(|source| numinous_core::parse_field(source).ok())
        .is_some_and(|expression| numinous_core::uses_field_vocabulary(&expression));
    let is_field = has_ymin || reading.is_some() || field_vocab;
    if is_field && x_source.is_some() {
        return tool_error("A field creation uses expr, not x_expr and y_expr.");
    }
    let a = args
        .get("a")
        .and_then(Value::as_f64)
        .unwrap_or(numinous_core::DEFAULT_STUDIO_PARAMETER);
    let creation_result = match (source, x_source, y_source) {
        (Some(source), None, None) if is_field => {
            if args.get("tmin").is_some() || args.get("tmax").is_some() {
                return tool_error(
                    "A field creation uses xmin, xmax, ymin, and ymax, not tmin and tmax.",
                );
            }
            if args.get("scale").is_some() {
                return tool_error("A field is seen first; it has no scale.");
            }
            numinous_core::StudioCreation::new_field(
                source,
                args.get("xmin")
                    .and_then(Value::as_f64)
                    .unwrap_or(numinous_core::DEFAULT_FIELD_MIN),
                args.get("xmax")
                    .and_then(Value::as_f64)
                    .unwrap_or(numinous_core::DEFAULT_FIELD_MAX),
                args.get("ymin")
                    .and_then(Value::as_f64)
                    .unwrap_or(numinous_core::DEFAULT_FIELD_MIN),
                args.get("ymax")
                    .and_then(Value::as_f64)
                    .unwrap_or(numinous_core::DEFAULT_FIELD_MAX),
                a,
                reading.unwrap_or_default(),
            )
        }
        (Some(source), None, None) => {
            if args.get("tmin").is_some() || args.get("tmax").is_some() {
                return tool_error("A graph creation uses xmin and xmax, not tmin and tmax.");
            }
            if args.get("ymin").is_some()
                || args.get("ymax").is_some()
                || args.get("reading").is_some()
            {
                return tool_error("A graph creation does not take ymin, ymax, or reading.");
            }
            if source.contains('&') {
                let parts: Vec<String> = source
                    .split('&')
                    .map(|part| part.trim().to_string())
                    .collect();
                numinous_core::StudioCreation::new_program(
                    parts,
                    args.get("xmin")
                        .and_then(Value::as_f64)
                        .unwrap_or(numinous_core::DEFAULT_STUDIO_XMIN),
                    args.get("xmax")
                        .and_then(Value::as_f64)
                        .unwrap_or(numinous_core::DEFAULT_STUDIO_XMAX),
                    a,
                )
            } else {
                numinous_core::StudioCreation::new(
                    source,
                    args.get("xmin")
                        .and_then(Value::as_f64)
                        .unwrap_or(numinous_core::DEFAULT_STUDIO_XMIN),
                    args.get("xmax")
                        .and_then(Value::as_f64)
                        .unwrap_or(numinous_core::DEFAULT_STUDIO_XMAX),
                    a,
                )
            }
        }
        (None, Some(x_source), Some(y_source)) => {
            if args.get("xmin").is_some() || args.get("xmax").is_some() {
                return tool_error("A parametric creation uses tmin and tmax, not xmin and xmax.");
            }
            numinous_core::StudioCreation::new_parametric(
                x_source,
                y_source,
                args.get("tmin")
                    .and_then(Value::as_f64)
                    .unwrap_or(numinous_core::DEFAULT_STUDIO_XMIN),
                args.get("tmax")
                    .and_then(Value::as_f64)
                    .unwrap_or(numinous_core::DEFAULT_STUDIO_XMAX),
                a,
            )
        }
        _ => unreachable!("creation mode validated"),
    };
    let mut creation = match creation_result {
        Ok(creation) => creation,
        Err(error) => return tool_error(&error),
    };
    match parse_sliders(args) {
        Ok(sliders) if sliders.is_empty() => {}
        Ok(sliders) => match creation.with_sliders(sliders) {
            Ok(bound) => creation = bound,
            Err(error) => return tool_error(&error),
        },
        Err(error) => return tool_error(&error),
    }
    creation = match studio_scale(args.get("scale").and_then(Value::as_str)) {
        Ok(scale) => creation.with_scale(scale),
        Err(error) => return tool_error(&error),
    };
    if let Some(title) = args.get("title").and_then(Value::as_str) {
        creation = match creation.with_title(title) {
            Ok(creation) => creation,
            Err(error) => return tool_error(&error),
        };
    }
    if let Some(author) = args.get("author").and_then(Value::as_str) {
        creation = match creation.with_author(author) {
            Ok(creation) => creation,
            Err(error) => return tool_error(&error),
        };
    }
    creation = match creation.with_credit_override(credit) {
        Ok(creation) => creation,
        Err(error) => return tool_error(&error),
    };
    if let Some(raw_era) = args.get("era").and_then(Value::as_str) {
        let Some(era) = numinous_core::Era::parse(raw_era) else {
            return tool_error("Argument 'era' must be phosphor, 8-bit, vector, or modern.");
        };
        creation = creation.with_era(era);
    }
    studio_creation_result("save", &creation, None, args)
}

/// Open caller-supplied capsule data. A path-shaped string remains data and is
/// refused by the capsule parser rather than becoming an ambient file read.
pub(super) fn open_creation_tool(args: &Value) -> Value {
    let Some(capsule) = args.get("capsule").and_then(Value::as_str) else {
        return tool_error("Missing required string argument 'capsule'.");
    };
    let creation = match numinous_core::StudioCreation::from_capsule(capsule) {
        Ok(creation) => creation,
        Err(error) => return tool_error(&format!("Could not open Studio capsule: {error}")),
    };
    studio_creation_result("open", &creation, None, args)
}

/// Make one child through the same core fork constructor the CLI uses.
pub(super) fn fork_creation_tool(args: &Value) -> Value {
    let credit = match studio_credit(args) {
        Ok(credit) => credit,
        Err(error) => return tool_error(error),
    };
    let Some(capsule) = args.get("parent").and_then(Value::as_str) else {
        return tool_error("Missing required string argument 'parent'.");
    };
    let parent = match numinous_core::StudioCreation::from_capsule(capsule) {
        Ok(creation) => creation,
        Err(error) => return tool_error(&format!("Could not open parent capsule: {error}")),
    };
    let parent_link = parent.to_link();
    let expr = args.get("expr").and_then(Value::as_str);
    let x_expr = args.get("x_expr").and_then(Value::as_str);
    let y_expr = args.get("y_expr").and_then(Value::as_str);
    if x_expr.is_some() != y_expr.is_some() {
        return tool_error("A parametric fork replaces both x_expr and y_expr, or neither.");
    }
    let child_result = match parent.kind() {
        numinous_core::StudioKind::Graph | numinous_core::StudioKind::Program => {
            if x_expr.is_some() || y_expr.is_some() {
                return tool_error("A graph fork accepts expr, not x_expr or y_expr.");
            }
            if args.get("reading").is_some() {
                return tool_error("Argument 'reading' applies only to field creations.");
            }
            parent.fork(
                expr,
                args.get("title").and_then(Value::as_str),
                args.get("author").and_then(Value::as_str),
            )
        }
        numinous_core::StudioKind::Field => {
            if x_expr.is_some() || y_expr.is_some() {
                return tool_error("A field fork accepts expr, not x_expr or y_expr.");
            }
            if args.get("scale").is_some() {
                return tool_error("A field creation does not store a musical scale.");
            }
            let reading = match args.get("reading").and_then(Value::as_str) {
                None => None,
                Some(value) => match numinous_core::FieldReading::parse(value) {
                    Some(reading) => Some(reading),
                    None => {
                        return tool_error("Argument 'reading' must be phase, height, or zero.");
                    }
                },
            };
            parent.fork_field(
                expr,
                reading,
                args.get("title").and_then(Value::as_str),
                args.get("author").and_then(Value::as_str),
            )
        }
        numinous_core::StudioKind::Parametric => {
            if expr.is_some() {
                return tool_error("A parametric fork accepts x_expr and y_expr, not expr.");
            }
            if args.get("reading").is_some() {
                return tool_error("Argument 'reading' applies only to field creations.");
            }
            parent.fork_parametric(
                x_expr,
                y_expr,
                args.get("title").and_then(Value::as_str),
                args.get("author").and_then(Value::as_str),
            )
        }
    };
    let mut child = match child_result {
        Ok(creation) => creation,
        Err(error) => return tool_error(&error),
    };
    match parse_sliders(args) {
        Ok(sliders) if sliders.is_empty() => {}
        Ok(sliders) => match child.with_sliders(sliders) {
            Ok(bound) => child = bound,
            Err(error) => return tool_error(&error),
        },
        Err(error) => return tool_error(&error),
    }
    if let Some(raw_scale) = args.get("scale").and_then(Value::as_str) {
        child = match studio_scale(Some(raw_scale)) {
            Ok(scale) => child.with_scale(scale),
            Err(error) => return tool_error(&error),
        };
    }
    child = match child.with_credit_override(credit) {
        Ok(creation) => creation,
        Err(error) => return tool_error(&error),
    };
    let song_unchanged = child.parametric_song_unchanged_from(&parent);
    let mut response = studio_creation_result("fork", &child, Some(&parent_link), args);
    if song_unchanged && response.get("isError").and_then(Value::as_bool) != Some(true) {
        response["structuredContent"]["sungMelodyUnchanged"] = json!(true);
        if let Some(text) = response["content"][0]["text"].as_str().map(str::to_owned) {
            response["content"][0]["text"] = json!(format!(
                "{text}\n\n{}",
                numinous_core::PARAMETRIC_SONG_UNCHANGED_NOTE
            ));
        }
    }
    response
}

fn studio_credit(args: &Value) -> Result<Option<&str>, &'static str> {
    args.get("credit")
        .map(|value| value.as_str().ok_or("Argument 'credit' must be a string."))
        .transpose()
}

fn studio_scale(value: Option<&str>) -> Result<numinous_core::StudioScale, String> {
    match value {
        Some(value) => numinous_core::StudioScale::parse(value).ok_or_else(|| {
            "Argument 'scale' must be continuous, chromatic, major, minor, or pentatonic."
                .to_string()
        }),
        None => Ok(numinous_core::StudioScale::Continuous),
    }
}

fn studio_preview_size(args: &Value) -> Result<(usize, usize), String> {
    let read = |name: &str, default: usize, maximum: usize| {
        let Some(value) = args.get(name) else {
            return Ok(default);
        };
        let value = value
            .as_u64()
            .and_then(|value| usize::try_from(value).ok())
            .ok_or_else(|| format!("Argument '{name}' must be a non-negative integer."))?;
        if !(2..=maximum).contains(&value) {
            return Err(format!(
                "Argument '{name}' must be an integer from 2 through {maximum}."
            ));
        }
        Ok(value)
    };
    Ok((
        read(
            "width",
            numinous_core::DEFAULT_PLOT_WIDTH,
            MAX_TOOL_WIDTH as usize,
        )?,
        read(
            "height",
            numinous_core::DEFAULT_PLOT_HEIGHT,
            MAX_TOOL_HEIGHT as usize,
        )?,
    ))
}

fn studio_creation_result(
    action: &str,
    creation: &numinous_core::StudioCreation,
    parent_link: Option<&str>,
    args: &Value,
) -> Value {
    let (width, height) = match studio_preview_size(args) {
        Ok(size) => size,
        Err(error) => return tool_error(&error),
    };
    let preview = match creation.plot_text(width, height) {
        Ok(preview) => preview,
        Err(error) if error.contains("undefined") => {
            return tool_error(&format!(
                "Cannot {action} this Studio creation: it is undefined across its saved range."
            ));
        }
        Err(error) => return tool_error(&error),
    };

    let num_file = creation.to_num_file();
    let link = creation.to_link();
    if link.chars().count() > numinous_core::MAX_JOURNAL_SUBJECT_CHARS {
        return tool_error("The canonical Studio link exceeds the journal subject bound.");
    }
    let capsule_format_version = num_file
        .lines()
        .next()
        .and_then(|header| header.strip_prefix("NUMINOUS_STUDIO "))
        .and_then(|version| version.parse::<u32>().ok())
        .unwrap_or(1);
    let verb = match action {
        "save" => "Saved",
        "open" => "Opened",
        "fork" => "Forked",
        _ => "Prepared",
    };
    let mut structured = json!({
        "schema": "numinous.studio-creation",
        "schemaVersion": 1,
        "action": action,
        "capsuleFormatVersion": capsule_format_version,
        "kind": creation.kind().name(),
        "expression": (creation.kind() != numinous_core::StudioKind::Parametric).then(|| {
            if creation.kind() == numinous_core::StudioKind::Program {
                creation.editor_source()
            } else {
                creation.source().to_string()
            }
        }),
        "expressions": (creation.kind() == numinous_core::StudioKind::Program)
            .then(|| creation.graph_sources()),
        "xExpression": (creation.kind() == numinous_core::StudioKind::Parametric).then(|| creation.source()),
        "yExpression": creation.second_source(),
        "xmin": (creation.kind() != numinous_core::StudioKind::Parametric).then(|| creation.xmin()),
        "xmax": (creation.kind() != numinous_core::StudioKind::Parametric).then(|| creation.xmax()),
        "ymin": creation.ymin(),
        "ymax": creation.ymax(),
        "reading": creation.reading().map(numinous_core::FieldReading::name),
        "tmin": (creation.kind() == numinous_core::StudioKind::Parametric).then(|| creation.xmin()),
        "tmax": (creation.kind() == numinous_core::StudioKind::Parametric).then(|| creation.xmax()),
        "a": creation.a(),
        "sliders": (!creation.sliders().is_empty()).then(|| sliders_json(creation.sliders())),
        "scale": (creation.kind() != numinous_core::StudioKind::Field).then(|| creation.scale().name()),
        "title": creation.title(),
        "author": creation.author(),
        "credit": creation.credit(),
        "era": creation.era().map(numinous_core::Era::name),
        "descends": creation.descends(),
        "numFile": num_file,
        "link": link,
        "journalSubject": link,
        "createdFile": false,
        "readHostFile": false,
        "containsHostPath": false,
        "preview": {
            "width": width,
            "height": height,
            "xmin": preview.xmin,
            "xmax": preview.xmax,
            "ymin": preview.ymin,
            "ymax": preview.ymax,
            "render": preview.text,
        }
    });
    if let Some(parent_link) = parent_link {
        structured["parentLink"] = json!(parent_link);
    }
    let closure = numinous_core::PathClosure::of(creation);
    if let Some(value) = closure_json(&closure) {
        structured["closure"] = value;
    }
    if let Some(tones) = closure.oscillator_tones() {
        structured["tones"] = tones_json(&tones);
    }
    if let Some(slope) = numinous_core::GraphSlope::of_creation(creation) {
        structured["slope"] = slope_json(&slope);
    } else if let Some(partial) = numinous_core::GraphPartial::of(creation) {
        structured["partial"] = partial_json(&partial.frequencies);
    }
    if let Some(partial) = numinous_core::HarmonicPartial::of(creation) {
        structured["partial"] = partial_json(&partial.frequencies);
    }
    let gaps = numinous_core::analyze_creation_gaps(creation, width);
    if let Some(gaps) = &gaps {
        structured["gaps"] = gaps_json(gaps);
    }
    attach_pattern(&mut structured, creation);
    if creation.kind() == numinous_core::StudioKind::Field {
        structured["field"] = json!({
            "reading": creation.reading().map(numinous_core::FieldReading::name),
            "complete": preview.field_unresolved == 0,
            "unresolved": preview.field_unresolved,
            "undefined": preview.field_undefined,
        });
    }
    // A kept creation that names no way onward is an archive entry, not a door.
    // Every other surface that hands a caller something already says what to do
    // with it: the room doorways name describe_room, the journal cue names
    // workspace. This says fork_creation, because continuing from a creation is
    // the one thing a caller can do after keeping it that they could not do
    // before, and it is what makes the capsule generative rather than stored.
    // It carries the capsule the caller already holds, so following it needs no
    // host file and invents no new state.
    structured["next"] = json!({
        "tool": "fork_creation",
        "arguments": { "parent": link },
    });
    let mut text = format!(
        "{verb} Studio creation as portable capsule data. No host file was read or created.\nForm: {}\nScale: {}\nLink: {}\n\n{}",
        creation.editor_source(),
        creation.scale().name(),
        creation.to_link(),
        preview.text
    );
    let closure_lines = closure.report_lines();
    if !closure_lines.is_empty() {
        text.push_str("\n\n");
        text.push_str(&closure_lines.join("\n"));
    }
    if let Some(tones) = closure.oscillator_tones() {
        text.push('\n');
        text.push_str(&tones.report_lines().join("\n"));
    }
    if let Some(slope) = numinous_core::GraphSlope::of_creation(creation) {
        text.push('\n');
        text.push_str(&slope.report_lines().join("\n"));
    } else if let Some(partial) = numinous_core::GraphPartial::of(creation) {
        text.push('\n');
        text.push_str(&partial.report_lines().join("\n"));
    }
    if let Some(partial) = numinous_core::HarmonicPartial::of(creation) {
        text.push('\n');
        text.push_str(&partial.report_lines().join("\n"));
    }
    if let Some(gaps) = &gaps
        && gaps.has_findings()
    {
        text.push('\n');
        text.push_str(&gaps.report_lines().join("\n"));
    }
    tool_structured(&text, structured)
}

fn closure_json(closure: &numinous_core::PathClosure) -> Option<Value> {
    match closure {
        numinous_core::PathClosure::Graph | numinous_core::PathClosure::Field => None,
        numinous_core::PathClosure::Unsupported => Some(json!({"kind": "unsupported"})),
        numinous_core::PathClosure::Voices(voices) => {
            let graphs: Vec<Value> = voices
                .voices
                .iter()
                .map(|voice| {
                    let mut item = json!({ "frequency": voice.frequency_text });
                    if let Some(cycles) = &voice.window_cycles {
                        item["windowCycles"] = json!(cycles);
                    }
                    item
                })
                .collect();
            let mut value = json!({
                "kind": "voices",
                "basis": "ideal",
                "commonPeriod": voices.period_text,
                "voices": graphs,
            });
            if let Some(window_is_period) = voices.window_is_common_period {
                value["windowIsCommonPeriod"] = json!(window_is_period);
            }
            if let Some(count) = voices.window_periods {
                value["windowPeriods"] = json!(count);
            }
            Some(value)
        }
        numinous_core::PathClosure::Periodic(periodic) => Some(json!({
            "kind": "periodic",
            "period": periodic.period_text,
            "xFrequency": periodic.x_frequency_text,
            "yFrequency": periodic.y_frequency_text,
            "xCycles": periodic.x_cycles,
            "yCycles": periodic.y_cycles,
            "windowPeriods": periodic.window_periods,
            "halfPeriod": checkpoint_json(&periodic.half_period),
            "windowEnd": checkpoint_json(&periodic.window_end),
        })),
        numinous_core::PathClosure::Aperiodic(aperiodic) => Some(json!({
            "kind": "aperiodic",
            "xFrequency": aperiodic.x_frequency_text,
            "yFrequency": aperiodic.y_frequency_text,
            "windowEnd": checkpoint_json(&aperiodic.window_end),
        })),
    }
}

fn partial_json(frequencies: &[numinous_core::OscillatorTone]) -> Value {
    let terms: Vec<Value> = frequencies
        .iter()
        .map(|tone| {
            let mut item = json!({ "frequency": tone.frequency_text });
            if let Some(hz) = tone.hz {
                item["hz"] = json!(hz);
            }
            item
        })
        .collect();
    json!({
        "basis": "sum",
        "terms": terms,
    })
}

fn slope_json(slope: &numinous_core::GraphSlope) -> Value {
    match slope {
        numinous_core::GraphSlope::Derivative(derivative) => json!({
            "kind": "derivative",
            "basis": "symbolic",
            "source": derivative.source,
        }),
        numinous_core::GraphSlope::Refused => json!({ "kind": "refused" }),
    }
}

fn tones_json(tones: &numinous_core::OscillatorTones) -> Value {
    let voices: Vec<Value> = tones
        .voices
        .iter()
        .map(|voice| {
            let mut item = json!({ "frequency": voice.frequency_text });
            if let Some(hz) = voice.hz {
                item["hz"] = json!(hz);
            }
            item
        })
        .collect();
    json!({
        "basis": "ideal",
        "referenceHz": tones.reference_hz,
        "voices": voices,
    })
}

fn checkpoint_json(checkpoint: &numinous_core::ClosureCheckpoint) -> Value {
    json!({
        "t": checkpoint.t,
        "positionReturns": checkpoint.position_returns,
        "stateReturns": checkpoint.state_returns,
    })
}

fn with_slider_args(mut arguments: Value, sliders: &[numinous_core::StudioSlider]) -> Value {
    if !sliders.is_empty() {
        arguments["sliders"] = sliders_json(sliders);
    }
    arguments
}

fn parse_sliders(args: &Value) -> Result<Vec<numinous_core::StudioSlider>, String> {
    let Some(value) = args.get("sliders") else {
        return Ok(Vec::new());
    };
    let Some(items) = value.as_array() else {
        return Err("Argument 'sliders' must be an array.".to_string());
    };
    items
        .iter()
        .map(|item| {
            if let Some(spec) = item.as_str() {
                return numinous_core::StudioSlider::from_spec(spec);
            }
            let Some(name) = item.get("name").and_then(Value::as_str) else {
                return Err("each slider needs a name".to_string());
            };
            let slider_value = item.get("value").and_then(Value::as_f64);
            let min = item.get("min").and_then(Value::as_f64);
            let max = item.get("max").and_then(Value::as_f64);
            match (slider_value, min, max) {
                (None, None, None) => numinous_core::StudioSlider::default_named(name),
                (Some(value), None, None) => numinous_core::StudioSlider::new(
                    name,
                    value,
                    numinous_core::DEFAULT_SLIDER_MIN,
                    numinous_core::DEFAULT_SLIDER_MAX,
                ),
                (None, Some(min), Some(max)) => numinous_core::StudioSlider::new(
                    name,
                    numinous_core::DEFAULT_SLIDER_VALUE,
                    min,
                    max,
                ),
                (Some(value), Some(min), Some(max)) => {
                    numinous_core::StudioSlider::new(name, value, min, max)
                }
                _ => Err("a slider needs both min and max, or neither".to_string()),
            }
        })
        .collect()
}

fn attach_pattern(structured: &mut Value, creation: &numinous_core::StudioCreation) {
    let pattern = creation.pattern_rows();
    if !pattern.is_empty() {
        structured["pattern"] = json!(pattern);
        if let Some(grid) = numinous_core::pattern_grid_text(&pattern) {
            structured["grid"] = json!(grid);
        }
    }
    if let Some(roll) = creation.piano_roll_text() {
        structured["roll"] = json!(roll);
    }
}

fn sliders_json(sliders: &[numinous_core::StudioSlider]) -> Value {
    Value::Array(
        sliders
            .iter()
            .map(|slider| {
                json!({
                    "name": slider.name(),
                    "value": slider.value(),
                    "min": slider.min(),
                    "max": slider.max(),
                })
            })
            .collect(),
    )
}

fn save_creation_next(arguments: Value) -> Value {
    // A plotted or sung experiment that names no way to keep it is a glance,
    // not a door. save_creation is the one thing a caller can do after making
    // that they could not do from the picture or the notes alone. The pointer
    // carries the expression and window already used, so following it needs
    // nothing remembered and invents no new experiment. Recipe lists and
    // errors do not get one: there is no experiment yet.
    json!({
        "tool": "save_creation",
        "arguments": arguments,
    })
}

/// Turn an agent's function into readable music and optional audio.
pub(super) fn sing_expression_tool(args: &Value) -> Value {
    let want_receipt = match encounter_request(args) {
        Ok(want) => want,
        Err(message) => return tool_error(&message),
    };
    let Some(source) = args.get("expr").and_then(Value::as_str) else {
        return tool_error("Missing required string argument 'expr'.");
    };
    let notes = match args.get("notes").and_then(Value::as_u64) {
        Some(notes @ 1..=64) => Some(notes as usize),
        Some(_) => return tool_error("Argument 'notes' must be an integer from 1 through 64."),
        None => None,
    };
    let sliders = match parse_sliders(args) {
        Ok(sliders) => sliders,
        Err(error) => return tool_error(&error),
    };
    let scale = match studio_scale(args.get("scale").and_then(Value::as_str)) {
        Ok(scale) => scale,
        Err(error) => return tool_error(&error),
    };
    let reading = match args.get("reading").and_then(Value::as_str) {
        None => None,
        Some(value) => match numinous_core::FieldReading::parse(value) {
            Some(reading) => Some(reading),
            None => return tool_error("Argument 'reading' must be phase, height, or zero."),
        },
    };
    let field_vocab = numinous_core::parse_field(source)
        .ok()
        .is_some_and(|expression| numinous_core::uses_field_vocabulary(&expression));
    if reading.is_some() && !field_vocab {
        return tool_error("reading is a field claim; this expression is not a field.");
    }
    let note_count = notes.unwrap_or(numinous_core::DEFAULT_MELODY_NOTES);
    let (spec, midi_spec, xmin, xmax, a, bound_sliders) = if source.contains('&') {
        let xmin = args
            .get("xmin")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_STUDIO_XMIN);
        let xmax = args
            .get("xmax")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_STUDIO_XMAX);
        let a = args
            .get("a")
            .and_then(Value::as_f64)
            .unwrap_or(numinous_core::DEFAULT_STUDIO_PARAMETER);
        let parts: Vec<String> = source
            .split('&')
            .map(|part| part.trim().to_string())
            .collect();
        let mut creation = match numinous_core::StudioCreation::new_program(parts, xmin, xmax, a) {
            Ok(creation) => creation,
            Err(error) => return tool_error(&error),
        };
        if !sliders.is_empty() {
            creation = match creation.with_sliders(sliders) {
                Ok(bound) => bound,
                Err(error) => return tool_error(&error),
            };
        }
        let creation = creation.with_scale(scale);
        let wav = creation.to_melody(note_count);
        if wav.notes.is_empty() {
            return tool_error("Nothing to sing: the function is undefined across this range.");
        }
        (
            wav,
            creation.to_midi_melody(note_count),
            creation.xmin(),
            creation.xmax(),
            creation.a(),
            creation.sliders().to_vec(),
        )
    } else {
        let mut request = match numinous_core::SingRequest::new(
            source,
            args.get("xmin").and_then(Value::as_f64),
            args.get("xmax").and_then(Value::as_f64),
            args.get("a").and_then(Value::as_f64),
            notes,
        ) {
            Ok(request) => request,
            Err(error) => return tool_error(&error.to_string()),
        };
        if let Some(reading) = reading {
            request = match request.with_reading(reading) {
                Ok(bound) => bound,
                Err(error) => return tool_error(&error.to_string()),
            };
        }
        if !sliders.is_empty() {
            request = match request.with_sliders(sliders) {
                Ok(bound) => bound,
                Err(error) => return tool_error(&error.to_string()),
            };
        }
        let spec = match request.execute_with_scale(scale) {
            Ok(spec) => spec,
            Err(numinous_core::StudioRequestError::Undefined) => {
                return tool_error("Nothing to sing: the function is undefined across this range.");
            }
            Err(error) => return tool_error(&error.to_string()),
        };
        (
            spec.clone(),
            spec,
            request.xmin(),
            request.xmax(),
            request.parameter(),
            request.sliders().to_vec(),
        )
    };
    let mut lines = vec![format!(
        "y = {source} as a melody on the {} scale: {:.1}s, {} notes. Each line names the step \
         taken to reach it: the size measured in cents, the equal-tempered \
         name when one is near enough, and the whole number ratio when one is, \
         with how far off it sits.",
        scale.name(),
        spec.duration,
        spec.notes.len()
    )];
    let mut steps = Vec::with_capacity(spec.notes.len().saturating_sub(1));
    for (i, note) in spec.notes.iter().enumerate() {
        let step = i
            .checked_sub(1)
            .and_then(|previous| spec.notes.get(previous))
            .and_then(|previous| {
                numinous_core::Interval::between(f64::from(previous.freq), f64::from(note.freq))
            });
        lines.push(format!(
            "  note {:>2}: {:>7.1} Hz ({:>3})  at {:>5.2}s{}",
            i + 1,
            note.freq,
            note_name(note.freq),
            note.start,
            match step.as_ref() {
                Some(step) => format!("  [{}]", step.describe()),
                None => String::new(),
            }
        ));
        if let Some(step) = step {
            steps.push(interval_value(&step));
        }
    }
    let audible = match audible::Wav::requested(args, &spec) {
        Ok(delivery) => delivery,
        Err(message) => return tool_error(&message),
    };
    let midi = match audible::midi_requested(args) {
        Ok(true) => match audible::midi_block(&midi_spec) {
            Ok(rendered) => Some(rendered),
            Err(message) => return tool_error(&message),
        },
        Ok(false) => None,
        Err(message) => return tool_error(&message),
    };
    let musicxml = match audible::musicxml_requested(args) {
        Ok(true) => match audible::musicxml_block(&midi_spec, Some(source)) {
            Ok(rendered) => Some(rendered),
            Err(message) => return tool_error(&message),
        },
        Ok(false) => None,
        Err(message) => return tool_error(&message),
    };
    if let Some(notice) = audible.notice() {
        lines.push(notice.to_owned());
    }
    if audible.is_attached() {
        lines.push(
            "A WAV of this melody follows as an audio attachment. It is \
             the only part of this reply that is not a description of the \
             melody, and it is a sound sent rather than a sound heard: \
             whether your client can surface it is its answer to give."
                .to_string(),
        );
    }
    if midi.is_some() {
        lines.push(
            "A Standard MIDI File of this melody follows as a resource. It \
             is 12-TET keys plus pitch bend of leftover cents, not the native \
             frequencies."
                .to_string(),
        );
    }
    if musicxml.is_some() {
        lines.push(
            "A MusicXML 4.0 score of this melody follows as a resource. It \
             uses a 4/4 120 BPM staff with fractional semitone alters for \
             microtonal steps."
                .to_string(),
        );
    }
    let mut structured = json!({
        "expr": source,
        "scale": scale.name(),
        "duration_seconds": spec.duration,
        "notes": spec.notes.iter().enumerate().map(|(index, note)| json!({
            "index": index + 1,
            "frequency_hz": note.freq,
            "name": note_name(note.freq),
            "start_seconds": note.start,
            "duration_seconds": note.dur,
            "amplitude": note.amp,
        })).collect::<Vec<_>>(),
        "steps": steps,
        "audio": audible.descriptor(),
        "audioOmission": audible.omission(),
        "midi": midi.as_ref().map(|(_, described)| described.clone()),
        "musicxml": musicxml.as_ref().map(|(_, described)| described.clone()),
    });
    if !bound_sliders.is_empty() {
        structured["sliders"] = sliders_json(&bound_sliders);
    }
    if !field_vocab {
        let gaps = if source.contains('&') {
            let parts: Vec<String> = source
                .split('&')
                .map(|part| part.trim().to_string())
                .collect();
            numinous_core::StudioCreation::new_program(parts, xmin, xmax, a)
                .ok()
                .and_then(|creation| {
                    if bound_sliders.is_empty() {
                        Some(creation)
                    } else {
                        creation.with_sliders(bound_sliders.clone()).ok()
                    }
                })
                .and_then(|creation| numinous_core::analyze_creation_gaps(&creation, note_count))
        } else {
            numinous_core::parse(source).ok().map(|expr| {
                numinous_core::analyze_graph_gaps(&expr, xmin, xmax, note_count, a, &bound_sliders)
            })
        };
        if let Some(gaps) = gaps {
            structured["gaps"] = gaps_json(&gaps);
            if gaps.has_findings() {
                lines.extend(gaps.report_lines());
            }
        }
    }
    if field_vocab {
        let stored = reading.unwrap_or_default();
        structured["reading"] = json!(stored.name());
        structured["next"] = save_creation_next(with_slider_args(
            json!({
                "expr": source,
                "xmin": xmin,
                "xmax": xmax,
                "ymin": numinous_core::DEFAULT_FIELD_MIN,
                "ymax": numinous_core::DEFAULT_FIELD_MAX,
                "a": a,
                "reading": stored.name(),
            }),
            &bound_sliders,
        ));
    } else {
        structured["next"] = save_creation_next(with_slider_args(
            json!({
                "expr": source,
                "xmin": xmin,
                "xmax": xmax,
                "a": a,
                "scale": scale.name(),
            }),
            &bound_sliders,
        ));
    }
    if want_receipt {
        let audio_asked = args.get("audio").and_then(Value::as_bool).unwrap_or(false);
        let action = encounter_sing_action(
            source,
            xmin,
            xmax,
            a,
            notes.unwrap_or(numinous_core::DEFAULT_MELODY_NOTES) as u64,
            scale,
            audio_asked,
        );
        let result = encounter_sing_result(
            source,
            spec.duration.into(),
            spec.notes.len() as u64,
            structured
                .get("audio")
                .and_then(|value| value.get("encodedBytes"))
                .and_then(Value::as_u64),
        );
        match issue_receipt(
            numinous_core::EncounterTool::SingExpression,
            &action.canonical_bytes(),
            &result.canonical_bytes(),
        ) {
            Ok(receipt) => {
                structured["encounter"] = receipt_json(&receipt, sing_action_json(&action))
            }
            Err(message) => return tool_error(&message),
        }
        lines.push("Encounter receipt attached.".to_string());
    }
    let result = tool_structured(&lines.join("\n"), structured);
    let result = audible.attach(result);
    let result = match midi {
        Some((block, _)) => audible::attach(result, block),
        None => result,
    };
    match musicxml {
        Some((block, _)) => audible::attach(result, block),
        None => result,
    }
}

/// Project one core discontinuity analysis into structured MCP evidence.
fn gaps_json(analysis: &numinous_core::GapAnalysis) -> Value {
    let witnesses: Vec<Value> = analysis
        .discontinuities
        .iter()
        .map(|item| match *item {
            numinous_core::IntervalDiscontinuity::CertifiedPole {
                root,
                interval_index,
                x_left,
                x_right,
            } => json!({
                "kind": item.kind_name(),
                "root": root,
                "intervalIndex": interval_index,
                "xLeft": x_left,
                "xRight": x_right,
            }),
            numinous_core::IntervalDiscontinuity::RemovableExcludedPoint {
                root,
                interval_index,
                x_left,
                x_right,
            } => json!({
                "kind": item.kind_name(),
                "root": root,
                "intervalIndex": interval_index,
                "xLeft": x_left,
                "xRight": x_right,
            }),
            numinous_core::IntervalDiscontinuity::Unresolved {
                interval_index,
                x_left,
                x_right,
                reason,
            } => json!({
                "kind": item.kind_name(),
                "intervalIndex": interval_index,
                "xLeft": x_left,
                "xRight": x_right,
                "reason": reason,
            }),
            numinous_core::IntervalDiscontinuity::Continuous {
                interval_index,
                x_left,
                x_right,
            } => json!({
                "kind": item.kind_name(),
                "intervalIndex": interval_index,
                "xLeft": x_left,
                "xRight": x_right,
            }),
        })
        .collect();
    json!({
        "poles": analysis.pole_count(),
        "excludedPoints": analysis.excluded_point_count(),
        "unresolved": analysis.unresolved_count(),
        "sampleCount": analysis.sample_count,
        "range": {
            "xmin": analysis.xmin,
            "xmax": analysis.xmax,
        },
        "witnesses": witnesses,
    })
}

/// Project one measured step between notes into typed evidence.
fn interval_value(step: &numinous_core::Interval) -> Value {
    json!({
        "cents": (step.cents * 10.0).round() / 10.0,
        "direction": step.direction.label(),
        "name": step.name,
        "ratio": step.ratio.map(|ratio| json!({
            "numerator": ratio.numerator,
            "denominator": ratio.denominator,
            "centsOff": ratio.cents_off,
        })),
    })
}

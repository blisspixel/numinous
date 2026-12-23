use super::{
    Expr, FieldReading, MAX_CREDIT_CHARS, MAX_EUCLID_STEPS, MAX_EXPR_TOKENS, MAX_MELODY_NOTES,
    MAX_META_TEXT_CHARS, MAX_PARSE_DEPTH, MAX_STUDIO_SOURCE_CHARS, STUDIO_EXPERIMENTS,
    STUDIO_RECIPES, StudioCreation, StudioKind, StudioProgram, StudioScale,
    adjacent_construction_creation, adjacent_studio_experiment, eval, eval_named,
    first_studio_construction, is_returning_home_transfer, parse, piano_roll_text,
    returning_home_transfer, studio_auto_recipe, studio_construction_family, studio_experiment,
    studio_experiment_matching, studio_experiment_meta, studio_experiments_in, studio_recipe,
    studio_recipe_count, to_melody, to_melody_with_scale, to_melody_with_scale_named,
    uses_field_vocabulary,
};
use super::{eval_field, parse_field};
use crate::complex::Complex;

#[test]
fn the_curve_grammar_still_refuses_every_field_name() {
    for source in [
        "y", "z", "i", "re(x)", "im(x)", "arg(x)", "conj(x)", "z^2 - 1",
    ] {
        let error = parse(source).expect_err("curve grammar rejects a field name");
        assert!(
            error.contains("unknown"),
            "{source} gave the wrong diagnostic: {error}"
        );
    }
}

#[test]
fn curated_curves_keep_their_meaning_in_the_field_grammar() {
    for source in STUDIO_RECIPES {
        let curve = parse(source).expect("recipe parses as a curve");
        let field = parse_field(source).expect("recipe parses as a field too");
        assert_eq!(curve, field, "{source} changed meaning between grammars");
    }
}

#[test]
fn a_bare_unknown_name_is_not_a_finished_creation() {
    for source in ["zzzzz", "  zzzzz  ", "((zzzzz))", "sin", "foo"] {
        for parser in [parse, parse_field] {
            let error = parser(source).expect_err("a bare name must be refused");
            assert!(error.contains("unknown name"), "{source}: {error}");
            if source.trim().contains("zzzzz") {
                assert!(error.contains("named slider"));
                let column = source.find("zzzzz").unwrap() + 1;
                assert!(error.contains(&format!("column {column};")));
            }
        }
        assert!(StudioCreation::new(source, -1.0, 1.0, 1.0).is_err());
    }
    for source in [
        "x",
        "t",
        "a",
        "pi",
        "e",
        "1",
        "sin(a*x)",
        "sin(b*x)",
        "b*x",
        "euclid(3,8)",
        "pat(x..x..x.)",
        "note(\"c e g\")",
    ] {
        parse(source).unwrap_or_else(|error| panic!("{source}: {error}"));
    }
    for source in ["z", "y", "i", "abs(z)", "b*z"] {
        parse_field(source).expect("field vocabulary and parameters still work");
    }
}

#[test]
fn a_field_reads_the_point_its_coordinates_and_the_imaginary_unit() {
    let z = Complex::new(3.0, -4.0);
    assert_eq!(eval_field(&parse_field("z").unwrap(), z, 0.0), z);
    assert_eq!(
        eval_field(&parse_field("x").unwrap(), z, 0.0),
        Complex::real(3.0)
    );
    assert_eq!(
        eval_field(&parse_field("y").unwrap(), z, 0.0),
        Complex::real(-4.0)
    );
    assert_eq!(eval_field(&parse_field("i").unwrap(), z, 0.0), Complex::I);
    assert_eq!(
        eval_field(&parse_field("a").unwrap(), z, 2.5),
        Complex::real(2.5)
    );
    assert_eq!(
        eval_field(&parse_field("x + i*y").unwrap(), z, 0.0),
        z,
        "the coordinates rebuild the point"
    );
}

#[test]
fn a_field_lands_exactly_on_its_zeros() {
    let expr = parse_field("z^2 - 1").expect("parses");
    assert_eq!(eval_field(&expr, Complex::ONE, 0.0), Complex::ZERO);
    assert_eq!(eval_field(&expr, Complex::real(-1.0), 0.0), Complex::ZERO);
    assert_eq!(
        eval_field(&expr, Complex::ZERO, 0.0),
        Complex::real(-1.0),
        "the origin is not a zero of this one"
    );
}

#[test]
fn a_pole_is_reported_as_a_pole_rather_than_as_an_undefined_sample() {
    let expr = parse_field("(z^2 - 1)/(z^2 + 1)").expect("parses");
    let at_pole = eval_field(&expr, Complex::I, 0.0);
    assert!(!at_pole.is_finite());
    assert!(!at_pole.is_nan(), "a pole has a size, not no answer");
    assert_eq!(eval_field(&expr, Complex::ONE, 0.0), Complex::ZERO);
}

#[test]
fn reading_a_value_apart_and_back_together_returns_it() {
    let z = Complex::new(0.75, -1.5);
    let expr = parse_field("re(z) + i*im(z)").expect("parses");
    assert_eq!(eval_field(&expr, z, 0.0), z);
    assert_eq!(
        eval_field(&parse_field("conj(z)").unwrap(), z, 0.0),
        z.conj()
    );
    let angle = eval_field(&parse_field("arg(z)").unwrap(), z, 0.0);
    assert!((angle.re - z.arg()).abs() < 1e-15);
    assert!(angle.is_real());
}

#[test]
fn the_functions_the_line_owns_refuse_a_point_off_it() {
    let off_axis = Complex::new(1.5, 0.5);
    for source in [
        "floor(z)",
        "mod(z, 2)",
        "min(z, 1)",
        "max(z, 1)",
        "euclid(z, 8)",
    ] {
        let expr = parse_field(source).expect("parses");
        assert!(
            eval_field(&expr, off_axis, 0.0).is_nan(),
            "{source} answered for a point off the real line"
        );
        assert!(
            !eval_field(&expr, Complex::real(1.5), 0.0).is_nan(),
            "{source} refused a point on the real line"
        );
    }
}

#[test]
fn a_real_valued_field_stays_on_the_axis_so_its_zero_set_is_a_boundary() {
    let expr = parse_field("x^2 + y^2 - 1").expect("parses");
    for point in [
        Complex::new(0.0, 0.0),
        Complex::new(2.0, 0.0),
        Complex::new(0.3, -0.9),
    ] {
        assert!(eval_field(&expr, point, 0.0).is_real());
    }
    assert_eq!(
        eval_field(&expr, Complex::new(0.0, 0.0), 0.0),
        Complex::real(-1.0)
    );
    assert_eq!(eval_field(&expr, Complex::ONE, 0.0), Complex::ZERO);
    assert!(eval_field(&expr, Complex::new(2.0, 0.0), 0.0).re > 0.0);
}

#[test]
fn a_field_expression_is_held_to_the_same_bounds_as_a_curve() {
    let deep = "sin(".repeat(MAX_PARSE_DEPTH + 2) + "z" + &")".repeat(MAX_PARSE_DEPTH + 2);
    assert!(parse_field(&deep).is_err());
    let wide = vec!["z"; MAX_EXPR_TOKENS + 1].join("+");
    assert!(parse_field(&wide).is_err());
}

#[test]
fn curated_recipes_parse_and_auto_walk_is_deterministic() {
    assert!(studio_recipe_count() >= 16);
    for (index, source) in STUDIO_RECIPES.iter().enumerate() {
        let expr = parse(source).unwrap_or_else(|e| panic!("recipe {index}: {e}"));
        let _ = eval(&expr, 0.5, 1.0);
        assert_eq!(studio_recipe(index as u64), *source);
    }
    assert_eq!(
        studio_recipe(studio_recipe_count() as u64),
        STUDIO_RECIPES[0]
    );
    assert_eq!(studio_auto_recipe(3, 0), studio_recipe(3));
    assert_eq!(studio_auto_recipe(3, 1), studio_recipe(4));
    assert_eq!(
        studio_auto_recipe(3, studio_recipe_count() as u64),
        studio_recipe(3)
    );
}

#[test]
fn bundled_studio_experiments_parse_keep_lineage_and_open_by_id() {
    assert_eq!(STUDIO_EXPERIMENTS.len(), 22);
    let full = studio_experiment("full-return").expect("full-return");
    assert_eq!(full.title(), Some("A full return"));
    assert_eq!(full.kind(), StudioKind::Parametric);
    assert_eq!(full.source(), "cos(2*pi*t)");
    assert_eq!(full.second_source(), Some("sin(2*pi*(17/12)*t)"));
    assert_eq!((full.xmin(), full.xmax(), full.a()), (0.0, 12.0, 1.0));
    assert_eq!(
        studio_experiment("experiment:full-return").expect("prefixed"),
        full
    );
    assert_eq!(
        StudioCreation::from_capsule("full-return").expect("capsule id"),
        full
    );

    let almost = studio_experiment("almost-home").expect("almost-home");
    assert_eq!(almost.title(), Some("Almost home"));
    let parent = full.to_link();
    assert_eq!(almost.descends(), Some(parent.as_str()));
    assert!(
        studio_experiment_meta("almost-home")
            .expect("meta")
            .invitation
            .contains("Compare its formula")
    );

    let same = studio_experiment("same-place").expect("same-place");
    assert_eq!(same.title(), Some("Same place, another direction"));
    assert!(same.descends().is_none());

    let transfer = studio_experiment("another-ratio").expect("another-ratio");
    assert_eq!(transfer.title(), Some("Another ratio"));
    assert_eq!(transfer.source(), "cos(2*pi*t)");
    assert_eq!(transfer.second_source(), Some("sin(2*pi*t)"));
    assert!(!transfer.source().contains("8/5"));
    assert!(!transfer.second_source().unwrap().contains("8/5"));
    assert!(transfer.descends().is_none());
    assert!(
        studio_experiment_meta("another-ratio")
            .expect("meta")
            .invitation
            .contains("Change one frequency")
    );
    assert!(
        !studio_experiment_meta("another-ratio")
            .expect("meta")
            .invitation
            .contains("8/5")
    );

    let ellipse = studio_experiment("circle-to-ellipse").expect("circle-to-ellipse");
    assert_eq!(ellipse.title(), Some("Circle to ellipse"));
    assert_eq!(ellipse.source(), "a*cos(t)");
    assert_eq!(ellipse.second_source(), Some("sin(t)"));
    let uniform = studio_experiment("uniform-circle").expect("uniform-circle");
    assert_eq!(uniform.title(), Some("Uniform circle"));
    assert_eq!(uniform.second_source(), Some("a*sin(t)"));
    assert_eq!(
        studio_experiment_meta("circle-to-ellipse")
            .expect("meta")
            .family,
        "shape-and-scale"
    );

    let home = studio_experiments_in(Some("returning-home")).expect("home family");
    assert_eq!(home.len(), 4);
    assert!(
        home.iter()
            .all(|experiment| experiment.family == "returning-home")
    );
    let shapes = studio_experiments_in(Some("shape-and-scale")).expect("shape family");
    assert_eq!(shapes.len(), 2);
    let readings = studio_experiments_in(Some("three-readings")).expect("readings family");
    assert_eq!(readings.len(), 4);
    let knobs = studio_experiments_in(Some("named-sliders")).expect("slider family");
    assert_eq!(knobs.len(), 2);
    let overlay = studio_experiments_in(Some("overlay")).expect("overlay family");
    assert_eq!(overlay.len(), 2);
    let euclidean = studio_experiments_in(Some("euclidean")).expect("euclidean family");
    assert_eq!(euclidean.len(), 2);
    let tresillo = studio_experiment("tresillo").expect("tresillo");
    assert_eq!(tresillo.source(), "euclid(3,8)");
    assert_eq!(tresillo.xmin(), 0.0);
    assert_eq!(tresillo.xmax(), 8.0);
    assert_eq!(tresillo.title(), Some("Tresillo"));
    let against = studio_experiment("three-against-five").expect("three-against-five");
    assert_eq!(against.kind(), StudioKind::Program);
    assert_eq!(against.editor_source(), "euclid(3,8) & euclid(5,8)");
    let voices = studio_experiments_in(Some("two-voices")).expect("voices family");
    assert_eq!(voices.len(), 3);
    let closing = studio_experiment("closing-voices").expect("closing-voices");
    assert_eq!(closing.kind(), StudioKind::Program);
    assert_eq!(closing.editor_source(), "cos(2*pi*x) & sin(2*pi*(17/12)*x)");
    assert_eq!(closing.xmin(), 0.0);
    assert_eq!(closing.xmax(), 12.0);
    let wandering = studio_experiment("wandering-voices").expect("wandering-voices");
    assert_eq!(wandering.kind(), StudioKind::Program);
    assert!(wandering.editor_source().contains("sqrt(2)"));
    let shorter = studio_experiment("shorter-window").expect("shorter-window");
    assert_eq!(shorter.kind(), StudioKind::Program);
    assert_eq!(shorter.editor_source(), "cos(2*pi*x) & sin(2*pi*(17/12)*x)");
    assert_eq!((shorter.xmin(), shorter.xmax()), (0.0, 1.0));
    let notes = studio_experiments_in(Some("notes")).expect("notes family");
    assert_eq!(notes.len(), 2);
    let triad = studio_experiment("major-triad").expect("major-triad");
    assert_eq!(triad.source(), "note(\"c e g\")");
    assert_eq!((triad.xmin(), triad.xmax()), (0.0, 3.0));
    let climb = studio_experiment("octave-climb").expect("octave-climb");
    assert_eq!(climb.source(), "note(\"c e g c5\")");
    assert_eq!((climb.xmin(), climb.xmax()), (0.0, 4.0));
    let sampling = studio_experiments_in(Some("sampling")).expect("sampling family");
    assert_eq!(sampling.len(), 1);
    let child = against.fork(None, Some("Remix"), None).expect("fork");
    assert_eq!(child.kind(), StudioKind::Program);
    assert_eq!(child.editor_source(), "euclid(3,8) & euclid(5,8)");
    let parts = studio_experiment("the-parts").expect("the-parts");
    assert_eq!(parts.kind(), StudioKind::Program);
    assert_eq!(parts.editor_source(), "sin(x) & cos(x)");
    assert!(parts.to_num_file().starts_with("NUMINOUS_STUDIO 7\n"));
    let sum = studio_experiment("the-sum").expect("the-sum");
    assert_eq!(sum.extra_sources().len(), 2);
    assert_eq!(
        studio_experiment_matching(&parts).map(|experiment| experiment.id),
        Some("the-parts")
    );
    assert_eq!(
        studio_experiment_matching(&sum).map(|experiment| experiment.id),
        Some("the-sum")
    );
    let plot = sum.plot_text(48, 16).expect("sum plot");
    assert!(plot.text.contains('#'));
    assert!(plot.text.contains('*'));
    assert!(plot.text.contains('+'));
    let extra = studio_experiment("extra-knob").expect("extra-knob");
    assert_eq!(extra.title(), Some("An extra knob"));
    assert_eq!(extra.source(), "sin(a*x) + b");
    assert_eq!(extra.sliders().len(), 1);
    assert_eq!(extra.sliders()[0].name(), "b");
    assert!(extra.to_num_file().starts_with("NUMINOUS_STUDIO 6\n"));
    let ratio = studio_experiment("live-ratio").expect("live-ratio");
    assert_eq!(ratio.title(), Some("A live ratio"));
    assert_eq!(ratio.source(), "cos(2*pi*p*t)");
    assert_eq!(ratio.second_source(), Some("sin(2*pi*q*t)"));
    assert_eq!(ratio.sliders()[0].name(), "p");
    assert_eq!(ratio.sliders()[0].value(), 3.0);
    assert_eq!(ratio.sliders()[1].name(), "q");
    assert_eq!(ratio.sliders()[1].value(), 2.0);
    match crate::path_closure::PathClosure::of(&ratio) {
        crate::path_closure::PathClosure::Periodic(periodic) => {
            assert_eq!(periodic.period_text, "1");
        }
        other => panic!("live-ratio should close: {other:?}"),
    }
    assert_eq!(
        studio_experiment("the-circle").expect("circle").reading(),
        Some(FieldReading::Zero)
    );
    assert_eq!(
        studio_experiment("the-bowl").expect("bowl").reading(),
        Some(FieldReading::Height)
    );
    assert!(studio_experiments_in(Some("no-such-family")).is_err());

    assert!(studio_experiment("missing").is_none());
    assert!(StudioCreation::from_capsule("docs/experiments/full-return.num").is_err());

    assert_eq!(
        studio_construction_family("lissajous"),
        Some("returning-home")
    );
    assert_eq!(studio_construction_family("times-tables"), None);
    assert_eq!(
        first_studio_construction("lissajous").map(|experiment| experiment.id),
        Some("full-return")
    );
    assert_eq!(
        studio_experiment_matching(&full).map(|experiment| experiment.id),
        Some("full-return")
    );
    assert_eq!(
        adjacent_studio_experiment("full-return", 1).map(|experiment| experiment.id),
        Some("almost-home")
    );
    assert_eq!(
        adjacent_studio_experiment("almost-home", 1).map(|experiment| experiment.id),
        Some("same-place")
    );
    assert_eq!(
        adjacent_studio_experiment("same-place", 1).map(|experiment| experiment.id),
        Some("another-ratio")
    );
    assert_eq!(
        adjacent_studio_experiment("another-ratio", 1).map(|experiment| experiment.id),
        Some("closing-voices")
    );
    assert_eq!(
        adjacent_studio_experiment("closing-voices", -1).map(|experiment| experiment.id),
        Some("another-ratio")
    );
    assert_eq!(
        adjacent_studio_experiment("closing-voices", 1).map(|experiment| experiment.id),
        Some("shorter-window")
    );
    assert_eq!(
        adjacent_studio_experiment("shorter-window", 1).map(|experiment| experiment.id),
        Some("wandering-voices")
    );
    assert!(adjacent_studio_experiment("wandering-voices", 1).is_none());
    assert!(adjacent_studio_experiment("full-return", -1).is_none());
    assert_eq!(
        adjacent_studio_experiment("same-place", -1).map(|experiment| experiment.id),
        Some("almost-home")
    );
    assert_eq!(
        adjacent_studio_experiment("another-ratio", -1).map(|experiment| experiment.id),
        Some("same-place")
    );
    assert!(adjacent_studio_experiment("circle-to-ellipse", 1).is_some());
    assert!(adjacent_studio_experiment("uniform-circle", 1).is_none());

    let transfer = returning_home_transfer();
    assert_eq!(transfer, studio_experiment("another-ratio").expect("id"));
    assert!(is_returning_home_transfer(&transfer));
    let from_same = adjacent_construction_creation(&same, 1).expect("transfer");
    assert!(is_returning_home_transfer(&from_same));
    let back = adjacent_construction_creation(&from_same, -1).expect("same-place");
    assert_eq!(back.title(), Some("Same place, another direction"));
    let voices = adjacent_construction_creation(&from_same, 1).expect("closing-voices");
    assert_eq!(voices.title(), Some("Closing voices"));
    assert_eq!(
        studio_experiment_matching(&voices).map(|experiment| experiment.id),
        Some("closing-voices")
    );
    let shorter = adjacent_construction_creation(&voices, 1).expect("shorter-window");
    assert_eq!(shorter.title(), Some("A shorter window"));
    let wandering = adjacent_construction_creation(&shorter, 1).expect("wandering-voices");
    assert_eq!(wandering.title(), Some("Wandering voices"));
    assert_eq!(
        studio_experiment_matching(&wandering).map(|experiment| experiment.id),
        Some("wandering-voices")
    );
    assert!(adjacent_construction_creation(&wandering, 1).is_none());
    assert_eq!(
        crate::PathClosure::of(&transfer).status_caption(),
        Some("PERIOD 1".to_string())
    );
    let edited = StudioCreation::new_parametric("cos(2*pi*t)", "sin(2*pi*(8/5)*t)", 0.0, 5.0, 1.0)
        .expect("player-typed ratio");
    assert!(!is_returning_home_transfer(&edited));
    assert!(adjacent_construction_creation(&edited, 1).is_none());
    assert!(adjacent_construction_creation(&edited, -1).is_none());
}

#[test]
fn same_song_twice_shares_nine_notes_and_splits_at_the_probe() {
    let song = studio_experiment("same-song").expect("same-song");
    assert_eq!(song.title(), Some("Same song twice"));
    assert_eq!(song.kind(), StudioKind::Program);
    assert_eq!(song.editor_source(), "sin(x) & sin(9*x)");
    assert_eq!(song.xmin(), 0.0);
    assert!((song.xmax() - std::f64::consts::TAU).abs() < 1e-12);
    let meta = studio_experiment_meta("same-song").expect("meta");
    assert_eq!(meta.family, "sampling");
    assert!(meta.invitation.contains("nine"));
    assert!(meta.invitation.contains("seventeen"));
    assert!(meta.invitation.contains("fourth"));
    assert!(adjacent_studio_experiment("same-song", 1).is_none());
    assert!(adjacent_studio_experiment("same-song", -1).is_none());
    // sin(x) carries no factor of pi, so the oscillator reading abstains.
    // The lesson is the sample list.
    assert!(matches!(
        crate::PathClosure::of(&song),
        crate::PathClosure::Graph
    ));

    let slow = parse("sin(x)").expect("sin");
    let fast = parse("sin(9*x)").expect("sin9");
    for k in 0..=8 {
        let x = std::f64::consts::PI * f64::from(k) / 4.0;
        let slow_y = eval(&slow, x, 1.0);
        let fast_y = eval(&fast, x, 1.0);
        assert!(
            (slow_y - crate::fmath::sin(x)).abs() < 1e-12,
            "sin grid {k}: {slow_y}"
        );
        assert!(
            (fast_y - crate::fmath::sin(9.0 * x)).abs() < 1e-12,
            "sin9 grid {k}: {fast_y}"
        );
        assert!(
            (slow_y - fast_y).abs() < 1e-9,
            "shared sample {k}: {slow_y} vs {fast_y}"
        );
    }
    let probe_x = 3.0 * std::f64::consts::PI / 8.0;
    let probe_slow = eval(&slow, probe_x, 1.0);
    let probe_fast = eval(&fast, probe_x, 1.0);
    assert!(probe_slow > 0.9, "{probe_slow}");
    assert!(probe_fast < -0.9, "{probe_fast}");
    assert!((probe_slow + probe_fast).abs() < 1e-9);

    let nine = song.to_melody(9);
    assert_eq!(nine.notes.len(), 18);
    for pair in nine.notes.chunks(2) {
        assert_eq!(pair.len(), 2);
        assert_eq!(pair[0].start, pair[1].start);
        assert_eq!(pair[0].dur, pair[1].dur);
        assert!(
            (pair[0].freq - pair[1].freq).abs() < 1e-3,
            "nine-note pair {} vs {}",
            pair[0].freq,
            pair[1].freq
        );
    }

    let denom = 16.0;
    let sampled = song.xmin() + (song.xmax() - song.xmin()) * 3.0 / denom;
    assert!((sampled - probe_x).abs() < 1e-9);
    let lead = to_melody(&slow, song.xmin(), song.xmax(), 17, song.a());
    let seventeen = song.to_melody(17);
    assert_eq!(seventeen.notes.len(), 34);
    let heard = &seventeen.notes[6];
    let other = &seventeen.notes[7];
    assert_eq!(heard.start, other.start);
    assert!((heard.freq - lead.notes[3].freq).abs() < 1e-3);
    assert!(
        heard.freq > other.freq + 100.0,
        "probe pitches {} and {}",
        heard.freq,
        other.freq
    );
    let midi = song.to_midi_melody(17);
    assert_eq!(midi.notes.len(), 17);
    assert!((midi.notes[3].freq - lead.notes[3].freq).abs() < 1e-3);

    let ordinary = song.to_melody(crate::DEFAULT_MELODY_NOTES);
    assert_eq!(crate::DEFAULT_MELODY_NOTES, 32);
    assert!(
        ordinary
            .notes
            .chunks(2)
            .any(|pair| pair.len() == 2 && (pair[0].freq - pair[1].freq).abs() > 1.0),
        "the default 32-note melody already separates the curves"
    );
}

fn at(source: &str, x: f64) -> f64 {
    eval(&parse(source).expect("parse"), x, 0.0)
}

#[test]
fn to_melody_bounds_a_hostile_note_count() {
    // A huge `notes` (from a hostile CLI --notes) would otherwise drive an
    // unbounded sample allocation; it must clamp, while still making music.
    let expr = parse("x").expect("parses");
    let spec = to_melody(&expr, 0.0, 1.0, usize::MAX, 0.0);
    assert!(spec.notes.len() <= MAX_MELODY_NOTES);
    assert!(!spec.notes.is_empty());
}

#[test]
fn to_melody_keeps_extreme_finite_ranges_finite() {
    let source = format!("x*{}", f64::MAX);
    let expr = parse(&source).expect("extreme finite expression parses");
    let spec = to_melody(&expr, -1.0, 1.0, 32, 0.0);

    assert_eq!(spec.notes.len(), 32);
    assert!(spec.notes.iter().all(|note| note.freq.is_finite()));
    assert!(spec.render(16_000).iter().all(|sample| sample.is_finite()));
}

#[test]
fn deeply_nested_input_is_rejected_not_overflowed() {
    // A crafted expression must never reach the stack limit: a Rust stack
    // overflow aborts the process uncatchably, and this parser is live on
    // the MCP surface (plot_expression, sing_expression). Each of the
    // three nesting operators is checked.
    for opener in ["(", "-", "0^"] {
        let deep = opener.repeat(MAX_PARSE_DEPTH + 50);
        let source = format!("{deep}1{}", ")".repeat(MAX_PARSE_DEPTH + 50));
        let err = parse(&source).expect_err("deep nesting must error, not crash");
        assert!(
            err.contains("deep") || err.contains("token"),
            "guides the caller: {err}"
        );
    }
}

#[test]
fn a_flood_of_tokens_is_rejected_at_the_door() {
    // A long-but-flat expression cannot overflow the stack, but it can
    // build a giant AST; the token cap bounds it before any descent.
    let flat = "1+".repeat(MAX_EXPR_TOKENS);
    let err = parse(&flat).expect_err("too many tokens must error");
    assert!(err.contains("token"), "names the limit: {err}");
}

#[test]
fn ordinary_nesting_still_parses() {
    // The guard must not bite real formulas: a dozen levels is plenty of
    // headroom for anything a human or agent actually writes.
    assert!((at("sin(cos(((x + 1) * 2) - 3))", 0.0)).is_finite());
    assert!((at("-(-(-(-(x))))", 5.0) - 5.0).abs() < 1e-9);
}

#[test]
fn arithmetic_and_precedence() {
    assert!((at("2 + 3 * 4", 0.0) - 14.0).abs() < 1e-9);
    assert!((at("(2 + 3) * 4", 0.0) - 20.0).abs() < 1e-9);
    assert!((at("2 - 3 - 4", 0.0) - -5.0).abs() < 1e-9); // left associative
}

#[test]
fn power_is_right_associative() {
    assert!((at("2 ^ 3 ^ 2", 0.0) - 512.0).abs() < 1e-9); // 2^(3^2)
}

#[test]
fn variable_and_unary_minus() {
    assert!((at("x^2", 3.0) - 9.0).abs() < 1e-9);
    assert!((at("-x + 1", 4.0) - -3.0).abs() < 1e-9);
}

#[test]
fn exponentiation_binds_before_conventional_unary_minus() {
    assert!((at("-x^2", 3.0) + 9.0).abs() < 1e-9);
    assert!((at("(-x)^2", 3.0) - 9.0).abs() < 1e-9);
    assert!((at("2^-2", 0.0) - 0.25).abs() < 1e-9);
    assert!((at("-2^2^2", 0.0) + 16.0).abs() < 1e-9);
}

#[test]
fn functions_and_constants() {
    assert!(at("sin(0)", 0.0).abs() < 1e-9);
    assert!((at("cos(0)", 0.0) - 1.0).abs() < 1e-9);
    assert!((at("sqrt(x)", 16.0) - 4.0).abs() < 1e-9);
    assert!((at("pi", 0.0) - std::f64::consts::PI).abs() < 1e-9);
    assert!((at("ln(e)", 0.0) - 1.0).abs() < 1e-9);
}

#[test]
fn floor_and_pair_functions_cover_steps_wraps_and_clamps() {
    assert!((at("floor(x)", -1.2) + 2.0).abs() < 1e-9);
    assert!((at("mod(x, 3)", -1.0) - 2.0).abs() < 1e-9);
    assert!((at("mod(x, 3)", 7.0) - 1.0).abs() < 1e-9);
    assert!((at("min(max(x, -2), 2)", -4.0) + 2.0).abs() < 1e-9);
    assert!((at("min(max(x, -2), 2)", 1.5) - 1.5).abs() < 1e-9);
    assert!((at("min(max(x, -2), 2)", 4.0) - 2.0).abs() < 1e-9);

    let threshold = parse("max(abs(x) - a, 0)").expect("pair function accepts a");
    assert!((eval(&threshold, -3.0, 1.25) - 1.75).abs() < 1e-9);
}

#[test]
fn euclidean_rhythms_place_onsets_evenly() {
    // Residue test (i * k) rem n < k, which is the Cuban tresillo on 8.
    let tresillo = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0];
    for (step, expected) in tresillo.iter().enumerate() {
        assert!(
            (at("euclid(3, 8)", step as f64) - expected).abs() < 1e-12,
            "step {step}"
        );
        assert!(
            (at("euclid(3, 8)", step as f64 + 0.75) - expected).abs() < 1e-12,
            "interior of step {step}"
        );
    }
    let five = [1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0];
    for (step, expected) in five.iter().enumerate() {
        assert!(
            (at("euclid(5, 8)", step as f64) - expected).abs() < 1e-12,
            "five step {step}"
        );
    }
    assert!((at("euclid(3, 8)", 8.0) - 1.0).abs() < 1e-12);
    assert!((at("euclid(3, 8)", -1.0) - 0.0).abs() < 1e-12);
    assert!((at("euclid(0, 8)", 3.0) - 0.0).abs() < 1e-12);
    assert!((at("euclid(8, 8)", 3.0) - 1.0).abs() < 1e-12);
    assert!((at("euclid(10, 8)", 1.0) - 1.0).abs() < 1e-12);
    assert!(at("euclid(3, 0)", 1.0).is_nan());
    assert!(at("euclid(3, 65)", 1.0).is_nan());
    assert!(at("euclid(3, -8)", 1.0).is_nan());
    let k = parse("euclid(k, 8)").expect("slider hits");
    let slider = crate::slider::StudioSlider::new("k", 3.0, 0.0, 8.0).expect("k");
    let bound = [slider];
    assert!((eval_named(&k, 0.0, 1.0, &bound) - 1.0).abs() < 1e-12);
    assert!((eval_named(&k, 1.0, 1.0, &bound) - 0.0).abs() < 1e-12);
    let plot = super::plot_text("euclid(3,8)", 0.0, 8.0, 1.0, 48, 8).expect("plot");
    assert!(plot.0.contains('#'), "{}", plot.0);
}

#[test]
fn euclidean_graphs_have_a_pattern_text_view() {
    let tresillo = studio_experiment("tresillo").expect("tresillo");
    assert_eq!(tresillo.pattern_rows(), ["x..x..x."]);
    let five = StudioCreation::new("euclid(5,8)", 0.0, 8.0, 1.0).expect("five");
    assert_eq!(five.pattern_rows(), ["x.x.xx.x"]);
    let layered = studio_experiment("three-against-five").expect("layered");
    assert_eq!(layered.pattern_rows(), ["x..x..x.", "x.x.xx.x"]);
    let curve = StudioCreation::new("sin(x)", 0.0, 8.0, 1.0).expect("curve");
    assert!(curve.pattern_rows().is_empty());
    let mixed =
        StudioCreation::new_program(["sin(x)", "euclid(3,8)"], 0.0, 8.0, 1.0).expect("mixed");
    assert!(
        mixed.pattern_rows().is_empty(),
        "a mixed overlay is not a tracker row"
    );
    let half = StudioCreation::new("euclid(3,8)", 0.0, 8.5, 1.0).expect("half");
    assert!(half.pattern_rows().is_empty());
    let path = studio_experiment("full-return").expect("path");
    assert!(path.pattern_rows().is_empty());
    assert_eq!(
        super::pattern_grid_text(&tresillo.pattern_rows()).expect("grid"),
        "12345678\nx..x..x."
    );
    assert_eq!(
        super::pattern_grid_text(&layered.pattern_rows()).expect("layered grid"),
        "12345678\nx..x..x.\nx.x.xx.x"
    );
    assert!(super::pattern_grid_text(&[]).is_none());
    assert!(super::pattern_grid_text(&["x.".into(), "x".into()]).is_none());
    let ten = StudioCreation::new("euclid(1,10)", 0.0, 10.0, 1.0).expect("ten");
    assert_eq!(
        super::pattern_grid_text(&ten.pattern_rows()).expect("ten grid"),
        "1234567890\nx........."
    );
}

#[test]
fn tracker_marks_are_an_explicit_pattern() {
    let marks = parse("x..x..x.").expect("bare");
    let named = parse("pat(x..x..x.)").expect("pat");
    assert_eq!(marks, named);
    assert_eq!(eval(&marks, 0.0, 1.0), 1.0);
    assert_eq!(eval(&marks, 1.0, 1.0), 0.0);
    assert_eq!(eval(&marks, 3.0, 1.0), 1.0);
    assert_eq!(eval(&marks, 8.0, 1.0), 1.0);
    assert_eq!(eval(&marks, -1.0, 1.0), 0.0);
    assert_eq!(
        to_melody(&marks, 0.0, 8.0, 32, 1.0),
        to_melody(&parse("euclid(3,8)").expect("euclid"), 0.0, 8.0, 32, 1.0)
    );
    let creation = StudioCreation::new("x..x..x.", 0.0, 8.0, 1.0).expect("row");
    assert_eq!(creation.pattern_rows(), ["x..x..x."]);
    assert_eq!(
        StudioProgram::from_editor("x..x..x.")
            .expect("editor")
            .kind(),
        StudioKind::Graph
    );
    assert_eq!(
        StudioProgram::from_editor("pat(x..x..x.)")
            .expect("named editor")
            .kind(),
        StudioKind::Graph
    );
    let layered = StudioProgram::from_editor("x..x..x. & x.x.xx.x").expect("overlay");
    assert_eq!(layered.kind(), StudioKind::Program);
    let program =
        StudioCreation::new_program(["x..x..x.", "x.x.xx.x"], 0.0, 8.0, 1.0).expect("two");
    assert_eq!(program.pattern_rows(), ["x..x..x.", "x.x.xx.x"]);
    assert_eq!(
        StudioCreation::from_num_file(&program.to_num_file()).expect("overlay file"),
        program
    );
    assert!(parse("pat()").is_err());
    assert!(parse("pat").is_err());
    assert!(parse("pat(z..)").is_err());
    assert!(matches!(parse("x").expect("variable"), Expr::Var));
    assert!(
        parse("xx").is_err(),
        "a bare name is neither a pattern nor a formula"
    );
    assert!(
        parse("xx*x").is_ok(),
        "named parameters belong in a formula"
    );
    assert_eq!(eval(&parse(".x").expect("rest then hit"), 0.0, 1.0), 0.0);
    assert_eq!(eval(&parse(".x").expect("rest then hit"), 1.0, 1.0), 1.0);
    assert!((at(".5 + x", 1.0) - 1.5).abs() < 1e-12);
    assert_eq!(at("pat(x..x..x.) * 2", 0.0), 2.0);
    assert_eq!(at("pat(x..x..x.) * 2", 1.0), 0.0);
    let five = parse("pat(x.x.xx.x)").expect("consecutive hits");
    for step in 0..8 {
        assert_eq!(
            eval(&five, step as f64, 1.0),
            at("euclid(5,8)", step as f64),
            "step {step}"
        );
    }
    for step in 0..8 {
        assert_eq!(
            at("pat(x..x..x.)", step as f64),
            at("euclid(3,8)", step as f64),
            "tresillo step {step}"
        );
        assert_eq!(
            at("pat(x..x..x.)", step as f64 + 0.75),
            at("euclid(3,8)", step as f64 + 0.75),
            "tresillo interior {step}"
        );
    }
    let handmade = StudioCreation::new("pat(x..x..x.)", 0.0, 8.0, 1.0).expect("named");
    assert_eq!(handmade.pattern_rows(), ["x..x..x."]);
    assert_eq!(
        StudioCreation::from_num_file(&handmade.to_num_file()).expect("file"),
        handmade
    );
    assert_eq!(
        StudioCreation::from_link(&handmade.to_link()).expect("link"),
        handmade
    );
    let too_long = format!("pat({})", "x".repeat(MAX_EUCLID_STEPS + 1));
    assert!(
        parse(&too_long)
            .expect_err("overlong pat")
            .contains("at most")
    );
    let too_long_row = format!("{}x.", "x".repeat(MAX_EUCLID_STEPS));
    assert!(
        parse(&too_long_row)
            .expect_err("overlong row")
            .contains("at most")
    );
}

#[test]
fn the_piano_roll_is_the_sung_midi_voice() {
    let tresillo = StudioCreation::new("pat(x..x..x.)", 0.0, 8.0, 1.0).expect("tresillo");
    assert_eq!(
        piano_roll_text(&tresillo, 8).expect("roll"),
        "   12345678\n24 x..x..x.\n 0 .xx.xx.x"
    );
    assert_eq!(
        tresillo.piano_roll_text().expect("creation roll"),
        "   12345678\n24 x..x..x.\n 0 .xx.xx.x"
    );
    assert_eq!(
        tresillo.piano_roll_marks().expect("marks"),
        ["x..x..x.", ".xx.xx.x"]
    );
    let layered =
        StudioCreation::new_program(["x..x..x.", "x.x.xx.x"], 0.0, 8.0, 1.0).expect("two");
    assert_eq!(
        layered.piano_roll_marks().expect("lead curve"),
        ["x..x..x.", ".xx.xx.x"],
        "MIDI keeps the first curve"
    );
    let silent = studio_experiment("the-circle").expect("zero field");
    assert!(silent.piano_roll_text().is_none());
    let euclid = StudioCreation::new("euclid(3,8)", 0.0, 8.0, 1.0).expect("euclid");
    assert_eq!(euclid.piano_roll_text(), tresillo.piano_roll_text());
    let curve = StudioCreation::new("sin(x)", -2.0, 2.0, 1.0).expect("curve");
    let roll = curve.piano_roll_text().expect("sung curve");
    assert!(roll.contains("1234567890"), "{roll}");
    assert!(roll.contains('x'), "{roll}");
}

#[test]
fn named_pitches_are_midi_steps_that_sing_and_read_as_a_roll() {
    let melody = parse("note(\"c e g\")").expect("triad");
    assert_eq!(eval(&melody, 0.0, 1.0), 60.0);
    assert_eq!(eval(&melody, 1.0, 1.0), 64.0);
    assert_eq!(eval(&melody, 2.0, 1.0), 67.0);
    assert_eq!(eval(&melody, 3.0, 1.0), 60.0);
    assert_eq!(eval(&melody, 0.75, 1.0), 60.0);
    let sharp = parse("note(\"c#\")").expect("sharp");
    assert_eq!(eval(&sharp, 0.0, 1.0), 61.0);
    assert_eq!(
        eval(&parse("note(\"cs\")").expect("s sharp"), 0.0, 1.0),
        61.0
    );
    assert_eq!(eval(&parse("note(\"eb\")").expect("flat"), 0.0, 1.0), 63.0);
    assert_eq!(
        eval(&parse("note(\"c5\")").expect("octave"), 0.0, 1.0),
        72.0
    );
    let rested = parse("note(\"c . g\")").expect("rest");
    assert_eq!(eval(&rested, 0.0, 1.0), 60.0);
    assert!(eval(&rested, 1.0, 1.0).is_nan());
    assert_eq!(eval(&rested, 2.0, 1.0), 67.0);
    let creation = StudioCreation::new("note(\"c e g\")", 0.0, 3.0, 1.0).expect("triad");
    assert!(creation.pattern_rows().is_empty());
    assert_eq!(
        creation.piano_roll_text().expect("roll"),
        "   123\n10 ..x\n 7 .x.\n 3 x.."
    );
    let sung = to_melody(&melody, 0.0, 3.0, 3, 1.0);
    assert_eq!(sung.notes.len(), 3);
    assert!((f64::from(sung.notes[0].freq) - 261.625565).abs() < 0.01);
    assert!((f64::from(sung.notes[1].freq) - 329.627557).abs() < 0.01);
    assert!((f64::from(sung.notes[2].freq) - 391.995436).abs() < 0.01);
    let rested_creation = StudioCreation::new("note(\"c . g\")", 0.0, 3.0, 1.0).expect("rested");
    assert_eq!(
        rested_creation.piano_roll_text().expect("rested roll"),
        "   123\n10 ..x\n 3 x.."
    );
    let climb = studio_experiment("octave-climb").expect("climb");
    assert_eq!(
        climb.piano_roll_marks().expect("climb marks"),
        ["...x", "..x.", ".x..", "x..."]
    );
    assert_eq!(
        StudioCreation::from_num_file(&creation.to_num_file()).expect("file"),
        creation
    );
    assert_eq!(
        StudioCreation::from_link(&creation.to_link()).expect("link"),
        creation
    );
    assert!(parse("note()").is_err());
    assert!(parse("note").is_err());
    assert!(parse("note(c e g)").is_err());
    assert!(parse("note(\"\")").is_err());
    assert!(parse("note(\"c").is_err());
    assert!(parse("note(\"h\")").is_err());
    assert!(parse("note(\"c e g\", 1)").is_err());
    let too_long = format!("note(\"{}\")", "c ".repeat(MAX_EUCLID_STEPS + 1));
    assert!(
        parse(&too_long)
            .expect_err("overlong note")
            .contains("at most")
    );
    let mixed = StudioCreation::new_program(["note(\"c e g\")", "euclid(3,8)"], 0.0, 8.0, 1.0)
        .expect("mixed");
    assert_eq!(
        mixed.piano_roll_marks().expect("lead melody"),
        ["..x..x..", ".x..x..x", "x..x..x."]
    );
}

#[test]
fn pair_functions_do_not_hide_undefined_arguments() {
    assert!(at("mod(1, 0)", 0.0).is_nan());
    assert!(at("min(sqrt(-1), 2)", 0.0).is_nan());
    assert!(at("max(2, sqrt(-1))", 0.0).is_nan());
    assert!(at("euclid(sqrt(-1), 8)", 0.0).is_nan());
}

#[test]
fn function_arity_errors_name_the_expected_separator() {
    assert_eq!(
        parse("min(1)").expect_err("pair function needs two arguments"),
        "expected ',' between arguments to min at column 6; found ')'"
    );
    assert_eq!(
        parse("min(1 2)").expect_err("pair function needs a comma"),
        "expected ',' between arguments to min at column 7; found number"
    );
    assert_eq!(
        parse("floor(1, 2)").expect_err("unary function rejects a second argument"),
        "expected ')' after floor( at column 8; found ','"
    );
    assert_eq!(
        parse("min(1, 2, 3)").expect_err("pair function rejects a third argument"),
        "expected ')' after min( at column 9; found ','"
    );
}

#[test]
fn the_parameter_a_is_read() {
    let expr = parse("a * x").expect("parse");
    assert!((eval(&expr, 3.0, 2.0) - 6.0).abs() < 1e-9);
}

#[test]
fn a_function_becomes_a_rising_melody() {
    let expr = parse("x").expect("parse");
    let spec = super::to_melody(&expr, -1.0, 1.0, 8, 0.0);
    assert_eq!(spec.notes.len(), 8);
    assert!(spec.duration > 0.0);
    assert!(spec.notes.last().unwrap().freq > spec.notes[0].freq);
}

#[test]
fn plot_text_draws_and_reports_the_range() {
    let (text, ymin, ymax) = super::plot_text("x", -1.0, 1.0, 0.0, 24, 8).expect("plot");
    assert!(text.contains('#'));
    assert!((ymin - -1.0).abs() < 0.1 && (ymax - 1.0).abs() < 0.1);
    assert!(super::plot_text("sin(", -1.0, 1.0, 0.0, 24, 8).is_err());
    assert!(super::plot_text("x", 1.0, -1.0, 0.0, 24, 8).is_err());
}

#[test]
fn graph_text_preserves_domain_gaps_and_isolated_finite_points() {
    let marked_columns = |text: &str| {
        let mut columns = std::collections::BTreeSet::new();
        for line in text.lines() {
            for (column, mark) in line.chars().enumerate() {
                if super::PROGRAM_MARKS.contains(&mark) {
                    columns.insert(column);
                }
            }
        }
        columns
    };
    let (text, ymin, ymax) =
        super::plot_text("sqrt(x*x-0.25)", -1.0, 1.0, 1.0, 9, 8).expect("finite islands");
    assert_eq!(ymin, 0.0);
    assert_eq!(ymax, 0.75_f64.sqrt());
    assert_eq!(marked_columns(&text), [0, 1, 2, 6, 7, 8].into());

    let (text, _, _) = super::plot_text("1/x", -1.0, 1.0, 1.0, 9, 8).expect("sampled pole");
    assert!(!marked_columns(&text).contains(&4));

    let (text, ymin, ymax) =
        super::plot_text("sqrt(-x*x)", -1.0, 1.0, 1.0, 9, 8).expect("single point");
    assert_eq!((ymin, ymax), (0.0, 0.0));
    assert_eq!(marked_columns(&text), [4].into());

    let overlay =
        StudioCreation::new_program(["sqrt(x*x-0.25)", "-sqrt(x*x-0.25)"], -1.0, 1.0, 1.0)
            .expect("overlay islands");
    let plate = overlay.plot_text(9, 8).expect("overlay picture");
    assert_eq!(marked_columns(&plate.text), [0, 1, 2, 6, 7, 8].into());
}

#[test]
fn errors_are_reported() {
    assert!(parse("2 +").is_err());
    assert!(parse("sin(").is_err());
    assert!(parse("2 3").is_err()); // trailing input
    assert!(parse("nope(x)").is_err());
    assert!(parse("Wut").is_err());
    assert!(parse("log").is_err());
    assert!(parse("2 @ 3").is_err());
}

#[test]
fn errors_name_the_source_column_and_expected_expression() {
    assert_eq!(
        parse("sin(").expect_err("incomplete call must fail"),
        "expression ended at column 5; expected a number, variable, function, or '('"
    );
    assert_eq!(
        parse("2 @ 3").expect_err("invalid character must fail"),
        "unexpected character '@' at column 3"
    );
    assert_eq!(
        parse("2 3").expect_err("trailing input must fail"),
        "unexpected trailing input at column 3"
    );
    assert_eq!(
        parse("(1 2)").expect_err("missing right parenthesis must name the token"),
        "expected ')' at column 4; found number"
    );
    assert_eq!(
        parse("+1").expect_err("unexpected token must be readable"),
        "unexpected token '+' at column 1"
    );
}

#[test]
fn studio_creation_round_trips_num_files_and_links() {
    let creation = StudioCreation::new("sin(a*x) + x/2", -3.0, 3.0, 1.25).expect("creation");
    let file = creation.to_num_file();
    assert!(file.starts_with("NUMINOUS_STUDIO 1\n"));
    assert!(file.contains("expr=sin(a*x) + x/2\n"));
    assert_eq!(
        StudioCreation::from_num_file(&file).expect("file round trip"),
        creation
    );

    let link = creation.to_link();
    assert!(link.starts_with("numinous://studio?expr=sin%28a%2Ax%29%20%2B%20x%2F2"));
    assert_eq!(
        StudioCreation::from_link(&link).expect("link round trip"),
        creation
    );
}

#[test]
fn pair_function_capsules_round_trip_their_separator() {
    let creation =
        StudioCreation::new("min(max(x, -2), 2)", -3.0, 3.0, 1.0).expect("pair function creation");
    assert_eq!(
        StudioCreation::from_num_file(&creation.to_num_file()).expect("file round trip"),
        creation
    );

    let link = creation.to_link();
    assert!(
        link.contains("%2C"),
        "the comma is encoded in the URI: {link}"
    );
    assert_eq!(
        StudioCreation::from_link(&link).expect("link round trip"),
        creation
    );
}

#[test]
fn studio_creation_preserves_tiny_ranges() {
    let creation = StudioCreation::new("x", 0.0, 1e-20, 1e-30).expect("tiny creation");
    let from_file =
        StudioCreation::from_num_file(&creation.to_num_file()).expect("file round trip");
    assert_eq!(from_file.xmin(), 0.0);
    assert_eq!(from_file.xmax(), 1e-20);
    assert_eq!(from_file.a(), 1e-30);
    let from_link = StudioCreation::from_link(&creation.to_link()).expect("link round trip");
    assert_eq!(from_link, creation);
}

#[test]
fn studio_creation_validates_source_and_range() {
    assert!(StudioCreation::new("", -1.0, 1.0, 1.0).is_err());
    assert!(StudioCreation::new("sin(", -1.0, 1.0, 1.0).is_err());
    assert!(StudioCreation::new("x\nx", -1.0, 1.0, 1.0).is_err());
    assert!(StudioCreation::new("x", 1.0, 1.0, 1.0).is_err());
    assert!(StudioCreation::new("x", -1.0, 1.0, f64::NAN).is_err());
    let too_long = "x".repeat(MAX_STUDIO_SOURCE_CHARS + 1);
    assert!(StudioCreation::new(too_long, -1.0, 1.0, 1.0).is_err());
}

#[test]
fn studio_creation_rejects_malformed_artifacts() {
    assert!(StudioCreation::from_num_file("nope").is_err());
    assert!(
        StudioCreation::from_num_file(
            "NUMINOUS_STUDIO 1\nexpr=x\nxmin=-1\nxmax=1\na=1\nunknown=2\n"
        )
        .is_err()
    );
    assert!(StudioCreation::from_link("https://example.com").is_err());
    assert!(StudioCreation::from_link("numinous://studio?expr=x&xmin=-1&xmax=1&a=%").is_err());
    assert!(
        StudioCreation::from_link("numinous://studio?expr=x&expr=x&xmin=-1&xmax=1&a=1").is_err()
    );
}

#[test]
fn oversized_and_out_of_range_shares_are_rejected_at_the_door() {
    // A hostile import bounds its own byte count rather than trusting the
    // caller, so a giant blob is refused before any per-line work.
    let giant = format!(
        "NUMINOUS_STUDIO 1\nexpr={}\nxmin=-1\nxmax=1\na=1\n",
        "x".repeat(super::MAX_SHARE_INPUT_BYTES)
    );
    let err = StudioCreation::from_num_file(&giant).expect_err("too large must error");
    assert!(err.contains("too large"), "names the cap: {err}");
    assert!(
        StudioCreation::from_link(&format!(
            "numinous://studio?expr={}&xmin=-1&xmax=1&a=1",
            "x".repeat(super::MAX_SHARE_INPUT_BYTES)
        ))
        .is_err()
    );
    // Absurd magnitudes are refused even when finite.
    assert!(StudioCreation::new("x".to_string(), -1e300, 1e300, 1.0).is_err());
    assert!(StudioCreation::new("x".to_string(), -1.0, 1.0, 1e300).is_err());
}

#[test]
fn a_capsule_without_metadata_stays_a_version_one_file() {
    // Older builds parse only NUMINOUS_STUDIO 1, so the lowest-version
    // rule is what keeps a plain share openable by the release before
    // this format existed.
    let plain = StudioCreation::new("sin(a*x)", -2.0, 2.0, 0.5).expect("plain");
    let text = plain.to_num_file();
    assert!(text.starts_with("NUMINOUS_STUDIO 1\n"), "{text}");
    assert_eq!(StudioCreation::from_num_file(&text).expect("reopen"), plain);
}

#[test]
fn a_capsule_with_metadata_round_trips_as_version_two() {
    let parent = StudioCreation::new("sin(x)", -1.0, 1.0, 0.0).expect("parent");
    let full = StudioCreation::new("sin(a*x)", -2.0, 2.0, 0.5)
        .expect("creation")
        .with_title("Slow Waves")
        .expect("title")
        .with_author("A Curious Mind")
        .expect("author")
        .with_era(crate::era::Era::Phosphor)
        .with_descends(&parent.to_link())
        .expect("descends");
    let text = full.to_num_file();
    assert!(text.starts_with("NUMINOUS_STUDIO 2\n"), "{text}");
    let reopened = StudioCreation::from_num_file(&text).expect("reopen");
    assert_eq!(reopened, full);
    assert_eq!(reopened.title(), Some("Slow Waves"));
    assert_eq!(reopened.author(), Some("A Curious Mind"));
    assert_eq!(reopened.era(), Some(crate::era::Era::Phosphor));
    assert_eq!(reopened.descends(), Some(parent.to_link().as_str()));
}

#[test]
fn links_carry_identity_but_never_lineage() {
    let parent = StudioCreation::new("sin(x)", -1.0, 1.0, 0.0).expect("parent");
    let full = StudioCreation::new("sin(a*x)", -2.0, 2.0, 0.5)
        .expect("creation")
        .with_title("Slow Waves")
        .expect("title")
        .with_era(crate::era::Era::Vector)
        .with_descends(&parent.to_link())
        .expect("descends");
    let link = full.to_link();
    assert!(link.contains("title=Slow%20Waves"), "{link}");
    assert!(link.contains("era=Vector"), "{link}");
    assert!(
        !link.contains("descends"),
        "a link that nests links is a growth format: {link}"
    );
    let reopened = StudioCreation::from_link(&link).expect("reopen");
    assert_eq!(reopened.title(), Some("Slow Waves"));
    assert_eq!(reopened.era(), Some(crate::era::Era::Vector));
    assert_eq!(reopened.descends(), None);
    assert!(
        StudioCreation::from_link("numinous://studio?expr=x&xmin=-1&xmax=1&a=0&descends=numinous")
            .is_err(),
        "a descends parameter in a link is refused as unknown"
    );
}

#[test]
fn forks_keep_the_canvas_but_take_their_own_identity() {
    let parent = StudioCreation::new("sin(a*x)", -3.0, 4.0, 0.75)
        .expect("parent")
        .with_title("First Wave")
        .expect("title")
        .with_author("First Hand")
        .expect("author")
        .with_era(crate::era::Era::Vector);
    let child = parent
        .fork(Some("sin(a*x)+0.1"), Some("Second Wave"), Some("Next Hand"))
        .expect("fork");

    assert_eq!(child.source(), "sin(a*x)+0.1");
    assert_eq!((child.xmin(), child.xmax(), child.a()), (-3.0, 4.0, 0.75));
    assert_eq!(child.title(), Some("Second Wave"));
    assert_eq!(child.author(), Some("Next Hand"));
    assert_eq!(child.era(), Some(crate::era::Era::Vector));
    assert_eq!(child.descends(), Some(parent.to_link().as_str()));

    let unsigned = parent.fork(None, None, None).expect("plain fork");
    assert_eq!(unsigned.source(), parent.source());
    assert_eq!(unsigned.title(), None);
    assert_eq!(unsigned.author(), None);
    assert_eq!(
        unsigned.credit(),
        Some("After First Wave by First Hand"),
        "a fork offers editable prose credit from the parent's identity"
    );
    assert!(unsigned.to_num_file().starts_with("NUMINOUS_STUDIO 4\n"));
    assert_eq!(unsigned.descends(), Some(parent.to_link().as_str()));
    assert_eq!(
        unsigned.clone().without_credit().credit(),
        None,
        "clearing the suggestion leaves the machine lineage"
    );
}

#[test]
fn credit_overrides_retain_clear_or_replace_without_empty_records() {
    let parent = StudioCreation::new("sin(x)", -2.0, 3.0, 0.5)
        .expect("parent")
        .with_title("First Wave")
        .expect("title");
    let child = parent.fork(None, None, None).expect("child");
    assert_eq!(
        child.clone().with_credit_override(None).expect("no edit"),
        child
    );
    assert_eq!(child.credit(), Some("After First Wave"));
    for edit in ["", "   ", "\t\n"] {
        let cleared = child
            .clone()
            .with_credit_override(Some(edit))
            .expect("clear");
        assert_eq!(cleared, child.clone().without_credit());
        assert_eq!(cleared.descends(), Some(parent.to_link().as_str()));
        assert!(!cleared.to_num_file().contains("credit="));
        assert!(!cleared.to_link().contains("credit="));
        assert_eq!(
            StudioCreation::from_num_file(&cleared.to_num_file()).expect("cleared file"),
            cleared
        );
    }
    let replaced = child
        .clone()
        .with_credit_override(Some("  A different source  "))
        .expect("replace");
    assert_eq!(replaced.credit(), Some("A different source"));
    assert_eq!(replaced.descends(), child.descends());
    for invalid in ["x".repeat(MAX_CREDIT_CHARS + 1), "line\nbreak".to_string()] {
        assert!(child.clone().with_credit_override(Some(&invalid)).is_err());
    }
    // Editing emptiness removes the field; stored emptiness remains invalid.
    let invalid_file = child
        .to_num_file()
        .replace("credit=After First Wave\n", "credit=\n");
    assert!(StudioCreation::from_num_file(&invalid_file).is_err());
    let invalid_link = child
        .to_link()
        .replace("credit=After%20First%20Wave", "credit=");
    assert!(StudioCreation::from_link(&invalid_link).is_err());
}

#[test]
fn prose_credit_round_trips_as_version_four() {
    let parent = StudioCreation::new("sin(x)", -1.0, 1.0, 0.0).expect("parent");
    let credited = StudioCreation::new("sin(a*x)", -2.0, 2.0, 0.5)
        .expect("creation")
        .with_title("Second Wave")
        .expect("title")
        .with_credit("After Slow Waves by A Curious Mind")
        .expect("credit");
    let text = credited.to_num_file();
    assert!(text.starts_with("NUMINOUS_STUDIO 4\n"), "{text}");
    assert!(text.contains("kind=graph\n"), "{text}");
    assert!(
        text.contains("credit=After Slow Waves by A Curious Mind\n"),
        "{text}"
    );
    assert_eq!(
        StudioCreation::from_num_file(&text).expect("file"),
        credited
    );
    let link = credited.to_link();
    assert!(link.contains("credit=After%20Slow%20Waves"), "{link}");
    assert!(!link.contains("descends"), "{link}");
    assert_eq!(StudioCreation::from_link(&link).expect("link"), credited);

    let child = parent
        .clone()
        .with_title("Slow Waves")
        .expect("title")
        .fork(None, Some("Remix"), None)
        .expect("fork");
    assert_eq!(child.credit(), Some("After Slow Waves"));
    assert_eq!(child.title(), Some("Remix"));

    let nameless = parent.fork(None, None, None).expect("nameless parent");
    assert_eq!(
        nameless.credit(),
        None,
        "a nameless parent invents no thanks"
    );
}

#[test]
fn portable_capsule_input_never_interprets_a_path() {
    let creation = StudioCreation::new("cos(x)", -2.0, 2.0, 0.5)
        .expect("creation")
        .with_title("Arc")
        .expect("title");
    assert_eq!(
        StudioCreation::from_capsule(&creation.to_num_file()).expect("num text"),
        creation
    );
    let from_link = StudioCreation::from_capsule(&creation.to_link()).expect("native link");
    assert_eq!(from_link.title(), creation.title());
    assert_eq!(from_link.source(), creation.source());

    let path = std::env::temp_dir().join(format!(
        "numinous_core_portable_capsule_inert_{}.num",
        std::process::id()
    ));
    std::fs::write(&path, creation.to_num_file()).expect("write valid path target");
    assert!(
        StudioCreation::from_capsule(&path.to_string_lossy()).is_err(),
        "portable input must not read even a valid capsule from a path"
    );
    std::fs::remove_file(path).expect("remove valid path target");
}

#[test]
fn the_old_header_rejects_the_new_fields_and_newer_headers_are_named() {
    // Version 1 cannot smuggle version 2 content.
    let smuggled = "NUMINOUS_STUDIO 1\nexpr=x\nxmin=-1\nxmax=1\na=0\ntitle=Sneak\n";
    let err = StudioCreation::from_num_file(smuggled).expect_err("smuggling refused");
    assert!(err.contains("NUMINOUS_STUDIO 2"), "{err}");
    let smuggled_credit = "NUMINOUS_STUDIO 3\nkind=graph\nexpr=x\nxmin=-1\nxmax=1\na=0\nscale=continuous\ncredit=After Waves\n";
    let err = StudioCreation::from_num_file(smuggled_credit).expect_err("credit needs v4");
    assert!(err.contains("NUMINOUS_STUDIO 4"), "{err}");
    // A future version is a fact to report, not a guess to parse.
    let future = "NUMINOUS_STUDIO 8\nexpr=x\nxmin=-1\nxmax=1\na=0\n";
    let err = StudioCreation::from_num_file(future).expect_err("future refused");
    assert!(err.contains("newer Numinous"), "{err}");
    let field_on_four = "NUMINOUS_STUDIO 4\nkind=field\nexpr=z\nxmin=-2\nxmax=2\nymin=-2\nymax=2\nreading=phase\na=1\n";
    let err = StudioCreation::from_num_file(field_on_four).expect_err("field needs v5");
    assert!(err.contains("NUMINOUS_STUDIO 5"), "{err}");
    let sliders_on_one = "NUMINOUS_STUDIO 1\nexpr=sin(b*x)\nxmin=-1\nxmax=1\na=1\n";
    let err = StudioCreation::from_num_file(sliders_on_one).expect_err("sliders need v6");
    assert!(err.contains("NUMINOUS_STUDIO 6"), "{err}");
}

#[test]
fn parametric_capsules_round_trip_as_version_three() {
    let creation = StudioCreation::new_parametric(
        "cos(3*t + a)",
        "sin(2*t)",
        0.0,
        std::f64::consts::TAU,
        0.25,
    )
    .expect("parametric creation")
    .with_scale(StudioScale::Minor)
    .with_title("Three by Two")
    .expect("title")
    .with_author("Curve Hand")
    .expect("author");

    assert_eq!(creation.kind(), StudioKind::Parametric);
    assert_eq!(creation.second_source(), Some("sin(2*t)"));
    assert_eq!(creation.scale(), StudioScale::Minor);
    assert_eq!(creation.editor_source(), "x(t)=cos(3*t + a); y(t)=sin(2*t)");

    let text = creation.to_num_file();
    assert!(text.starts_with("NUMINOUS_STUDIO 3\n"), "{text}");
    assert!(text.contains("kind=parametric\n"), "{text}");
    assert!(text.contains("scale=minor\n"), "{text}");
    assert_eq!(
        StudioCreation::from_num_file(&text).expect("file"),
        creation
    );

    let link = creation.to_link();
    assert!(link.contains("kind=parametric"), "{link}");
    assert!(link.contains("xexpr=cos%283%2At%20%2B%20a%29"), "{link}");
    assert_eq!(StudioCreation::from_link(&link).expect("link"), creation);
}

#[test]
fn field_capsules_round_trip_as_version_five() {
    let creation = StudioCreation::new_field(
        "x^2 + y^2 - 1",
        -2.0,
        2.0,
        -2.0,
        2.0,
        1.0,
        FieldReading::Zero,
    )
    .expect("field")
    .with_title("The circle")
    .expect("title");
    assert_eq!(creation.kind(), StudioKind::Field);
    let text = creation.to_num_file();
    assert!(text.starts_with("NUMINOUS_STUDIO 5\n"), "{text}");
    assert!(text.contains("kind=field\n"), "{text}");
    assert!(text.contains("reading=zero\n"), "{text}");
    assert!(!text.contains("scale="), "{text}");
    assert_eq!(
        StudioCreation::from_num_file(&text).expect("file"),
        creation
    );
    let link = creation.to_link();
    assert!(link.contains("kind=field"), "{link}");
    assert!(link.contains("reading=zero"), "{link}");
    assert_eq!(StudioCreation::from_link(&link).expect("link"), creation);

    let plot = creation.plot_text(72, 28).expect("plot");
    assert!(plot.text.contains('#'));
    assert!(!plot.text.contains('?'));

    let child = creation
        .fork_field(None, Some(FieldReading::Height), Some("The bowl"), None)
        .expect("fork");
    assert_eq!(child.reading(), Some(FieldReading::Height));
    assert_eq!(child.source(), creation.source());
    assert!(child.descends().unwrap().contains("kind=field"));
    assert!(
        !child.to_melody(8).notes.is_empty(),
        "height along the real axis is a sample, so it sings"
    );
    assert!(creation.to_melody(8).notes.is_empty(), "zero is a proof");

    assert!(
        StudioCreation::new_field("z^2 - 1", -2.0, 2.0, -2.0, 2.0, 1.0, FieldReading::Zero)
            .is_err()
    );
    assert_eq!(
        StudioProgram::from_editor("x^2 + y^2 - 1")
            .expect("editor")
            .kind(),
        StudioKind::Field
    );
    assert_eq!(
        StudioProgram::from_editor("sin(x)").expect("graph").kind(),
        StudioKind::Graph
    );
    assert_eq!(
        StudioProgram::from_editor("z").expect("identity").kind(),
        StudioKind::Field
    );
    assert!(uses_field_vocabulary(&parse_field("re(z)").expect("re")));
    assert!(!uses_field_vocabulary(&parse("sin(x)").expect("sin")));
}

#[test]
fn height_and_phase_fields_sing_the_real_axis_and_zero_stays_silent() {
    let height = studio_experiment("the-bowl").expect("the-bowl");
    assert_eq!(height.reading(), Some(FieldReading::Height));
    let sung = height.to_melody(8);
    assert_eq!(sung.notes.len(), 8);
    assert_eq!(sung, height.to_midi_melody(8), "a field is one voice");

    let phase = studio_experiment("simple-zero").expect("simple-zero");
    assert_eq!(phase.reading(), Some(FieldReading::Phase));
    let wheel = phase.to_melody(16);
    assert_eq!(wheel.notes.len(), 16);
    let low = wheel
        .notes
        .iter()
        .map(|note| note.freq)
        .fold(f32::INFINITY, f32::min);
    let high = wheel
        .notes
        .iter()
        .map(|note| note.freq)
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        high > low * 1.5,
        "z on the real axis points left, then right: {low} then {high}"
    );

    let pole = studio_experiment("a-pole").expect("a-pole");
    let pole_voice = pole.to_melody(16);
    assert!(pole_voice.notes.len() > 1);
    let first = pole_voice.notes[0].freq;
    assert!(
        pole_voice
            .notes
            .iter()
            .any(|note| (note.freq - first).abs() > 1.0),
        "1/z on the real axis changes direction at the origin"
    );

    let zero = studio_experiment("the-circle").expect("the-circle");
    assert_eq!(zero.reading(), Some(FieldReading::Zero));
    assert!(zero.to_melody(8).notes.is_empty());
    assert!(zero.to_midi_melody(8).notes.is_empty());

    let identity = StudioProgram::field("z").expect("z");
    let identity_height = identity
        .clone()
        .with_reading(FieldReading::Height)
        .to_melody(-2.0, 2.0, 5, 1.0, &[], StudioScale::Continuous);
    assert_eq!(identity_height.notes.len(), 5);
    assert!(
        identity_height.notes[2].freq < identity_height.notes[0].freq,
        "height of z along the real axis is a V: the origin is the bottom"
    );
    let identity_zero = identity.with_reading(FieldReading::Zero).to_melody(
        -2.0,
        2.0,
        5,
        1.0,
        &[],
        StudioScale::Continuous,
    );
    assert!(identity_zero.notes.is_empty());
}

#[test]
fn named_sliders_round_trip_as_version_six() {
    let creation = StudioCreation::new("sin(b*x)", -1.0, 1.0, 1.0)
        .expect("creation")
        .with_sliders(vec![
            crate::slider::StudioSlider::new("b", 2.0, 0.25, 8.0).expect("b"),
        ])
        .expect("sliders");
    assert_eq!(creation.sliders().len(), 1);
    assert_eq!(creation.sliders()[0].value(), 2.0);
    let text = creation.to_num_file();
    assert!(text.starts_with("NUMINOUS_STUDIO 6\n"), "{text}");
    assert!(text.contains("slider=b:2:0.25:8\n"), "{text}");
    assert_eq!(
        StudioCreation::from_num_file(&text).expect("file"),
        creation
    );
    let link = creation.to_link();
    assert!(link.contains("slider="), "{link}");
    assert_eq!(StudioCreation::from_link(&link).expect("link"), creation);
    let plot = creation.plot_text(48, 16).expect("plot");
    assert!(plot.text.contains('#'));
    let at_default = eval(&parse("sin(b*x)").expect("parse"), 0.5, 1.0);
    let at_bound = eval_named(
        &parse("sin(b*x)").expect("parse"),
        0.5,
        1.0,
        creation.sliders(),
    );
    assert!((at_default - crate::fmath::sin(1.0_f64 * 0.5)).abs() < 1e-12);
    assert!((at_bound - crate::fmath::sin(2.0_f64 * 0.5)).abs() < 1e-12);

    let pair =
        StudioCreation::new_parametric("cos(p*t)", "sin(q*t)", 0.0, std::f64::consts::TAU, 1.0)
            .expect("pair")
            .with_sliders(vec![
                crate::slider::StudioSlider::new("p", 3.0, 1.0, 8.0).expect("p"),
                crate::slider::StudioSlider::new("q", 2.0, 1.0, 8.0).expect("q"),
            ])
            .expect("ratio");
    let pair_text = pair.to_num_file();
    assert!(pair_text.starts_with("NUMINOUS_STUDIO 6\n"), "{pair_text}");
    assert!(pair_text.contains("kind=parametric\n"), "{pair_text}");
    assert_eq!(
        StudioCreation::from_num_file(&pair_text).expect("pair file"),
        pair
    );
    let child = pair.fork(None, Some("Remix"), None).expect("fork");
    assert_eq!(child.sliders()[0].value(), 3.0);
    assert_eq!(child.sliders()[1].value(), 2.0);
}

#[test]
fn overlay_programs_round_trip_as_version_seven() {
    let creation = StudioCreation::new_program(
        ["sin(x)", "cos(x)"],
        -std::f64::consts::TAU,
        std::f64::consts::TAU,
        1.0,
    )
    .expect("program")
    .with_title("The parts")
    .expect("title");
    assert_eq!(creation.kind(), StudioKind::Program);
    assert_eq!(creation.extra_sources(), ["cos(x)"]);
    assert_eq!(creation.editor_source(), "sin(x) & cos(x)");
    let text = creation.to_num_file();
    assert!(text.starts_with("NUMINOUS_STUDIO 7\n"), "{text}");
    assert!(text.contains("kind=program\n"), "{text}");
    assert!(text.contains("expr=sin(x)\nexpr=cos(x)\n"), "{text}");
    assert_eq!(
        StudioCreation::from_num_file(&text).expect("file"),
        creation
    );
    let link = creation.to_link();
    assert!(link.contains("kind=program"), "{link}");
    assert_eq!(StudioCreation::from_link(&link).expect("link"), creation);
    let plot = creation.plot_text(48, 16).expect("plot");
    assert!(plot.text.contains('#'));
    assert!(plot.text.contains('*'));
    assert_eq!(
        StudioProgram::from_editor("sin(x) & cos(x)")
            .expect("editor")
            .kind(),
        StudioKind::Program
    );
    let child = creation.fork(None, Some("Remix"), None).expect("fork");
    assert_eq!(child.kind(), StudioKind::Program);
    assert_eq!(child.extra_sources(), ["cos(x)"]);
    let err = StudioCreation::new_program(["sin(x)"], -1.0, 1.0, 1.0).expect_err("one");
    assert!(err.contains("2 to"), "{err}");
    let program_on_six = "NUMINOUS_STUDIO 6\nkind=program\nexpr=sin(x)\nexpr=cos(x)\nxmin=-1\nxmax=1\na=1\nscale=continuous\n";
    let err = StudioCreation::from_num_file(program_on_six).expect_err("program needs v7");
    assert!(err.contains("NUMINOUS_STUDIO 7"), "{err}");
}

#[test]
fn overlay_programs_mix_every_graph_in_wav_and_keep_the_first_in_midi() {
    let creation =
        StudioCreation::new_program(["sin(x)", "cos(x)"], -1.0, 1.0, 1.0).expect("program");
    let mixed = creation.to_melody(8);
    let lead = creation.to_midi_melody(8);
    let first = to_melody_with_scale_named(
        &parse("sin(x)").expect("sin"),
        -1.0,
        1.0,
        8,
        1.0,
        &[],
        StudioScale::Continuous,
    );
    let second = to_melody_with_scale_named(
        &parse("cos(x)").expect("cos"),
        -1.0,
        1.0,
        8,
        1.0,
        &[],
        StudioScale::Continuous,
    );
    assert_eq!(lead, first, "MIDI stays the first graph");
    assert_eq!(mixed.notes.len(), first.notes.len() + second.notes.len());
    for note in first.notes.iter().chain(second.notes.iter()) {
        assert!(
            mixed.notes.iter().any(|sung| sung == note),
            "WAV is missing {note:?}"
        );
    }
    assert_eq!(lead.midi(), first.midi());
    assert_ne!(
        mixed.render(8_000),
        first.render(8_000),
        "the second graph has to change the WAV"
    );
    let graph = StudioCreation::new("sin(x)", -1.0, 1.0, 1.0).expect("graph");
    assert_eq!(
        graph.to_melody(8),
        graph.to_midi_melody(8),
        "a single graph is the same voice in WAV and MIDI"
    );
}

#[test]
fn stored_scale_grows_a_graph_capsule_without_changing_old_defaults() {
    let plain = StudioCreation::new("sin(x)", -2.0, 2.0, 0.0).expect("plain");
    assert_eq!(plain.scale(), StudioScale::Continuous);
    assert!(plain.to_num_file().starts_with("NUMINOUS_STUDIO 1\n"));

    let scaled = plain.clone().with_scale(StudioScale::Pentatonic);
    let text = scaled.to_num_file();
    assert!(text.starts_with("NUMINOUS_STUDIO 3\n"), "{text}");
    assert!(text.contains("kind=graph\n"), "{text}");
    assert_eq!(StudioCreation::from_num_file(&text).expect("file"), scaled);
    assert_eq!(
        StudioCreation::from_link(&scaled.to_link()).expect("link"),
        scaled
    );
}

fn parametric_cells(plot: &super::StudioPlot) -> Vec<(usize, usize)> {
    plot.text
        .lines()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars()
                .enumerate()
                .filter(|(_, mark)| *mark != ' ')
                .map(move |(x, _)| (x, y))
        })
        .collect()
}

fn cell_bounds(cells: &[(usize, usize)]) -> ((usize, usize), (usize, usize)) {
    (
        (
            cells.iter().map(|p| p.0).min().unwrap(),
            cells.iter().map(|p| p.1).min().unwrap(),
        ),
        (
            cells.iter().map(|p| p.0).max().unwrap(),
            cells.iter().map(|p| p.1).max().unwrap(),
        ),
    )
}

#[test]
fn parametric_canvas_keeps_circles_round_and_ellipses_distinct() {
    let circle =
        StudioCreation::new_parametric("cos(t)", "sin(t)", 0.0, std::f64::consts::TAU, 0.0)
            .unwrap();
    let ellipse =
        StudioCreation::new_parametric("4*cos(t)", "sin(t)", 0.0, std::f64::consts::TAU, 0.0)
            .unwrap();
    for (width, height) in [(81, 41), (41, 81), (120, 40), (40, 120)] {
        let circle_plot = circle.plot_text(width, height).unwrap();
        let ellipse_plot = ellipse.plot_text(width, height).unwrap();
        assert_ne!(circle_plot.text, ellipse_plot.text);
        for (plot, ratio) in [(&circle_plot, 1.0), (&ellipse_plot, 4.0)] {
            let (lower, upper) = cell_bounds(&parametric_cells(plot));
            let dx = (upper.0 - lower.0) as f64;
            let dy = 2.0 * (upper.1 - lower.1) as f64;
            // A terminal cell is twice as tall as wide. One-cell endpoint
            // rounding permits one column plus one scaled row of error.
            assert!((dx - ratio * dy).abs() <= 1.0 + 2.0 * ratio);
            assert!((lower.0 + upper.0).abs_diff(width - 1) <= 1);
            assert!((lower.1 + upper.1).abs_diff(height - 1) <= 1);
        }
    }
}

#[test]
fn translated_parametric_paths_keep_their_centered_geometry_and_values() {
    let circle =
        StudioCreation::new_parametric("cos(t)", "sin(t)", 0.0, std::f64::consts::TAU, 0.0)
            .unwrap();
    let translated =
        StudioCreation::new_parametric("cos(t)+17", "sin(t)-11", 0.0, std::f64::consts::TAU, 0.0)
            .unwrap();
    let capsule = translated.to_num_file();
    for (width, height) in [(81, 41), (41, 81)] {
        let base = circle.plot_text(width, height).unwrap();
        let shifted = translated.plot_text(width, height).unwrap();
        assert!((shifted.xmin - base.xmin - 17.0).abs() < 1e-12);
        assert!((shifted.xmax - base.xmax - 17.0).abs() < 1e-12);
        assert!((shifted.ymin - base.ymin + 11.0).abs() < 1e-12);
        assert!((shifted.ymax - base.ymax + 11.0).abs() < 1e-12);
        let base_cells = parametric_cells(&base);
        let shifted_cells = parametric_cells(&shifted);
        for (left, right) in [(&base_cells, &shifted_cells), (&shifted_cells, &base_cells)] {
            for p in left {
                assert!(
                    right
                        .iter()
                        .any(|q| p.0.abs_diff(q.0) <= 1 && p.1.abs_diff(q.1) <= 1)
                );
            }
        }
    }
    assert_eq!(translated.to_num_file(), capsule);
    assert_eq!(StudioCreation::from_num_file(&capsule).unwrap(), translated);
}

#[test]
fn parametric_lines_and_points_remain_centered_and_visible() {
    for (width, height) in [(81, 41), (41, 81)] {
        for (x, y, expected) in [
            (
                "t",
                "7",
                ((0, (height - 1) / 2), (width - 1, (height - 1) / 2)),
            ),
            (
                "2",
                "t",
                (((width - 1) / 2, 0), ((width - 1) / 2, height - 1)),
            ),
            (
                "7",
                "-3",
                (
                    ((width - 1) / 2, (height - 1) / 2),
                    ((width - 1) / 2, (height - 1) / 2),
                ),
            ),
        ] {
            let creation = StudioCreation::new_parametric(x, y, -1.0, 1.0, 0.0).unwrap();
            let cells = parametric_cells(&creation.plot_text(width, height).unwrap());
            assert_eq!(cell_bounds(&cells), expected);
            if x == "7" {
                assert_eq!(cells.len(), 1);
            }
        }
    }
    // Only t=0 is finite, so no segment exists to make this point visible.
    let isolated = StudioCreation::new_parametric("7", "sqrt(-t)", 0.0, 1.0, 0.0).unwrap();
    assert_eq!(
        parametric_cells(&isolated.plot_text(81, 41).unwrap()),
        [(40, 20)]
    );
}

#[test]
fn parametric_undefined_intervals_remain_gaps() {
    let creation = StudioCreation::new_parametric("t", "sqrt(t^2-0.25)", -1.0, 1.0, 0.0).unwrap();
    let cells = parametric_cells(&creation.plot_text(81, 41).unwrap());
    assert!(cells.iter().any(|p| p.0 < 20));
    assert!(cells.iter().any(|p| p.0 > 60));
    // Finite samples next to x=+/-0.5 can round onto the boundary columns.
    assert!(cells.iter().all(|p| p.0 <= 20 || p.0 >= 60));
    let undefined = StudioCreation::new_parametric("sqrt(-1)", "t", -1.0, 1.0, 0.0).unwrap();
    assert!(undefined.plot_text(81, 41).is_err());
}

#[test]
fn parametric_finite_extreme_curves_and_hostile_sizes_stay_bounded() {
    for exponent in [-700, 700] {
        let creation = StudioCreation::new_parametric(
            format!("exp({exponent})*cos(t)"),
            format!("exp({exponent})*sin(t)"),
            0.0,
            std::f64::consts::TAU,
            0.0,
        )
        .unwrap();
        let plot = creation.plot_text(81, 41).unwrap();
        let (lower, upper) = cell_bounds(&parametric_cells(&plot));
        assert!((upper.0 - lower.0).abs_diff(2 * (upper.1 - lower.1)) <= 2);
        assert!(plot.xmin < 0.0 && plot.xmax > 0.0);
    }
    let creation = StudioCreation::new_parametric("t", "t", -1.0, 1.0, 0.0).unwrap();
    let plot = creation.plot_text(usize::MAX, 18).unwrap();
    assert_eq!(plot.text.lines().count(), 18);
    assert!(
        plot.text
            .lines()
            .all(|line| line.len() <= crate::surface::MAX_DIM)
    );
    let (lower, upper) = cell_bounds(&parametric_cells(&plot));
    assert!((upper.0 - lower.0).abs_diff(2 * (upper.1 - lower.1)) <= 2);
    assert!(creation.plot_text(1, 18).is_err());
    let unresolved =
        StudioCreation::new_parametric("exp(-700)*t", "exp(700)*t", -1.0, 1.0, 0.0).unwrap();
    assert_eq!(
        unresolved.plot_text(81, 41).unwrap_err(),
        "the planar coordinate range cannot be represented faithfully"
    );
    let graph = StudioCreation::new("t", -1.0, 1.0, 0.0).unwrap();
    assert_eq!(
        graph.plot_text(1, 41).unwrap_err(),
        "need width >= 2, height >= 2, and xmax > xmin"
    );
}

#[test]
fn parametric_editor_and_plot_are_one_bounded_program() {
    let program =
        StudioProgram::from_editor(" x(t) = cos(t) ; y(t) = sin(t) ").expect("editor pair");
    assert_eq!(program.kind(), StudioKind::Parametric);
    assert_eq!(program.editor_source(), "x(t)=cos(t); y(t)=sin(t)");
    let creation =
        StudioCreation::new_parametric("cos(t)", "sin(t)", 0.0, std::f64::consts::TAU, 0.0)
            .expect("circle");
    let plot = creation.plot_text(40, 18).expect("plot");
    assert!(plot.text.contains('#'));
    assert!((plot.xmin + 1.0).abs() < 0.01, "{}", plot.xmin);
    assert!((plot.xmax - 1.0).abs() < 0.01, "{}", plot.xmax);
    assert!((plot.ymin + 1.0).abs() < 0.01, "{}", plot.ymin);
    assert!((plot.ymax - 1.0).abs() < 0.01, "{}", plot.ymax);

    assert!(StudioProgram::from_editor("x(t)=t").is_err());
    assert!(StudioProgram::from_editor("x(t)=t; y(t)=t; y(t)=0").is_err());
    assert!(
        StudioCreation::from_num_file(
            "NUMINOUS_STUDIO 3\nkind=parametric\nxexpr=cos(t)\ntmin=0\ntmax=1\na=0\nscale=major\n"
        )
        .is_err()
    );
}

#[test]
fn named_scales_quantize_the_portable_voice() {
    let expression = parse("x").expect("expression");
    let continuous = to_melody_with_scale(&expression, 0.0, 1.0, 19, 0.0, StudioScale::Continuous);
    let major = to_melody_with_scale(&expression, 0.0, 1.0, 19, 0.0, StudioScale::Major);
    assert_eq!(continuous.notes.len(), major.notes.len());
    assert!(
        continuous
            .notes
            .iter()
            .zip(&major.notes)
            .any(|(left, right)| (left.freq - right.freq).abs() > 0.1)
    );
    let allowed = [0, 2, 4, 5, 7, 9, 11];
    for note in &major.notes {
        let semitones = (12.0 * crate::fmath::log2_f32(note.freq / 220.0)).round() as i32;
        assert!(allowed.contains(&semitones.rem_euclid(12)) || semitones == 24);
    }
}

#[test]
fn parametric_forks_keep_both_coordinates_and_scale() {
    let parent = StudioCreation::new_parametric("cos(t)", "sin(t)", 0.0, 6.0, 0.5)
        .expect("parent")
        .with_scale(StudioScale::Pentatonic)
        .with_era(crate::era::Era::Vector);
    let child = parent
        .fork_parametric(Some("cos(3*t)"), Some("sin(2*t)"), Some("Lissajous"), None)
        .expect("fork");
    assert_eq!(child.source(), "cos(3*t)");
    assert_eq!(child.second_source(), Some("sin(2*t)"));
    assert_eq!(child.scale(), StudioScale::Pentatonic);
    assert_eq!(child.descends(), Some(parent.to_link().as_str()));
    assert!(parent.fork(Some("cos(2*t)"), None, None).is_err());
    assert!(parent.fork_parametric(Some("t"), None, None, None).is_err());
}

#[test]
fn capsule_metadata_is_capped_and_printable_only() {
    let base = || StudioCreation::new("x", -1.0, 1.0, 0.0).expect("base");
    assert!(base().with_title("").is_err(), "empty is not a name");
    assert!(base().with_title("   ").is_err(), "spaces are not a name");
    assert!(
        base()
            .with_title(&"x".repeat(MAX_META_TEXT_CHARS + 1))
            .is_err(),
        "the cap bites"
    );
    assert!(
        base().with_title("line\u{1b}[31mbreak").is_err(),
        "a control byte cannot ride in a title"
    );
    assert!(
        base().with_author("newline\nauthor").is_err(),
        "a line break cannot fork the line format"
    );
    assert!(
        base().with_title("Prismatic Chord No. 7").is_ok(),
        "an ordinary name passes"
    );
    assert!(base().with_credit("").is_err(), "empty is not credit");
    assert!(
        base()
            .with_credit(&"x".repeat(MAX_CREDIT_CHARS + 1))
            .is_err(),
        "the credit cap bites"
    );
    assert!(
        base().with_credit("thanks\nnope").is_err(),
        "a line break cannot fork the line format"
    );
    let title = "T".repeat(MAX_META_TEXT_CHARS);
    let author = "A".repeat(MAX_META_TEXT_CHARS);
    let maxed = base()
        .with_title(&title)
        .expect("max title")
        .with_author(&author)
        .expect("max author");
    let suggestion = maxed.fork_credit_suggestion().expect("suggestion");
    assert!(
        suggestion.chars().count() <= MAX_CREDIT_CHARS,
        "the default sentence must fit the credit cap"
    );
    assert!(base().with_credit(&suggestion).is_ok());

    // Lineage must reopen or it is not lineage.
    assert!(base().with_descends("not a link").is_err());
    assert!(
        base()
            .with_descends("numinous://studio?expr=x&xmin=-1&xmax=1&a=%")
            .is_err(),
        "a broken parent link is refused"
    );
    let mut giant = String::from("numinous://studio?expr=x&xmin=-1&xmax=1&a=0");
    giant.push_str(&"&".repeat(5000));
    assert!(
        base().with_descends(&giant).is_err(),
        "an oversized parent link is refused"
    );

    // A control byte inside the link text would split the written
    // descends line and make the saved capsule unreadable, so it is
    // refused at the door even when the link parser tolerates it.
    assert!(
        base()
            .with_descends("numinous://studio?expr=x\n&xmin=-1&xmax=1&a=0")
            .is_err(),
        "a line break cannot ride inside a recorded parent link"
    );
}

#[test]
fn num_files_load_from_disk_through_one_bounded_door() {
    // Every face that reads a `.num` from disk goes through this loader,
    // so the byte cap, the read order, and the refusal reasons are proved
    // once here rather than once per face.
    let dir = std::env::temp_dir();

    assert!(matches!(
        StudioCreation::from_num_path(&dir),
        Err(super::NumFileError::Io(error)) if error.kind() == std::io::ErrorKind::InvalidInput
    ));

    let good = dir.join("numinous_core_from_num_path_good.num");
    let creation = StudioCreation::new("sin(a*x)", -2.0, 2.0, 0.5).expect("creation");
    std::fs::write(&good, creation.to_num_file()).expect("write good");
    let reopened = StudioCreation::from_num_path(&good).expect("reopen");
    assert_eq!(reopened, creation, "a reopen is exact, not approximate");
    let _ = std::fs::remove_file(&good);

    let missing = dir.join("numinous_core_from_num_path_missing.num");
    let _ = std::fs::remove_file(&missing);
    assert!(matches!(
        StudioCreation::from_num_path(&missing),
        Err(super::NumFileError::Io(_))
    ));

    let huge = dir.join("numinous_core_from_num_path_huge.num");
    std::fs::write(&huge, "x".repeat(super::MAX_SHARE_INPUT_BYTES + 1)).expect("write huge");
    assert!(matches!(
        StudioCreation::from_num_path(&huge),
        Err(super::NumFileError::TooLarge)
    ));
    let _ = std::fs::remove_file(&huge);

    let invalid = dir.join("numinous_core_from_num_path_invalid.num");
    std::fs::write(&invalid, "not a studio file\n").expect("write invalid");
    assert!(matches!(
        StudioCreation::from_num_path(&invalid),
        Err(super::NumFileError::Invalid(_))
    ));
    let _ = std::fs::remove_file(&invalid);

    // Bytes that are not UTF-8 are a read refusal, never a panic.
    let binary = dir.join("numinous_core_from_num_path_binary.num");
    std::fs::write(&binary, [0xFFu8, 0xFE, 0x00, 0x01]).expect("write binary");
    assert!(matches!(
        StudioCreation::from_num_path(&binary),
        Err(super::NumFileError::Io(_))
    ));
    let _ = std::fs::remove_file(&binary);
}

// A seeded totality harness for the untrusted-input surface. EXTENSIBILITY.md
// promises the Studio parser and importers are "fuzzed continuously"; a
// full cargo-fuzz run needs a nightly toolchain and is the CI-nightly
// future, but the core totality properties (never panic, never diverge,
// always terminate, caps always bite) belong in the stable gate where
// every commit exercises them. This is that guard: deterministic, so a
// regression names the exact seed that broke it.

/// A pseudo-random hostile string over an alphabet biased toward the
/// characters that actually drive the parser, plus junk and multi-byte
/// UTF-8 to probe byte-boundary slicing.
fn hostile_string(rng: &mut crate::rng::SplitMix64, max_len: usize) -> String {
    // Weighted so parens and operators dominate: deep nesting and long
    // operator runs are the shapes that stress a recursive-descent parser.
    const ALPHABET: &[char] = &[
        '(', '(', '(', ')', ')', '+', '-', '*', '/', '^', 'x', 'a', '.', '0', '1', '9', 's', 'i',
        'n', 'c', 'o', 'e', ' ', 'z', '%', '=', '&', '\n', '\t', '\u{00e9}', '\u{4e16}',
    ];
    let len = (rng.below(max_len as u64 + 1)) as usize;
    (0..len)
        .map(|_| ALPHABET[rng.below(ALPHABET.len() as u64) as usize])
        .collect()
}

#[test]
fn the_parser_is_total_over_hostile_input() {
    let mut rng = crate::rng::SplitMix64::new(0x00D1_5EA5);
    for _ in 0..20_000 {
        let source = hostile_string(&mut rng, 200);
        // The only contract: parse returns, never panics, never hangs. A
        // panic or a non-terminating input fails this test outright.
        if let Ok(expr) = parse(&source) {
            // A parsed expression must evaluate totally at any x, however
            // hostile: the caller (renderer, melody) relies on a finite
            // world downstream, but eval itself must never panic.
            for &x in &[0.0, 1.0, -1e300, 1e300, f64::MIN_POSITIVE, -0.0] {
                let y = eval(&expr, x, 0.5);
                let _ = y.is_finite(); // touch it; NaN and inf are allowed
            }
        }
    }
}

#[test]
fn the_caps_always_bite_pathological_input() {
    // Past the caps, parse must ALWAYS reject, never accept and never
    // crash. Both nesting and breadth are checked, at and beyond the edge.
    let mut rng = crate::rng::SplitMix64::new(0x0000_CA95);
    for _ in 0..500 {
        let over_depth = rng.below(200) as usize + MAX_PARSE_DEPTH + 1;
        let nested = format!("{}1{}", "(".repeat(over_depth), ")".repeat(over_depth));
        assert!(
            parse(&nested).is_err(),
            "depth {over_depth} must be rejected"
        );

        // A well-formed but oversized sum: "1+1+...+1" with a trailing
        // operand, so it would parse cleanly if not for the token cap.
        // (A trailing "+" would error on its own and prove nothing.) The
        // error must name the token limit, so this guards the cap itself,
        // not some incidental syntax failure.
        let pairs = rng.below(500) as usize + MAX_EXPR_TOKENS;
        let flooded = format!("{}1", "1+".repeat(pairs));
        let err = parse(&flooded).expect_err("token flood must be rejected");
        assert!(
            err.contains("token"),
            "the token cap must be the reason: {err}"
        );
    }
}

#[test]
fn the_importers_are_total_and_never_forge_state() {
    let mut rng = crate::rng::SplitMix64::new(0x0000_F11E);
    for _ in 0..20_000 {
        // Feed both importers arbitrary bytes, including well-formed
        // prefixes so the per-field parsing is actually reached.
        let body = hostile_string(&mut rng, 120);
        let file = if rng.below(2) == 0 {
            format!("NUMINOUS_STUDIO 1\n{body}")
        } else {
            body.clone()
        };
        let _ = StudioCreation::from_num_file(&file); // must not panic
        let link = if rng.below(2) == 0 {
            format!("numinous://studio?{body}")
        } else {
            body
        };
        let _ = StudioCreation::from_link(&link); // must not panic
    }
}

#[test]
fn valid_creations_round_trip_under_fuzzed_values() {
    // Any creation the constructor accepts must survive both
    // serializations unchanged: sharing is lossless or it is a bug.
    // Real formulas so the round-trip path is reliably exercised; the
    // fuzzing is in the numeric fields and the occasional hostile source.
    const VALID: &[&str] = &[
        "x",
        "sin(x)",
        "a*x + 1",
        "x^2 - 3",
        "cos(x) / 2",
        "-x",
        "abs(x)",
    ];
    let mut rng = crate::rng::SplitMix64::new(0x0000_5EED);
    let mut round_tripped = 0;
    for _ in 0..5_000 {
        let source = if rng.below(2) == 0 {
            VALID[rng.below(VALID.len() as u64) as usize].to_string()
        } else {
            hostile_string(&mut rng, 40)
        };
        let span = rng.next_f64() * 2000.0 - 1000.0;
        let xmin = rng.next_f64() * 2000.0 - 1000.0;
        let xmax = xmin + span.abs() + 1e-6;
        let a = rng.next_f64() * 20.0 - 10.0;
        if let Ok(creation) = StudioCreation::new(source, xmin, xmax, a) {
            assert_eq!(
                StudioCreation::from_num_file(&creation.to_num_file()).as_ref(),
                Ok(&creation),
                ".num round trip must be lossless"
            );
            assert_eq!(
                StudioCreation::from_link(&creation.to_link()).as_ref(),
                Ok(&creation),
                "link round trip must be lossless"
            );
            round_tripped += 1;
        }
    }
    assert!(
        round_tripped > 500,
        "the generator must actually produce valid creations, got {round_tripped}"
    );
}

fn decode_midi_note_spans(bytes: &[u8]) -> (Vec<(u8, u32, u32)>, u32) {
    assert_eq!(&bytes[..4], b"MThd");
    assert_eq!(&bytes[14..18], b"MTrk");
    let read_vlq = |offset: &mut usize| -> u32 {
        let mut value = 0u32;
        for _ in 0..4 {
            let byte = bytes[*offset];
            *offset += 1;
            value = (value << 7) | u32::from(byte & 0x7F);
            if byte < 0x80 {
                return value;
            }
        }
        panic!("invalid MIDI VLQ");
    };
    let mut offset = 22usize;
    let mut tick = 0u32;
    let mut active: Option<(u8, u32)> = None;
    let mut spans = Vec::new();
    loop {
        tick = tick.checked_add(read_vlq(&mut offset)).expect("tick");
        let status = bytes[offset];
        offset += 1;
        if status == 0xFF {
            let kind = bytes[offset];
            offset += 1;
            let len = read_vlq(&mut offset) as usize;
            offset += len;
            if kind == 0x2F {
                assert!(active.is_none(), "unclosed MIDI note at end of track");
                return (spans, tick);
            }
            continue;
        }
        let first = bytes[offset];
        let second = bytes[offset + 1];
        offset += 2;
        match status {
            0x90 => {
                assert!(second > 0);
                assert!(active.is_none(), "overlapping MIDI note at tick {tick}");
                active = Some((first, tick));
            }
            0x80 => {
                let (key, start) = active.take().expect("note off without note on");
                assert_eq!(key, first);
                spans.push((key, start, tick));
            }
            0xB0 | 0xE0 => {}
            other => panic!("unexpected MIDI status {other:#x}"),
        }
    }
}

fn decode_wav_pcm16(bytes: &[u8]) -> (u32, Vec<i16>) {
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert_eq!(&bytes[36..40], b"data");
    let rate = u32::from_le_bytes(bytes[24..28].try_into().expect("rate"));
    let data_len = u32::from_le_bytes(bytes[40..44].try_into().expect("data len")) as usize;
    assert_eq!(data_len, bytes.len() - 44);
    let samples = bytes[44..]
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| i16::from_le_bytes(*pair))
        .collect();
    (rate, samples)
}

#[test]
fn sampled_gap_preserves_grid_timing_in_spec_midi_and_wav() {
    let expr = parse("1/x").expect("parse 1/x");
    let spec = to_melody_with_scale(&expr, -1.0, 1.0, 3, 1.0, StudioScale::Continuous);
    assert_eq!(spec.notes.len(), 2);
    assert!((spec.duration - 0.66).abs() < 1e-6, "dur={}", spec.duration);
    assert!((spec.notes[0].freq - 220.0).abs() < 1e-3);
    assert!((spec.notes[1].freq - 880.0).abs() < 1e-3);
    assert!((spec.notes[0].start - 0.0).abs() < 1e-6);
    assert!((spec.notes[0].dur - 0.168).abs() < 1e-6);
    assert!((spec.notes[1].start - 0.24).abs() < 1e-6);
    assert!((spec.notes[1].dur - 0.168).abs() < 1e-6);
    assert!(
        ((spec.notes[1].start - (spec.notes[0].start + spec.notes[0].dur)) - 0.072).abs() < 1e-6,
        "expected 72 ms internal gap"
    );

    // Decoded real MIDI export: note 0 ends at tick 161, note 1 starts at tick 230 -> 69-tick rest.
    let (midi_spans, end_tick) = decode_midi_note_spans(&spec.midi());
    assert_eq!(midi_spans.len(), 2);
    assert_eq!(midi_spans[0], (57, 0, 161));
    assert_eq!(midi_spans[1], (81, 230, 392));
    assert_eq!(midi_spans[1].1 - midi_spans[0].2, 69);
    assert_eq!(end_tick, 634);

    // Rendered real WAV at 44100 Hz: exact zero PCM16 samples between 0.168s and 0.24s.
    let (rate, pcm) = decode_wav_pcm16(&spec.wav(44_100));
    assert_eq!(rate, 44_100);
    let note0_end = (0.168_f32 * rate as f32) as usize;
    let note1_start = (0.24_f32 * rate as f32) as usize;
    assert!(note1_start > note0_end + 3000);
    assert!(
        pcm[..note0_end].iter().any(|&s| s.unsigned_abs() > 1000),
        "note 0 must be audible"
    );
    assert!(
        pcm[note0_end..note1_start].iter().all(|&s| s == 0),
        "single-voice gap window [{note0_end}..{note1_start}) must be silent"
    );
    assert!(
        pcm[note1_start..].iter().any(|&s| s.unsigned_abs() > 1000),
        "note 1 must be audible"
    );
}

#[test]
fn sampled_gap_controls_cover_finite_leading_trailing_overlay_exports_and_undefined() {
    // Finite control: x on [-1, 1] with 3 notes has 0.0, 0.12, 0.24s and 0.66s duration.
    let linear = to_melody_with_scale(
        &parse("x").expect("x"),
        -1.0,
        1.0,
        3,
        1.0,
        StudioScale::Continuous,
    );
    assert_eq!(linear.notes.len(), 3);
    assert!((linear.duration - 0.66).abs() < 1e-6);
    assert!((linear.notes[0].start - 0.0).abs() < 1e-6);
    assert!((linear.notes[1].start - 0.12).abs() < 1e-6);
    assert!((linear.notes[2].start - 0.24).abs() < 1e-6);
    let (linear_midi, _) = decode_midi_note_spans(&linear.midi());
    assert_eq!(linear_midi[1].1, linear_midi[0].2);
    assert_eq!(linear_midi[2].1, linear_midi[1].2);

    // Leading omission: 1/(x+1) at [-1, 0, 1] omits index 0 -> notes at 0.12s and 0.24s.
    let leading = to_melody_with_scale(
        &parse("1/(x+1)").expect("leading"),
        -1.0,
        1.0,
        3,
        1.0,
        StudioScale::Continuous,
    );
    assert_eq!(leading.notes.len(), 2);
    assert!((leading.duration - 0.66).abs() < 1e-6);
    assert!((leading.notes[0].start - 0.12).abs() < 1e-6);
    assert!((leading.notes[1].start - 0.24).abs() < 1e-6);
    let (lead_midi, _) = decode_midi_note_spans(&leading.midi());
    assert_eq!(lead_midi[0].1, 115);

    // Trailing omission: 1/(x-1) at [-1, 0, 1] omits index 2 -> notes at 0.0s and 0.12s, dur 0.66s.
    let trailing = to_melody_with_scale(
        &parse("1/(x-1)").expect("trailing"),
        -1.0,
        1.0,
        3,
        1.0,
        StudioScale::Continuous,
    );
    assert_eq!(trailing.notes.len(), 2);
    assert!((trailing.duration - 0.66).abs() < 1e-6);
    assert!((trailing.notes[0].start - 0.0).abs() < 1e-6);
    assert!((trailing.notes[1].start - 0.12).abs() < 1e-6);
    let (trail_midi, trail_end) = decode_midi_note_spans(&trailing.midi());
    assert_eq!(trail_end, 634);
    assert!(trail_end - trail_midi[1].2 > 300);

    // Overlay alignment (1/x & x) shares time grid at 0.24s; MIDI keeps first voice (1/x).
    let overlay = StudioCreation::new_program(["1/x", "x"], -1.0, 1.0, 1.0).expect("overlay");
    let wav_spec = overlay.to_melody(3);
    assert!((wav_spec.duration - 0.66).abs() < 1e-6);
    assert_eq!(wav_spec.notes.len(), 5);
    let at_024: Vec<_> = wav_spec
        .notes
        .iter()
        .filter(|n| (n.start - 0.24).abs() < 1e-6)
        .collect();
    assert_eq!(at_024.len(), 2, "both overlay voices must align at 0.24s");
    let midi_spec = overlay.to_midi_melody(3);
    assert_eq!(midi_spec.notes.len(), 2);
    let (overlay_midi, _) = decode_midi_note_spans(&midi_spec.midi());
    assert_eq!(overlay_midi[1].1 - overlay_midi[0].2, 69);

    // MusicXML & piano_roll compatibility on sampled gap.
    let xml = midi_spec.musicxml(Some("1/x"));
    assert!(
        xml.contains("<rest/>\n        <duration>69</duration>"),
        "MusicXML must carry the 69-division internal rest: {xml}"
    );
    let expected_per_measure = crate::musicxml::MUSICXML_DIVISIONS * 4;
    for measure in xml.split("<measure number=\"").skip(1) {
        let sum: u32 = measure
            .split("<duration>")
            .skip(1)
            .filter_map(|p| p.split("</duration>").next()?.parse::<u32>().ok())
            .sum();
        assert_eq!(sum, expected_per_measure);
    }
    let singular_creation = StudioCreation::new("1/x", -1.0, 1.0, 1.0).expect("1/x creation");
    assert!(singular_creation.piano_roll_text().is_some());

    // Wholly undefined input returns empty notes with duration MELODY_STEP and Undefined error.
    let undef = to_melody_with_scale(
        &parse("1/0").expect("1/0"),
        -1.0,
        1.0,
        3,
        1.0,
        StudioScale::Continuous,
    );
    assert!(undef.notes.is_empty());
    assert!((undef.duration - super::MELODY_STEP).abs() < 1e-6);
    let req = crate::studio_request::SingRequest::new("1/0", Some(-1.0), Some(1.0), None, Some(3))
        .expect("request parses");
    assert_eq!(
        req.execute(),
        Err(crate::studio_request::StudioRequestError::Undefined)
    );
}

#[test]
fn tanh_evaluates_in_curve_and_field_grammars() {
    let curve = parse("tanh(100*(x-a))").expect("tanh curve parses");
    let field = parse_field("tanh(z)").expect("tanh field parses");
    assert!((eval(&curve, 1.0, 1.0)).abs() < 1e-12);
    assert!((eval(&curve, 1.05, 1.0) - crate::fmath::tanh(5.0_f64)).abs() < 1e-12);
    assert!((eval(&curve, 0.95, 1.0) - crate::fmath::tanh(-5.0_f64)).abs() < 1e-12);
    let z = Complex::new(0.4, 0.7);
    let expected = z.tanh();
    let actual = eval_field(&field, z, 1.0);
    assert!((actual.re - expected.re).abs() < 1e-12);
    assert!((actual.im - expected.im).abs() < 1e-12);
}

#[test]
fn certified_between_sample_pole_breaks_plot_and_audio_while_steep_tanh_stays_connected() {
    // Place a strictly between sample 4 and sample 5 on [-1, 1] with width = 10:
    // x_4 = -1 + 2 * 4 / 9 = -1/9, x_5 = +1/9, midpoint = 0.0.
    let pole = parse("1/(x-a)").expect("parse 1/(x-a)");
    let (pole_text, _, _) = super::plot_parsed_text(&pole, -1.0, 1.0, 0.0, 10, 11).expect("plot");
    let pole_rows: Vec<&[u8]> = pole_text.lines().map(str::as_bytes).collect();
    assert_eq!(pole_rows.len(), 11);
    // Column 4 sits at bottom (y = -9, row 10) and column 5 sits at top (y = +9, row 0).
    // The left branch from x_3=-1/3 (row 6) to x_4=-1/9 (row 10) ends at rows 8..=10,
    // and the right branch from x_5=+1/9 (row 0) to x_6=+1/3 (row 3) sits at rows 0..=1.
    // Because the certified pole lies between x_4 and x_5, no vertical bridge may
    // connect them across rows 2..=7.
    for (row_idx, row) in pole_rows.iter().enumerate().take(8).skip(2) {
        assert_eq!(
            row.get(4).copied().unwrap_or(b' '),
            b' ',
            "pole plot must not draw vertical bridge at col 4 row {row_idx}:\n{pole_text}"
        );
        assert_eq!(
            row.get(5).copied().unwrap_or(b' '),
            b' ',
            "pole plot must not draw vertical bridge at col 5 row {row_idx}:\n{pole_text}"
        );
    }

    // Audio / MIDI / WAV for 1/(x-a) with n = 4 on [-1, 1], a = 0.0 (midpoint of x_1=-1/3, x_2=+1/3):
    let pole_spec = to_melody_with_scale(&pole, -1.0, 1.0, 4, 0.0, StudioScale::Continuous);
    assert_eq!(pole_spec.notes.len(), 4);
    assert!((pole_spec.notes[0].dur - 0.168).abs() < 1e-6);
    assert!(
        (pole_spec.notes[1].dur - super::MELODY_BREAK_DUR).abs() < 1e-6,
        "note before certified pole must shorten to break dur, got {}",
        pole_spec.notes[1].dur
    );
    assert!((pole_spec.notes[2].dur - 0.168).abs() < 1e-6);
    let (pole_midi, _) = decode_midi_note_spans(&pole_spec.midi());
    assert_eq!(pole_midi.len(), 4);
    assert_eq!(
        pole_midi[1].1, pole_midi[0].2,
        "no rest before continuous step 0->1"
    );
    let pole_rest_ticks = pole_midi[2].1 - pole_midi[1].2;
    assert!(
        pole_rest_ticks >= 50,
        "decoded MIDI must contain crisp rest across certified pole, got {pole_rest_ticks}"
    );
    assert_eq!(
        pole_midi[3].1, pole_midi[2].2,
        "no rest on continuous step 2->3"
    );

    let (rate, pcm) = decode_wav_pcm16(&pole_spec.wav(44_100));
    // Note 0 ends at 0.168s, note 1 runs 0.12s..0.18s, note 2 starts at 0.24s.
    let silence_start = (0.18_f32 * rate as f32).ceil() as usize + 2;
    let silence_end = (0.24_f32 * rate as f32).floor() as usize;
    assert!(silence_end > silence_start + 2500);
    assert!(
        pcm[silence_start..silence_end].iter().all(|&s| s == 0),
        "WAV must be silent across certified between-sample pole [{silence_start}..{silence_end})"
    );

    // Steep continuous controls: tanh(100*(x-a)), tanh(500*(x-a)), and logistic sigmoid
    // must produce zero false breaks in both plot and MIDI.
    for steep_src in [
        "tanh(100*(x-a))",
        "tanh(500*(x-a))",
        "2/(1+exp(-200*(x-a)))-1",
    ] {
        let steep = parse(steep_src).expect("steep control parses");
        let gaps = crate::studio_gaps::analyze_graph_gaps(&steep, -1.0, 1.0, 10, 0.0, &[]);
        assert!(
            !gaps.has_findings(),
            "{steep_src} must have 0 gap findings, got {:?}",
            gaps.discontinuities
        );
        let (steep_text, _, _) =
            super::plot_parsed_text(&steep, -1.0, 1.0, 0.0, 10, 11).expect("plot steep");
        let steep_rows: Vec<&[u8]> = steep_text.lines().map(str::as_bytes).collect();
        let middle_marks: usize = steep_rows
            .iter()
            .take(9)
            .skip(2)
            .filter(|row| row.get(4).copied() == Some(b'#') || row.get(5).copied() == Some(b'#'))
            .count();
        assert!(
            middle_marks >= 5,
            "{steep_src} must stay vertically connected across steep jump:\n{steep_text}"
        );

        let steep_spec = to_melody_with_scale(&steep, -1.0, 1.0, 4, 0.0, StudioScale::Continuous);
        assert_eq!(steep_spec.notes.len(), 4);
        for (idx, note) in steep_spec.notes.iter().enumerate() {
            assert!(
                (note.dur - 0.168).abs() < 1e-6,
                "{steep_src} note {idx} must keep full legato duration, got {}",
                note.dur
            );
        }
        let (steep_midi, _) = decode_midi_note_spans(&steep_spec.midi());
        for pair in steep_midi.windows(2) {
            assert_eq!(
                pair[1].1, pair[0].2,
                "{steep_src} MIDI must have zero internal rests"
            );
        }
    }
}

#[test]
fn removable_excluded_point_breaks_plot_and_audio_distinct_from_pole() {
    let hole = parse("(x-a)/(x-a)").expect("parse (x-a)/(x-a)");
    let gaps = crate::studio_gaps::analyze_graph_gaps(&hole, -1.0, 1.0, 4, 0.0, &[]);
    assert_eq!(gaps.pole_count(), 0);
    assert_eq!(gaps.excluded_point_count(), 1);
    assert_eq!(gaps.unresolved_count(), 0);
    assert_eq!(gaps.break_mask(), vec![false, true, false]);

    let spec = to_melody_with_scale(&hole, -1.0, 1.0, 4, 0.0, StudioScale::Continuous);
    assert!((spec.notes[1].dur - super::MELODY_BREAK_DUR).abs() < 1e-6);
    let (midi, _) = decode_midi_note_spans(&spec.midi());
    assert!(midi[2].1 - midi[1].2 >= 50);

    // Overlay combining a pole curve and a full-amplitude continuous steep curve
    // breaks only the pole curve across rows 2..=7 while keeping the steep curve bridged.
    let overlay = StudioCreation::new_program(["1/(x-a)", "9*tanh(100*(x-a))"], -1.0, 1.0, 0.0)
        .expect("overlay");
    let plot = overlay.plot_text(10, 11).expect("overlay plot");
    let rows: Vec<&[u8]> = plot.text.lines().map(str::as_bytes).collect();
    let pole_bridge = rows
        .iter()
        .take(8)
        .skip(2)
        .filter(|row| row.get(4).copied() == Some(b'#') || row.get(5).copied() == Some(b'#'))
        .count();
    let second_mark = super::PROGRAM_MARKS[1] as u8;
    let tanh_bridge = rows
        .iter()
        .take(8)
        .skip(2)
        .filter(|row| {
            row.get(4).copied() == Some(second_mark) || row.get(5).copied() == Some(second_mark)
        })
        .count();
    assert_eq!(
        pole_bridge, 0,
        "pole curve '#' must break across pole:\n{}",
        plot.text
    );
    assert!(
        tanh_bridge >= 5,
        "continuous curve '{}' must stay connected across steep jump:\n{}",
        super::PROGRAM_MARKS[1],
        plot.text
    );
}

#[test]
fn parametric_song_unchanged_tracks_y_scale_domain_and_sliders() {
    let parent = studio_experiment("circle-to-ellipse").expect("circle-to-ellipse");
    let unchanged_x = parent
        .fork_parametric(Some("a*cos(3*t)"), Some("sin(t)"), None, None)
        .expect("x-only remix");
    assert!(unchanged_x.parametric_song_unchanged_from(&parent));
    assert!(unchanged_x.parametric_parent_song_unchanged());
    assert!(!unchanged_x.parametric_parent_song_unchanged_with(
        unchanged_x.xmin(),
        unchanged_x.xmax(),
        unchanged_x.a(),
        StudioScale::Major,
        unchanged_x.sliders(),
    ));

    let changed_y = parent
        .fork_parametric(Some("a*cos(t)"), Some("sin(2*t)"), None, None)
        .expect("changed y remix");
    assert!(!changed_y.parametric_song_unchanged_from(&parent));
    assert!(!changed_y.parametric_parent_song_unchanged());

    let changed_scale = unchanged_x.clone().with_scale(StudioScale::Major);
    assert!(!changed_scale.parametric_song_unchanged_from(&parent));
    assert!(!changed_scale.parametric_parent_song_unchanged());

    let graph = StudioCreation::new("sin(x)", -3.0, 3.0, 1.0).expect("graph");
    let graph_fork = graph
        .fork(Some("sin(2*x)"), None, None)
        .expect("graph fork");
    assert!(!graph_fork.parametric_song_unchanged_from(&graph));
    assert!(!graph_fork.parametric_parent_song_unchanged());
}

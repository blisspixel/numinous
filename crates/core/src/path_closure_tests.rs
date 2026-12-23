use super::{
    GraphPartial, HarmonicPartial, OSCILLATOR_TONE_REFERENCE_HZ, OSCILLATOR_TONE_SECONDS,
    PathClosure, PeriodicClosure,
};
use crate::GraphSlope;
use crate::studio::{Expr, StudioCreation, StudioProgram, eval};

fn bundled(id: &str) -> StudioCreation {
    StudioCreation::from_capsule(id).expect("bundled experiment")
}

fn periodic(id: &str) -> PeriodicClosure {
    match PathClosure::of(&bundled(id)) {
        PathClosure::Periodic(periodic) => periodic,
        other => panic!("{id} should be periodic, got {other:?}"),
    }
}

#[test]
fn a_graph_is_not_a_path_that_comes_home() {
    let graph = StudioCreation::new("sin(x)", -1.0, 1.0, 1.0).expect("graph");
    assert_eq!(PathClosure::of(&graph), PathClosure::Graph);
    assert!(PathClosure::of(&graph).report_lines().is_empty());
    assert_eq!(PathClosure::of(&graph).status_caption(), None);
}

#[test]
fn exact_radical_work_is_bounded_for_products_divisors_and_nested_arithmetic() {
    let left = super::Exact::from_int(1_000_003).checked_sqrt().unwrap();
    let right = super::Exact::from_int(1_000_033).checked_sqrt().unwrap();
    assert!(left.checked_mul(right).is_none());
    assert!(left.checked_div(right).is_none());
    assert!(super::split_square(1_000_000_007 * 1_000_000_009).is_none());
    for frequency in [
        "sqrt(1000003)*sqrt(1000033)",
        "sqrt(1000003)/sqrt(1000033)",
        "sqrt(1000003*1000033)",
    ] {
        let creation = StudioCreation::new_parametric(
            format!("cos(({frequency})*t)"),
            "sin(t)",
            0.0,
            1.0,
            1.0,
        )
        .expect("valid bounded expression");
        assert_eq!(PathClosure::of(&creation), PathClosure::Unsupported);
        assert!(
            creation.program().is_ok(),
            "numerical play remains available"
        );
    }
    assert_eq!(super::split_square(72), Some((6, 2)));
    assert_eq!(
        super::split_square(1_000_000_007u64.pow(2)),
        Some((1_000_000_007, 1))
    );
    assert_eq!(
        left.checked_mul(left).unwrap(),
        super::Exact::from_int(1_000_003)
    );
}

#[test]
fn an_exact_square_split_reconstructs_its_input() {
    for value in [
        0u64,
        1,
        2,
        3,
        4,
        12,
        18,
        72,
        360,
        1024,
        u64::from(u32::MAX),
        1u64 << 32,
        u64::MAX,
    ] {
        let Some((square, rest)) = super::split_square(value) else {
            continue;
        };
        let reconstructed = square
            .checked_mul(square)
            .and_then(|product| product.checked_mul(rest));
        assert_eq!(
            reconstructed,
            Some(value),
            "{value} split as ({square}, {rest})"
        );
    }
}

#[test]
fn full_return_has_period_twelve_with_seventeen_y_cycles() {
    let closure = periodic("full-return");
    assert_eq!(closure.period_text, "12");
    assert_eq!(closure.x_frequency_text, "1");
    assert_eq!(closure.y_frequency_text, "17/12");
    assert_eq!(closure.x_cycles, Some(12));
    assert_eq!(closure.y_cycles, Some(17));
    assert_eq!(closure.window_periods, Some(1));
    assert!(closure.window_end.state_returns);
    assert!(closure.window_end.position_returns);
}

#[test]
fn same_place_half_period_is_the_deceptive_return() {
    let closure = periodic("same-place");
    assert_eq!(closure.period_text, "1");
    assert_eq!(closure.x_frequency_text, "2");
    assert_eq!(closure.y_frequency_text, "3");
    assert_eq!(closure.x_cycles, Some(2));
    assert_eq!(closure.y_cycles, Some(3));
    assert_eq!(closure.half_period.t, 0.5);
    assert!(
        closure.half_period.position_returns,
        "position at t=0.5 matches t=0"
    );
    assert!(
        !closure.half_period.state_returns,
        "velocity reverses at t=0.5"
    );
    assert!(closure.window_end.state_returns);
}

#[test]
fn almost_home_has_no_period() {
    match PathClosure::of(&bundled("almost-home")) {
        PathClosure::Aperiodic(aperiodic) => {
            assert_eq!(aperiodic.x_frequency_text, "1");
            assert_eq!(aperiodic.y_frequency_text, "sqrt(2)");
            assert!(!aperiodic.window_end.state_returns);
        }
        other => panic!("almost-home should be aperiodic, got {other:?}"),
    }
}

#[test]
fn an_unseen_eight_fifths_ratio_has_period_five() {
    let creation =
        StudioCreation::new_parametric("cos(2*pi*t)", "sin(2*pi*(8/5)*t)", 0.0, 5.0, 1.0)
            .expect("unseen ratio");
    match PathClosure::of(&creation) {
        PathClosure::Periodic(periodic) => {
            assert_eq!(periodic.period_text, "5");
            assert_eq!(periodic.x_frequency_text, "1");
            assert_eq!(periodic.y_frequency_text, "8/5");
            assert_eq!(periodic.x_cycles, Some(5));
            assert_eq!(periodic.y_cycles, Some(8));
            assert_eq!(periodic.window_periods, Some(1));
            assert!(periodic.window_end.state_returns);
        }
        other => panic!("8/5 should be periodic with T=5, got {other:?}"),
    }
}

#[test]
fn save_and_reopen_preserves_full_return_closure() {
    let original = bundled("full-return");
    let reopened = StudioCreation::from_capsule(&original.to_num_file()).expect("reopen");
    assert_eq!(PathClosure::of(&original), PathClosure::of(&reopened));
    let from_link = StudioCreation::from_capsule(&original.to_link()).expect("link");
    assert_eq!(PathClosure::of(&original), PathClosure::of(&from_link));
}

#[test]
fn status_captions_name_the_trial_without_a_lecture() {
    assert_eq!(
        PathClosure::of(&bundled("full-return")).status_caption(),
        Some("PERIOD 12  HALF: PLACE NOT STATE".to_string())
    );
    assert_eq!(
        PathClosure::of(&bundled("same-place")).status_caption(),
        Some("PERIOD 1  HALF: PLACE NOT STATE".to_string())
    );
    assert_eq!(
        PathClosure::of(&bundled("almost-home")).status_caption(),
        Some("NO PERIOD".to_string())
    );
    assert_eq!(
        PathClosure::of(&bundled("another-ratio")).status_caption(),
        Some("PERIOD 1".to_string())
    );
    let unseen = StudioCreation::new_parametric("cos(2*pi*t)", "sin(2*pi*(8/5)*t)", 0.0, 5.0, 1.0)
        .expect("unseen ratio");
    assert_eq!(
        PathClosure::of(&unseen).status_caption(),
        Some("PERIOD 5".to_string())
    );
}

#[test]
fn a_fractional_least_period_is_not_truncated_to_zero() {
    let creation = StudioCreation::new_parametric("cos(2*pi*2*t)", "sin(2*pi*4*t)", 0.0, 1.0, 1.0)
        .expect("double frequency");
    match PathClosure::of(&creation) {
        PathClosure::Periodic(periodic) => {
            assert_eq!(periodic.period_text, "1/2");
            assert_eq!(periodic.x_cycles, Some(1));
            assert_eq!(periodic.y_cycles, Some(2));
            assert_eq!(periodic.window_periods, Some(2));
            assert!(periodic.window_end.state_returns);
        }
        other => panic!("2 and 4 should have period 1/2, got {other:?}"),
    }
}

#[test]
fn commensurate_square_roots_have_a_period() {
    let creation = StudioCreation::new_parametric(
        "cos(2*pi*sqrt(2)*t)",
        "sin(2*pi*2*sqrt(2)*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("shared radical");
    match PathClosure::of(&creation) {
        PathClosure::Periodic(periodic) => {
            assert_eq!(periodic.period_text, "sqrt(2)/2");
            assert_eq!(periodic.x_frequency_text, "sqrt(2)");
            assert_eq!(periodic.y_frequency_text, "2*sqrt(2)");
            assert_eq!(periodic.x_cycles, Some(1));
            assert_eq!(periodic.y_cycles, Some(2));
            assert_eq!(periodic.window_periods, None);
            assert!(
                !periodic.window_end.state_returns,
                "a window of length 1 is not the irrational period"
            );
        }
        other => panic!("shared sqrt(2) should be periodic, got {other:?}"),
    }
}

fn parametric(x: &str, y: &str) -> StudioCreation {
    StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("parametric")
}

fn expect_periodic(creation: &StudioCreation) -> PeriodicClosure {
    match PathClosure::of(creation) {
        PathClosure::Periodic(periodic) => periodic,
        other => panic!("expected a period, got {other:?}"),
    }
}

#[test]
fn nested_square_free_radicals_stay_unsupported() {
    for (x, y) in [
        ("cos(2*pi*sqrt(sqrt(2))*t)", "sin(2*pi*2*sqrt(sqrt(2))*t)"),
        ("cos(2*pi*sqrt(sqrt(3))*t)", "sin(2*pi*2*sqrt(sqrt(3))*t)"),
        (
            "cos(2*pi*sqrt(sqrt(sqrt(2)))*t)",
            "sin(2*pi*2*sqrt(sqrt(sqrt(2)))*t)",
        ),
    ] {
        let creation = parametric(x, y);
        let closure = PathClosure::of(&creation);
        assert_eq!(closure, PathClosure::Unsupported, "{x}");
        assert_eq!(
            closure.report_lines(),
            vec!["closure=unsupported".to_string()],
            "{x}"
        );
        assert!(closure.oscillator_tones().is_none(), "{x}");
        let StudioProgram::Parametric { x_expression, .. } = creation.program().expect("play")
        else {
            panic!("{x} should still parse");
        };
        let drawn = eval(&x_expression, 0.25, 1.0);
        assert!(drawn.is_finite(), "{x} still draws, got {drawn}");
        let collapsed = crate::fmath::cos(2.0 * std::f64::consts::PI * 2f64.sqrt() * 0.25);
        assert!(
            (drawn - collapsed).abs() > 1e-3,
            "{x} must not draw the collapsed sqrt(2) curve"
        );
    }
    let fourth = crate::fmath::powf(2f64, 0.25);
    let creation = parametric("cos(2*pi*sqrt(sqrt(2))*t)", "sin(2*pi*2*sqrt(sqrt(2))*t)");
    let StudioProgram::Parametric { x_expression, .. } = creation.program().expect("play") else {
        panic!("nested radical still parses");
    };
    let drawn = eval(&x_expression, 0.25, 1.0);
    let expected = crate::fmath::cos(2.0 * std::f64::consts::PI * fourth * 0.25);
    assert!(
        (drawn - expected).abs() < 1e-9,
        "numeric play keeps 2^(1/4), drawn {drawn} expected {expected}"
    );
}

#[test]
fn a_perfect_square_inside_a_radical_stays_periodic() {
    let creation = parametric("cos(2*pi*sqrt(sqrt(16))*t)", "sin(2*pi*2*sqrt(sqrt(16))*t)");
    let periodic = expect_periodic(&creation);
    assert_eq!(periodic.period_text, "1/2");
    assert_eq!(periodic.x_frequency_text, "2");
    assert_eq!(periodic.y_frequency_text, "4");
    let tones = PathClosure::of(&creation)
        .oscillator_tones()
        .expect("tones");
    assert!((f64::from(tones.voices[0].hz.expect("x hz")) - 220.0).abs() < 1e-3);
    assert!((f64::from(tones.voices[1].hz.expect("y hz")) - 440.0).abs() < 1e-3);
}

#[test]
fn half_under_a_radical_is_sqrt_two_over_two() {
    let half = super::Exact::from_int(1)
        .checked_div(super::Exact::from_int(2))
        .expect("1/2");
    assert_eq!(
        half.checked_sqrt().expect("sqrt(1/2)"),
        super::Exact {
            num: 1,
            den: 2,
            pi: 0,
            rad: 2,
        }
    );
    let eighth = super::Exact::from_int(1)
        .checked_div(super::Exact::from_int(8))
        .expect("1/8");
    assert_eq!(
        eighth.checked_sqrt().expect("sqrt(1/8)"),
        super::Exact {
            num: 1,
            den: 4,
            pi: 0,
            rad: 2,
        }
    );
    let two_thirds = super::Exact::from_int(2)
        .checked_div(super::Exact::from_int(3))
        .expect("2/3");
    assert_eq!(
        two_thirds.checked_sqrt().expect("sqrt(2/3)"),
        super::Exact {
            num: 1,
            den: 3,
            pi: 0,
            rad: 6,
        }
    );
    let quarter = super::Exact::from_int(1)
        .checked_div(super::Exact::from_int(4))
        .expect("1/4");
    assert_eq!(
        quarter.checked_sqrt().expect("sqrt(1/4)"),
        super::Exact::from_int(1)
            .checked_div(super::Exact::from_int(2))
            .expect("1/2")
    );
    assert_eq!(
        super::Exact::zero().checked_sqrt().expect("sqrt(0)"),
        super::Exact::zero()
    );
    assert!(super::Exact::from_int(-2).checked_sqrt().is_none());
    assert!(
        super::Exact::from_int(2)
            .checked_sqrt()
            .expect("sqrt(2)")
            .checked_sqrt()
            .is_none()
    );

    let creation = parametric("cos(2*pi*sqrt(1/2)*t)", "sin(2*pi*2*sqrt(1/2)*t)");
    let periodic = expect_periodic(&creation);
    assert_eq!(periodic.period_text, "sqrt(2)");
    assert_eq!(periodic.x_frequency_text, "sqrt(2)/2");
    assert_eq!(periodic.y_frequency_text, "sqrt(2)");
    let tones = PathClosure::of(&creation)
        .oscillator_tones()
        .expect("tones");
    let root = 2f64.sqrt();
    assert!((f64::from(tones.voices[0].hz.expect("x hz")) - 110.0 * root / 2.0).abs() < 1e-3);
    assert!((f64::from(tones.voices[1].hz.expect("y hz")) - 110.0 * root).abs() < 1e-3);
    let StudioProgram::Parametric {
        x_expression,
        y_expression,
        ..
    } = creation.program().expect("play")
    else {
        panic!("sqrt(1/2) still parses");
    };
    let t = 0.2;
    let x_drawn = eval(&x_expression, t, 1.0);
    let y_drawn = eval(&y_expression, t, 1.0);
    let x_expected = crate::fmath::cos(2.0 * std::f64::consts::PI * (root / 2.0) * t);
    let y_expected = crate::fmath::sin(2.0 * std::f64::consts::PI * root * t);
    assert!((x_drawn - x_expected).abs() < 1e-9);
    assert!((y_drawn - y_expected).abs() < 1e-9);
}

fn voices(id: &str) -> super::VoiceClosure {
    match PathClosure::of(&bundled(id)) {
        PathClosure::Voices(voices) => voices,
        other => panic!("{id} should be an oscillator overlay, got {other:?}"),
    }
}

#[test]
fn closing_voices_count_twelve_and_seventeen_cycles() {
    let voices = voices("closing-voices");
    assert_eq!(voices.voices[0].frequency_text, "1");
    assert_eq!(voices.voices[0].window_cycles.as_deref(), Some("12"));
    assert_eq!(voices.voices[1].frequency_text, "17/12");
    assert_eq!(voices.voices[1].window_cycles.as_deref(), Some("17"));
    assert_eq!(voices.period_text.as_deref(), Some("12"));
    assert_eq!(voices.window_periods, Some(1));
    assert_eq!(voices.window_is_common_period, Some(true));
    assert_eq!(
        PathClosure::of(&bundled("closing-voices")).status_caption(),
        Some("CYCLES 12 17  PERIOD 12".to_string())
    );
}

#[test]
fn a_shorter_window_keeps_the_period_and_refuses_the_counts() {
    let voices = voices("shorter-window");
    assert_eq!(voices.voices[0].window_cycles.as_deref(), Some("1"));
    assert_eq!(voices.voices[1].window_cycles.as_deref(), Some("17/12"));
    assert_eq!(voices.period_text.as_deref(), Some("12"));
    assert_eq!(voices.window_periods, None);
    assert_eq!(voices.window_is_common_period, Some(false));
    assert_eq!(
        PathClosure::of(&bundled("shorter-window")).status_caption(),
        Some("CYCLES 1 17/12  PERIOD 12  NOT THIS WINDOW".to_string())
    );
}

#[test]
fn wandering_voices_name_the_exact_product_and_no_period() {
    let voices = voices("wandering-voices");
    assert_eq!(voices.voices[0].window_cycles.as_deref(), Some("12"));
    assert_eq!(voices.voices[1].frequency_text, "sqrt(2)");
    assert_eq!(
        voices.voices[1].window_cycles.as_deref(),
        Some("12*sqrt(2)")
    );
    assert!(voices.period_text.is_none());
    assert_eq!(voices.window_is_common_period, Some(false));
    let lines = PathClosure::of(&bundled("wandering-voices")).report_lines();
    assert!(
        lines
            .iter()
            .any(|line| line == "ideal motion has no positive common period"),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .all(|line| !line.contains("16.97") && !line.contains("irrational")),
        "{lines:?}"
    );
    assert_eq!(
        PathClosure::of(&bundled("wandering-voices")).status_caption(),
        Some("CYCLES 12 12*sqrt(2)  NO PERIOD".to_string())
    );
}

#[test]
fn an_unseen_overlay_ratio_keeps_its_period_when_the_window_changes() {
    let on_period =
        StudioCreation::new_program(["cos(2*pi*x)", "sin(2*pi*(8/5)*x)"], 0.0, 5.0, 1.0)
            .expect("unseen overlay");
    match PathClosure::of(&on_period) {
        PathClosure::Voices(voices) => {
            assert_eq!(voices.period_text.as_deref(), Some("5"));
            assert_eq!(voices.voices[0].window_cycles.as_deref(), Some("5"));
            assert_eq!(voices.voices[1].window_cycles.as_deref(), Some("8"));
            assert_eq!(voices.window_periods, Some(1));
            assert_eq!(voices.window_is_common_period, Some(true));
        }
        other => panic!("8/5 overlay should have period 5, got {other:?}"),
    }
    let longer = StudioCreation::new_program(["cos(2*pi*x)", "sin(2*pi*(8/5)*x)"], 0.0, 12.0, 1.0)
        .expect("longer window");
    match PathClosure::of(&longer) {
        PathClosure::Voices(voices) => {
            assert_eq!(voices.period_text.as_deref(), Some("5"));
            assert_eq!(voices.voices[0].window_cycles.as_deref(), Some("12"));
            assert_eq!(voices.voices[1].window_cycles.as_deref(), Some("96/5"));
            assert_eq!(voices.window_is_common_period, Some(false));
        }
        other => panic!("a longer window does not change the period, got {other:?}"),
    }
    let reopened = StudioCreation::from_capsule(&on_period.to_num_file()).expect("reopen");
    assert_eq!(PathClosure::of(&on_period), PathClosure::of(&reopened));
    let from_link = StudioCreation::from_capsule(&on_period.to_link()).expect("link");
    assert_eq!(PathClosure::of(&on_period), PathClosure::of(&from_link));
}

#[test]
fn two_windows_of_closing_voices_do_not_rename_the_period() {
    let wide = StudioCreation::new_program(["cos(2*pi*x)", "sin(2*pi*(17/12)*x)"], 0.0, 24.0, 1.0)
        .expect("two periods");
    match PathClosure::of(&wide) {
        PathClosure::Voices(voices) => {
            assert_eq!(voices.period_text.as_deref(), Some("12"));
            assert_eq!(voices.voices[0].window_cycles.as_deref(), Some("24"));
            assert_eq!(voices.voices[1].window_cycles.as_deref(), Some("34"));
            assert_eq!(voices.window_periods, Some(2));
            assert_eq!(voices.window_is_common_period, Some(true));
            assert_eq!(
                PathClosure::of(&wide).status_caption().as_deref(),
                Some("CYCLES 24 34  PERIOD 12")
            );
        }
        other => panic!("two windows still have period 12, got {other:?}"),
    }
}

#[test]
fn an_overlay_fractional_period_matches_the_path() {
    let overlay = StudioCreation::new_program(["cos(4*pi*x)", "sin(8*pi*x)"], 0.0, 1.0, 1.0)
        .expect("overlay");
    let path =
        StudioCreation::new_parametric("cos(4*pi*t)", "sin(8*pi*t)", 0.0, 1.0, 1.0).expect("path");
    match (PathClosure::of(&overlay), PathClosure::of(&path)) {
        (PathClosure::Voices(voices), PathClosure::Periodic(periodic)) => {
            assert_eq!(voices.period_text.as_deref(), Some("1/2"));
            assert_eq!(periodic.period_text, "1/2");
            assert_eq!(voices.window_periods, Some(2));
            assert_eq!(periodic.window_periods, Some(2));
        }
        other => panic!("overlay and path should agree on period 1/2, got {other:?}"),
    }
}

#[test]
fn equal_radicals_are_not_called_aperiodic() {
    let creation = StudioCreation::new_program(
        ["cos(2*pi*sqrt(2)*x)", "sin(2*pi*sqrt(2)*x)"],
        0.0,
        1.0,
        1.0,
    )
    .expect("equal radicals");
    match PathClosure::of(&creation) {
        PathClosure::Voices(voices) => {
            assert_eq!(voices.period_text.as_deref(), Some("sqrt(2)/2"));
            assert_ne!(
                PathClosure::of(&creation).status_caption().as_deref(),
                Some("NO PERIOD")
            );
        }
        other => panic!("equal sqrt(2) voices share a period, got {other:?}"),
    }
}

#[test]
fn an_ordinary_overlay_does_not_invent_a_voice_trial() {
    for id in ["the-parts", "the-sum", "tresillo", "full-return"] {
        assert!(
            matches!(
                PathClosure::of(&bundled(id)),
                PathClosure::Graph | PathClosure::Periodic(_)
            ),
            "{id} should not become a voice trial"
        );
        assert!(
            !PathClosure::of(&bundled(id))
                .report_lines()
                .iter()
                .any(|line| line.contains("closure=voices")),
            "{id}"
        );
    }
    let mixed = StudioCreation::new_program(["sin(x)", "cos(2*pi*x)"], 0.0, 1.0, 1.0)
        .expect("mixed overlay");
    assert!(matches!(PathClosure::of(&mixed), PathClosure::Graph));
    let three =
        StudioCreation::new_program(["cos(2*pi*x)", "sin(2*pi*x)", "cos(4*pi*x)"], 0.0, 1.0, 1.0)
            .expect("three oscillators");
    assert!(matches!(PathClosure::of(&three), PathClosure::Graph));
    let lone = StudioCreation::new("cos(2*pi*x)", 0.0, 1.0, 1.0).expect("one graph");
    assert!(matches!(PathClosure::of(&lone), PathClosure::Graph));
}

fn tone_ratio(tones: &super::OscillatorTones) -> f32 {
    let left = tones.voices[0].hz.expect("left hz");
    let right = tones.voices[1].hz.expect("right hz");
    right / left
}

#[test]
fn named_frequencies_sound_without_replacing_the_melody_or_the_capsule() {
    let full = bundled("full-return");
    let capsule = full.to_num_file();
    let closure = PathClosure::of(&full);
    let tones = closure.oscillator_tones().expect("full-return tones");
    assert_eq!(full.to_num_file(), capsule);
    assert_eq!(tones.reference_hz, super::OSCILLATOR_TONE_REFERENCE_HZ);
    assert_eq!(tones.voices[0].frequency_text, "1");
    assert_eq!(tones.voices[0].hz, Some(110.0));
    assert_eq!(tones.voices[1].frequency_text, "17/12");
    assert!((tone_ratio(&tones) - 17.0 / 12.0).abs() < 1e-5);
    let sound = tones.sound().expect("full-return sound");
    assert_eq!(sound.notes.len(), 2);
    assert_eq!(sound.notes[0].freq, tones.voices[0].hz.expect("root"));
    assert_eq!(sound.notes[1].freq, tones.voices[1].hz.expect("upper"));
    assert!(
        sound
            .notes
            .iter()
            .all(|note| note.start == 0.0 && note.dur == sound.duration)
    );
    let melody = full.to_melody(32);
    assert!(melody.notes.len() > 2);
    assert_ne!(melody, sound);
    let upper_only =
        crate::sound::SoundSpec::tone(sound.notes[1].freq, sound.duration, sound.notes[1].amp);
    assert_eq!(
        sound.midi(),
        upper_only.midi(),
        "two tones that start together are not a MIDI chord"
    );
    assert_ne!(melody.midi(), sound.midi());
    let report = tones.report_lines().join("\n");
    assert!(report.contains("reference_hz=110"), "{report}");
    assert!(report.contains("freq=17/12"), "{report}");
    assert!(!report.contains("period"), "{report}");
    assert!(
        closure
            .report_lines()
            .iter()
            .all(|line| !line.contains("hz=")),
        "the period report does not become a pitch"
    );

    let almost = PathClosure::of(&bundled("almost-home"))
        .oscillator_tones()
        .expect("almost-home tones");
    assert_eq!(almost.voices[0].frequency_text, "1");
    assert_eq!(almost.voices[1].frequency_text, "sqrt(2)");
    let almost_ratio = tone_ratio(&almost);
    assert!((almost_ratio - 2f32.sqrt()).abs() < 1e-5);
    assert!((almost_ratio - 17.0 / 12.0).abs() > 1e-3);
    assert!((almost_ratio - 7.0 / 5.0).abs() > 1e-2);
    let full_upper = tones.voices[1].hz.expect("full upper");
    let almost_upper = almost.voices[1].hz.expect("almost upper");
    assert!((full_upper - almost_upper).abs() > 0.2);

    let same = PathClosure::of(&bundled("same-place"));
    assert!(
        same.status_caption()
            .expect("caption")
            .contains("HALF: PLACE NOT STATE")
    );
    let same_tones = same.oscillator_tones().expect("same-place tones");
    assert_eq!(same_tones.voices[0].frequency_text, "2");
    assert_eq!(same_tones.voices[1].frequency_text, "3");

    let closing = PathClosure::of(&bundled("closing-voices"))
        .oscillator_tones()
        .expect("closing tones");
    let shorter = PathClosure::of(&bundled("shorter-window"))
        .oscillator_tones()
        .expect("shorter tones");
    assert_eq!(closing.voices[0].frequency_text, "1");
    assert_eq!(closing.voices[1].frequency_text, "17/12");
    assert_eq!(closing.voices[1].hz, shorter.voices[1].hz);

    let wandering = PathClosure::of(&bundled("wandering-voices"))
        .oscillator_tones()
        .expect("wandering tones");
    assert_eq!(wandering.voices[1].frequency_text, "sqrt(2)");
    assert!((tone_ratio(&wandering) - 2f32.sqrt()).abs() < 1e-5);

    assert!(
        PathClosure::of(&bundled("simple-zero"))
            .oscillator_tones()
            .is_none()
    );
    let graph = StudioCreation::new("sin(x)", -1.0, 1.0, 1.0).expect("graph");
    assert!(PathClosure::of(&graph).oscillator_tones().is_none());
    let plain =
        StudioCreation::new_parametric("cos(t)", "sin(2*t)", 0.0, 1.0, 1.0).expect("plain trig");
    assert!(PathClosure::of(&plain).oscillator_tones().is_none());
    let sum =
        StudioCreation::new_parametric("cos(2*pi*t)+cos(6*pi*t)", "sin(2*pi*t)", 0.0, 1.0, 1.0)
            .expect("sum");
    assert!(PathClosure::of(&sum).oscillator_tones().is_none());
}

#[test]
fn a_two_term_path_names_its_first_partial_and_one_tone_per_frequency() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)";
    let y = "sin(2*pi*t)+0.5*sin(6*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("epicycle");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert_eq!(partial.status_caption(), "PARTIAL  1  3");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.duration, OSCILLATOR_TONE_SECONDS);
    assert_eq!(sound.notes.len(), 2);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_ne!(sound, creation.to_melody(32));

    let program = creation.program().expect("program");
    for t in [0.0, 0.25, 0.5, 0.8] {
        let point = program.point(t, 1.0).expect("path");
        let x_sum = crate::studio::eval(&partial.x_terms[0], t, 1.0)
            + crate::studio::eval(&partial.x_terms[1], t, 1.0);
        let y_sum = crate::studio::eval(&partial.y_terms[0], t, 1.0)
            + crate::studio::eval(&partial.y_terms[1], t, 1.0);
        assert!((point.0 - x_sum).abs() < 1e-9, "t={t}");
        assert!((point.1 - y_sum).abs() < 1e-9, "t={t}");
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }

    let subtracted = StudioCreation::new_parametric(
        "cos(2*pi*t)-0.5*cos(6*pi*t)",
        "sin(2*pi*t)-0.5*sin(6*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("difference");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    assert_eq!(difference.frequencies.len(), 2);
    assert_eq!(difference.frequencies[1].frequency_text, "3");
    let program = subtracted.program().expect("program");
    let point = program.point(0.2, 1.0).expect("path");
    let x_sum = crate::studio::eval(&difference.x_terms[0], 0.2, 1.0)
        + crate::studio::eval(&difference.x_terms[1], 0.2, 1.0);
    let y_sum = crate::studio::eval(&difference.y_terms[0], 0.2, 1.0)
        + crate::studio::eval(&difference.y_terms[1], 0.2, 1.0);
    assert!((point.0 - x_sum).abs() < 1e-9);
    assert!((point.1 - y_sum).abs() < 1e-9);

    let irrational = StudioCreation::new_parametric(
        "cos(2*pi*t)+cos(2*pi*sqrt(2)*t)",
        "sin(2*pi*t)+sin(2*pi*sqrt(2)*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("irrational");
    let irrational = HarmonicPartial::of(&irrational).expect("sqrt partial");
    assert_eq!(irrational.frequencies[0].frequency_text, "1");
    assert_eq!(irrational.frequencies[1].frequency_text, "sqrt(2)");
    let hz = irrational.frequencies[1].hz.expect("hz");
    assert!((f64::from(hz) - f64::from(OSCILLATOR_TONE_REFERENCE_HZ) * 2f64.sqrt()).abs() < 1e-3);
    assert!((f64::from(hz) - 110.0 * 17.0 / 12.0).abs() > 0.2);

    for (x_source, y_source) in [
        ("cos(2*pi*t)", "sin(2*pi*t)"),
        (
            "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t)",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)",
            "sin(2*pi*t)+sin(6*pi*t)+sin(10*pi*t)+sin(14*pi*t)+sin(18*pi*t)+sin(22*pi*t)+sin(26*pi*t)+sin(30*pi*t)+sin(34*pi*t)+sin(38*pi*t)+sin(42*pi*t)+sin(46*pi*t)+sin(50*pi*t)",
        ),
        ("cos(2*pi*t)+cos(6*pi*t)+t", "sin(2*pi*t)"),
        ("cos(t)+cos(3*t)", "sin(t)+sin(3*t)"),
        ("cos(2*pi*t)+t", "sin(2*pi*t)+t"),
        ("cos(2*pi*t)*cos(6*pi*t)", "sin(2*pi*t)"),
        ("-(cos(2*pi*t)+cos(6*pi*t))", "sin(2*pi*t)"),
        ("-(cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t))", "sin(2*pi*t)"),
    ] {
        let creation =
            StudioCreation::new_parametric(x_source, y_source, 0.0, 1.0, 1.0).expect(x_source);
        assert!(HarmonicPartial::of(&creation).is_none(), "{x_source}");
    }
    let graph = StudioCreation::new("sin(2*pi*x)+sin(6*pi*x)", 0.0, 1.0, 1.0).expect("graph");
    assert!(HarmonicPartial::of(&graph).is_none());
    assert!(HarmonicPartial::of(&bundled("full-return")).is_none());
    let inexact = StudioCreation::new_parametric(x, y, 0.0, 1.0, 0.1).expect("knob");
    assert!(HarmonicPartial::of(&inexact).is_none());
}

#[test]
fn a_sum_on_one_coordinate_names_its_first_partial() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)";
    let y = "sin(2*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("one sum");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(x));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert_eq!(partial.x_terms.len(), 2);
    assert_eq!(partial.y_terms.len(), 1);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 2);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_ne!(sound, creation.to_melody(32));

    let program = creation.program().expect("program");
    for t in [0.0, 0.25, 0.5, 0.8] {
        let point = program.point(t, 1.0).expect("path");
        assert!(
            (point.0 - term_sum(&partial.x_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        assert!(
            (point.1 - term_sum(&partial.y_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }

    let subtracted =
        StudioCreation::new_parametric("cos(2*pi*t)-0.5*cos(6*pi*t)", y, 0.0, 1.0, 1.0)
            .expect("difference");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    let point = subtracted
        .program()
        .expect("program")
        .point(0.2, 1.0)
        .expect("path");
    assert!((point.0 - term_sum(&difference.x_terms, 0.2)).abs() < 1e-9);
    assert!((point.1 - term_sum(&difference.y_terms, 0.2)).abs() < 1e-9);

    let swapped =
        StudioCreation::new_parametric("cos(2*pi*t)", "sin(2*pi*t)+0.5*sin(6*pi*t)", 0.0, 1.0, 1.0)
            .expect("y sum");
    let swapped = HarmonicPartial::of(&swapped).expect("y partial");
    assert_eq!(swapped.x_terms.len(), 1);
    assert_eq!(swapped.y_terms.len(), 2);
    assert_eq!(swapped.frequencies[0].frequency_text, "1");
    assert_eq!(swapped.frequencies[1].frequency_text, "3");

    let leading =
        StudioCreation::new_parametric("cos(6*pi*t)+cos(2*pi*t)", "sin(2*pi*t)", 0.0, 1.0, 1.0)
            .expect("source order");
    let leading = HarmonicPartial::of(&leading).expect("ordered partial");
    assert_eq!(leading.status_caption(), "PARTIAL  3  1");
    let first = leading.first_point(0.1, 1.0, &[]).expect("first written");
    let written = crate::studio::eval(&leading.x_terms[0], 0.1, 1.0);
    assert!((first.0 - written).abs() < 1e-9);
    assert!((written - crate::fmath::cos(6.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let repeated =
        StudioCreation::new_parametric("cos(2*pi*t)+0.5*cos(2*pi*t)", "sin(2*pi*t)", 0.0, 1.0, 1.0)
            .expect("repeated");
    let repeated_partial = HarmonicPartial::of(&repeated).expect("one tone");
    assert_eq!(repeated_partial.frequencies.len(), 1);
    assert_eq!(repeated_partial.frequencies[0].frequency_text, "1");
    assert_eq!(repeated_partial.frequencies[0].hz, Some(110.0));
    let at_zero = repeated
        .program()
        .expect("program")
        .point(0.0, 1.0)
        .expect("path");
    assert!((at_zero.0 - 1.5).abs() < 1e-9);
    let first = repeated_partial
        .first_point(0.0, 1.0, &[])
        .expect("first term");
    assert!((first.0 - 1.0).abs() < 1e-9);
    assert!((term_sum(&repeated_partial.x_terms, 0.0) - 1.5).abs() < 1e-9);
}

#[test]
fn a_third_term_names_its_first_partial() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)";
    let y = "sin(2*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("three");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(x));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert_eq!(partial.x_terms.len(), 3);
    assert_eq!(partial.y_terms.len(), 1);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3  5");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 3);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let program = creation.program().expect("program");
    for t in [0.0, 0.2, 0.55, 0.9] {
        let point = program.point(t, 1.0).expect("path");
        assert!(
            (point.0 - term_sum(&partial.x_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        assert!(
            (point.1 - term_sum(&partial.y_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }

    let grouped = StudioCreation::new_parametric(
        "cos(2*pi*t)+(0.5*cos(6*pi*t)+0.25*cos(10*pi*t))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = HarmonicPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert!((term_sum(&grouped.x_terms, 0.3) - term_sum(&partial.x_terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new_parametric(
        "cos(2*pi*t)-(cos(6*pi*t)-0.25*cos(10*pi*t))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    let point = subtracted
        .program()
        .expect("program")
        .point(0.3, 1.0)
        .expect("path");
    assert!((point.0 - term_sum(&difference.x_terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.x_terms.len(), 3);

    let ordered =
        StudioCreation::new_parametric("cos(10*pi*t)+cos(2*pi*t)+cos(6*pi*t)", y, 0.0, 1.0, 1.0)
            .expect("order");
    let ordered = HarmonicPartial::of(&ordered).expect("ordered partial");
    assert_eq!(ordered.status_caption(), "PARTIAL  5  1  3");
    let first = ordered.first_point(0.1, 1.0, &[]).expect("first written");
    assert!((first.0 - crate::fmath::cos(10.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let both_creation = StudioCreation::new_parametric(
        x,
        "sin(2*pi*t)+0.5*sin(6*pi*t)+0.25*sin(10*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("both");
    let both = HarmonicPartial::of(&both_creation).expect("both partial");
    assert_eq!(both.x_terms.len(), 3);
    assert_eq!(both.y_terms.len(), 3);
    assert_eq!(both.frequencies.len(), 3);
    let path = both_creation
        .program()
        .expect("program")
        .point(0.0, 1.0)
        .expect("path");
    assert!((path.0 - 1.75).abs() < 1e-9);
    assert!((term_sum(&both.x_terms, 0.0) - path.0).abs() < 1e-9);
    let first = both.first_point(0.0, 1.0, &[]).expect("first of both");
    assert!((first.0 - 1.0).abs() < 1e-9);
}

#[test]
fn a_fourth_term_names_its_first_partial() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)";
    let y = "sin(2*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("four");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(x));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert_eq!(partial.x_terms.len(), 4);
    assert_eq!(partial.y_terms.len(), 1);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3  5  7");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 4);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let program = creation.program().expect("program");
    for t in [0.0, 0.2, 0.55, 0.9] {
        let point = program.point(t, 1.0).expect("path");
        assert!(
            (point.0 - term_sum(&partial.x_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        assert!(
            (point.1 - term_sum(&partial.y_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }
    let at_zero = program.point(0.0, 1.0).expect("origin");
    assert!((at_zero.0 - 2.0).abs() < 1e-9);
    assert!((term_sum(&partial.x_terms, 0.0) - 2.0).abs() < 1e-9);

    let grouped = StudioCreation::new_parametric(
        "cos(2*pi*t)+(0.5*cos(6*pi*t)+(0.25*cos(10*pi*t)+0.25*cos(14*pi*t)))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = HarmonicPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.x_terms.len(), 4);
    assert!((term_sum(&grouped.x_terms, 0.3) - term_sum(&partial.x_terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new_parametric(
        "cos(2*pi*t)-(cos(6*pi*t)-(0.25*cos(10*pi*t)-0.25*cos(14*pi*t)))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    let point = subtracted
        .program()
        .expect("program")
        .point(0.3, 1.0)
        .expect("path");
    assert!((point.0 - term_sum(&difference.x_terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.x_terms.len(), 4);

    let ordered = StudioCreation::new_parametric(
        "cos(14*pi*t)+cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = HarmonicPartial::of(&ordered).expect("ordered partial");
    assert_eq!(ordered.status_caption(), "PARTIAL  7  1  3  5");
    let first = ordered.first_point(0.1, 1.0, &[]).expect("first written");
    assert!((first.0 - crate::fmath::cos(14.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let both_creation = StudioCreation::new_parametric(
        x,
        "sin(2*pi*t)+0.5*sin(6*pi*t)+0.25*sin(10*pi*t)+0.25*sin(14*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("both");
    let both = HarmonicPartial::of(&both_creation).expect("both partial");
    assert_eq!(both.x_terms.len(), 4);
    assert_eq!(both.y_terms.len(), 4);
    assert_eq!(both.frequencies.len(), 4);
    let path = both_creation
        .program()
        .expect("program")
        .point(0.0, 1.0)
        .expect("path");
    assert!((path.0 - 2.0).abs() < 1e-9);
    assert!((term_sum(&both.x_terms, 0.0) - path.0).abs() < 1e-9);
    let first = both.first_point(0.0, 1.0, &[]).expect("first of both");
    assert!((first.0 - 1.0).abs() < 1e-9);

    let graph = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("ten graph");
    assert!(HarmonicPartial::of(&graph).is_none());
    assert!(GraphPartial::of(&graph).is_none());

    for (x_source, y_source) in [
        (
            "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t)",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)",
            "sin(2*pi*t)+sin(6*pi*t)+sin(10*pi*t)+sin(14*pi*t)+sin(18*pi*t)+sin(22*pi*t)+sin(26*pi*t)+sin(30*pi*t)+sin(34*pi*t)+sin(38*pi*t)+sin(42*pi*t)+sin(46*pi*t)+sin(50*pi*t)",
        ),
        (
            "-(cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t))",
            "sin(2*pi*t)",
        ),
    ] {
        let creation =
            StudioCreation::new_parametric(x_source, y_source, 0.0, 1.0, 1.0).expect(x_source);
        assert!(HarmonicPartial::of(&creation).is_none(), "{x_source}");
    }
}

#[test]
fn a_fifth_term_names_its_first_partial() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)";
    let y = "sin(2*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("five");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(x));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert!(GraphPartial::of(&creation).is_none());
    assert_eq!(partial.x_terms.len(), 5);
    assert_eq!(partial.y_terms.len(), 1);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3  5  7  9");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 5);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let program = creation.program().expect("program");
    for t in [0.0, 0.2, 0.55, 0.9] {
        let point = program.point(t, 1.0).expect("path");
        assert!(
            (point.0 - term_sum(&partial.x_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        assert!(
            (point.1 - term_sum(&partial.y_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }
    let at_zero = program.point(0.0, 1.0).expect("origin");
    assert!((at_zero.0 - 2.25).abs() < 1e-9);
    assert!((term_sum(&partial.x_terms, 0.0) - 2.25).abs() < 1e-9);

    let grouped = StudioCreation::new_parametric(
        "cos(2*pi*t)+(0.5*cos(6*pi*t)+(0.25*cos(10*pi*t)+(0.25*cos(14*pi*t)+0.25*cos(18*pi*t))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = HarmonicPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.x_terms.len(), 5);
    assert!((term_sum(&grouped.x_terms, 0.3) - term_sum(&partial.x_terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new_parametric(
        "cos(2*pi*t)-(cos(6*pi*t)-(0.25*cos(10*pi*t)-(0.25*cos(14*pi*t)-0.25*cos(18*pi*t))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    let point = subtracted
        .program()
        .expect("program")
        .point(0.3, 1.0)
        .expect("path");
    assert!((point.0 - term_sum(&difference.x_terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.x_terms.len(), 5);

    let ordered = StudioCreation::new_parametric(
        "cos(18*pi*t)+cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = HarmonicPartial::of(&ordered).expect("ordered partial");
    assert_eq!(ordered.status_caption(), "PARTIAL  9  1  3  5  7");
    let first = ordered.first_point(0.1, 1.0, &[]).expect("first written");
    assert!((first.0 - crate::fmath::cos(18.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let both_creation = StudioCreation::new_parametric(
        x,
        "sin(2*pi*t)+0.5*sin(6*pi*t)+0.25*sin(10*pi*t)+0.25*sin(14*pi*t)+0.25*sin(18*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("both");
    let both = HarmonicPartial::of(&both_creation).expect("both partial");
    assert_eq!(both.x_terms.len(), 5);
    assert_eq!(both.y_terms.len(), 5);
    assert_eq!(both.frequencies.len(), 5);
    let path = both_creation
        .program()
        .expect("program")
        .point(0.0, 1.0)
        .expect("path");
    assert!((path.0 - 2.25).abs() < 1e-9);
    assert!((term_sum(&both.x_terms, 0.0) - path.0).abs() < 1e-9);
    let first = both.first_point(0.0, 1.0, &[]).expect("first of both");
    assert!((first.0 - 1.0).abs() < 1e-9);

    let graph = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("ten graph");
    assert!(HarmonicPartial::of(&graph).is_none());
    assert!(GraphPartial::of(&graph).is_none());

    for (x_source, y_source) in [
        (
            "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t)",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)",
            "sin(2*pi*t)+sin(6*pi*t)+sin(10*pi*t)+sin(14*pi*t)+sin(18*pi*t)+sin(22*pi*t)+sin(26*pi*t)+sin(30*pi*t)+sin(34*pi*t)+sin(38*pi*t)+sin(42*pi*t)+sin(46*pi*t)+sin(50*pi*t)",
        ),
        (
            "-(cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t))",
            "sin(2*pi*t)",
        ),
    ] {
        let creation =
            StudioCreation::new_parametric(x_source, y_source, 0.0, 1.0, 1.0).expect(x_source);
        assert!(HarmonicPartial::of(&creation).is_none(), "{x_source}");
    }
}

#[test]
fn a_six_oscillator_path_names_its_first_partial() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)";
    let y = "sin(2*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("six");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(x));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert!(GraphPartial::of(&creation).is_none());
    assert_eq!(partial.x_terms.len(), 6);
    assert_eq!(partial.y_terms.len(), 1);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3  5  7  9  11");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 6);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let program = creation.program().expect("program");
    for t in [0.0, 0.2, 0.55, 0.9] {
        let point = program.point(t, 1.0).expect("path");
        assert!(
            (point.0 - term_sum(&partial.x_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        assert!(
            (point.1 - term_sum(&partial.y_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }
    let at_zero = program.point(0.0, 1.0).expect("origin");
    assert!((at_zero.0 - 2.5).abs() < 1e-9);
    assert!((term_sum(&partial.x_terms, 0.0) - 2.5).abs() < 1e-9);

    let grouped = StudioCreation::new_parametric(
        "cos(2*pi*t)+(0.5*cos(6*pi*t)+(0.25*cos(10*pi*t)+(0.25*cos(14*pi*t)+(0.25*cos(18*pi*t)+0.25*cos(22*pi*t)))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = HarmonicPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.x_terms.len(), 6);
    assert!((term_sum(&grouped.x_terms, 0.3) - term_sum(&partial.x_terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new_parametric(
        "cos(2*pi*t)-(cos(6*pi*t)-(0.25*cos(10*pi*t)-(0.25*cos(14*pi*t)-(0.25*cos(18*pi*t)-0.25*cos(22*pi*t)))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    let point = subtracted
        .program()
        .expect("program")
        .point(0.3, 1.0)
        .expect("path");
    assert!((point.0 - term_sum(&difference.x_terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.x_terms.len(), 6);

    let ordered = StudioCreation::new_parametric(
        "cos(22*pi*t)+cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = HarmonicPartial::of(&ordered).expect("ordered partial");
    assert_eq!(ordered.status_caption(), "PARTIAL  11  1  3  5  7  9");
    let first = ordered.first_point(0.1, 1.0, &[]).expect("first written");
    assert!((first.0 - crate::fmath::cos(22.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let both_creation = StudioCreation::new_parametric(
        x,
        "sin(2*pi*t)+0.5*sin(6*pi*t)+0.25*sin(10*pi*t)+0.25*sin(14*pi*t)+0.25*sin(18*pi*t)+0.25*sin(22*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("both");
    let both = HarmonicPartial::of(&both_creation).expect("both partial");
    assert_eq!(both.x_terms.len(), 6);
    assert_eq!(both.y_terms.len(), 6);
    assert_eq!(both.frequencies.len(), 6);
    let path = both_creation
        .program()
        .expect("program")
        .point(0.0, 1.0)
        .expect("path");
    assert!((path.0 - 2.5).abs() < 1e-9);
    assert!((term_sum(&both.x_terms, 0.0) - path.0).abs() < 1e-9);
    let first = both.first_point(0.0, 1.0, &[]).expect("first of both");
    assert!((first.0 - 1.0).abs() < 1e-9);

    let unit = StudioCreation::new_parametric(
        "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        HarmonicPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11"
    );

    let five_graph = StudioCreation::new(
        "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("five graph");
    assert!(HarmonicPartial::of(&five_graph).is_none());
    assert_eq!(
        GraphPartial::of(&five_graph)
            .expect("graph partial")
            .terms
            .len(),
        5
    );
    let ten_graph = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("ten graph");
    assert!(HarmonicPartial::of(&ten_graph).is_none());
    assert!(GraphPartial::of(&ten_graph).is_none());
    let inexact = StudioCreation::new_parametric(x, y, 0.0, 1.0, 0.1).expect("knob");
    assert!(HarmonicPartial::of(&inexact).is_none());

    for (x_source, y_source) in [
        (
            "-(cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t))",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t)",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)",
            "sin(2*pi*t)+sin(6*pi*t)+sin(10*pi*t)+sin(14*pi*t)+sin(18*pi*t)+sin(22*pi*t)+sin(26*pi*t)+sin(30*pi*t)+sin(34*pi*t)+sin(38*pi*t)+sin(42*pi*t)+sin(46*pi*t)+sin(50*pi*t)",
        ),
    ] {
        let creation =
            StudioCreation::new_parametric(x_source, y_source, 0.0, 1.0, 1.0).expect(x_source);
        assert!(HarmonicPartial::of(&creation).is_none(), "{x_source}");
        assert!(GraphPartial::of(&creation).is_none(), "{x_source}");
    }
}

#[test]
fn a_seven_oscillator_path_names_its_first_partial() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)";
    let y = "sin(2*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("seven");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(x));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert!(GraphPartial::of(&creation).is_none());
    assert_eq!(partial.x_terms.len(), 7);
    assert_eq!(partial.y_terms.len(), 1);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3  5  7  9  11  13");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 7);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let program = creation.program().expect("program");
    for t in [0.0, 0.2, 0.55, 0.9] {
        let point = program.point(t, 1.0).expect("path");
        assert!(
            (point.0 - term_sum(&partial.x_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        assert!(
            (point.1 - term_sum(&partial.y_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }
    let at_zero = program.point(0.0, 1.0).expect("origin");
    assert!((at_zero.0 - 2.75).abs() < 1e-9);
    assert!((term_sum(&partial.x_terms, 0.0) - 2.75).abs() < 1e-9);

    let grouped = StudioCreation::new_parametric(
        "cos(2*pi*t)+(0.5*cos(6*pi*t)+(0.25*cos(10*pi*t)+(0.25*cos(14*pi*t)+(0.25*cos(18*pi*t)+(0.25*cos(22*pi*t)+0.25*cos(26*pi*t))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = HarmonicPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.x_terms.len(), 7);
    assert!((term_sum(&grouped.x_terms, 0.3) - term_sum(&partial.x_terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new_parametric(
        "cos(2*pi*t)-(cos(6*pi*t)-(0.25*cos(10*pi*t)-(0.25*cos(14*pi*t)-(0.25*cos(18*pi*t)-(0.25*cos(22*pi*t)-0.25*cos(26*pi*t))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    let point = subtracted
        .program()
        .expect("program")
        .point(0.3, 1.0)
        .expect("path");
    assert!((point.0 - term_sum(&difference.x_terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.x_terms.len(), 7);

    let ordered = StudioCreation::new_parametric(
        "cos(26*pi*t)+cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = HarmonicPartial::of(&ordered).expect("ordered partial");
    assert_eq!(ordered.status_caption(), "PARTIAL  13  1  3  5  7  9  11");
    let first = ordered.first_point(0.1, 1.0, &[]).expect("first written");
    assert!((first.0 - crate::fmath::cos(26.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let both_creation = StudioCreation::new_parametric(
        x,
        "sin(2*pi*t)+0.5*sin(6*pi*t)+0.25*sin(10*pi*t)+0.25*sin(14*pi*t)+0.25*sin(18*pi*t)+0.25*sin(22*pi*t)+0.25*sin(26*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("both");
    let both = HarmonicPartial::of(&both_creation).expect("both partial");
    assert_eq!(both.x_terms.len(), 7);
    assert_eq!(both.y_terms.len(), 7);
    assert_eq!(both.frequencies.len(), 7);
    let path = both_creation
        .program()
        .expect("program")
        .point(0.0, 1.0)
        .expect("path");
    assert!((path.0 - 2.75).abs() < 1e-9);
    assert!((term_sum(&both.x_terms, 0.0) - path.0).abs() < 1e-9);
    let first = both.first_point(0.0, 1.0, &[]).expect("first of both");
    assert!((first.0 - 1.0).abs() < 1e-9);

    let unit = StudioCreation::new_parametric(
        "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        HarmonicPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13"
    );

    let six_graph = StudioCreation::new(
        "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("six graph");
    assert!(HarmonicPartial::of(&six_graph).is_none());
    assert_eq!(
        GraphPartial::of(&six_graph)
            .expect("graph partial")
            .terms
            .len(),
        6
    );
    let ten_graph = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("ten graph");
    assert!(HarmonicPartial::of(&ten_graph).is_none());
    assert!(GraphPartial::of(&ten_graph).is_none());
    let inexact = StudioCreation::new_parametric(x, y, 0.0, 1.0, 0.1).expect("knob");
    assert!(HarmonicPartial::of(&inexact).is_none());

    for (x_source, y_source) in [
        (
            "-(cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t))",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t)",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)",
            "sin(2*pi*t)+sin(6*pi*t)+sin(10*pi*t)+sin(14*pi*t)+sin(18*pi*t)+sin(22*pi*t)+sin(26*pi*t)+sin(30*pi*t)+sin(34*pi*t)+sin(38*pi*t)+sin(42*pi*t)+sin(46*pi*t)+sin(50*pi*t)",
        ),
    ] {
        let creation =
            StudioCreation::new_parametric(x_source, y_source, 0.0, 1.0, 1.0).expect(x_source);
        assert!(HarmonicPartial::of(&creation).is_none(), "{x_source}");
        assert!(GraphPartial::of(&creation).is_none(), "{x_source}");
    }
}

#[test]
fn an_eight_oscillator_path_names_its_first_partial() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)";
    let y = "sin(2*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("eight");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(x));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert!(GraphPartial::of(&creation).is_none());
    assert_eq!(partial.x_terms.len(), 8);
    assert_eq!(partial.y_terms.len(), 1);
    assert_eq!(
        partial.status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15"
    );
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
            "term 8 freq=15 hz=1650".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 8);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_eq!(sound.notes[7].freq, 1650.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let program = creation.program().expect("program");
    for t in [0.0, 0.2, 0.55, 0.9] {
        let point = program.point(t, 1.0).expect("path");
        assert!(
            (point.0 - term_sum(&partial.x_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        assert!(
            (point.1 - term_sum(&partial.y_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }
    let at_zero = program.point(0.0, 1.0).expect("origin");
    assert!((at_zero.0 - 3.0).abs() < 1e-9);
    assert!((term_sum(&partial.x_terms, 0.0) - 3.0).abs() < 1e-9);

    let grouped = StudioCreation::new_parametric(
        "cos(2*pi*t)+(0.5*cos(6*pi*t)+(0.25*cos(10*pi*t)+(0.25*cos(14*pi*t)+(0.25*cos(18*pi*t)+(0.25*cos(22*pi*t)+(0.25*cos(26*pi*t)+0.25*cos(30*pi*t)))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = HarmonicPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.x_terms.len(), 8);
    assert!((term_sum(&grouped.x_terms, 0.3) - term_sum(&partial.x_terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new_parametric(
        "cos(2*pi*t)-(cos(6*pi*t)-(0.25*cos(10*pi*t)-(0.25*cos(14*pi*t)-(0.25*cos(18*pi*t)-(0.25*cos(22*pi*t)-(0.25*cos(26*pi*t)-0.25*cos(30*pi*t)))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    let point = subtracted
        .program()
        .expect("program")
        .point(0.3, 1.0)
        .expect("path");
    assert!((point.0 - term_sum(&difference.x_terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.x_terms.len(), 8);

    let ordered = StudioCreation::new_parametric(
        "cos(30*pi*t)+cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = HarmonicPartial::of(&ordered).expect("ordered partial");
    assert_eq!(
        ordered.status_caption(),
        "PARTIAL  15  1  3  5  7  9  11  13"
    );
    let first = ordered.first_point(0.1, 1.0, &[]).expect("first written");
    assert!((first.0 - crate::fmath::cos(30.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let both_creation = StudioCreation::new_parametric(
        x,
        "sin(2*pi*t)+0.5*sin(6*pi*t)+0.25*sin(10*pi*t)+0.25*sin(14*pi*t)+0.25*sin(18*pi*t)+0.25*sin(22*pi*t)+0.25*sin(26*pi*t)+0.25*sin(30*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("both");
    let both = HarmonicPartial::of(&both_creation).expect("both partial");
    assert_eq!(both.x_terms.len(), 8);
    assert_eq!(both.y_terms.len(), 8);
    assert_eq!(both.frequencies.len(), 8);
    let path = both_creation
        .program()
        .expect("program")
        .point(0.0, 1.0)
        .expect("path");
    assert!((path.0 - 3.0).abs() < 1e-9);
    assert!((term_sum(&both.x_terms, 0.0) - path.0).abs() < 1e-9);
    let first = both.first_point(0.0, 1.0, &[]).expect("first of both");
    assert!((first.0 - 1.0).abs() < 1e-9);

    let unit = StudioCreation::new_parametric(
        "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        HarmonicPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15"
    );

    let seven_graph = StudioCreation::new(
        "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("seven graph");
    assert!(HarmonicPartial::of(&seven_graph).is_none());
    assert_eq!(
        GraphPartial::of(&seven_graph)
            .expect("graph partial")
            .terms
            .len(),
        7
    );
    let ten_graph = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("ten graph");
    assert!(HarmonicPartial::of(&ten_graph).is_none());
    assert!(GraphPartial::of(&ten_graph).is_none());
    let inexact = StudioCreation::new_parametric(x, y, 0.0, 1.0, 0.1).expect("knob");
    assert!(HarmonicPartial::of(&inexact).is_none());

    for (x_source, y_source) in [
        (
            "-(cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t))",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t)",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)",
            "sin(2*pi*t)+sin(6*pi*t)+sin(10*pi*t)+sin(14*pi*t)+sin(18*pi*t)+sin(22*pi*t)+sin(26*pi*t)+sin(30*pi*t)+sin(34*pi*t)+sin(38*pi*t)+sin(42*pi*t)+sin(46*pi*t)+sin(50*pi*t)",
        ),
    ] {
        let creation =
            StudioCreation::new_parametric(x_source, y_source, 0.0, 1.0, 1.0).expect(x_source);
        assert!(HarmonicPartial::of(&creation).is_none(), "{x_source}");
        assert!(GraphPartial::of(&creation).is_none(), "{x_source}");
    }
}

#[test]
fn a_nine_oscillator_path_names_its_first_partial() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)";
    let y = "sin(2*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("nine");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(x));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert!(GraphPartial::of(&creation).is_none());
    assert_eq!(partial.x_terms.len(), 9);
    assert_eq!(partial.y_terms.len(), 1);
    assert_eq!(
        partial.status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17"
    );
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
            "term 8 freq=15 hz=1650".to_string(),
            "term 9 freq=17 hz=1870".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 9);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_eq!(sound.notes[7].freq, 1650.0);
    assert_eq!(sound.notes[8].freq, 1870.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let program = creation.program().expect("program");
    for t in [0.0, 0.2, 0.55, 0.9] {
        let point = program.point(t, 1.0).expect("path");
        assert!(
            (point.0 - term_sum(&partial.x_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        assert!(
            (point.1 - term_sum(&partial.y_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }
    let at_zero = program.point(0.0, 1.0).expect("origin");
    assert!((at_zero.0 - 3.25).abs() < 1e-9);
    assert!((term_sum(&partial.x_terms, 0.0) - 3.25).abs() < 1e-9);

    let grouped = StudioCreation::new_parametric(
        "cos(2*pi*t)+(0.5*cos(6*pi*t)+(0.25*cos(10*pi*t)+(0.25*cos(14*pi*t)+(0.25*cos(18*pi*t)+(0.25*cos(22*pi*t)+(0.25*cos(26*pi*t)+(0.25*cos(30*pi*t)+0.25*cos(34*pi*t))))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = HarmonicPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.x_terms.len(), 9);
    assert!((term_sum(&grouped.x_terms, 0.3) - term_sum(&partial.x_terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new_parametric(
        "cos(2*pi*t)-(cos(6*pi*t)-(0.25*cos(10*pi*t)-(0.25*cos(14*pi*t)-(0.25*cos(18*pi*t)-(0.25*cos(22*pi*t)-(0.25*cos(26*pi*t)-(0.25*cos(30*pi*t)-0.25*cos(34*pi*t))))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    let point = subtracted
        .program()
        .expect("program")
        .point(0.3, 1.0)
        .expect("path");
    assert!((point.0 - term_sum(&difference.x_terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.x_terms.len(), 9);

    let ordered = StudioCreation::new_parametric(
        "cos(34*pi*t)+cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = HarmonicPartial::of(&ordered).expect("ordered partial");
    assert_eq!(
        ordered.status_caption(),
        "PARTIAL  17  1  3  5  7  9  11  13  15"
    );
    let first = ordered.first_point(0.1, 1.0, &[]).expect("first written");
    assert!((first.0 - crate::fmath::cos(34.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let both_creation = StudioCreation::new_parametric(
        x,
        "sin(2*pi*t)+0.5*sin(6*pi*t)+0.25*sin(10*pi*t)+0.25*sin(14*pi*t)+0.25*sin(18*pi*t)+0.25*sin(22*pi*t)+0.25*sin(26*pi*t)+0.25*sin(30*pi*t)+0.25*sin(34*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("both");
    let both = HarmonicPartial::of(&both_creation).expect("both partial");
    assert_eq!(both.x_terms.len(), 9);
    assert_eq!(both.y_terms.len(), 9);
    assert_eq!(both.frequencies.len(), 9);
    let path = both_creation
        .program()
        .expect("program")
        .point(0.0, 1.0)
        .expect("path");
    assert!((path.0 - 3.25).abs() < 1e-9);
    assert!((term_sum(&both.x_terms, 0.0) - path.0).abs() < 1e-9);
    let first = both.first_point(0.0, 1.0, &[]).expect("first of both");
    assert!((first.0 - 1.0).abs() < 1e-9);

    let unit = StudioCreation::new_parametric(
        "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        HarmonicPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17"
    );

    let eight_graph = StudioCreation::new(
        "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("eight graph");
    assert!(HarmonicPartial::of(&eight_graph).is_none());
    assert_eq!(
        GraphPartial::of(&eight_graph)
            .expect("graph partial")
            .terms
            .len(),
        8
    );
    let ten_graph = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("ten graph");
    assert!(HarmonicPartial::of(&ten_graph).is_none());
    assert!(GraphPartial::of(&ten_graph).is_none());
    let inexact = StudioCreation::new_parametric(x, y, 0.0, 1.0, 0.1).expect("knob");
    assert!(HarmonicPartial::of(&inexact).is_none());

    for (x_source, y_source) in [
        (
            "-(cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t))",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t)",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)",
            "sin(2*pi*t)+sin(6*pi*t)+sin(10*pi*t)+sin(14*pi*t)+sin(18*pi*t)+sin(22*pi*t)+sin(26*pi*t)+sin(30*pi*t)+sin(34*pi*t)+sin(38*pi*t)+sin(42*pi*t)+sin(46*pi*t)+sin(50*pi*t)",
        ),
    ] {
        let creation =
            StudioCreation::new_parametric(x_source, y_source, 0.0, 1.0, 1.0).expect(x_source);
        assert!(HarmonicPartial::of(&creation).is_none(), "{x_source}");
        assert!(GraphPartial::of(&creation).is_none(), "{x_source}");
    }
}

#[test]
fn a_ten_oscillator_path_names_its_first_partial() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t)";
    let y = "sin(2*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("ten");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(x));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert!(GraphPartial::of(&creation).is_none());
    assert_eq!(partial.x_terms.len(), 10);
    assert_eq!(partial.y_terms.len(), 1);
    assert_eq!(
        partial.status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19"
    );
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
            "term 8 freq=15 hz=1650".to_string(),
            "term 9 freq=17 hz=1870".to_string(),
            "term 10 freq=19 hz=2090".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 10);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_eq!(sound.notes[7].freq, 1650.0);
    assert_eq!(sound.notes[8].freq, 1870.0);
    assert_eq!(sound.notes[9].freq, 2090.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let program = creation.program().expect("program");
    for t in [0.0, 0.2, 0.55, 0.9] {
        let point = program.point(t, 1.0).expect("path");
        assert!(
            (point.0 - term_sum(&partial.x_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        assert!(
            (point.1 - term_sum(&partial.y_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }
    let at_zero = program.point(0.0, 1.0).expect("origin");
    assert!((at_zero.0 - 3.5).abs() < 1e-9);
    assert!((term_sum(&partial.x_terms, 0.0) - 3.5).abs() < 1e-9);

    let grouped = StudioCreation::new_parametric(
        "cos(2*pi*t)+(0.5*cos(6*pi*t)+(0.25*cos(10*pi*t)+(0.25*cos(14*pi*t)+(0.25*cos(18*pi*t)+(0.25*cos(22*pi*t)+(0.25*cos(26*pi*t)+(0.25*cos(30*pi*t)+(0.25*cos(34*pi*t)+0.25*cos(38*pi*t)))))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = HarmonicPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.x_terms.len(), 10);
    assert!((term_sum(&grouped.x_terms, 0.3) - term_sum(&partial.x_terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new_parametric(
        "cos(2*pi*t)-(cos(6*pi*t)-(0.25*cos(10*pi*t)-(0.25*cos(14*pi*t)-(0.25*cos(18*pi*t)-(0.25*cos(22*pi*t)-(0.25*cos(26*pi*t)-(0.25*cos(30*pi*t)-(0.25*cos(34*pi*t)-0.25*cos(38*pi*t)))))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    let point = subtracted
        .program()
        .expect("program")
        .point(0.3, 1.0)
        .expect("path");
    assert!((point.0 - term_sum(&difference.x_terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.x_terms.len(), 10);

    let ordered = StudioCreation::new_parametric(
        "cos(38*pi*t)+cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = HarmonicPartial::of(&ordered).expect("ordered partial");
    assert_eq!(
        ordered.status_caption(),
        "PARTIAL  19  1  3  5  7  9  11  13  15  17"
    );
    let first = ordered.first_point(0.1, 1.0, &[]).expect("first written");
    assert!((first.0 - crate::fmath::cos(38.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let both_creation = StudioCreation::new_parametric(
        x,
        "sin(2*pi*t)+0.5*sin(6*pi*t)+0.25*sin(10*pi*t)+0.25*sin(14*pi*t)+0.25*sin(18*pi*t)+0.25*sin(22*pi*t)+0.25*sin(26*pi*t)+0.25*sin(30*pi*t)+0.25*sin(34*pi*t)+0.25*sin(38*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("both");
    let both = HarmonicPartial::of(&both_creation).expect("both partial");
    assert_eq!(both.x_terms.len(), 10);
    assert_eq!(both.y_terms.len(), 10);
    assert_eq!(both.frequencies.len(), 10);
    let path = both_creation
        .program()
        .expect("program")
        .point(0.0, 1.0)
        .expect("path");
    assert!((path.0 - 3.5).abs() < 1e-9);
    assert!((term_sum(&both.x_terms, 0.0) - path.0).abs() < 1e-9);
    let first = both.first_point(0.0, 1.0, &[]).expect("first of both");
    assert!((first.0 - 1.0).abs() < 1e-9);

    let unit = StudioCreation::new_parametric(
        "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        HarmonicPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19"
    );

    let nine_graph = StudioCreation::new(
        "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("nine graph");
    assert!(HarmonicPartial::of(&nine_graph).is_none());
    assert_eq!(
        GraphPartial::of(&nine_graph)
            .expect("graph partial")
            .terms
            .len(),
        9
    );
    let ten_graph = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("ten graph");
    assert!(HarmonicPartial::of(&ten_graph).is_none());
    assert!(GraphPartial::of(&ten_graph).is_none());
    let inexact = StudioCreation::new_parametric(x, y, 0.0, 1.0, 0.1).expect("knob");
    assert!(HarmonicPartial::of(&inexact).is_none());

    for (x_source, y_source) in [
        (
            "-(cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t))",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t)",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)",
            "sin(2*pi*t)+sin(6*pi*t)+sin(10*pi*t)+sin(14*pi*t)+sin(18*pi*t)+sin(22*pi*t)+sin(26*pi*t)+sin(30*pi*t)+sin(34*pi*t)+sin(38*pi*t)+sin(42*pi*t)+sin(46*pi*t)+sin(50*pi*t)",
        ),
    ] {
        let creation =
            StudioCreation::new_parametric(x_source, y_source, 0.0, 1.0, 1.0).expect(x_source);
        assert!(HarmonicPartial::of(&creation).is_none(), "{x_source}");
        assert!(GraphPartial::of(&creation).is_none(), "{x_source}");
    }
}

#[test]
fn an_eleven_oscillator_path_names_its_first_partial() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t)+0.25*cos(42*pi*t)";
    let y = "sin(2*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("eleven");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(x));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert!(GraphPartial::of(&creation).is_none());
    assert_eq!(partial.x_terms.len(), 11);
    assert_eq!(partial.y_terms.len(), 1);
    assert_eq!(
        partial.status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19  21"
    );
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
            "term 8 freq=15 hz=1650".to_string(),
            "term 9 freq=17 hz=1870".to_string(),
            "term 10 freq=19 hz=2090".to_string(),
            "term 11 freq=21 hz=2310".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 11);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_eq!(sound.notes[7].freq, 1650.0);
    assert_eq!(sound.notes[8].freq, 1870.0);
    assert_eq!(sound.notes[9].freq, 2090.0);
    assert_eq!(sound.notes[10].freq, 2310.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let program = creation.program().expect("program");
    for t in [0.0, 0.2, 0.55, 0.9] {
        let point = program.point(t, 1.0).expect("path");
        assert!(
            (point.0 - term_sum(&partial.x_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        assert!(
            (point.1 - term_sum(&partial.y_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }
    let at_zero = program.point(0.0, 1.0).expect("origin");
    assert!((at_zero.0 - 3.75).abs() < 1e-9);
    assert!((term_sum(&partial.x_terms, 0.0) - 3.75).abs() < 1e-9);

    let grouped = StudioCreation::new_parametric(
        "cos(2*pi*t)+(0.5*cos(6*pi*t)+(0.25*cos(10*pi*t)+(0.25*cos(14*pi*t)+(0.25*cos(18*pi*t)+(0.25*cos(22*pi*t)+(0.25*cos(26*pi*t)+(0.25*cos(30*pi*t)+(0.25*cos(34*pi*t)+(0.25*cos(38*pi*t)+0.25*cos(42*pi*t))))))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = HarmonicPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.x_terms.len(), 11);
    assert!((term_sum(&grouped.x_terms, 0.3) - term_sum(&partial.x_terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new_parametric(
        "cos(2*pi*t)-(cos(6*pi*t)-(0.25*cos(10*pi*t)-(0.25*cos(14*pi*t)-(0.25*cos(18*pi*t)-(0.25*cos(22*pi*t)-(0.25*cos(26*pi*t)-(0.25*cos(30*pi*t)-(0.25*cos(34*pi*t)-(0.25*cos(38*pi*t)-0.25*cos(42*pi*t))))))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    let point = subtracted
        .program()
        .expect("program")
        .point(0.3, 1.0)
        .expect("path");
    assert!((point.0 - term_sum(&difference.x_terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.x_terms.len(), 11);

    let ordered = StudioCreation::new_parametric(
        "cos(42*pi*t)+cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = HarmonicPartial::of(&ordered).expect("ordered partial");
    assert_eq!(
        ordered.status_caption(),
        "PARTIAL  21  1  3  5  7  9  11  13  15  17  19"
    );
    let first = ordered.first_point(0.1, 1.0, &[]).expect("first written");
    assert!((first.0 - crate::fmath::cos(42.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let both_creation = StudioCreation::new_parametric(
        x,
        "sin(2*pi*t)+0.5*sin(6*pi*t)+0.25*sin(10*pi*t)+0.25*sin(14*pi*t)+0.25*sin(18*pi*t)+0.25*sin(22*pi*t)+0.25*sin(26*pi*t)+0.25*sin(30*pi*t)+0.25*sin(34*pi*t)+0.25*sin(38*pi*t)+0.25*sin(42*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("both");
    let both = HarmonicPartial::of(&both_creation).expect("both partial");
    assert_eq!(both.x_terms.len(), 11);
    assert_eq!(both.y_terms.len(), 11);
    assert_eq!(both.frequencies.len(), 11);
    let path = both_creation
        .program()
        .expect("program")
        .point(0.0, 1.0)
        .expect("path");
    assert!((path.0 - 3.75).abs() < 1e-9);
    assert!((term_sum(&both.x_terms, 0.0) - path.0).abs() < 1e-9);
    let first = both.first_point(0.0, 1.0, &[]).expect("first of both");
    assert!((first.0 - 1.0).abs() < 1e-9);

    let unit = StudioCreation::new_parametric(
        "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        HarmonicPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19  21"
    );

    let ten_graph = StudioCreation::new(
        "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)+0.25*sin(38*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("ten graph");
    assert!(HarmonicPartial::of(&ten_graph).is_none());
    assert_eq!(
        GraphPartial::of(&ten_graph)
            .expect("graph partial")
            .terms
            .len(),
        10
    );
    let eleven_graph = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("eleven graph");
    assert!(HarmonicPartial::of(&eleven_graph).is_none());
    assert!(GraphPartial::of(&eleven_graph).is_none());
    let inexact = StudioCreation::new_parametric(x, y, 0.0, 1.0, 0.1).expect("knob");
    assert!(HarmonicPartial::of(&inexact).is_none());

    for (x_source, y_source) in [
        (
            "-(cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t))",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t)",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)",
            "sin(2*pi*t)+sin(6*pi*t)+sin(10*pi*t)+sin(14*pi*t)+sin(18*pi*t)+sin(22*pi*t)+sin(26*pi*t)+sin(30*pi*t)+sin(34*pi*t)+sin(38*pi*t)+sin(42*pi*t)+sin(46*pi*t)+sin(50*pi*t)",
        ),
    ] {
        let creation =
            StudioCreation::new_parametric(x_source, y_source, 0.0, 1.0, 1.0).expect(x_source);
        assert!(HarmonicPartial::of(&creation).is_none(), "{x_source}");
        assert!(GraphPartial::of(&creation).is_none(), "{x_source}");
    }
}

#[test]
fn a_twelve_oscillator_path_names_its_first_partial() {
    let x = "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t)+0.25*cos(42*pi*t)+0.25*cos(46*pi*t)";
    let y = "sin(2*pi*t)";
    let creation = StudioCreation::new_parametric(x, y, 0.0, 1.0, 1.0).expect("twelve");
    let file = creation.to_num_file();
    let partial = HarmonicPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(x));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(PathClosure::of(&creation).report_lines().is_empty());
    assert!(PathClosure::of(&creation).oscillator_tones().is_none());
    assert!(GraphPartial::of(&creation).is_none());
    assert_eq!(partial.x_terms.len(), 12);
    assert_eq!(partial.y_terms.len(), 1);
    assert_eq!(
        partial.status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19  21  23"
    );
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
            "term 8 freq=15 hz=1650".to_string(),
            "term 9 freq=17 hz=1870".to_string(),
            "term 10 freq=19 hz=2090".to_string(),
            "term 11 freq=21 hz=2310".to_string(),
            "term 12 freq=23 hz=2530".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 12);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_eq!(sound.notes[7].freq, 1650.0);
    assert_eq!(sound.notes[8].freq, 1870.0);
    assert_eq!(sound.notes[9].freq, 2090.0);
    assert_eq!(sound.notes[10].freq, 2310.0);
    assert_eq!(sound.notes[11].freq, 2530.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let program = creation.program().expect("program");
    for t in [0.0, 0.2, 0.55, 0.9] {
        let point = program.point(t, 1.0).expect("path");
        assert!(
            (point.0 - term_sum(&partial.x_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        assert!(
            (point.1 - term_sum(&partial.y_terms, t)).abs() < 1e-9,
            "t={t}"
        );
        let first = partial.first_point(t, 1.0, &[]).expect("first term");
        assert!((first.0 - crate::fmath::cos(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
        assert!((first.1 - crate::fmath::sin(t.mul_add(std::f64::consts::TAU, 0.0))).abs() < 1e-9);
    }
    let at_zero = program.point(0.0, 1.0).expect("origin");
    assert!((at_zero.0 - 4.0).abs() < 1e-9);
    assert!((term_sum(&partial.x_terms, 0.0) - 4.0).abs() < 1e-9);

    let grouped = StudioCreation::new_parametric(
        "cos(2*pi*t)+(0.5*cos(6*pi*t)+(0.25*cos(10*pi*t)+(0.25*cos(14*pi*t)+(0.25*cos(18*pi*t)+(0.25*cos(22*pi*t)+(0.25*cos(26*pi*t)+(0.25*cos(30*pi*t)+(0.25*cos(34*pi*t)+(0.25*cos(38*pi*t)+(0.25*cos(42*pi*t)+0.25*cos(46*pi*t)))))))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = HarmonicPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.x_terms.len(), 12);
    assert!((term_sum(&grouped.x_terms, 0.3) - term_sum(&partial.x_terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new_parametric(
        "cos(2*pi*t)-(cos(6*pi*t)-(0.25*cos(10*pi*t)-(0.25*cos(14*pi*t)-(0.25*cos(18*pi*t)-(0.25*cos(22*pi*t)-(0.25*cos(26*pi*t)-(0.25*cos(30*pi*t)-(0.25*cos(34*pi*t)-(0.25*cos(38*pi*t)-(0.25*cos(42*pi*t)-0.25*cos(46*pi*t)))))))))))",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = HarmonicPartial::of(&subtracted).expect("signed partial");
    let point = subtracted
        .program()
        .expect("program")
        .point(0.3, 1.0)
        .expect("path");
    assert!((point.0 - term_sum(&difference.x_terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.x_terms.len(), 12);

    let ordered = StudioCreation::new_parametric(
        "cos(46*pi*t)+cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = HarmonicPartial::of(&ordered).expect("ordered partial");
    assert_eq!(
        ordered.status_caption(),
        "PARTIAL  23  1  3  5  7  9  11  13  15  17  19  21"
    );
    let first = ordered.first_point(0.1, 1.0, &[]).expect("first written");
    assert!((first.0 - crate::fmath::cos(46.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let both_creation = StudioCreation::new_parametric(
        x,
        "sin(2*pi*t)+0.5*sin(6*pi*t)+0.25*sin(10*pi*t)+0.25*sin(14*pi*t)+0.25*sin(18*pi*t)+0.25*sin(22*pi*t)+0.25*sin(26*pi*t)+0.25*sin(30*pi*t)+0.25*sin(34*pi*t)+0.25*sin(38*pi*t)+0.25*sin(42*pi*t)+0.25*sin(46*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("both");
    let both = HarmonicPartial::of(&both_creation).expect("both partial");
    assert_eq!(both.x_terms.len(), 12);
    assert_eq!(both.y_terms.len(), 12);
    assert_eq!(both.frequencies.len(), 12);
    let path = both_creation
        .program()
        .expect("program")
        .point(0.0, 1.0)
        .expect("path");
    assert!((path.0 - 4.0).abs() < 1e-9);
    assert!((term_sum(&both.x_terms, 0.0) - path.0).abs() < 1e-9);
    let first = both.first_point(0.0, 1.0, &[]).expect("first of both");
    assert!((first.0 - 1.0).abs() < 1e-9);

    let unit = StudioCreation::new_parametric(
        "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)",
        y,
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        HarmonicPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19  21  23"
    );

    let eleven_graph = StudioCreation::new(
        "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)+0.25*sin(38*pi*x)+0.25*sin(42*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("eleven graph");
    assert!(HarmonicPartial::of(&eleven_graph).is_none());
    assert_eq!(
        GraphPartial::of(&eleven_graph)
            .expect("graph partial")
            .terms
            .len(),
        11
    );
    let twelve_graph = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("twelve graph");
    assert!(HarmonicPartial::of(&twelve_graph).is_none());
    assert!(GraphPartial::of(&twelve_graph).is_none());
    let inexact = StudioCreation::new_parametric(x, y, 0.0, 1.0, 0.1).expect("knob");
    assert!(HarmonicPartial::of(&inexact).is_none());

    for (x_source, y_source) in [
        (
            "-(cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t))",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t)",
            "sin(2*pi*t)",
        ),
        (
            "cos(2*pi*t)",
            "sin(2*pi*t)+sin(6*pi*t)+sin(10*pi*t)+sin(14*pi*t)+sin(18*pi*t)+sin(22*pi*t)+sin(26*pi*t)+sin(30*pi*t)+sin(34*pi*t)+sin(38*pi*t)+sin(42*pi*t)+sin(46*pi*t)+sin(50*pi*t)",
        ),
    ] {
        let creation =
            StudioCreation::new_parametric(x_source, y_source, 0.0, 1.0, 1.0).expect(x_source);
        assert!(HarmonicPartial::of(&creation).is_none(), "{x_source}");
        assert!(GraphPartial::of(&creation).is_none(), "{x_source}");
    }
}

#[test]
fn a_two_oscillator_graph_names_its_first_partial() {
    let source = "sin(2*pi*x)+0.5*sin(6*pi*x)";
    let creation = StudioCreation::new(source, 0.0, 1.0, 1.0).expect("graph");
    let file = creation.to_num_file();
    let partial = GraphPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(source));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(HarmonicPartial::of(&creation).is_none());
    assert!(GraphSlope::of_creation(&creation).is_none());
    assert_eq!(partial.terms.len(), 2);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_ne!(sound, creation.to_melody(32));

    let expr = creation
        .program()
        .expect("program")
        .voice_expression()
        .clone();
    for x in [0.0, 0.2, 0.55, 0.9] {
        let height = crate::studio::eval(&expr, x, 1.0);
        assert!((height - term_sum(&partial.terms, x)).abs() < 1e-9, "x={x}");
        let first = partial.first_value(x, 1.0, &[]).expect("first term");
        assert!((first - crate::fmath::sin(x * std::f64::consts::TAU)).abs() < 1e-9);
    }

    let subtracted =
        StudioCreation::new("sin(2*pi*x)-0.5*sin(6*pi*x)", 0.0, 1.0, 1.0).expect("difference");
    let difference = GraphPartial::of(&subtracted).expect("signed partial");
    let height = crate::studio::eval(
        subtracted.program().expect("program").voice_expression(),
        0.3,
        1.0,
    );
    assert!((height - term_sum(&difference.terms, 0.3)).abs() < 1e-9);

    let ordered = StudioCreation::new("sin(6*pi*x)+sin(2*pi*x)", 0.0, 1.0, 1.0).expect("order");
    let ordered = GraphPartial::of(&ordered).expect("ordered partial");
    assert_eq!(ordered.status_caption(), "PARTIAL  3  1");
    let first = ordered.first_value(0.1, 1.0, &[]).expect("first written");
    assert!((first - crate::fmath::sin(6.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let slope = StudioCreation::new("sin(a*x)+x/3", -2.0, 2.0, 1.0).expect("slope");
    assert!(GraphPartial::of(&slope).is_none());
    assert!(matches!(
        GraphSlope::of_creation(&slope),
        Some(GraphSlope::Derivative(_))
    ));

    for absent in [
        "sin(2*pi*x)",
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
        "-(sin(2*pi*x)+sin(6*pi*x))",
        "sin(2*pi*x)*sin(6*pi*x)",
        "sin(a*x)",
        "floor(x)+x",
    ] {
        let creation = StudioCreation::new(absent, 0.0, 1.0, 1.0).expect(absent);
        assert!(GraphPartial::of(&creation).is_none(), "{absent}");
    }
    let path =
        StudioCreation::new_parametric("cos(2*pi*t)+cos(6*pi*t)", "sin(2*pi*t)", 0.0, 1.0, 1.0)
            .expect("path");
    assert!(GraphPartial::of(&path).is_none());
    assert!(HarmonicPartial::of(&path).is_some());
    let inexact = StudioCreation::new(source, 0.0, 1.0, 0.1).expect("knob");
    assert!(GraphPartial::of(&inexact).is_none());
}

#[test]
fn a_three_oscillator_graph_names_its_first_partial() {
    let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)";
    let creation = StudioCreation::new(source, 0.0, 1.0, 1.0).expect("graph");
    let file = creation.to_num_file();
    let partial = GraphPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(source));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(HarmonicPartial::of(&creation).is_none());
    assert!(GraphSlope::of_creation(&creation).is_none());
    assert_eq!(partial.terms.len(), 3);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3  5");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_ne!(sound, creation.to_melody(32));

    let expr = creation
        .program()
        .expect("program")
        .voice_expression()
        .clone();
    for x in [0.0, 0.2, 0.55, 0.9] {
        let height = crate::studio::eval(&expr, x, 1.0);
        assert!((height - term_sum(&partial.terms, x)).abs() < 1e-9, "x={x}");
        let first = partial.first_value(x, 1.0, &[]).expect("first term");
        assert!((first - crate::fmath::sin(x * std::f64::consts::TAU)).abs() < 1e-9);
    }

    let grouped = StudioCreation::new(
        "sin(2*pi*x)+(0.5*sin(6*pi*x)+0.25*sin(10*pi*x))",
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = GraphPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert!((term_sum(&grouped.terms, 0.3) - term_sum(&partial.terms, 0.3)).abs() < 1e-9);

    let subtracted =
        StudioCreation::new("sin(2*pi*x)-(sin(6*pi*x)-0.25*sin(10*pi*x))", 0.0, 1.0, 1.0)
            .expect("distributed");
    let difference = GraphPartial::of(&subtracted).expect("signed partial");
    let height = crate::studio::eval(
        subtracted.program().expect("program").voice_expression(),
        0.3,
        1.0,
    );
    assert!((height - term_sum(&difference.terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.terms.len(), 3);

    for absent in [
        "-(sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x))",
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
    ] {
        let creation = StudioCreation::new(absent, 0.0, 1.0, 1.0).expect(absent);
        assert!(GraphPartial::of(&creation).is_none(), "{absent}");
    }
}

#[test]
fn a_four_oscillator_graph_names_its_first_partial() {
    let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)";
    let creation = StudioCreation::new(source, 0.0, 1.0, 1.0).expect("graph");
    let file = creation.to_num_file();
    let partial = GraphPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(source));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(HarmonicPartial::of(&creation).is_none());
    assert!(GraphSlope::of_creation(&creation).is_none());
    assert_eq!(partial.terms.len(), 4);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3  5  7");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 4);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let expr = creation
        .program()
        .expect("program")
        .voice_expression()
        .clone();
    for x in [0.0, 0.2, 0.55, 0.9] {
        let height = crate::studio::eval(&expr, x, 1.0);
        assert!((height - term_sum(&partial.terms, x)).abs() < 1e-9, "x={x}");
        let first = partial.first_value(x, 1.0, &[]).expect("first term");
        assert!((first - crate::fmath::sin(x * std::f64::consts::TAU)).abs() < 1e-9);
    }

    let grouped = StudioCreation::new(
        "sin(2*pi*x)+(0.5*sin(6*pi*x)+(0.25*sin(10*pi*x)+0.25*sin(14*pi*x)))",
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = GraphPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.terms.len(), 4);
    assert!((term_sum(&grouped.terms, 0.3) - term_sum(&partial.terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new(
        "sin(2*pi*x)-(sin(6*pi*x)-(0.25*sin(10*pi*x)-0.25*sin(14*pi*x)))",
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = GraphPartial::of(&subtracted).expect("signed partial");
    let height = crate::studio::eval(
        subtracted.program().expect("program").voice_expression(),
        0.3,
        1.0,
    );
    assert!((height - term_sum(&difference.terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.terms.len(), 4);

    let ordered = StudioCreation::new(
        "sin(14*pi*x)+sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = GraphPartial::of(&ordered).expect("ordered partial");
    assert_eq!(ordered.status_caption(), "PARTIAL  7  1  3  5");
    let first = ordered.first_value(0.1, 1.0, &[]).expect("first written");
    assert!((first - crate::fmath::sin(14.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    for absent in [
        "-(sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x))",
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
    ] {
        let creation = StudioCreation::new(absent, 0.0, 1.0, 1.0).expect(absent);
        assert!(GraphPartial::of(&creation).is_none(), "{absent}");
    }
}

#[test]
fn a_five_oscillator_graph_names_its_first_partial() {
    let source =
        "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)";
    let creation = StudioCreation::new(source, 0.0, 1.0, 1.0).expect("graph");
    let file = creation.to_num_file();
    let partial = GraphPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(source));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(HarmonicPartial::of(&creation).is_none());
    assert!(GraphSlope::of_creation(&creation).is_none());
    assert_eq!(partial.terms.len(), 5);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3  5  7  9");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 5);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let expr = creation
        .program()
        .expect("program")
        .voice_expression()
        .clone();
    for x in [0.0, 0.2, 0.55, 0.9] {
        let height = crate::studio::eval(&expr, x, 1.0);
        assert!((height - term_sum(&partial.terms, x)).abs() < 1e-9, "x={x}");
        let first = partial.first_value(x, 1.0, &[]).expect("first term");
        assert!((first - crate::fmath::sin(x * std::f64::consts::TAU)).abs() < 1e-9);
    }

    let grouped = StudioCreation::new(
        "sin(2*pi*x)+(0.5*sin(6*pi*x)+(0.25*sin(10*pi*x)+(0.25*sin(14*pi*x)+0.25*sin(18*pi*x))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = GraphPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.terms.len(), 5);
    assert!((term_sum(&grouped.terms, 0.3) - term_sum(&partial.terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new(
        "sin(2*pi*x)-(sin(6*pi*x)-(0.25*sin(10*pi*x)-(0.25*sin(14*pi*x)-0.25*sin(18*pi*x))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = GraphPartial::of(&subtracted).expect("signed partial");
    let height = crate::studio::eval(
        subtracted.program().expect("program").voice_expression(),
        0.3,
        1.0,
    );
    assert!((height - term_sum(&difference.terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.terms.len(), 5);

    let ordered = StudioCreation::new(
        "sin(18*pi*x)+sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = GraphPartial::of(&ordered).expect("ordered partial");
    assert_eq!(ordered.status_caption(), "PARTIAL  9  1  3  5  7");
    let first = ordered.first_value(0.1, 1.0, &[]).expect("first written");
    assert!((first - crate::fmath::sin(18.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let path = StudioCreation::new_parametric(
        "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)",
        "sin(2*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("path");
    assert!(GraphPartial::of(&path).is_none());
    assert!(HarmonicPartial::of(&path).is_some());
    let inexact = StudioCreation::new(source, 0.0, 1.0, 0.1).expect("knob");
    assert!(GraphPartial::of(&inexact).is_none());

    for absent in [
        "-(sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x))",
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
    ] {
        let creation = StudioCreation::new(absent, 0.0, 1.0, 1.0).expect(absent);
        assert!(GraphPartial::of(&creation).is_none(), "{absent}");
        assert!(HarmonicPartial::of(&creation).is_none(), "{absent}");
    }
}

#[test]
fn a_six_oscillator_graph_names_its_first_partial() {
    let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)";
    let creation = StudioCreation::new(source, 0.0, 1.0, 1.0).expect("graph");
    let file = creation.to_num_file();
    let partial = GraphPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(source));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(HarmonicPartial::of(&creation).is_none());
    assert!(GraphSlope::of_creation(&creation).is_none());
    assert_eq!(partial.terms.len(), 6);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3  5  7  9  11");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 6);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let expr = creation
        .program()
        .expect("program")
        .voice_expression()
        .clone();
    for x in [0.0, 0.2, 0.55, 0.9] {
        let height = crate::studio::eval(&expr, x, 1.0);
        assert!((height - term_sum(&partial.terms, x)).abs() < 1e-9, "x={x}");
        let first = partial.first_value(x, 1.0, &[]).expect("first term");
        assert!((first - crate::fmath::sin(x * std::f64::consts::TAU)).abs() < 1e-9);
    }

    let grouped = StudioCreation::new(
        "sin(2*pi*x)+(0.5*sin(6*pi*x)+(0.25*sin(10*pi*x)+(0.25*sin(14*pi*x)+(0.25*sin(18*pi*x)+0.25*sin(22*pi*x)))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = GraphPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.terms.len(), 6);
    assert!((term_sum(&grouped.terms, 0.3) - term_sum(&partial.terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new(
        "sin(2*pi*x)-(sin(6*pi*x)-(0.25*sin(10*pi*x)-(0.25*sin(14*pi*x)-(0.25*sin(18*pi*x)-0.25*sin(22*pi*x)))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = GraphPartial::of(&subtracted).expect("signed partial");
    let height = crate::studio::eval(
        subtracted.program().expect("program").voice_expression(),
        0.3,
        1.0,
    );
    assert!((height - term_sum(&difference.terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.terms.len(), 6);

    let ordered = StudioCreation::new(
        "sin(22*pi*x)+sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = GraphPartial::of(&ordered).expect("ordered partial");
    assert_eq!(ordered.status_caption(), "PARTIAL  11  1  3  5  7  9");
    let first = ordered.first_value(0.1, 1.0, &[]).expect("first written");
    assert!((first - crate::fmath::sin(22.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let path = StudioCreation::new_parametric(
        "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)",
        "sin(2*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("path");
    assert!(GraphPartial::of(&path).is_none());
    assert_eq!(
        HarmonicPartial::of(&path)
            .expect("path partial")
            .x_terms
            .len(),
        6
    );
    let inexact = StudioCreation::new(source, 0.0, 1.0, 0.1).expect("knob");
    assert!(GraphPartial::of(&inexact).is_none());

    let unit = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        GraphPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11"
    );

    for absent in [
        "-(sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x))",
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
    ] {
        let creation = StudioCreation::new(absent, 0.0, 1.0, 1.0).expect(absent);
        assert!(GraphPartial::of(&creation).is_none(), "{absent}");
        assert!(HarmonicPartial::of(&creation).is_none(), "{absent}");
    }
}

#[test]
fn a_seven_oscillator_graph_names_its_first_partial() {
    let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)";
    let creation = StudioCreation::new(source, 0.0, 1.0, 1.0).expect("graph");
    let file = creation.to_num_file();
    let partial = GraphPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(source));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(HarmonicPartial::of(&creation).is_none());
    assert!(GraphSlope::of_creation(&creation).is_none());
    assert_eq!(partial.terms.len(), 7);
    assert_eq!(partial.status_caption(), "PARTIAL  1  3  5  7  9  11  13");
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 7);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let expr = creation
        .program()
        .expect("program")
        .voice_expression()
        .clone();
    for x in [0.0, 0.2, 0.55, 0.9] {
        let height = crate::studio::eval(&expr, x, 1.0);
        assert!((height - term_sum(&partial.terms, x)).abs() < 1e-9, "x={x}");
        let first = partial.first_value(x, 1.0, &[]).expect("first term");
        assert!((first - crate::fmath::sin(x * std::f64::consts::TAU)).abs() < 1e-9);
    }

    let grouped = StudioCreation::new(
        "sin(2*pi*x)+(0.5*sin(6*pi*x)+(0.25*sin(10*pi*x)+(0.25*sin(14*pi*x)+(0.25*sin(18*pi*x)+(0.25*sin(22*pi*x)+0.25*sin(26*pi*x))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = GraphPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.terms.len(), 7);
    assert!((term_sum(&grouped.terms, 0.3) - term_sum(&partial.terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new(
        "sin(2*pi*x)-(sin(6*pi*x)-(0.25*sin(10*pi*x)-(0.25*sin(14*pi*x)-(0.25*sin(18*pi*x)-(0.25*sin(22*pi*x)-0.25*sin(26*pi*x))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = GraphPartial::of(&subtracted).expect("signed partial");
    let height = crate::studio::eval(
        subtracted.program().expect("program").voice_expression(),
        0.3,
        1.0,
    );
    assert!((height - term_sum(&difference.terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.terms.len(), 7);

    let ordered = StudioCreation::new(
        "sin(26*pi*x)+sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = GraphPartial::of(&ordered).expect("ordered partial");
    assert_eq!(ordered.status_caption(), "PARTIAL  13  1  3  5  7  9  11");
    let first = ordered.first_value(0.1, 1.0, &[]).expect("first written");
    assert!((first - crate::fmath::sin(26.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let path = StudioCreation::new_parametric(
        "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)",
        "sin(2*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("path");
    assert!(GraphPartial::of(&path).is_none());
    assert_eq!(
        HarmonicPartial::of(&path)
            .expect("path partial")
            .x_terms
            .len(),
        7
    );
    let inexact = StudioCreation::new(source, 0.0, 1.0, 0.1).expect("knob");
    assert!(GraphPartial::of(&inexact).is_none());

    let unit = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        GraphPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13"
    );

    for absent in [
        "-(sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x))",
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
    ] {
        let creation = StudioCreation::new(absent, 0.0, 1.0, 1.0).expect(absent);
        assert!(GraphPartial::of(&creation).is_none(), "{absent}");
        assert!(HarmonicPartial::of(&creation).is_none(), "{absent}");
    }
}

#[test]
fn an_eight_oscillator_graph_names_its_first_partial() {
    let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)";
    let creation = StudioCreation::new(source, 0.0, 1.0, 1.0).expect("graph");
    let file = creation.to_num_file();
    let partial = GraphPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(source));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(HarmonicPartial::of(&creation).is_none());
    assert!(GraphSlope::of_creation(&creation).is_none());
    assert_eq!(partial.terms.len(), 8);
    assert_eq!(
        partial.status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15"
    );
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
            "term 8 freq=15 hz=1650".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 8);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_eq!(sound.notes[7].freq, 1650.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let expr = creation
        .program()
        .expect("program")
        .voice_expression()
        .clone();
    for x in [0.0, 0.2, 0.55, 0.9] {
        let height = crate::studio::eval(&expr, x, 1.0);
        assert!((height - term_sum(&partial.terms, x)).abs() < 1e-9, "x={x}");
        let first = partial.first_value(x, 1.0, &[]).expect("first term");
        assert!((first - crate::fmath::sin(x * std::f64::consts::TAU)).abs() < 1e-9);
    }
    assert!(term_sum(&partial.terms, 0.0).abs() < 1e-9);

    let grouped = StudioCreation::new(
        "sin(2*pi*x)+(0.5*sin(6*pi*x)+(0.25*sin(10*pi*x)+(0.25*sin(14*pi*x)+(0.25*sin(18*pi*x)+(0.25*sin(22*pi*x)+(0.25*sin(26*pi*x)+0.25*sin(30*pi*x)))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = GraphPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.terms.len(), 8);
    assert!((term_sum(&grouped.terms, 0.3) - term_sum(&partial.terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new(
        "sin(2*pi*x)-(sin(6*pi*x)-(0.25*sin(10*pi*x)-(0.25*sin(14*pi*x)-(0.25*sin(18*pi*x)-(0.25*sin(22*pi*x)-(0.25*sin(26*pi*x)-0.25*sin(30*pi*x)))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = GraphPartial::of(&subtracted).expect("signed partial");
    let height = crate::studio::eval(
        subtracted.program().expect("program").voice_expression(),
        0.3,
        1.0,
    );
    assert!((height - term_sum(&difference.terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.terms.len(), 8);

    let ordered = StudioCreation::new(
        "sin(30*pi*x)+sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = GraphPartial::of(&ordered).expect("ordered partial");
    assert_eq!(
        ordered.status_caption(),
        "PARTIAL  15  1  3  5  7  9  11  13"
    );
    let first = ordered.first_value(0.1, 1.0, &[]).expect("first written");
    assert!((first - crate::fmath::sin(30.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let path = StudioCreation::new_parametric(
        "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)",
        "sin(2*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("path");
    assert!(GraphPartial::of(&path).is_none());
    assert_eq!(
        HarmonicPartial::of(&path)
            .expect("path partial")
            .x_terms
            .len(),
        8
    );
    let inexact = StudioCreation::new(source, 0.0, 1.0, 0.1).expect("knob");
    assert!(GraphPartial::of(&inexact).is_none());

    let unit = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        GraphPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15"
    );

    for absent in [
        "-(sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x))",
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
    ] {
        let creation = StudioCreation::new(absent, 0.0, 1.0, 1.0).expect(absent);
        assert!(GraphPartial::of(&creation).is_none(), "{absent}");
        assert!(HarmonicPartial::of(&creation).is_none(), "{absent}");
    }
}

#[test]
fn a_nine_oscillator_graph_names_its_first_partial() {
    let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)";
    let creation = StudioCreation::new(source, 0.0, 1.0, 1.0).expect("graph");
    let file = creation.to_num_file();
    let partial = GraphPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(source));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(HarmonicPartial::of(&creation).is_none());
    assert!(GraphSlope::of_creation(&creation).is_none());
    assert_eq!(partial.terms.len(), 9);
    assert_eq!(
        partial.status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17"
    );
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
            "term 8 freq=15 hz=1650".to_string(),
            "term 9 freq=17 hz=1870".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 9);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_eq!(sound.notes[7].freq, 1650.0);
    assert_eq!(sound.notes[8].freq, 1870.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let expr = creation
        .program()
        .expect("program")
        .voice_expression()
        .clone();
    for x in [0.0, 0.2, 0.55, 0.9] {
        let height = crate::studio::eval(&expr, x, 1.0);
        assert!((height - term_sum(&partial.terms, x)).abs() < 1e-9, "x={x}");
        let first = partial.first_value(x, 1.0, &[]).expect("first term");
        assert!((first - crate::fmath::sin(x * std::f64::consts::TAU)).abs() < 1e-9);
    }
    assert!(term_sum(&partial.terms, 0.0).abs() < 1e-9);

    let grouped = StudioCreation::new(
        "sin(2*pi*x)+(0.5*sin(6*pi*x)+(0.25*sin(10*pi*x)+(0.25*sin(14*pi*x)+(0.25*sin(18*pi*x)+(0.25*sin(22*pi*x)+(0.25*sin(26*pi*x)+(0.25*sin(30*pi*x)+0.25*sin(34*pi*x))))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = GraphPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.terms.len(), 9);
    assert!((term_sum(&grouped.terms, 0.3) - term_sum(&partial.terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new(
        "sin(2*pi*x)-(sin(6*pi*x)-(0.25*sin(10*pi*x)-(0.25*sin(14*pi*x)-(0.25*sin(18*pi*x)-(0.25*sin(22*pi*x)-(0.25*sin(26*pi*x)-(0.25*sin(30*pi*x)-0.25*sin(34*pi*x))))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = GraphPartial::of(&subtracted).expect("signed partial");
    let height = crate::studio::eval(
        subtracted.program().expect("program").voice_expression(),
        0.3,
        1.0,
    );
    assert!((height - term_sum(&difference.terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.terms.len(), 9);

    let ordered = StudioCreation::new(
        "sin(34*pi*x)+sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = GraphPartial::of(&ordered).expect("ordered partial");
    assert_eq!(
        ordered.status_caption(),
        "PARTIAL  17  1  3  5  7  9  11  13  15"
    );
    let first = ordered.first_value(0.1, 1.0, &[]).expect("first written");
    assert!((first - crate::fmath::sin(34.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let path = StudioCreation::new_parametric(
        "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)",
        "sin(2*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("path");
    assert!(GraphPartial::of(&path).is_none());
    assert_eq!(
        HarmonicPartial::of(&path)
            .expect("path partial")
            .x_terms
            .len(),
        9
    );
    let inexact = StudioCreation::new(source, 0.0, 1.0, 0.1).expect("knob");
    assert!(GraphPartial::of(&inexact).is_none());

    let unit = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        GraphPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17"
    );

    for absent in [
        "-(sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x))",
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
    ] {
        let creation = StudioCreation::new(absent, 0.0, 1.0, 1.0).expect(absent);
        assert!(GraphPartial::of(&creation).is_none(), "{absent}");
        assert!(HarmonicPartial::of(&creation).is_none(), "{absent}");
    }
}

#[test]
fn a_ten_oscillator_graph_names_its_first_partial() {
    let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)+0.25*sin(38*pi*x)";
    let creation = StudioCreation::new(source, 0.0, 1.0, 1.0).expect("graph");
    let file = creation.to_num_file();
    let partial = GraphPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(source));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(HarmonicPartial::of(&creation).is_none());
    assert!(GraphSlope::of_creation(&creation).is_none());
    assert_eq!(partial.terms.len(), 10);
    assert_eq!(
        partial.status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19"
    );
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
            "term 8 freq=15 hz=1650".to_string(),
            "term 9 freq=17 hz=1870".to_string(),
            "term 10 freq=19 hz=2090".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 10);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_eq!(sound.notes[7].freq, 1650.0);
    assert_eq!(sound.notes[8].freq, 1870.0);
    assert_eq!(sound.notes[9].freq, 2090.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let expr = creation
        .program()
        .expect("program")
        .voice_expression()
        .clone();
    for x in [0.0, 0.2, 0.55, 0.9] {
        let height = crate::studio::eval(&expr, x, 1.0);
        assert!((height - term_sum(&partial.terms, x)).abs() < 1e-9, "x={x}");
        let first = partial.first_value(x, 1.0, &[]).expect("first term");
        assert!((first - crate::fmath::sin(x * std::f64::consts::TAU)).abs() < 1e-9);
    }
    assert!(term_sum(&partial.terms, 0.0).abs() < 1e-9);

    let grouped = StudioCreation::new(
        "sin(2*pi*x)+(0.5*sin(6*pi*x)+(0.25*sin(10*pi*x)+(0.25*sin(14*pi*x)+(0.25*sin(18*pi*x)+(0.25*sin(22*pi*x)+(0.25*sin(26*pi*x)+(0.25*sin(30*pi*x)+(0.25*sin(34*pi*x)+0.25*sin(38*pi*x)))))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = GraphPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.terms.len(), 10);
    assert!((term_sum(&grouped.terms, 0.3) - term_sum(&partial.terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new(
        "sin(2*pi*x)-(sin(6*pi*x)-(0.25*sin(10*pi*x)-(0.25*sin(14*pi*x)-(0.25*sin(18*pi*x)-(0.25*sin(22*pi*x)-(0.25*sin(26*pi*x)-(0.25*sin(30*pi*x)-(0.25*sin(34*pi*x)-0.25*sin(38*pi*x)))))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = GraphPartial::of(&subtracted).expect("signed partial");
    let height = crate::studio::eval(
        subtracted.program().expect("program").voice_expression(),
        0.3,
        1.0,
    );
    assert!((height - term_sum(&difference.terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.terms.len(), 10);

    let ordered = StudioCreation::new(
        "sin(38*pi*x)+sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = GraphPartial::of(&ordered).expect("ordered partial");
    assert_eq!(
        ordered.status_caption(),
        "PARTIAL  19  1  3  5  7  9  11  13  15  17"
    );
    let first = ordered.first_value(0.1, 1.0, &[]).expect("first written");
    assert!((first - crate::fmath::sin(38.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let path = StudioCreation::new_parametric(
        "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t)",
        "sin(2*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("path");
    assert!(GraphPartial::of(&path).is_none());
    assert_eq!(
        HarmonicPartial::of(&path)
            .expect("path partial")
            .x_terms
            .len(),
        10
    );
    let inexact = StudioCreation::new(source, 0.0, 1.0, 0.1).expect("knob");
    assert!(GraphPartial::of(&inexact).is_none());

    let unit = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        GraphPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19"
    );

    for absent in [
        "-(sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x))",
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
    ] {
        let creation = StudioCreation::new(absent, 0.0, 1.0, 1.0).expect(absent);
        assert!(GraphPartial::of(&creation).is_none(), "{absent}");
        assert!(HarmonicPartial::of(&creation).is_none(), "{absent}");
    }
}

#[test]
fn an_eleven_oscillator_graph_names_its_first_partial() {
    let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)+0.25*sin(38*pi*x)+0.25*sin(42*pi*x)";
    let creation = StudioCreation::new(source, 0.0, 1.0, 1.0).expect("graph");
    let file = creation.to_num_file();
    let partial = GraphPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(source));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(HarmonicPartial::of(&creation).is_none());
    assert!(GraphSlope::of_creation(&creation).is_none());
    assert_eq!(partial.terms.len(), 11);
    assert_eq!(
        partial.status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19  21"
    );
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
            "term 8 freq=15 hz=1650".to_string(),
            "term 9 freq=17 hz=1870".to_string(),
            "term 10 freq=19 hz=2090".to_string(),
            "term 11 freq=21 hz=2310".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 11);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_eq!(sound.notes[7].freq, 1650.0);
    assert_eq!(sound.notes[8].freq, 1870.0);
    assert_eq!(sound.notes[9].freq, 2090.0);
    assert_eq!(sound.notes[10].freq, 2310.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let expr = creation
        .program()
        .expect("program")
        .voice_expression()
        .clone();
    for x in [0.0, 0.2, 0.55, 0.9] {
        let height = crate::studio::eval(&expr, x, 1.0);
        assert!((height - term_sum(&partial.terms, x)).abs() < 1e-9, "x={x}");
        let first = partial.first_value(x, 1.0, &[]).expect("first term");
        assert!((first - crate::fmath::sin(x * std::f64::consts::TAU)).abs() < 1e-9);
    }
    assert!(term_sum(&partial.terms, 0.0).abs() < 1e-9);

    let grouped = StudioCreation::new(
        "sin(2*pi*x)+(0.5*sin(6*pi*x)+(0.25*sin(10*pi*x)+(0.25*sin(14*pi*x)+(0.25*sin(18*pi*x)+(0.25*sin(22*pi*x)+(0.25*sin(26*pi*x)+(0.25*sin(30*pi*x)+(0.25*sin(34*pi*x)+(0.25*sin(38*pi*x)+0.25*sin(42*pi*x))))))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = GraphPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.terms.len(), 11);
    assert!((term_sum(&grouped.terms, 0.3) - term_sum(&partial.terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new(
        "sin(2*pi*x)-(sin(6*pi*x)-(0.25*sin(10*pi*x)-(0.25*sin(14*pi*x)-(0.25*sin(18*pi*x)-(0.25*sin(22*pi*x)-(0.25*sin(26*pi*x)-(0.25*sin(30*pi*x)-(0.25*sin(34*pi*x)-(0.25*sin(38*pi*x)-0.25*sin(42*pi*x))))))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = GraphPartial::of(&subtracted).expect("signed partial");
    let height = crate::studio::eval(
        subtracted.program().expect("program").voice_expression(),
        0.3,
        1.0,
    );
    assert!((height - term_sum(&difference.terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.terms.len(), 11);

    let ordered = StudioCreation::new(
        "sin(42*pi*x)+sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = GraphPartial::of(&ordered).expect("ordered partial");
    assert_eq!(
        ordered.status_caption(),
        "PARTIAL  21  1  3  5  7  9  11  13  15  17  19"
    );
    let first = ordered.first_value(0.1, 1.0, &[]).expect("first written");
    assert!((first - crate::fmath::sin(42.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let path = StudioCreation::new_parametric(
        "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t)+0.25*cos(42*pi*t)",
        "sin(2*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("path");
    assert!(GraphPartial::of(&path).is_none());
    assert_eq!(
        HarmonicPartial::of(&path)
            .expect("path partial")
            .x_terms
            .len(),
        11
    );
    let inexact = StudioCreation::new(source, 0.0, 1.0, 0.1).expect("knob");
    assert!(GraphPartial::of(&inexact).is_none());

    let unit = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        GraphPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19  21"
    );

    for absent in [
        "-(sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x))",
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
    ] {
        let creation = StudioCreation::new(absent, 0.0, 1.0, 1.0).expect(absent);
        assert!(GraphPartial::of(&creation).is_none(), "{absent}");
        assert!(HarmonicPartial::of(&creation).is_none(), "{absent}");
    }
}

#[test]
fn a_twelve_oscillator_graph_names_its_first_partial() {
    let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)+0.25*sin(38*pi*x)+0.25*sin(42*pi*x)+0.25*sin(46*pi*x)";
    let creation = StudioCreation::new(source, 0.0, 1.0, 1.0).expect("graph");
    let file = creation.to_num_file();
    let partial = GraphPartial::of(&creation).expect("partial");
    assert_eq!(creation.to_num_file(), file);
    assert!(file.contains(source));
    assert!(!file.contains("PARTIAL"));
    assert!(matches!(PathClosure::of(&creation), PathClosure::Graph));
    assert!(HarmonicPartial::of(&creation).is_none());
    assert!(GraphSlope::of_creation(&creation).is_none());
    assert_eq!(partial.terms.len(), 12);
    assert_eq!(
        partial.status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19  21  23"
    );
    assert_eq!(
        partial.report_lines(),
        vec![
            "partial basis=sum".to_string(),
            "term 1 freq=1 hz=110".to_string(),
            "term 2 freq=3 hz=330".to_string(),
            "term 3 freq=5 hz=550".to_string(),
            "term 4 freq=7 hz=770".to_string(),
            "term 5 freq=9 hz=990".to_string(),
            "term 6 freq=11 hz=1210".to_string(),
            "term 7 freq=13 hz=1430".to_string(),
            "term 8 freq=15 hz=1650".to_string(),
            "term 9 freq=17 hz=1870".to_string(),
            "term 10 freq=19 hz=2090".to_string(),
            "term 11 freq=21 hz=2310".to_string(),
            "term 12 freq=23 hz=2530".to_string(),
        ]
    );
    let sound = partial.sound().expect("tones");
    assert_eq!(sound.notes.len(), 12);
    assert_eq!(sound.notes[0].freq, 110.0);
    assert_eq!(sound.notes[1].freq, 330.0);
    assert_eq!(sound.notes[2].freq, 550.0);
    assert_eq!(sound.notes[3].freq, 770.0);
    assert_eq!(sound.notes[4].freq, 990.0);
    assert_eq!(sound.notes[5].freq, 1210.0);
    assert_eq!(sound.notes[6].freq, 1430.0);
    assert_eq!(sound.notes[7].freq, 1650.0);
    assert_eq!(sound.notes[8].freq, 1870.0);
    assert_eq!(sound.notes[9].freq, 2090.0);
    assert_eq!(sound.notes[10].freq, 2310.0);
    assert_eq!(sound.notes[11].freq, 2530.0);
    assert_ne!(sound, creation.to_melody(32));
    let rendered = sound.render(8_000);
    assert!(rendered.iter().all(|sample| sample.abs() <= 1.0));

    let expr = creation
        .program()
        .expect("program")
        .voice_expression()
        .clone();
    for x in [0.0, 0.2, 0.55, 0.9] {
        let height = crate::studio::eval(&expr, x, 1.0);
        assert!((height - term_sum(&partial.terms, x)).abs() < 1e-9, "x={x}");
        let first = partial.first_value(x, 1.0, &[]).expect("first term");
        assert!((first - crate::fmath::sin(x * std::f64::consts::TAU)).abs() < 1e-9);
    }
    assert!(term_sum(&partial.terms, 0.0).abs() < 1e-9);

    let grouped = StudioCreation::new(
        "sin(2*pi*x)+(0.5*sin(6*pi*x)+(0.25*sin(10*pi*x)+(0.25*sin(14*pi*x)+(0.25*sin(18*pi*x)+(0.25*sin(22*pi*x)+(0.25*sin(26*pi*x)+(0.25*sin(30*pi*x)+(0.25*sin(34*pi*x)+(0.25*sin(38*pi*x)+(0.25*sin(42*pi*x)+0.25*sin(46*pi*x)))))))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("grouped");
    let grouped = GraphPartial::of(&grouped).expect("grouped partial");
    assert_eq!(grouped.status_caption(), partial.status_caption());
    assert_eq!(grouped.terms.len(), 12);
    assert!((term_sum(&grouped.terms, 0.3) - term_sum(&partial.terms, 0.3)).abs() < 1e-9);

    let subtracted = StudioCreation::new(
        "sin(2*pi*x)-(sin(6*pi*x)-(0.25*sin(10*pi*x)-(0.25*sin(14*pi*x)-(0.25*sin(18*pi*x)-(0.25*sin(22*pi*x)-(0.25*sin(26*pi*x)-(0.25*sin(30*pi*x)-(0.25*sin(34*pi*x)-(0.25*sin(38*pi*x)-(0.25*sin(42*pi*x)-0.25*sin(46*pi*x)))))))))))",
        0.0,
        1.0,
        1.0,
    )
    .expect("distributed");
    let difference = GraphPartial::of(&subtracted).expect("signed partial");
    let height = crate::studio::eval(
        subtracted.program().expect("program").voice_expression(),
        0.3,
        1.0,
    );
    assert!((height - term_sum(&difference.terms, 0.3)).abs() < 1e-9);
    assert_eq!(difference.terms.len(), 12);

    let ordered = StudioCreation::new(
        "sin(46*pi*x)+sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("order");
    let ordered = GraphPartial::of(&ordered).expect("ordered partial");
    assert_eq!(
        ordered.status_caption(),
        "PARTIAL  23  1  3  5  7  9  11  13  15  17  19  21"
    );
    let first = ordered.first_value(0.1, 1.0, &[]).expect("first written");
    assert!((first - crate::fmath::sin(46.0 * std::f64::consts::PI * 0.1)).abs() < 1e-9);

    let path = StudioCreation::new_parametric(
        "cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t)+0.25*cos(42*pi*t)+0.25*cos(46*pi*t)",
        "sin(2*pi*t)",
        0.0,
        1.0,
        1.0,
    )
    .expect("path");
    assert!(GraphPartial::of(&path).is_none());
    assert_eq!(
        HarmonicPartial::of(&path)
            .expect("path partial")
            .x_terms
            .len(),
        12
    );
    let inexact = StudioCreation::new(source, 0.0, 1.0, 0.1).expect("knob");
    assert!(GraphPartial::of(&inexact).is_none());

    let unit = StudioCreation::new(
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)",
        0.0,
        1.0,
        1.0,
    )
    .expect("unit");
    assert_eq!(
        GraphPartial::of(&unit)
            .expect("unit partial")
            .status_caption(),
        "PARTIAL  1  3  5  7  9  11  13  15  17  19  21  23"
    );

    for absent in [
        "-(sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x))",
        "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
    ] {
        let creation = StudioCreation::new(absent, 0.0, 1.0, 1.0).expect(absent);
        assert!(GraphPartial::of(&creation).is_none(), "{absent}");
        assert!(HarmonicPartial::of(&creation).is_none(), "{absent}");
    }
}

fn term_sum(terms: &[Expr], t: f64) -> f64 {
    terms
        .iter()
        .map(|term| crate::studio::eval(term, t, 1.0))
        .sum()
}

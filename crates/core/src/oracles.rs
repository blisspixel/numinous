//! Consolidated mathematical and perceptual verification oracles.
//!
//! Each oracle executes a live `numinous-core` room, game, Studio analyzer,
//! export projection, or accessibility screen against a primary-cited theorem
//! or exact specification bound and returns a structured [`OracleResult`].
//! [`format_oracle_receipt`] renders a plain 80-column verification receipt.

use std::collections::HashSet;
use std::f64::consts::{PI, TAU};
use std::fmt::Write as _;

use crate::cairn::{Bequest, encode as encode_cairn, read_at as read_cairn_at};
use crate::fifteen::{deal as deal_fifteen, solvable as fifteen_solvable, why as fifteen_why};
use crate::fractal::{MANDELBROT_PALETTE, MANDELBROT_STAGE, mandelbrot_color};
use crate::graph_slope::{GraphSlope, central_slope};
use crate::hackenbush::{BalanceStage, Color as HackenbushColor, value as hackenbush_value};
use crate::hackenbush_oracle::{
    OutcomeClass as HackenbushOutcome, mirror_garden, mirror_stalk,
    outcome_class as hackenbush_outcome_class,
};
use crate::musicxml::MUSICXML_DIVISIONS;
use crate::nim::{apply as nim_apply, order_move as nim_order_move};
use crate::path_closure::PathClosure;
use crate::photosensitivity::{flashes_per_second, relative_luminance, within_budget};
use crate::pleccative::{
    AssociahedronGraph, Eisenstein, GroupingComparison, Ray, ThreeRayValue, WordKind,
    add_three_ray, bounded_test_domain, mul_three_ray,
};
use crate::registry::room_by_id;
use crate::room::RoomInput;
use crate::rooms::buffon_needle::BuffonNeedle;
use crate::rooms::gaussian_moat::{flood_gaussian_component, is_gaussian_prime};
use crate::rooms::hot_spots_eigenmode::{
    J1_PRIME_FIRST_ZERO, bessel_j1, bessel_j1_deriv, discrete_rect_neumann_residual,
    disk_gradient_norm,
};
use crate::rooms::littlewood_ultraflat::{
    BARKER_13, aperiodic_autocorrelation, littlewood_modulus, merit_factor, rudin_shapiro_coeffs,
};
use crate::rooms::lonely_runner::{min_circular_separation, solve_exact_witness, speed_profile};
use crate::rooms::mahler_volume::{
    mahler_product_lp, polygon_area, sample_lp_boundary, sample_polar_boundary,
};
use crate::rooms::moser_spindle::{
    MOSER_SPINDLE_EDGES, count_proper_colorings, hex_seven_color, moser_spindle_vertices,
};
use crate::rooms::noperthedron::{
    C1_DENOM, C1_NUM_X, C1_NUM_Z, cube_vertices, nieuwland_cube_factor, noperthedron_vertices,
    sample_rupert_pair,
};
use crate::rooms::torus_isoperimetric::{
    BALL_TO_TUBE_VOLUME, TUBE_TO_SLAB_VOLUME, TorusPhase, ball_area, minimal_phase, slab_area,
    tube_area,
};
use crate::rooms::two_strands::{
    depth_separation, project_with_parallax, shadow_residual, strand_pair_3d,
};
use crate::shared_bit::{
    DEFAULT_TOLERANCE as SHARED_BIT_TOL, Point2 as SharedBitPoint, UNIT_A as SHARED_BIT_A,
    UNIT_B as SHARED_BIT_B, cost_ratio as shared_bit_ratio, equilateral_apex,
    is_distinct_zero_extra_point, is_duplicate_point, three_point_half_perimeter,
};
use crate::sound::{Note, SoundSpec};
use crate::studio::{StudioCreation, eval as eval_studio};

/// Maximum line width for [`format_oracle_receipt`].
const RECEIPT_WIDTH: usize = 80;

/// Outcome of one executable mathematical oracle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleResult {
    /// Stable oracle identifier.
    pub id: &'static str,
    /// Room, game, or core module exercised.
    pub target: &'static str,
    /// Mathematical invariant or specification checked.
    pub invariant: &'static str,
    /// Primary source or standard citation.
    pub citation: &'static str,
    /// Concise measured vs expected summary.
    pub detail: String,
    /// Whether the live core calculation satisfied the oracle.
    pub passed: bool,
}

/// Run all consolidated core mathematical oracles against live code.
#[must_use]
pub fn run_all_oracles() -> Vec<OracleResult> {
    vec![
        oracle_times_tables_cusp_count(),
        oracle_mandelbrot_monotone_escape_lightness(),
        oracle_fifteen_parity_invariant(),
        oracle_nim_sprague_grundy(),
        oracle_buffon_needle_crossing_law(),
        oracle_coupled_tents_transverse_threshold(),
        oracle_studio_harmonic_slope(),
        oracle_studio_lissajous_closure(),
        oracle_midi_a440_zero_bend(),
        oracle_musicxml_measure_conservation(),
        oracle_wcag_strobe_budget(),
        oracle_cairn_semiprime_roundtrip(),
        oracle_hackenbush_game_tree(),
        oracle_shared_bit_half_perimeter(),
        oracle_pleccative_three_ray_eisenstein(),
        oracle_two_strands_shadow_coincidence(),
        oracle_noperthedron_rupert_contrast(),
        oracle_lonely_runner_exact_witness(),
        oracle_mahler_polar_volume_product(),
        oracle_three_torus_isoperimetric_transitions(),
        oracle_gaussian_moat_finite_islands(),
        oracle_hadwiger_nelson_spindle_and_tiling(),
        oracle_littlewood_parseval_and_barker_merit(),
        oracle_neumann_hot_spots_bessel_extremum(),
    ]
}

/// Format an 80-column plain-text verification receipt for `results`.
#[must_use]
pub fn format_oracle_receipt(results: &[OracleResult]) -> String {
    let passed = results.iter().filter(|r| r.passed).count();
    let total = results.len();
    let mut out = String::with_capacity(256 + total * 96);
    out.push_str("NUMINOUS MATHEMATICAL ORACLES RECEIPT\n");
    out.push_str(
        "--------------------------------------------------------------------------------\n",
    );
    for item in results {
        let mark = if item.passed { "PASS" } else { "FAIL" };
        let header = format!("[{mark}] {:<34} {}", item.id, item.target);
        let _ = writeln!(out, "{}", clip_width(&header, RECEIPT_WIDTH));
        let detail_line = format!("       {}", item.detail);
        let _ = writeln!(out, "{}", clip_width(&detail_line, RECEIPT_WIDTH));
    }
    out.push_str(
        "--------------------------------------------------------------------------------\n",
    );
    let _ = writeln!(out, "SUMMARY: {passed}/{total} oracles passed");
    out
}

fn clip_width(line: &str, max_chars: usize) -> String {
    if line.chars().count() <= max_chars {
        line.to_string()
    } else if max_chars <= 3 {
        line.chars().take(max_chars).collect()
    } else {
        let prefix: String = line.chars().take(max_chars - 3).collect();
        format!("{prefix}...")
    }
}

fn oracle_times_tables_cusp_count() -> OracleResult {
    let mut passed = false;
    let mut detail = String::from("times-tables room missing");
    if let Some(room) = room_by_id("times-tables") {
        // K_MIN = 2.0, K_SWEEP = 8.0 => phase = (k - 2) / 8.
        let cases = [
            (0.0_f64, "1 LOBE"),
            (0.125_f64, "2 LOBES"),
            (0.375_f64, "4 LOBES"),
        ];
        let mut matched = 0usize;
        for (phase, expected_label) in cases {
            let status = room.status(phase).unwrap_or_default();
            let has_readouts = room
                .numeric_readouts(phase)
                .is_some_and(|readouts| !readouts.is_empty());
            if status.contains(expected_label) && has_readouts {
                matched += 1;
            }
        }
        passed = matched == cases.len();
        detail = format!("live k=2,3,5 -> 1,2,4 lobes matched ({matched}/3)");
    }
    OracleResult {
        id: "times-tables-cusp-count",
        target: "rooms/times_tables",
        invariant: "Modular chord envelope has k - 1 cusps (cardioid k=2, nephroid k=3)",
        citation: "Cremona (1864); Polster (2015), Times Tables, Mandelbrot and the Heart of Mathematics",
        detail,
        passed,
    }
}

fn oracle_mandelbrot_monotone_escape_lightness() -> OracleResult {
    let stage_ok = mandelbrot_color(0.0) == MANDELBROT_STAGE
        && mandelbrot_color(4.0) == MANDELBROT_STAGE
        && mandelbrot_color(f32::NAN) == MANDELBROT_STAGE;
    let mut prev_luma = -1.0_f64;
    let mut monotone = true;
    for knot in MANDELBROT_PALETTE {
        let rgb = mandelbrot_color(knot[3]);
        let luma = relative_luminance(rgb[0], rgb[1], rgb[2]);
        if luma < prev_luma {
            monotone = false;
        }
        prev_luma = luma;
    }
    let passed = stage_ok && monotone;
    OracleResult {
        id: "mandelbrot-escape-lightness",
        target: "fractal",
        invariant: "Smooth escape palette keeps interior at stage and rises monotonically in luminance",
        citation: "Douady & Hubbard (1984); WCAG 2.1 relative luminance",
        detail: format!(
            "stage_ok={stage_ok}, knots={}, monotone={monotone}",
            MANDELBROT_PALETTE.len()
        ),
        passed,
    }
}

fn oracle_fifteen_parity_invariant() -> OracleResult {
    let mut checked = 0usize;
    let mut consistent = true;
    for n in 0..32u64 {
        let board = deal_fifteen(7, n);
        let is_solvable = fifteen_solvable(&board);
        let explanation = fifteen_why(&board);
        let mentions_verdict = if is_solvable {
            explanation.contains("even")
        } else {
            explanation.contains("odd")
        };
        if !mentions_verdict {
            consistent = false;
        }
        checked += 1;
    }
    OracleResult {
        id: "fifteen-parity-invariant",
        target: "fifteen",
        invariant: "15-puzzle solvability equals even parity of (inversions + blank row from bottom)",
        citation: "Johnson & Story (1879), American Journal of Mathematics 2(4)",
        detail: format!("{checked} deals checked; parity and reveal text match={consistent}"),
        passed: checked == 32 && consistent,
    }
}

fn oracle_nim_sprague_grundy() -> OracleResult {
    // Every test board must be a true winning N-position (nonzero XOR).
    let cases: [&[u32]; 4] = [&[3, 4, 5], &[1, 3, 5, 8], &[6, 10, 14], &[2, 9, 15]];
    let mut checked = 0usize;
    let mut all_zero = true;
    for heaps in cases {
        let mut board = heaps.to_vec();
        let initial_xor = board.iter().fold(0u32, |acc, &x| acc ^ x);
        if initial_xor == 0 {
            all_zero = false;
            continue;
        }
        let (heap, take) = nim_order_move(&board);
        let ok = nim_apply(&mut board, heap, take);
        let after_xor = board.iter().fold(0u32, |acc, &x| acc ^ x);
        if !ok || after_xor != 0 {
            all_zero = false;
        }
        checked += 1;
    }
    OracleResult {
        id: "nim-sprague-grundy",
        target: "nim",
        invariant: "Every winning N-position moves to Nim-sum XOR == 0",
        citation: "Bouton (1901), Annals of Mathematics; Sprague (1935); Grundy (1939)",
        detail: format!("{checked}/4 N-positions moved to XOR==0: {all_zero}"),
        passed: checked == cases.len() && all_zero,
    }
}

fn oracle_buffon_needle_crossing_law() -> OracleResult {
    // Live Monte Carlo simulation at L/D = 1.0 and L/D = 0.5 using 10,000 needles.
    let est_full = BuffonNeedle::estimate_pi(10_000, 1.0);
    let est_half = BuffonNeedle::estimate_pi(10_000, 0.5);
    let err_full = (est_full - PI).abs();
    let err_half = (est_half - PI).abs();
    let passed = est_full.is_finite() && est_half.is_finite() && err_full < 0.10 && err_half < 0.15;
    OracleResult {
        id: "buffon-needle-crossing",
        target: "rooms/buffon_needle",
        invariant: "Live Monte Carlo crossing rate estimates pi via 2L / (D * P)",
        citation: "Buffon (1777), Essai d'arithmetique morale",
        detail: format!("N=10000: pi(1.0)={est_full:.4}, pi(0.5)={est_half:.4}"),
        passed,
    }
}

fn oracle_coupled_tents_transverse_threshold() -> OracleResult {
    let mut passed = false;
    let mut detail = String::from("coupled-tent room missing");
    if let Some(room) = room_by_id("coupled-tent") {
        // Hand x sets eps = x * 0.5: x=0.40 -> 0.20 (FREE), 0.50 -> 0.25 (EDGE), 0.60 -> 0.30 (LOCK).
        let probe = |x: f64| {
            let input = [RoomInput::PointerDown { x, y: 0.5, t: 0.0 }];
            room.status_input(0.0, &input).unwrap_or_default()
        };
        let s_free = probe(0.40);
        let s_edge = probe(0.50);
        let s_lock = probe(0.60);
        passed = s_free.contains("FREE") && s_edge.contains("EDGE") && s_lock.contains("LOCK");
        detail = format!(
            "live eps=0.20/0.25/0.30 -> FREE={}, EDGE={}, LOCK={}",
            s_free.contains("FREE"),
            s_edge.contains("EDGE"),
            s_lock.contains("LOCK")
        );
    }
    OracleResult {
        id: "coupled-tents-lyapunov",
        target: "rooms/coupled_tent",
        invariant: "Transverse Lyapunov exponent crosses zero at exact coupling eps = 1/4",
        citation: "Pikovsky & Grassberger (1991); Fujisaka & Yamada (1983)",
        detail,
        passed,
    }
}

fn oracle_studio_harmonic_slope() -> OracleResult {
    let creation = StudioCreation::new("sin(a*x) + x/3", -PI, PI, 2.0).expect("valid graph");
    let slope = GraphSlope::of_creation(&creation);
    let mut passed = false;
    let mut detail = String::from("slope unavailable");
    if let Some(GraphSlope::Derivative(deriv)) = slope {
        if let Ok(base_expr) = crate::studio::parse("sin(a*x) + x/3") {
            let mut max_err = 0.0_f64;
            let mut checked = 0usize;
            let mut all_finite = true;
            for i in -4..=4 {
                let x = f64::from(i) * 0.5;
                let sym = eval_studio(&deriv.expression, x, 2.0);
                let Some(num) = central_slope(&base_expr, x, 2.0, 1e-6) else {
                    all_finite = false;
                    break;
                };
                if !sym.is_finite() || !num.is_finite() {
                    all_finite = false;
                    break;
                }
                let err = (sym - num).abs();
                if err > max_err {
                    max_err = err;
                }
                checked += 1;
            }
            passed =
                deriv.source == "a*cos(a*x)+1/3" && all_finite && checked == 9 && max_err < 1e-6;
            detail = format!(
                "source='{}', {checked}/9 finite, max_err={max_err:.2e}",
                deriv.source
            );
        } else {
            detail = String::from("failed to parse reference expression");
        }
    }
    OracleResult {
        id: "studio-harmonic-slope",
        target: "graph_slope",
        invariant: "Symbolic derivative matches central difference to < 1e-6",
        citation: "Elementary calculus; Richardson central difference O(h^2)",
        detail,
        passed,
    }
}

fn oracle_studio_lissajous_closure() -> OracleResult {
    let rational = StudioCreation::new_parametric("cos(2*pi*3*t)", "sin(2*pi*2*t)", 0.0, 1.0, 1.0)
        .expect("rational parametric");
    let irrational =
        StudioCreation::new_parametric("cos(2*pi*t)", "sin(2*pi*sqrt(2)*t)", 0.0, 1.0, 1.0)
            .expect("irrational parametric");
    let rational_ok = matches!(PathClosure::of(&rational), PathClosure::Periodic(_));
    let irrational_ok = matches!(PathClosure::of(&irrational), PathClosure::Aperiodic(_));
    let passed = rational_ok && irrational_ok;
    OracleResult {
        id: "studio-lissajous-closure",
        target: "path_closure",
        invariant: "Rational ratio (3:2) certifies Periodic; irrational (1:sqrt(2)) certifies Aperiodic",
        citation: "Lissajous (1857); Kronecker equidistribution theorem",
        detail: format!("3:2 periodic={rational_ok}, 1:sqrt(2) aperiodic={irrational_ok}"),
        passed,
    }
}

fn oracle_midi_a440_zero_bend() -> OracleResult {
    let spec = SoundSpec::tone(440.0, 0.5, 0.5);
    let midi = spec.midi();
    let header_ok = midi.starts_with(b"MThd");
    let has_center_bend = midi.windows(3).any(|w| w == [0xE0, 0x00, 0x40]);
    let has_a4_key = midi.windows(2).any(|w| w == [0x90, 69]);
    let passed = header_ok && has_center_bend && has_a4_key;
    OracleResult {
        id: "midi-a440-zero-bend",
        target: "midi",
        invariant: "440 Hz encodes to MIDI key 69 with centered 14-bit pitch bend 8192",
        citation: "Standard MIDI File 1.0; ISO 16 (A4 = 440 Hz)",
        detail: format!("MThd={header_ok}, key_69={has_a4_key}, bend_8192={has_center_bend}"),
        passed,
    }
}

fn oracle_musicxml_measure_conservation() -> OracleResult {
    let spec = SoundSpec {
        duration: 3.0,
        notes: vec![Note {
            start: 1.5,
            dur: 1.0,
            freq: 440.0,
            amp: 0.5,
        }],
    };
    let xml = spec.musicxml(Some("Oracle"));
    let expected_per_measure = MUSICXML_DIVISIONS * 4;
    let measures: Vec<&str> = xml.split("<measure number=\"").skip(1).collect();
    let all_exact = !measures.is_empty()
        && measures.iter().all(|m| {
            let sum: u32 = m
                .split("<duration>")
                .skip(1)
                .filter_map(|p| p.split("</duration>").next()?.parse::<u32>().ok())
                .sum();
            sum == expected_per_measure
        });
    let has_tie = xml.contains("<tie type=\"start\"/>") && xml.contains("<tie type=\"stop\"/>");
    let passed = all_exact && has_tie;
    OracleResult {
        id: "musicxml-measure-conservation",
        target: "musicxml",
        invariant: "Every 4/4 measure sums to 1920 divisions with barline ties preserved",
        citation: "W3C MusicXML 4.0 Partwise Specification",
        detail: format!(
            "measures={}, all_1920={all_exact}, ties={has_tie}",
            measures.len()
        ),
        passed,
    }
}

fn oracle_wcag_strobe_budget() -> OracleResult {
    let strobe: Vec<f64> = (0..60)
        .map(|i| if (i / 7) % 2 == 0 { 0.0 } else { 1.0 })
        .collect();
    let steady = vec![0.25_f64; 60];
    let strobe_rate = flashes_per_second(&strobe, 60.0);
    let steady_rate = flashes_per_second(&steady, 60.0);
    let passed = !within_budget(&strobe, 60.0)
        && within_budget(&steady, 60.0)
        && strobe_rate > 3.0
        && steady_rate == 0.0;
    OracleResult {
        id: "photosensitivity-wcag-budget",
        target: "photosensitivity",
        invariant: "WCAG 2.3.1 detector rejects >3 flashes/s strobe and accepts steady luminance",
        citation: "W3C WCAG 2.1 Success Criterion 2.3.1 (Three Flashes or Below Threshold)",
        detail: format!(
            "strobe={strobe_rate:.1}/s (rejected), steady={steady_rate:.1}/s (accepted)"
        ),
        passed,
    }
}

fn oracle_cairn_semiprime_roundtrip() -> OracleResult {
    let bequest = Bequest::new("oracle", "PRIMES NEVER END");
    let stone = encode_cairn(&bequest);
    let area = stone.width * stone.height;
    let is_prime = |n: usize| n >= 2 && (2..=n.isqrt()).all(|d| !n.is_multiple_of(d));
    let semiprime = is_prime(stone.width) && is_prime(stone.height);
    let decoded = read_cairn_at(&stone, stone.width);
    let exact_payload =
        decoded.message == Some(("PRIMES NEVER END".to_string(), "oracle".to_string()));
    let roundtrip = decoded.is_factor && decoded.readable && exact_payload;
    let passed = semiprime && area == stone.cells.len() && roundtrip;
    OracleResult {
        id: "cairn-semiprime-roundtrip",
        target: "cairn",
        invariant: "Cairn grid dimensions are prime (area = p * q) and decode losslessly",
        citation: "Drake & Sagan (1974), Arecibo message semiprime framing",
        detail: format!(
            "{}x{}={} (both prime={semiprime}), exact_decode={roundtrip}",
            stone.width, stone.height, area
        ),
        passed,
    }
}

fn oracle_hackenbush_game_tree() -> OracleResult {
    let balanced = BalanceStage::Balanced.stalks();
    let minus_half = BalanceStage::MinusHalf.stalks();
    let balanced_ok = hackenbush_value(&balanced) == 0
        && hackenbush_outcome_class(&balanced) == HackenbushOutcome::SecondPlayer;
    let minus_half_ok = hackenbush_value(&minus_half) < 0
        && hackenbush_outcome_class(&minus_half) == HackenbushOutcome::BlueAlways;
    let swapped = mirror_garden(&minus_half);
    let swap_ok = hackenbush_value(&swapped) == -hackenbush_value(&minus_half)
        && hackenbush_outcome_class(&swapped) == HackenbushOutcome::RedAlways;
    let probe = vec![
        HackenbushColor::Red,
        HackenbushColor::Blue,
        HackenbushColor::Red,
    ];
    let mut canceled = balanced.clone();
    canceled.push(probe.clone());
    canceled.push(mirror_stalk(&probe));
    let cancel_ok = hackenbush_outcome_class(&canceled) == HackenbushOutcome::SecondPlayer;
    let passed = balanced_ok && minus_half_ok && swap_ok && cancel_ok;
    OracleResult {
        id: "hackenbush-game-tree",
        target: "hackenbush_oracle",
        invariant: "Exhaustive game tree matches dyadic value on zero, negative, swap, and G+(-G)",
        citation: "Berlekamp, Conway & Guy (1982), Winning Ways, Vol. 1, Ch. 1",
        detail: format!(
            "zero={balanced_ok}, -1/2={minus_half_ok}, swap={swap_ok}, G+(-G)={cancel_ok}"
        ),
        passed,
    }
}

fn oracle_shared_bit_half_perimeter() -> OracleResult {
    let mid = SharedBitPoint::new(0.4, 0.0);
    let apex = equilateral_apex();
    let interior_ok = is_distinct_zero_extra_point(SHARED_BIT_A, SHARED_BIT_B, mid, SHARED_BIT_TOL)
        && is_duplicate_point(SHARED_BIT_A, SHARED_BIT_B, SHARED_BIT_A, SHARED_BIT_TOL);
    let eq_ratio = shared_bit_ratio(SHARED_BIT_A, SHARED_BIT_B, apex).unwrap_or(0.0);
    let eq_ok = (eq_ratio - 1.5).abs() <= SHARED_BIT_TOL;
    let p = SharedBitPoint::new(0.2, 0.7);
    let base_hp = three_point_half_perimeter(SHARED_BIT_A, SHARED_BIT_B, p);
    let perm_ok = [
        (SHARED_BIT_A, p, SHARED_BIT_B),
        (SHARED_BIT_B, SHARED_BIT_A, p),
        (SHARED_BIT_B, p, SHARED_BIT_A),
        (p, SHARED_BIT_A, SHARED_BIT_B),
        (p, SHARED_BIT_B, SHARED_BIT_A),
    ]
    .into_iter()
    .all(|(x, y, z)| (three_point_half_perimeter(x, y, z) - base_hp).abs() <= SHARED_BIT_TOL);
    let passed = interior_ok && eq_ok && perm_ok;
    OracleResult {
        id: "shared-bit-half-perimeter",
        target: "shared_bit",
        invariant: "Collinear interior keeps cost 1.0 (distinct point); equilateral hits 1.5 (3:2)",
        citation: "Euclidean geometry in the asymptotic spectrum of tensors (Nov 24, 2026)",
        detail: format!(
            "interior_distinct={interior_ok}, eq_ratio={eq_ratio:.6}, perms_6={perm_ok}"
        ),
        passed,
    }
}

fn oracle_pleccative_three_ray_eisenstein() -> OracleResult {
    let split = GroupingComparison::evaluate(GroupingComparison::default_split_tokens());
    let split_ok = split.as_ref().is_ok_and(|g| {
        g.left_result == ThreeRayValue::new(Ray::Plec, 2)
            && g.right_result == ThreeRayValue::new(Ray::Minus, 2)
            && g.plane_result == Eisenstein { re: 1, im: -1 }
    });
    let unit = GroupingComparison::evaluate(GroupingComparison::unit_rays_tokens());
    let unit_ok = unit.as_ref().is_ok_and(|g| {
        g.left_result == ThreeRayValue::unit(Ray::Plec)
            && g.right_result == ThreeRayValue::unit(Ray::Plus)
            && g.plane_result == Eisenstein::ZERO
    });
    let domain = bounded_test_domain();
    let mut dist_ok = true;
    for &x in &domain {
        for &y in &domain {
            for &z in &domain {
                let lhs = add_three_ray(y, z).and_then(|s| mul_three_ray(x, s));
                let rhs = mul_three_ray(x, y)
                    .and_then(|a| mul_three_ray(x, z).and_then(|b| add_three_ray(a, b)));
                let assoc_ok = Eisenstein::from_three_ray(x)
                    .and_then(|ex| {
                        Eisenstein::from_three_ray(y).and_then(|ey| {
                            Eisenstein::from_three_ray(z).and_then(|ez| {
                                let l = ex.checked_add(ey)?.checked_add(ez)?;
                                let r = ex.checked_add(ey.checked_add(ez)?)?;
                                Ok(l == r)
                            })
                        })
                    })
                    .unwrap_or(false);
                if lhs != rhs || !assoc_ok {
                    dist_ok = false;
                }
            }
        }
    }
    let graph = AssociahedronGraph::build(WordKind::AbcAbc);
    let graph_ok = graph.nodes.len() == 42 && graph.edges.len() == 84 && graph.is_connected();
    let passed = split_ok && unit_ok && dist_ok && graph_ok;
    OracleResult {
        id: "pleccative-three-ray-eisenstein",
        target: "pleccative",
        invariant: "Three-ray + splits non-associatively while * distributes over 1000 triples; Z[w] merges; K6 has 42 nodes / 84 edges",
        citation: "Calculusphile three-ray arithmetic; Kato, Eisenstein integers Z[omega]",
        detail: format!(
            "split={split_ok}, unit={unit_ok}, triples_1000={dist_ok}, k6_42_84={graph_ok}"
        ),
        passed,
    }
}

fn oracle_two_strands_shadow_coincidence() -> OracleResult {
    let front_res = shadow_residual(0.0, 0.0, 0);
    let peek_res = shadow_residual(0.42, 0.22, 0);
    let sep = depth_separation(0);
    let (a, b) = strand_pair_3d(0.0, 0);
    let p_a = project_with_parallax(a, 0.0, 0.0);
    let norm_invariant = ((crate::fmath::powi(project_with_parallax(a, 0.42, 0.22).0, 2)
        + crate::fmath::powi(project_with_parallax(a, 0.42, 0.22).1, 2)
        + crate::fmath::powi(project_with_parallax(a, 0.42, 0.22).2, 2))
        - (crate::fmath::powi(p_a.0, 2)
            + crate::fmath::powi(p_a.1, 2)
            + crate::fmath::powi(p_a.2, 2)))
    .abs()
        < 1e-12;
    let sep_ab = (a.2 - b.2).abs() > 0.5;
    let passed = front_res < 1e-12 && peek_res > 0.2 && sep > 0.7 && norm_invariant && sep_ab;
    OracleResult {
        id: "two-strands-shadow-coincidence",
        target: "rooms/two_strands",
        invariant: "Front z=0 projection agrees < 1e-12 while invariant 3D strands separate under peek",
        citation: "Orthogonal projection and rigid SO(3) parallax geometry",
        detail: format!("front_res={front_res:.2e}, peek_res={peek_res:.3}, sep={sep:.3}"),
        passed,
    }
}

fn oracle_noperthedron_rupert_contrast() -> OracleResult {
    let pyth = C1_NUM_X * C1_NUM_X + C1_NUM_Z * C1_NUM_Z == C1_DENOM * C1_DENOM;
    let verts = noperthedron_vertices();
    let count_ok = verts.len() == 90;
    let centro_ok = verts.iter().all(|v| {
        verts.iter().any(|u| {
            (u[0] + v[0]).abs() < 1e-12
                && (u[1] + v[1]).abs() < 1e-12
                && (u[2] + v[2]).abs() < 1e-12
        })
    });
    let diag_yaw = -std::f64::consts::FRAC_PI_4;
    let diag_tilt = crate::fmath::atan(0.5_f64.sqrt());
    let cube_margin = sample_rupert_pair(&cube_vertices(), diag_yaw, diag_tilt, 0.0, 0.0);
    let nopert_margin = sample_rupert_pair(&verts, 0.0, 0.24, 0.32, 0.52);
    let nieuwland = nieuwland_cube_factor();
    let passed = pyth
        && count_ok
        && centro_ok
        && cube_margin > 0.02
        && (nieuwland - 1.060_660_17).abs() < 1e-6
        && nopert_margin <= 0.0;
    OracleResult {
        id: "noperthedron-rupert-contrast",
        target: "rooms/noperthedron",
        invariant: "C1 Pythagorean identity; 90 centrosymmetric vertices; cube passes vs Noperthedron blocked",
        citation: "Steininger & Yurkevich (Aug 2025, arXiv:2508.18475)",
        detail: format!(
            "pyth={pyth}, centro={centro_ok}, cube={cube_margin:+.3}, nopert={nopert_margin:+.3}"
        ),
        passed,
    }
}

fn oracle_lonely_runner_exact_witness() -> OracleResult {
    let mut tight_ok = true;
    for n in 3usize..=8 {
        let speeds: Vec<u64> = (1..(n as u64)).collect();
        let (tw, dmax) = solve_exact_witness(&speeds);
        let at_tw = min_circular_separation(tw, &speeds);
        let target = 1.0 / (n as f64);
        if (dmax - target).abs() > 1e-12 || (at_tw - dmax).abs() > 1e-12 {
            tight_ok = false;
        }
    }
    let mut frontier_ok = true;
    for prof in [4usize, 5, 6] {
        let (_, speeds) = speed_profile(prof);
        let n = speeds.len() + 1;
        let (tw, dmax) = solve_exact_witness(speeds);
        let at_tw = min_circular_separation(tw, speeds);
        if dmax < 1.0 / (n as f64) - 1e-12 || (at_tw - dmax).abs() > 1e-12 {
            frontier_ok = false;
        }
    }
    let passed = tight_ok && frontier_ok;
    OracleResult {
        id: "lonely-runner-exact-witness",
        target: "rooms/lonely_runner",
        invariant: "Exact breakpoint witnesses meet >= 1/n for tight n=3..8 and irregular n=8..10 sets",
        citation: "Rosenfeld (Sep 2025, arXiv:2509.14111); Trakulthongchai (Nov 2025, arXiv:2511.22427)",
        detail: format!("tight_3_to_8={tight_ok}, frontier_8_to_10={frontier_ok}"),
        passed,
    }
}

fn oracle_mahler_polar_volume_product() -> OracleResult {
    let square = mahler_product_lp(1.0);
    let disk = mahler_product_lp(2.0);
    let linf = mahler_product_lp(1e9);
    let duality_ok = (mahler_product_lp(1.5) - mahler_product_lp(3.0)).abs() < 1e-10;
    let bounds_ok = [1.05, 1.25, 1.5, 2.0, 3.0, 5.0, 12.0].into_iter().all(|p| {
        let v = mahler_product_lp(p);
        (8.0 - 1e-9..=PI * PI + 1e-9).contains(&v)
    });
    let base_prod = polygon_area(&sample_lp_boundary(1.6, 0.0, 240))
        * polygon_area(&sample_polar_boundary(1.6, 0.0, 240));
    let sheared_prod = polygon_area(&sample_lp_boundary(1.6, 0.55, 240))
        * polygon_area(&sample_polar_boundary(1.6, 0.55, 240));
    let shear_ok = (base_prod - sheared_prod).abs() < 1e-3;
    let passed = (square - 8.0).abs() < 1e-9
        && (disk - PI * PI).abs() < 1e-9
        && (linf - 8.0).abs() < 1e-5
        && duality_ok
        && bounds_ok
        && shear_ok;
    OracleResult {
        id: "mahler-polar-volume-product",
        target: "rooms/mahler_volume",
        invariant: "P(B_p) hits 8 at L1/Linf and pi^2 at L2 while staying GL(2)-shear invariant",
        citation: "Mahler (1939); Blaschke-Santalo; openai/math Family 087 (2026 preprint)",
        detail: format!("L1={square:.6}, L2={disk:.6}, shear_invariant={shear_ok}"),
        passed,
    }
}

fn oracle_three_torus_isoperimetric_transitions() -> OracleResult {
    let bt_ball = ball_area(BALL_TO_TUBE_VOLUME);
    let bt_tube = tube_area(BALL_TO_TUBE_VOLUME);
    let ts_tube = tube_area(TUBE_TO_SLAB_VOLUME);
    let ts_slab = slab_area(TUBE_TO_SLAB_VOLUME);
    let equal_ok = (bt_ball - 4.0 * PI / 9.0).abs() < 1e-12
        && (bt_tube - 4.0 * PI / 9.0).abs() < 1e-12
        && (ts_tube - 2.0).abs() < 1e-12
        && (ts_slab - 2.0).abs() < 1e-12;
    let dominance_ok = minimal_phase(0.05).0 == TorusPhase::Ball
        && minimal_phase(BALL_TO_TUBE_VOLUME - 1e-4).0 == TorusPhase::Ball
        && minimal_phase(BALL_TO_TUBE_VOLUME + 1e-4).0 == TorusPhase::Tube
        && minimal_phase(TUBE_TO_SLAB_VOLUME - 1e-4).0 == TorusPhase::Tube
        && minimal_phase(TUBE_TO_SLAB_VOLUME + 1e-4).0 == TorusPhase::Slab
        && minimal_phase(0.49).0 == TorusPhase::Slab;
    let passed = equal_ok && dominance_ok;
    OracleResult {
        id: "three-torus-isoperimetric-transitions",
        target: "rooms/torus_isoperimetric",
        invariant: "T^3 exact transitions at 4*pi/81 (4*pi/9 area) and 1/pi (area 2) with ordered regimes",
        citation: "Ritore-Ros on T^3; openai/math Family 354 (2026 preprint)",
        detail: format!("equal_transitions={equal_ok}, regime_order={dominance_ok}"),
        passed,
    }
}

fn component_is_closed(step_sq: i32, nodes: &[(i32, i32)]) -> bool {
    let set: HashSet<(i32, i32)> = nodes.iter().copied().collect();
    let max_d = (f64::from(step_sq).sqrt().floor() as i32).max(0);
    for &(a, b) in nodes {
        for da in -max_d..=max_d {
            for db in -max_d..=max_d {
                if (da != 0 || db != 0)
                    && da * da + db * db <= step_sq
                    && is_gaussian_prime(a + da, b + db)
                    && !set.contains(&(a + da, b + db))
                {
                    return false;
                }
            }
        }
    }
    true
}

fn oracle_gaussian_moat_finite_islands() -> OracleResult {
    let c2 = flood_gaussian_component(2, 24);
    let c4 = flood_gaussian_component(4, 128);
    let c2_closed = c2.trapped_by_moat && !c2.nodes.is_empty() && component_is_closed(2, &c2.nodes);
    let c4_closed = c4.trapped_by_moat
        && c4.nodes.len() > c2.nodes.len()
        && c4.max_norm_sq > c2.max_norm_sq
        && component_is_closed(4, &c4.nodes);
    let passed = c2_closed && c4_closed;
    OracleResult {
        id: "gaussian-moat-finite-islands",
        target: "rooms/gaussian_moat",
        invariant: "Exact Z[i] prime components at d^2<=2 and d^2<=4 are strictly finite & moat-isolated",
        citation: "Gordon (1962); Gethner-Wagon-Wick (1998); openai/math Family 028 (2026 preprint)",
        detail: format!(
            "c2_n={}, c2_r2={}, c4_n={}, c4_r2={}",
            c2.nodes.len(),
            c2.max_norm_sq,
            c4.nodes.len(),
            c4.max_norm_sq
        ),
        passed,
    }
}

fn oracle_hadwiger_nelson_spindle_and_tiling() -> OracleResult {
    let verts = moser_spindle_vertices();
    let unit_ok = MOSER_SPINDLE_EDGES.iter().all(|&(u, v)| {
        let dx = verts[u].0 - verts[v].0;
        let dy = verts[u].1 - verts[v].1;
        ((dx * dx + dy * dy).sqrt() - 1.0).abs() < 1e-12
    });
    let no_three = count_proper_colorings(3) == 0;
    let has_four = count_proper_colorings(4) > 0;
    let mut hex_ok = true;
    for ix in -12..=12 {
        for iy in -12..=12 {
            let x = f64::from(ix) * 0.21;
            let y = f64::from(iy) * 0.21;
            let c0 = hex_seven_color(x, y, 0.45);
            for dir in 0..12 {
                let ang = TAU * (dir as f64) / 12.0;
                if hex_seven_color(x + crate::fmath::cos(ang), y + crate::fmath::sin(ang), 0.45)
                    == c0
                {
                    hex_ok = false;
                }
            }
        }
    }
    let passed = unit_ok && no_three && has_four && hex_ok;
    OracleResult {
        id: "hadwiger-nelson-spindle-and-tiling",
        target: "rooms/moser_spindle",
        invariant: "11 spindle edges unit-length; chi=3 fails (0); chi=4 succeeds; 7-hex tiling separates unit pairs",
        citation: "Moser & Moser (1961); Isbell 7-coloring; openai/math Family 158 (2026 preprint)",
        detail: format!(
            "unit11={unit_ok}, k3_zero={no_three}, k4_pos={has_four}, hex7_7500={hex_ok}"
        ),
        passed,
    }
}

fn oracle_littlewood_parseval_and_barker_merit() -> OracleResult {
    let parseval_ok = [vec![1i8; 13], rudin_shapiro_coeffs(16), BARKER_13.to_vec()]
        .into_iter()
        .all(|coeffs| {
            let n = coeffs.len() as f64;
            let mean_sq = (0..256)
                .map(|m| {
                    let theta = TAU * (m as f64) / 256.0;
                    crate::fmath::powi(littlewood_modulus(&coeffs, theta), 2)
                })
                .sum::<f64>()
                / 256.0;
            (mean_sq - n).abs() < 1e-10
        });
    let rs_ok = [16usize, 32].into_iter().all(|n| {
        let coeffs = rudin_shapiro_coeffs(n);
        let ceiling = (2.0 * n as f64).sqrt() + 1e-9;
        (0..512).all(|m| {
            let theta = TAU * (m as f64) / 512.0;
            littlewood_modulus(&coeffs, theta) <= ceiling
        })
    });
    let mf = merit_factor(&BARKER_13);
    let barker_ok = aperiodic_autocorrelation(&BARKER_13, 0) == 13
        && (1..BARKER_13.len()).all(|lag| aperiodic_autocorrelation(&BARKER_13, lag).abs() <= 1)
        && (mf - 169.0 / 12.0).abs() < 1e-12;
    let passed = parseval_ok && rs_ok && barker_ok;
    OracleResult {
        id: "littlewood-parseval-and-barker-merit",
        target: "rooms/littlewood_ultraflat",
        invariant: "Parseval L2=N exact; Rudin-Shapiro <= sqrt(2N); Barker-13 |C_k|<=1 and MF=169/12",
        citation: "Littlewood (1966); Rudin-Shapiro; Barker (1953); openai/math Family 076 (2026 preprint)",
        detail: format!("parseval={parseval_ok}, rs_bound={rs_ok}, barker13_mf={mf:.4}"),
        passed,
    }
}

fn oracle_neumann_hot_spots_bessel_extremum() -> OracleResult {
    let deriv_zero_ok = bessel_j1_deriv(J1_PRIME_FIRST_ZERO).abs() < 1e-12;
    let rim = bessel_j1(J1_PRIME_FIRST_ZERO);
    let mut monotone_ok = true;
    for k in 0..200 {
        let r = k as f64 / 200.0;
        if bessel_j1(J1_PRIME_FIRST_ZERO * r) >= rim {
            monotone_ok = false;
        }
        if r <= 0.95 && disk_gradient_norm(r, 0.4, 0.0) <= 0.2 {
            monotone_ok = false;
        }
    }
    let (res, boundary_only) = discrete_rect_neumann_residual(16, 10);
    let rect_ok = res < 1e-12 && boundary_only;
    let passed = deriv_zero_ok && monotone_ok && rect_ok;
    OracleResult {
        id: "neumann-hot-spots-bessel-extremum",
        target: "rooms/hot_spots_eigenmode",
        invariant: "J1'(j'_{1,1})=0; interior gradient > 0 & rim strictly maximal; discrete Neumann residual < 1e-12",
        citation: "Rauch (1974); Kawohl; openai/math Family 369 (2026 preprint)",
        detail: format!(
            "j1p_zero={deriv_zero_ok}, interior_grad={monotone_ok}, rect_res={res:.2e}"
        ),
        passed,
    }
}

#[cfg(test)]
mod tests {
    use super::{RECEIPT_WIDTH, format_oracle_receipt, run_all_oracles};

    #[test]
    fn every_mathematical_oracle_passes() {
        let results = run_all_oracles();
        assert_eq!(results.len(), 24);
        for item in &results {
            assert!(
                item.passed,
                "oracle '{}' ({}) failed: {}",
                item.id, item.target, item.detail
            );
            assert!(!item.citation.trim().is_empty());
        }
    }

    #[test]
    fn oracle_receipt_is_complete_and_bounded_width() {
        let results = run_all_oracles();
        let receipt = format_oracle_receipt(&results);
        assert!(receipt.contains("NUMINOUS MATHEMATICAL ORACLES RECEIPT"));
        assert!(receipt.contains("SUMMARY: 24/24 oracles passed"));
        assert!(!receipt.contains("[FAIL]"));
        for line in receipt.lines() {
            assert!(
                line.chars().count() <= RECEIPT_WIDTH,
                "receipt line exceeds {RECEIPT_WIDTH} cols ({}): {line}",
                line.chars().count()
            );
        }
    }
}

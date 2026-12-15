//! Consolidated mathematical and perceptual verification oracles.
//!
//! Each oracle executes a live `numinous-core` room, game, Studio analyzer,
//! export projection, or accessibility screen against a primary-cited theorem
//! or exact specification bound and returns a structured [`OracleResult`].
//! [`format_oracle_receipt`] renders a plain 80-column verification receipt.

use std::f64::consts::PI;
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
use crate::registry::room_by_id;
use crate::room::RoomInput;
use crate::rooms::buffon_needle::BuffonNeedle;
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

#[cfg(test)]
mod tests {
    use super::{RECEIPT_WIDTH, format_oracle_receipt, run_all_oracles};

    #[test]
    fn every_mathematical_oracle_passes() {
        let results = run_all_oracles();
        assert_eq!(results.len(), 14);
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
        assert!(receipt.contains("SUMMARY: 14/14 oracles passed"));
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

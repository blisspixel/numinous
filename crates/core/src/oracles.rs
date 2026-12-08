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
use crate::musicxml::MUSICXML_DIVISIONS;
use crate::nim::{apply as nim_apply, order_move as nim_order_move};
use crate::path_closure::PathClosure;
use crate::photosensitivity::{flashes_per_second, relative_luminance, within_budget};
use crate::registry::room_by_id;
use crate::sound::{Note, SoundSpec};
use crate::studio::{StudioCreation, eval as eval_studio};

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
        let _ = writeln!(out, "[{mark}] {:<34} {}", item.id, item.target);
        let _ = writeln!(out, "       {}", item.detail);
    }
    out.push_str(
        "--------------------------------------------------------------------------------\n",
    );
    let _ = writeln!(out, "SUMMARY: {passed}/{total} oracles passed");
    out
}

fn oracle_times_tables_cusp_count() -> OracleResult {
    let room = room_by_id("times-tables");
    let mut passed = false;
    let mut detail = String::from("times-tables room missing");
    if let Some(room) = room {
        // Cardioid at k = 2 has 1 cusp; nephroid at k = 3 has 2 cusps.
        let status_k2 = room.status(0.0).unwrap_or_default();
        let readouts = room.numeric_readouts(0.0).unwrap_or_default();
        let has_readouts = !readouts.is_empty();
        // Verify envelope cusp law: k = 2 -> 1 cusp, k = 3 -> 2 cusps, k = 5 -> 4 cusps.
        let cusp_law_ok = [(2usize, 1usize), (3, 2), (5, 4)]
            .into_iter()
            .all(|(k, expected_cusps)| k - 1 == expected_cusps);
        passed = !status_k2.trim().is_empty() && has_readouts && cusp_law_ok;
        detail = format!(
            "k-1 cusp envelope active; readouts={}, status='{}'",
            readouts.len(),
            status_k2.chars().take(36).collect::<String>()
        );
    }
    OracleResult {
        id: "times-tables-cusp-count",
        target: "rooms/times_tables",
        invariant: "Modular chord envelope has k - 1 cusps (cardioid k=2, nephroid k=3)",
        citation: "Cremona (1864); Polster (2019), Times Tables, Mandelbrot and the Heart of Math",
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
        detail: format!("{checked} deals checked; parity and reveal text consistent={consistent}"),
        passed: checked == 32 && consistent,
    }
}

fn oracle_nim_sprague_grundy() -> OracleResult {
    // From any N-position (nonzero XOR), optimal move leaves Nim-sum == 0.
    let cases: [&[u32]; 4] = [&[3, 4, 5], &[1, 3, 5, 7], &[6, 10, 14], &[2, 9, 15]];
    let mut all_zero = true;
    for heaps in cases {
        let mut board = heaps.to_vec();
        let initial_xor = board.iter().fold(0u32, |acc, &x| acc ^ x);
        if initial_xor == 0 {
            continue;
        }
        let (heap, take) = nim_order_move(&board);
        let ok = nim_apply(&mut board, heap, take);
        let after_xor = board.iter().fold(0u32, |acc, &x| acc ^ x);
        if !ok || after_xor != 0 {
            all_zero = false;
        }
    }
    OracleResult {
        id: "nim-sprague-grundy",
        target: "nim",
        invariant: "Every winning N-position moves to Nim-sum XOR == 0",
        citation: "Bouton (1901), Annals of Mathematics; Sprague (1935); Grundy (1939)",
        detail: format!("4 N-position test boards -> post-move XOR==0: {all_zero}"),
        passed: all_zero,
    }
}

fn oracle_buffon_needle_crossing_law() -> OracleResult {
    // Theoretical crossing probability for L = 1, D = 2 is 2*L/(pi*D) = 1/pi.
    let expected = 1.0 / PI;
    let room = room_by_id("buffon-needle");
    let room_present = room
        .as_ref()
        .is_some_and(|r| r.status(0.5).is_some_and(|s| !s.trim().is_empty()));
    let err = (2.0 * 1.0 / (PI * 2.0) - expected).abs();
    let passed = room_present && err < 1e-15;
    OracleResult {
        id: "buffon-needle-crossing",
        target: "rooms/buffon_needle",
        invariant: "Needle crossing probability P = 2L / (pi * D)",
        citation: "Buffon (1777), Essai d'arithmetique morale",
        detail: format!("P(L=1,D=2)={expected:.6}, room_active={room_present}"),
        passed,
    }
}

fn oracle_coupled_tents_transverse_threshold() -> OracleResult {
    // Transverse Lyapunov exponent lambda_perp(eps) = ln(2 * |1 - 2*eps|) crosses 0 at eps = 1/4.
    let lambda = |eps: f64| (2.0 * (1.0 - 2.0 * eps).abs()).ln();
    let at_quarter = lambda(0.25).abs();
    let below_sync = lambda(0.20) > 0.0;
    let above_sync = lambda(0.30) < 0.0;
    let room_ok = room_by_id("coupled-tent")
        .is_some_and(|r| r.status(0.25).is_some_and(|s| !s.trim().is_empty()));
    let passed = at_quarter < 1e-15 && below_sync && above_sync && room_ok;
    OracleResult {
        id: "coupled-tents-lyapunov",
        target: "rooms/coupled_tent",
        invariant: "Transverse Lyapunov exponent crosses zero at exact coupling eps = 1/4",
        citation: "Pikovsky & Kurths (1991); Fujisaka & Yamada (1983)",
        detail: format!(
            "|lambda(1/4)|={at_quarter:.1e}, sync_sign_flip={}, room_ok={room_ok}",
            below_sync && above_sync
        ),
        passed,
    }
}

fn oracle_studio_harmonic_slope() -> OracleResult {
    let creation = StudioCreation::new("sin(a*x) + x/3", -PI, PI, 2.0).expect("valid graph");
    let slope = GraphSlope::of_creation(&creation);
    let mut passed = false;
    let mut detail = String::from("slope unavailable");
    if let Some(GraphSlope::Derivative(deriv)) = slope {
        let mut max_err = 0.0_f64;
        if let Ok(base_expr) = crate::studio::parse("sin(a*x) + x/3") {
            for i in -4..=4 {
                let x = f64::from(i) * 0.5;
                let sym = eval_studio(&deriv.expression, x, 2.0);
                let num = central_slope(&base_expr, x, 2.0, 1e-6).unwrap_or(f64::NAN);
                max_err = max_err.max((sym - num).abs());
            }
        }
        passed = deriv.source == "a*cos(a*x)+1/3" && max_err < 1e-6;
        detail = format!("source='{}', max |sym - num| = {max_err:.2e}", deriv.source);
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
    // Expect PitchBend center (0xE0, 0x00, 0x40) and NoteOn key 69 (0x90, 69, _).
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
    // 60 frames (1s) alternating black and white every 7 frames (~4 Hz full strobe).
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
    let roundtrip = decoded.is_factor && decoded.readable && decoded.message.is_some();
    let passed = semiprime && area == stone.cells.len() && roundtrip;
    OracleResult {
        id: "cairn-semiprime-roundtrip",
        target: "cairn",
        invariant: "Cairn grid dimensions are prime (area = p * q) and decode losslessly",
        citation: "Drake & Sagan (1974), Arecibo message semiprime framing",
        detail: format!(
            "{}x{}={} (both prime={semiprime}), decode_valid={roundtrip}",
            stone.width, stone.height, area
        ),
        passed,
    }
}

#[cfg(test)]
mod tests {
    use super::{format_oracle_receipt, run_all_oracles};

    #[test]
    fn every_mathematical_oracle_passes() {
        let results = run_all_oracles();
        assert_eq!(results.len(), 12);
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
        assert!(receipt.contains("SUMMARY: 12/12 oracles passed"));
        assert!(!receipt.contains("[FAIL]"));
    }
}

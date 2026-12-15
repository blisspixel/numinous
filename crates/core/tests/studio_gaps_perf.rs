//! Wall-clock cold-cost check for bounded Studio gap certification.
//!
//! Kept in an integration test outside `crates/core/src/` so core source stays
//! free of wall-clock reads while still guarding sub-millisecond cold cost.

use std::time::Instant;

use numinous_core::{analyze_graph_gaps, parse};

#[test]
fn cold_cost_stays_sub_millisecond_per_expression() {
    let cases = [
        "1/(x - a)",
        "(x - a)/(x - a)",
        "tanh(100*(x - a))",
        "2/(1 + exp(-200*(x - a))) - 1",
        "1/(x^2 - 0.1)",
        "sin(a*x) + x/3",
    ];
    let parsed: Vec<_> = cases.iter().map(|s| parse(s).expect(s)).collect();
    let rounds = 100usize;
    let start = Instant::now();
    let mut total_findings = 0usize;
    for _ in 0..rounds {
        for expr in &parsed {
            let analysis = analyze_graph_gaps(expr, -2.0, 2.0, 72, 0.028_169, &[]);
            total_findings += analysis.discontinuities.len();
        }
    }
    let elapsed = start.elapsed();
    assert!(total_findings > 0);
    let total_calls = (rounds * parsed.len()) as f64;
    let avg_micros = elapsed.as_secs_f64() * 1_000_000.0 / total_calls;
    eprintln!(
        "studio_gaps cold_cost: {total_calls} calls in {:.2} ms ({avg_micros:.2} us/expr)",
        elapsed.as_secs_f64() * 1_000.0
    );
    assert!(
        avg_micros < 1_000.0,
        "gap analysis averaged {avg_micros:.2} us/expr (expected < 1000 us)"
    );
}

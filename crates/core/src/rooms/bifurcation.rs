//! Logistic bifurcation diagram: r sweeps, long-term x densifies.
//!
//! Distinct from logistic-map cobweb/orbit rooms: this is the full r-x weather,
//! plus fixed-seed inspection of the period-3 island (`r = 3.83`) with honest
//! bounded attracting-cycle certification and step-by-step frozen orbit playback.
//! A moving hand retargets the r window without sweeping the inspection cursor.
//! DRAG: R WINDOW  I:P3  Z:FREEZE  T:STEP. See `docs/ROOMS.md`.

use crate::logistic::{
    BIFURCATION_REFERENCE_STOPS, BIFURCATION_ZOOM_SPANS, BifurcationCommand,
    DEFAULT_LOGISTIC_BURN_IN, DEFAULT_LOGISTIC_MAX_PERIOD, DEFAULT_LOGISTIC_TOL, LogisticVerdict,
    classify_logistic_orbit, logistic_initial_x0, logistic_step, settled_orbit_steps,
};
use crate::room::{MAX_ROOM_INPUTS, Room, RoomInput, inputs_from_pokes};
use crate::surface::Surface;

const R_MIN: f64 = 2.5;
const R_MAX: f64 = 4.0;
const PERIOD_THREE_R: f64 = 3.83;
const CHAOTIC_COMPARE_R: f64 = 3.90;
/// Samples that must share one aim before the inspection cursor is drawn.
///
/// The cursor is a column of this room's saturated red accent. A hand that is
/// still crossing aim buckets must not sweep that column: the scripted drag
/// measured 6 red flashes per second when it did. The diagram itself keeps
/// following the hand.
const POINTER_SETTLE_SAMPLES: usize = 8;
const R_AIM_BUCKET: f64 = 0.05;
const SPAN_AIM_BUCKET: f64 = 0.04;

fn aim_bucket(value: f64, step: f64) -> i32 {
    (value / step).round() as i32
}

/// A click or a hand that has rested in one aim bucket may show the cursor.
/// A sweep whose recent samples disagree must not.
fn pointer_motion_is_unsettled(buckets: &[(i32, i32)]) -> bool {
    let Some(&latest) = buckets.last() else {
        return false;
    };
    if buckets.len() < 2 {
        return false;
    }
    let start = buckets.len().saturating_sub(POINTER_SETTLE_SAMPLES);
    buckets[start..].iter().any(|bucket| *bucket != latest)
}

fn phase_unit(t: f64) -> f64 {
    if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn r_window_overview(t: f64) -> (f64, f64) {
    let u = phase_unit(t);
    let lo = 2.8 + u * 0.6;
    (lo, (lo + 0.8).min(R_MAX))
}

fn nearby_compare_r(r_inspect: f64) -> f64 {
    if (r_inspect - PERIOD_THREE_R).abs() < 0.03 {
        CHAOTIC_COMPARE_R
    } else if (r_inspect - CHAOTIC_COMPARE_R).abs() < 0.03 {
        PERIOD_THREE_R
    } else if r_inspect + 0.07 <= 3.98 {
        r_inspect + 0.07
    } else {
        (r_inspect - 0.07).max(R_MIN)
    }
}

#[derive(Debug, Clone, Copy)]
struct InspectionState {
    touched: bool,
    r_inspect: f64,
    half_span: f64,
    zoom_index: usize,
    stop_index: usize,
    compare: bool,
    frozen: bool,
    step_index: usize,
    /// The hand is still moving between aim buckets, so the cursor stays off.
    pointer_unsettled: bool,
}

impl InspectionState {
    fn from_inputs(inputs: &[RoomInput]) -> Self {
        let mut state = Self {
            touched: false,
            r_inspect: PERIOD_THREE_R,
            half_span: BIFURCATION_ZOOM_SPANS[1],
            zoom_index: 1,
            stop_index: 2,
            compare: false,
            frozen: false,
            step_index: 0,
            pointer_unsettled: false,
        };
        let mut pointer_buckets = Vec::new();
        let start = inputs.len().saturating_sub(MAX_ROOM_INPUTS);
        for &input in &inputs[start..] {
            match input {
                RoomInput::PointerDown { x, y, .. } | RoomInput::PointerMove { x, y, .. }
                    if x.is_finite() && y.is_finite() =>
                {
                    let ux = x.clamp(0.0, 1.0);
                    let uy = y.clamp(0.0, 1.0);
                    state.touched = true;
                    state.r_inspect = (R_MIN + ux * (R_MAX - R_MIN)).clamp(R_MIN, R_MAX);
                    state.half_span = (0.015 + uy * 0.385).clamp(0.015, 0.40);
                    state.step_index = 0;
                    pointer_buckets.push((
                        aim_bucket(state.r_inspect, R_AIM_BUCKET),
                        aim_bucket(state.half_span, SPAN_AIM_BUCKET),
                    ));
                }
                RoomInput::Key { ch } => {
                    pointer_buckets.clear();
                    let Some(cmd) = BifurcationCommand::from_key(ch) else {
                        continue;
                    };
                    match cmd {
                        BifurcationCommand::NudgeDown => {
                            let step = if state.half_span < 0.10 { 0.002 } else { 0.01 };
                            state.touched = true;
                            state.r_inspect = (state.r_inspect - step).clamp(R_MIN, R_MAX);
                            state.step_index = 0;
                        }
                        BifurcationCommand::NudgeUp => {
                            let step = if state.half_span < 0.10 { 0.002 } else { 0.01 };
                            state.touched = true;
                            state.r_inspect = (state.r_inspect + step).clamp(R_MIN, R_MAX);
                            state.step_index = 0;
                        }
                        BifurcationCommand::CycleReference => {
                            if !state.touched {
                                state.stop_index = 0;
                            } else {
                                state.stop_index =
                                    (state.stop_index + 1) % BIFURCATION_REFERENCE_STOPS.len();
                            }
                            state.touched = true;
                            state.r_inspect = BIFURCATION_REFERENCE_STOPS[state.stop_index];
                            state.step_index = 0;
                        }
                        BifurcationCommand::JumpPeriodThree => {
                            state.touched = true;
                            state.stop_index = 2;
                            state.r_inspect = PERIOD_THREE_R;
                            state.zoom_index = 2;
                            state.half_span = BIFURCATION_ZOOM_SPANS[2];
                            state.compare = true;
                            state.step_index = 0;
                        }
                        BifurcationCommand::ToggleCompare => {
                            state.touched = true;
                            state.compare = !state.compare;
                        }
                        BifurcationCommand::CycleZoom => {
                            state.touched = true;
                            state.zoom_index =
                                (state.zoom_index + 1) % BIFURCATION_ZOOM_SPANS.len();
                            state.half_span = BIFURCATION_ZOOM_SPANS[state.zoom_index];
                        }
                        BifurcationCommand::ToggleFreeze => {
                            state.touched = true;
                            state.frozen = !state.frozen;
                            state.step_index = 0;
                        }
                        BifurcationCommand::StepOrbit => {
                            state.touched = true;
                            if !state.frozen {
                                state.frozen = true;
                                state.step_index = 0;
                            } else {
                                state.step_index = state.step_index.saturating_add(1);
                            }
                        }
                    }
                }
                RoomInput::PointerDown { .. }
                | RoomInput::PointerMove { .. }
                | RoomInput::PointerUp { .. }
                | RoomInput::PointerCancel
                | RoomInput::Wheel { .. } => {}
            }
        }
        state.pointer_unsettled = pointer_motion_is_unsettled(&pointer_buckets);
        state
    }

    fn r_window(&self, t: f64) -> (f64, f64) {
        if !self.touched {
            return r_window_overview(t);
        }
        let mut r0 = (self.r_inspect - self.half_span).max(R_MIN);
        let mut r1 = (self.r_inspect + self.half_span).min(R_MAX);
        if self.compare {
            let cmp = nearby_compare_r(self.r_inspect);
            r0 = r0.min((cmp - 0.01).max(R_MIN));
            r1 = r1.max((cmp + 0.01).min(R_MAX));
        }
        (r0, r1)
    }
}

fn draw_diagram(canvas: &mut dyn Surface, r0: f64, r1: f64, seed: u64) {
    let (width, height) = canvas.draw_bounds();
    if width == 0 || height == 0 {
        return;
    }
    let r0 = r0.min(r1 - 1e-6);
    let r1 = r1.max(r0 + 1e-6);
    let burn = 80usize;
    let keep = 40usize;
    let start_x = logistic_initial_x0(seed);
    for col in 0..width {
        let r = r0 + (r1 - r0) * (col as f64 / width.saturating_sub(1).max(1) as f64);
        let mut x = start_x;
        for _ in 0..burn {
            x = logistic_step(r, x);
        }
        for k in 0..keep {
            x = logistic_step(r, x);
            if !x.is_finite() {
                break;
            }
            let py = ((1.0 - x.clamp(0.0, 1.0)) * height.saturating_sub(1) as f64).round() as i32;
            let ch = if k + 5 > keep { '#' } else { '*' };
            canvas.plot(col as i32, py, ch);
        }
    }
}

fn r_to_col(r: f64, r0: f64, r1: f64, width: usize) -> i32 {
    let span = (r1 - r0).max(1e-9);
    let u = ((r - r0) / span).clamp(0.0, 1.0);
    (u * width.saturating_sub(1) as f64).round() as i32
}

fn x_to_row(x: f64, height: usize) -> i32 {
    ((1.0 - x.clamp(0.0, 1.0)) * height.saturating_sub(1) as f64).round() as i32
}

fn draw_inspection_overlay(
    canvas: &mut dyn Surface,
    state: InspectionState,
    r0: f64,
    r1: f64,
    seed: u64,
) {
    let (width, height) = canvas.draw_bounds();
    if width < 4 || height < 4 {
        return;
    }
    let x0 = logistic_initial_x0(seed);
    let col = r_to_col(state.r_inspect, r0, r1, width);
    let bottom = height.saturating_sub(1) as i32;

    // Non-color-only vertical cursor at inspected r: '|' column with '^' anchor.
    for row in (0..height as i32).step_by(2) {
        canvas.plot(col, row, '|');
    }
    canvas.plot(col, bottom, '^');

    // Optional nearby comparison parameter r_compare marked distinctly with '^' caps.
    if state.compare {
        let cmp_col = r_to_col(nearby_compare_r(state.r_inspect), r0, r1, width);
        for row in (0..height as i32).step_by(4) {
            canvas.plot(cmp_col, row, '|');
        }
        canvas.plot(cmp_col, 0, '^');
        canvas.plot(cmp_col, bottom, '^');
    }

    // Highlight certified attracting fixed point or cycle points with 'o' and '-' ticks.
    let verdict = classify_logistic_orbit(
        state.r_inspect,
        x0,
        DEFAULT_LOGISTIC_BURN_IN,
        DEFAULT_LOGISTIC_MAX_PERIOD,
        DEFAULT_LOGISTIC_TOL,
    );
    match &verdict {
        LogisticVerdict::AttractingFixed { x, .. } => {
            let row = x_to_row(*x, height);
            canvas.plot(col - 1, row, '-');
            canvas.plot(col, row, 'o');
            canvas.plot(col + 1, row, '-');
        }
        LogisticVerdict::AttractingCycle { period, points, .. } => {
            let labels = ['1', '2', '3'];
            for (idx, &pt) in points.iter().enumerate() {
                let row = x_to_row(pt, height);
                canvas.plot(col - 1, row, '-');
                canvas.plot(col, row, 'o');
                if *period == 3 && idx < labels.len() {
                    canvas.plot(col + 1, row, labels[idx]);
                } else {
                    canvas.plot(col + 1, row, '-');
                }
            }
        }
        LogisticVerdict::SpecialOrbit { .. } | LogisticVerdict::NoShortCycleConfirmed { .. } => {}
    }

    // Frozen orbit step cursor: highlight the current iterate x_n with '#' and '-' wings.
    if state.frozen {
        let steps = settled_orbit_steps(
            state.r_inspect,
            x0,
            DEFAULT_LOGISTIC_BURN_IN,
            state.step_index.min(255) + 1,
        );
        if let Some(&current_x) = steps.last() {
            let row = x_to_row(current_x, height);
            canvas.plot(col - 2, row, '-');
            canvas.plot(col - 1, row, '-');
            canvas.plot(col, row, '#');
            canvas.plot(col + 1, row, '-');
            canvas.plot(col + 2, row, '-');
        }
    }
}

/// Logistic bifurcation diagram room.
#[derive(Debug, Default)]
pub struct Bifurcation {
    seed: u64,
}

impl Bifurcation {
    /// Create the room with default seed (0).
    #[must_use]
    pub fn new() -> Self {
        Self { seed: 0 }
    }

    /// Create with variation seed.
    #[must_use]
    pub fn new_with(seed: u64) -> Self {
        Self { seed }
    }
}

impl Room for Bifurcation {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let (r0, r1) = r_window_overview(t);
        draw_diagram(canvas, r0, r1, self.seed);
    }

    fn postcard_t(&self) -> f64 {
        0.7
    }

    fn motif(&self) -> Option<crate::motifs::Motif> {
        Some(crate::motifs::Motif {
            key: "bifurcation",
            root: 233.08,
            tempo: 106,
            line: &[0, 0, 5, 5, 7, 7, 12, 12],
            encodes: "period doubling cascade into dense chaos bands",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: R WINDOW  I:P3  Z:FREEZE  T:STEP")
    }

    fn status(&self, t: f64) -> Option<String> {
        let (r0, r1) = r_window_overview(t);
        Some(format!("r=[{r0:.2},{r1:.2}]  DRAG:WINDOW  I:P3  Z:FREEZE"))
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let inputs = inputs_from_pokes(pokes, t);
        self.render_input(canvas, t, &inputs);
    }

    fn render_input(&self, canvas: &mut dyn Surface, t: f64, inputs: &[RoomInput]) {
        let state = InspectionState::from_inputs(inputs);
        if !state.touched {
            self.render(canvas, t);
            return;
        }
        let (r0, r1) = state.r_window(t);
        // Keep x0 fixed for self.seed across all moves and keys.
        draw_diagram(canvas, r0, r1, self.seed);
        // The cursor is saturated red. Leave it off while the aim is still
        // changing so a drag does not sweep that column across the diagram.
        if !state.pointer_unsettled {
            draw_inspection_overlay(canvas, state, r0, r1, self.seed);
        }
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let state = InspectionState::from_inputs(inputs);
        if !state.touched {
            return self.status(t);
        }
        let x0 = logistic_initial_x0(self.seed);
        let verdict = classify_logistic_orbit(
            state.r_inspect,
            x0,
            DEFAULT_LOGISTIC_BURN_IN,
            DEFAULT_LOGISTIC_MAX_PERIOD,
            DEFAULT_LOGISTIC_TOL,
        );
        let mut line = format!(
            "r={:.3} x0={:.2} {}",
            state.r_inspect,
            x0,
            verdict.compact_label()
        );
        if state.frozen {
            let steps = settled_orbit_steps(
                state.r_inspect,
                x0,
                DEFAULT_LOGISTIC_BURN_IN,
                state.step_index.min(255) + 1,
            );
            if let Some(&current_x) = steps.last() {
                line.push_str(&format!(
                    "  FREEZE n={} x={:.3}",
                    state.step_index, current_x
                ));
            }
        }
        if state.compare {
            let cmp_r = nearby_compare_r(state.r_inspect);
            let cmp_verdict = classify_logistic_orbit(
                cmp_r,
                x0,
                DEFAULT_LOGISTIC_BURN_IN,
                DEFAULT_LOGISTIC_MAX_PERIOD,
                DEFAULT_LOGISTIC_TOL,
            );
            line.push_str(&format!(
                "  vs r={cmp_r:.2} {}",
                cmp_verdict.compact_label()
            ));
        } else if !state.frozen && line.chars().count() + 15 <= 56 {
            line.push_str("  i:p3 z:freeze");
        }
        Some(line)
    }

    fn reveal(&self) -> &'static str {
        "Feigenbaum's cascade: as r rises, the logistic map doubles its period \
         repeatedly, then bursts into chaos with windows of order. The diagram \
         is a map of long-term weather, not a single orbit."
    }
}

#[cfg(test)]
mod tests {
    use super::{Bifurcation, POINTER_SETTLE_SAMPLES};
    use crate::canvas::Canvas;
    use crate::room::{Room, RoomInput};

    #[test]
    fn status_invites() {
        let s = Bifurcation::new().status(0.3).unwrap();
        assert!(s.contains("DRAG") || s.contains("WINDOW"));
        assert!(s.chars().count() <= 56);
    }

    #[test]
    fn window_changes() {
        let r = Bifurcation::new();
        let o = r.status(0.3).unwrap();
        let a = r
            .status_input(
                0.3,
                &[RoomInput::PointerDown {
                    x: 0.9,
                    y: 0.2,
                    t: 0.0,
                }],
            )
            .unwrap();
        assert_ne!(o, a);
    }

    #[test]
    fn render_ink() {
        let mut c = Canvas::new(40, 28);
        Bifurcation::new().render(&mut c, 0.5);
        assert!(c.ink_count() > 20);
    }

    #[test]
    fn motif_ok() {
        assert!(Bifurcation::new().motif().unwrap().line.len() >= 6);
    }

    #[test]
    fn x0_stays_constant_across_pointer_moves_and_keys() {
        let room = Bifurcation::new();
        // Moving the pointer across multiple locations to the same final point must render
        // identically to landing there directly (no seed ^ hands.len() drift).
        let one_poke = [RoomInput::PointerDown {
            x: 0.886_666_666_7,
            y: 0.1,
            t: 0.0,
        }];
        let arrived = RoomInput::PointerMove {
            x: 0.886_666_666_7,
            y: 0.1,
            t: 0.2,
        };
        let mut multi_pokes = vec![
            RoomInput::PointerDown {
                x: 0.2,
                y: 0.3,
                t: 0.0,
            },
            RoomInput::PointerMove {
                x: 0.5,
                y: 0.2,
                t: 0.1,
            },
            arrived,
        ];
        // Repeat the arrival so the gesture counts as rested, matching a click.
        for _ in 1..POINTER_SETTLE_SAMPLES {
            multi_pokes.push(arrived);
        }
        let mut a = Canvas::new(60, 24);
        let mut b = Canvas::new(60, 24);
        room.render_input(&mut a, 0.5, &one_poke);
        room.render_input(&mut b, 0.5, &multi_pokes);
        assert_eq!(
            a.to_text(),
            b.to_text(),
            "moving controls must not change x0"
        );
        assert_eq!(
            room.status_input(0.5, &one_poke),
            room.status_input(0.5, &multi_pokes)
        );
        assert!(
            room.status_input(0.5, &multi_pokes)
                .unwrap()
                .contains("x0=0.50")
        );
    }

    #[test]
    fn a_moving_hand_keeps_the_window_and_holds_the_inspection_cursor() {
        let room = Bifurcation::new();
        let mut sweeping = Vec::new();
        for step in 0..12 {
            sweeping.push(RoomInput::PointerMove {
                x: step as f64 / 11.0,
                y: 0.5,
                t: 0.2,
            });
        }
        let mut moving = Canvas::new(72, 28);
        room.render_input(&mut moving, 0.4, &sweeping);
        let moving_text = moving.to_text();
        assert!(
            moving_text.contains('*') || moving_text.contains('#'),
            "the r window still draws while the hand moves:\n{moving_text}"
        );
        assert!(
            !moving_text.contains('|'),
            "the saturated cursor must not sweep with the hand:\n{moving_text}"
        );

        let mut rested = sweeping.clone();
        let arrived = *sweeping.last().expect("sweep");
        for _ in 1..POINTER_SETTLE_SAMPLES {
            rested.push(arrived);
        }
        let mut settled = Canvas::new(72, 28);
        room.render_input(&mut settled, 0.4, &rested);
        assert!(
            settled.to_text().contains('|'),
            "a hand that rests in one aim bucket shows the cursor"
        );
    }

    #[test]
    fn keyboard_period_three_island_freeze_step_and_monochrome_readout() {
        let room = Bifurcation::new();
        // Press 'i' to jump straight to the period-3 island at r = 3.83 with nearby r = 3.90.
        let p3_inputs = [RoomInput::Key { ch: 'i' }];
        let p3_status = room.status_input(0.5, &p3_inputs).unwrap();
        assert!(p3_status.contains("r=3.830"), "{p3_status}");
        assert!(p3_status.contains("x0=0.50"), "{p3_status}");
        assert!(
            p3_status.contains("p3 island 0.505->0.957->0.156"),
            "{p3_status}"
        );
        assert!(
            p3_status.contains("vs r=3.90 no short cycle confirmed"),
            "{p3_status}"
        );

        let mut p3_canvas = Canvas::new(72, 28);
        room.render_input(&mut p3_canvas, 0.5, &p3_inputs);
        let p3_text = p3_canvas.to_text();
        assert!(
            p3_text.contains('o')
                && p3_text.contains('1')
                && p3_text.contains('2')
                && p3_text.contains('3'),
            "NO_COLOR ASCII must mark the 3 island points explicitly:\n{p3_text}"
        );
        assert!(p3_text.contains('|') && p3_text.contains('^'));

        // Freeze ('z') and step ('t') walks 0.505 -> 0.957 -> 0.156 -> 0.505.
        let step0 = room
            .status_input(
                0.5,
                &[RoomInput::Key { ch: 'i' }, RoomInput::Key { ch: 'z' }],
            )
            .unwrap();
        let step1 = room
            .status_input(
                0.5,
                &[
                    RoomInput::Key { ch: 'i' },
                    RoomInput::Key { ch: 'z' },
                    RoomInput::Key { ch: 't' },
                ],
            )
            .unwrap();
        let step2 = room
            .status_input(
                0.5,
                &[
                    RoomInput::Key { ch: 'i' },
                    RoomInput::Key { ch: 'z' },
                    RoomInput::Key { ch: 't' },
                    RoomInput::Key { ch: 't' },
                ],
            )
            .unwrap();
        let step3 = room
            .status_input(
                0.5,
                &[
                    RoomInput::Key { ch: 'i' },
                    RoomInput::Key { ch: 'z' },
                    RoomInput::Key { ch: 't' },
                    RoomInput::Key { ch: 't' },
                    RoomInput::Key { ch: 't' },
                ],
            )
            .unwrap();
        assert!(step0.contains("FREEZE n=0 x=0.505"), "{step0}");
        assert!(step1.contains("FREEZE n=1 x=0.957"), "{step1}");
        assert!(step2.contains("FREEZE n=2 x=0.156"), "{step2}");
        assert!(step3.contains("FREEZE n=3 x=0.505"), "{step3}");

        // Compare directly against r = 3.90 (4th reference stop via 'c' four times).
        let chaos_inputs = [
            RoomInput::Key { ch: 'c' },
            RoomInput::Key { ch: 'c' },
            RoomInput::Key { ch: 'c' },
            RoomInput::Key { ch: 'c' },
        ];
        let chaos_status = room.status_input(0.5, &chaos_inputs).unwrap();
        assert!(chaos_status.contains("r=3.900"), "{chaos_status}");
        assert!(
            chaos_status.contains("no short cycle confirmed"),
            "{chaos_status}"
        );
        assert!(!chaos_status.contains("p3 island"), "{chaos_status}");
    }

    #[test]
    fn special_orbit_at_r_4_x0_half_is_not_labeled_attracting_fixed() {
        let room = Bifurcation::new();
        let at_four = room
            .status_input(
                0.5,
                &[RoomInput::PointerDown {
                    x: 1.0,
                    y: 0.2,
                    t: 0.0,
                }],
            )
            .unwrap();
        assert!(at_four.contains("r=4.000"), "{at_four}");
        assert!(at_four.contains("special p1 repel"), "{at_four}");
        assert!(!at_four.contains("fixed x="), "{at_four}");
    }
}

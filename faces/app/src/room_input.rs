use numinous_core::{Room, RoomInput, all_rooms_with};

pub(crate) const ROOM_CARD_FRAMES: u64 = 240;
const POKE_TRAIL_STEP: f64 = 0.02;

pub(crate) fn wrapped_room_index(current: usize, delta: isize, room_count: usize) -> usize {
    if room_count == 0 {
        return 0;
    }
    let n = room_count as isize;
    (((current as isize + delta) % n + n) % n) as usize
}

/// Step within a chosen set of catalog indices, wrapping at its ends.
///
/// The catalog is ordered for arrival rather than by wing, so a wing's rooms
/// are scattered through it and stepping by one never walks a wing. Given the
/// wing's own indices this walks it in catalog order and wraps inside it, so a
/// player who chose a wing stays in the wing until they leave it.
///
/// A room outside the set means the player arrived by some other route, and the
/// honest answer is the nearest room of the set in the direction they asked
/// for, rather than silently jumping to its first.
pub(crate) fn stepped_within(current: usize, delta: isize, within: &[usize]) -> usize {
    if within.is_empty() {
        return current;
    }
    match within.binary_search(&current) {
        Ok(position) => {
            let step = wrapped_room_index(position, delta, within.len());
            within[step]
        }
        Err(insertion) => {
            let landing = if delta < 0 {
                insertion.checked_sub(1).unwrap_or(within.len() - 1)
            } else {
                insertion % within.len()
            };
            within[landing.min(within.len() - 1)]
        }
    }
}

pub(crate) fn redeal_rooms(variation: &mut u64, current: &mut usize) -> Vec<Box<dyn Room>> {
    *variation = variation.wrapping_add(1);
    let rooms = all_rooms_with(*variation);
    if !rooms.is_empty() {
        *current = (*current).min(rooms.len() - 1);
    }
    rooms
}

pub(crate) fn reset_room_view(
    t: &mut f64,
    room_card: &mut u64,
    pokes: &mut Vec<(f64, f64)>,
    inputs: &mut Vec<RoomInput>,
) {
    *t = 0.0;
    *room_card = ROOM_CARD_FRAMES;
    pokes.clear();
    inputs.clear();
}

fn normalize_poke(point: (f64, f64)) -> Option<(f64, f64)> {
    if !point.0.is_finite() || !point.1.is_finite() {
        return None;
    }
    Some((point.0.clamp(0.0, 1.0), point.1.clamp(0.0, 1.0)))
}

fn keep_newest_pokes(pokes: &mut Vec<(f64, f64)>) {
    let overflow = pokes.len().saturating_sub(numinous_core::MAX_ROOM_POKES);
    if overflow > 0 {
        pokes.drain(0..overflow);
    }
}

pub(crate) fn push_poke(pokes: &mut Vec<(f64, f64)>, point: (f64, f64)) -> bool {
    let Some(point) = normalize_poke(point) else {
        keep_newest_pokes(pokes);
        return false;
    };
    pokes.push(point);
    keep_newest_pokes(pokes);
    true
}

pub(crate) fn extend_poke_trail(pokes: &mut Vec<(f64, f64)>, point: (f64, f64)) -> bool {
    let Some(point) = normalize_poke(point) else {
        keep_newest_pokes(pokes);
        return false;
    };
    let far_enough = pokes.last().is_none_or(|&(lx, ly)| {
        (numinous_core::fmath::powi(point.0 - lx, 2) + numinous_core::fmath::powi(point.1 - ly, 2))
            .sqrt()
            > POKE_TRAIL_STEP
    });
    if far_enough {
        return push_poke(pokes, point);
    }
    keep_newest_pokes(pokes);
    false
}

pub(crate) fn tick_room_card(room_card: &mut u64, obscured: bool) {
    if !obscured {
        *room_card = room_card.saturating_sub(1);
    }
}

fn keep_newest_inputs(inputs: &mut Vec<RoomInput>) {
    let overflow = inputs.len().saturating_sub(numinous_core::MAX_ROOM_INPUTS);
    if overflow > 0 {
        inputs.drain(0..overflow);
    }
}

/// Record the pointer landing: the start of a gesture, stamped with the
/// room phase. Points are normalized exactly like pokes.
pub(crate) fn record_pointer_down(inputs: &mut Vec<RoomInput>, point: (f64, f64), t: f64) -> bool {
    let Some((x, y)) = normalize_poke(point) else {
        keep_newest_inputs(inputs);
        return false;
    };
    inputs.push(RoomInput::PointerDown { x, y, t });
    keep_newest_inputs(inputs);
    true
}

/// Record a held move, stamped with the room phase. Callers gate this on the
/// same trail decimation as pokes, so gestures and poke trails stay in step.
pub(crate) fn record_pointer_move(inputs: &mut Vec<RoomInput>, point: (f64, f64), t: f64) -> bool {
    let Some((x, y)) = normalize_poke(point) else {
        keep_newest_inputs(inputs);
        return false;
    };
    inputs.push(RoomInput::PointerMove { x, y, t });
    keep_newest_inputs(inputs);
    true
}

/// Retain one native key as the same bounded event other faces replay.
pub(crate) fn record_key(inputs: &mut Vec<RoomInput>, ch: char) {
    inputs.push(RoomInput::Key { ch });
    keep_newest_inputs(inputs);
}

/// How a room should treat the lift that ends a pointer gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReleaseMode {
    /// Dial: strip drag so ambient resumes; pure click keeps its plant.
    Dial,
    /// Click plant: micro-moves collapse to one plant at the release point.
    Plant,
    /// Fling, drop, or persistent edit: keep the full down / move / up sequence.
    Fling,
}

/// Choose release retention from the room id and its declared verb.
#[must_use]
pub(crate) fn release_mode(room_id: &str, verb: &str) -> ReleaseMode {
    if room_keeps_drag_after_release(room_id) {
        return ReleaseMode::Fling;
    }
    if verb.starts_with("CLICK") {
        return ReleaseMode::Plant;
    }
    ReleaseMode::Dial
}

/// Whether a room's presented frames may ease its dial toward the hand.
///
/// Only a drag that turns a dial eases. A HOLD must end the moment the hand
/// lifts (the HOLD verb contract), a CLICK plants a discrete choice, and a
/// fling or persistent edit reads its raw samples as physics or as the edit
/// itself, so each of those always presents exactly what the hand did.
/// Attention and Strange Loop are the exceptions: the placed key and the zoom
/// have to stay, and each hand still eases.
#[must_use]
pub(crate) fn eases_hand(room_id: &str, verb: &str) -> bool {
    verb.starts_with("DRAG")
        && (release_mode(room_id, verb) == ReleaseMode::Dial
            || room_id == "attention"
            || room_id == "strange-loop")
}

/// Retain the down that a dial release must undo, along with an earlier
/// plant if it still fits. Once the input history is full, an older move
/// inside the open gesture can give up its slot to the next one. Always
/// leave the newest visible trail intact.
pub(crate) fn reserve_dial_move(inputs: &mut Vec<RoomInput>) {
    if inputs.len() < numinous_core::MAX_ROOM_INPUTS {
        return;
    }
    let keep_from = inputs.len() - numinous_core::MAX_ROOM_POKES;
    let open = inputs.iter().rposition(|input| {
        matches!(
            input,
            RoomInput::PointerDown { .. } | RoomInput::PointerUp { .. } | RoomInput::PointerCancel
        )
    });
    if let Some(down) = open
        && matches!(inputs[down], RoomInput::PointerDown { .. })
        && down + 1 < keep_from
        && let Some(offset) = inputs[down + 1..keep_from]
            .iter()
            .position(|input| matches!(input, RoomInput::PointerMove { .. }))
    {
        inputs.remove(down + 1 + offset);
    }
}

/// Record the lift that completes a gesture, stamped with the room phase.
///
/// - [`ReleaseMode::Dial`]: a drag is dropped so the room resumes ambient
///   motion with no sticky hand. A pure click keeps its plant.
/// - [`ReleaseMode::Plant`]: even a jittery click collapses to one down/up at
///   the release point (no leftover trail, plant still fires).
/// - [`ReleaseMode::Fling`]: the full release sequence is retained.
pub(crate) fn record_pointer_up(
    inputs: &mut Vec<RoomInput>,
    point: (f64, f64),
    t: f64,
    mode: ReleaseMode,
) -> bool {
    let Some((x, y)) = normalize_poke(point) else {
        keep_newest_inputs(inputs);
        return false;
    };
    let drag_start = open_drag_start(inputs);
    match mode {
        ReleaseMode::Fling => {
            inputs.push(RoomInput::PointerUp { x, y, t });
        }
        ReleaseMode::Dial => {
            if let Some(start) = drag_start {
                inputs.truncate(start);
                keep_newest_inputs(inputs);
                return true;
            }
            inputs.push(RoomInput::PointerUp { x, y, t });
        }
        ReleaseMode::Plant => {
            if let Some(start) = drag_start {
                // Drop move samples so CLICK rooms add one plant, not a trail.
                inputs.truncate(start);
                inputs.push(RoomInput::PointerDown { x, y, t });
            }
            inputs.push(RoomInput::PointerUp { x, y, t });
        }
    }
    keep_newest_inputs(inputs);
    true
}

/// Find the open drag that the release discards. When earlier events have
/// already aged out, all retained moves since the opening belong to it.
fn open_drag_start(inputs: &[RoomInput]) -> Option<usize> {
    let mut saw_move = false;
    for (index, input) in inputs.iter().enumerate().rev() {
        match input {
            RoomInput::PointerMove { .. } => saw_move = true,
            RoomInput::PointerDown { .. } => return saw_move.then_some(index),
            RoomInput::Wheel { .. } | RoomInput::Key { .. } => {}
            _ => return None,
        }
    }
    saw_move.then_some(0)
}

/// Rooms whose completed gestures must persist, including flings and edits.
#[must_use]
pub(crate) fn room_keeps_drag_after_release(room_id: &str) -> bool {
    matches!(
        room_id,
        "double-pendulum"
            | "galton-board"
            | "slingshot"
            | "buffon-needle"
            | "sandpile"
            | "game-of-life"
            | "mandelbrot"
            | "murmuration"
            | "phantom-jam"
            | "sphere-eversion"
            | "starbow"
            | "route-lab"
            | "attention"
            | "strange-loop"
    )
}

/// Close a gesture that ended without a lift (focus loss, a modal opening).
/// A cancel is appended only while a gesture is actually open, so releases
/// recorded normally are never followed by a stray cancel. A final stationary
/// move stamps the cancellation phase without inventing release velocity.
pub(crate) fn cancel_open_gesture(inputs: &mut Vec<RoomInput>, t: f64) -> bool {
    let point = match inputs.last() {
        Some(RoomInput::PointerDown { x, y, .. }) | Some(RoomInput::PointerMove { x, y, .. }) => {
            Some((*x, *y))
        }
        _ => None,
    };
    if let Some((x, y)) = point {
        inputs.push(RoomInput::PointerMove { x, y, t });
        inputs.push(RoomInput::PointerCancel);
        keep_newest_inputs(inputs);
    }
    point.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_within_a_wing_stays_in_the_wing_and_wraps_inside_it() {
        // A wing's rooms are scattered through a catalog ordered for arrival,
        // so this is the whole reason wing navigation needs its own step.
        let wing = [3usize, 7, 8, 40];
        assert_eq!(stepped_within(3, 1, &wing), 7);
        assert_eq!(stepped_within(8, 1, &wing), 40);
        assert_eq!(stepped_within(40, 1, &wing), 3, "the far end wraps home");
        assert_eq!(stepped_within(3, -1, &wing), 40, "and wraps backwards");
        assert_eq!(stepped_within(7, -1, &wing), 3);

        // A room outside the wing means the player got here another way. Going
        // forward lands on the next room of the wing, going back on the one
        // before it, rather than throwing them to the wing's first room.
        assert_eq!(stepped_within(5, 1, &wing), 7);
        assert_eq!(stepped_within(5, -1, &wing), 3);
        assert_eq!(stepped_within(100, 1, &wing), 3, "past the end wraps home");
        assert_eq!(stepped_within(0, -1, &wing), 40);

        // A wing of one is a room that never moves, and an empty set cannot
        // move anyone anywhere.
        assert_eq!(stepped_within(9, 1, &[9]), 9);
        assert_eq!(stepped_within(9, -1, &[9]), 9);
        assert_eq!(stepped_within(4, 1, &[]), 4);
    }

    #[test]
    fn every_catalog_wing_can_be_walked_end_to_end() {
        // The property that matters to a player: choose a wing, keep pressing,
        // and you meet every room in it and then come back to where you began.
        for wing in numinous_core::wings() {
            let mut seen = vec![wing.doorway()];
            let mut at = wing.doorway();
            for _ in 1..wing.len() {
                at = stepped_within(at, 1, &wing.rooms);
                seen.push(at);
            }
            let mut walked = seen.clone();
            walked.sort_unstable();
            walked.dedup();
            assert_eq!(
                walked.len(),
                wing.len(),
                "{} repeats a room before showing them all",
                wing.name
            );
            assert_eq!(
                stepped_within(at, 1, &wing.rooms),
                wing.doorway(),
                "{} does not close its loop",
                wing.name
            );
        }
    }

    #[test]
    fn wrapped_room_index_handles_both_directions() {
        assert_eq!(wrapped_room_index(0, -1, 5), 4);
        assert_eq!(wrapped_room_index(4, 1, 5), 0);
        assert_eq!(wrapped_room_index(2, -2, 5), 0);
        assert_eq!(wrapped_room_index(2, 3, 5), 0);
        assert_eq!(wrapped_room_index(2, 1, 0), 0);
    }

    #[test]
    fn redeal_rooms_advances_variation_and_keeps_index_valid() {
        let mut variation = 0;
        let mut current = usize::MAX;
        let rooms = redeal_rooms(&mut variation, &mut current);
        assert_eq!(variation, 1);
        assert!(!rooms.is_empty());
        assert_eq!(current, rooms.len() - 1);
    }

    #[test]
    fn reset_room_view_clears_visit_state() {
        let mut t = 0.7;
        let mut room_card = 3;
        let mut pokes = vec![(0.1, 0.2)];
        let mut inputs = Vec::new();
        reset_room_view(&mut t, &mut room_card, &mut pokes, &mut inputs);
        assert_eq!(t, 0.0);
        assert_eq!(room_card, ROOM_CARD_FRAMES);
        assert!(pokes.is_empty());
    }

    #[test]
    fn poke_history_is_bounded_and_keeps_newest_points() {
        let mut pokes = Vec::new();
        for i in 0..(numinous_core::MAX_ROOM_POKES + 3) {
            assert!(push_poke(&mut pokes, (i as f64, 0.0)));
        }
        assert_eq!(pokes.len(), numinous_core::MAX_ROOM_POKES);
        assert_eq!(pokes[0], (1.0, 0.0));
    }

    #[test]
    fn poke_history_repairs_oversized_vectors() {
        let mut pokes = vec![(0.0, 0.0); numinous_core::MAX_ROOM_POKES + 7];
        assert!(push_poke(&mut pokes, (0.25, 0.75)));
        assert_eq!(pokes.len(), numinous_core::MAX_ROOM_POKES);
        assert_eq!(pokes.last(), Some(&(0.25, 0.75)));
    }

    #[test]
    fn poke_points_are_normalized_before_storage() {
        let mut pokes = Vec::new();
        assert!(push_poke(&mut pokes, (-0.2, 1.4)));
        assert_eq!(pokes, vec![(0.0, 1.0)]);
        assert!(!push_poke(&mut pokes, (f64::NAN, 0.5)));
        assert_eq!(pokes, vec![(0.0, 1.0)]);
    }

    #[test]
    fn poke_trail_only_extends_after_meaningful_motion() {
        let mut pokes = vec![(0.5, 0.5)];
        assert!(!extend_poke_trail(&mut pokes, (0.51, 0.5)));
        assert_eq!(pokes.len(), 1);
        assert!(extend_poke_trail(&mut pokes, (1.3, -0.1)));
        assert_eq!(pokes, vec![(0.5, 0.5), (1.0, 0.0)]);
        assert!(!extend_poke_trail(&mut pokes, (f64::INFINITY, 0.0)));
        assert_eq!(pokes, vec![(0.5, 0.5), (1.0, 0.0)]);
    }

    #[test]
    fn a_recorded_gesture_bridges_to_the_same_pokes_as_the_trail() {
        // Down and moves recorded beside the poke trail must bridge back to
        // an identical poke list, so legacy rooms see no wiring change.
        let mut pokes = Vec::new();
        let mut inputs = Vec::new();
        assert!(push_poke(&mut pokes, (0.30, 0.40)));
        assert!(record_pointer_down(&mut inputs, (0.30, 0.40), 0.10));
        // (0.305, 0.40) is inside the decimation step and must be rejected
        // by the trail AND therefore never recorded as a gesture move.
        for (i, point) in [(0.305, 0.40), (0.40, 0.40), (0.50, 0.45), (0.60, 0.50)]
            .iter()
            .enumerate()
        {
            if extend_poke_trail(&mut pokes, *point) {
                assert!(record_pointer_move(
                    &mut inputs,
                    *point,
                    0.11 + i as f64 * 0.01
                ));
            }
        }
        assert!(record_pointer_up(
            &mut inputs,
            (0.60, 0.50),
            0.15,
            ReleaseMode::Dial
        ));
        // Drag release clears the gesture so dial rooms resume ambient art.
        assert!(
            inputs.is_empty(),
            "drag release must not leave a sticky hand trail: {inputs:?}"
        );
    }

    #[test]
    fn a_drag_release_clears_the_gesture_so_the_art_can_breathe() {
        let mut inputs = Vec::new();
        assert!(record_pointer_down(&mut inputs, (0.1, 0.2), 0.0));
        assert!(record_pointer_move(&mut inputs, (0.4, 0.5), 0.1));
        assert!(record_pointer_move(&mut inputs, (0.7, 0.6), 0.2));
        assert!(record_pointer_up(
            &mut inputs,
            (0.8, 0.7),
            0.3,
            ReleaseMode::Dial
        ));
        assert!(
            inputs.is_empty(),
            "dial drags must not leave sticky hands: {inputs:?}"
        );
    }

    #[test]
    fn a_truncated_move_trail_still_uses_its_rooms_release_policy() {
        use numinous_core::RoomInput;

        let trail = vec![
            RoomInput::PointerMove {
                x: 0.2,
                y: 0.5,
                t: 0.1
            };
            numinous_core::MAX_ROOM_INPUTS
        ];
        for mode in [ReleaseMode::Dial, ReleaseMode::Plant, ReleaseMode::Fling] {
            let mut inputs = trail.clone();
            assert!(record_pointer_up(&mut inputs, (0.8, 0.5), 0.3, mode));
            match mode {
                ReleaseMode::Dial => assert!(inputs.is_empty()),
                ReleaseMode::Plant => assert!(matches!(
                    inputs.as_slice(),
                    [
                        RoomInput::PointerDown { x: 0.8, .. },
                        RoomInput::PointerUp { x: 0.8, .. }
                    ]
                )),
                ReleaseMode::Fling => {
                    assert_eq!(inputs.len(), numinous_core::MAX_ROOM_INPUTS);
                    assert_eq!(inputs[..inputs.len() - 1], trail[1..]);
                    assert!(matches!(
                        inputs.last(),
                        Some(RoomInput::PointerUp { x: 0.8, .. })
                    ));
                }
            }
        }
    }

    #[test]
    fn a_pure_click_keeps_the_plant_for_rooms_that_need_it() {
        let mut inputs = Vec::new();
        assert!(record_pointer_down(&mut inputs, (0.3, 0.4), 0.0));
        assert!(record_pointer_up(
            &mut inputs,
            (0.3, 0.4),
            0.1,
            ReleaseMode::Plant
        ));
        assert_eq!(inputs.len(), 2);
        assert!(matches!(inputs[0], RoomInput::PointerDown { .. }));
        assert!(matches!(inputs[1], RoomInput::PointerUp { .. }));
    }

    #[test]
    fn a_jittery_click_collapses_to_one_plant_not_a_trail() {
        let mut inputs = Vec::new();
        assert!(record_pointer_down(&mut inputs, (0.30, 0.40), 0.0));
        assert!(record_pointer_move(&mut inputs, (0.31, 0.41), 0.02));
        assert!(record_pointer_move(&mut inputs, (0.32, 0.42), 0.04));
        assert!(record_pointer_up(
            &mut inputs,
            (0.33, 0.43),
            0.06,
            ReleaseMode::Plant
        ));
        assert_eq!(
            inputs.len(),
            2,
            "jitter must not leave move chrome: {inputs:?}"
        );
        assert!(matches!(
            inputs[0],
            RoomInput::PointerDown {
                x,
                y,
                ..
            } if (x - 0.33).abs() < 1e-9 && (y - 0.43).abs() < 1e-9
        ));
        assert!(matches!(inputs[1], RoomInput::PointerUp { .. }));
        assert_eq!(
            release_mode("upside-ruler", "CLICK: ADD ONE"),
            ReleaseMode::Plant
        );
        assert_eq!(
            release_mode("serpentine", "DRAG: TUNE A"),
            ReleaseMode::Dial
        );
        assert_eq!(
            release_mode("double-pendulum", "CLICK: RE-DROP"),
            ReleaseMode::Fling
        );
    }

    #[test]
    fn only_dial_drags_ease_across_the_real_catalog() {
        let mut eased = 0;
        for room in numinous_core::all_rooms() {
            let id = room.meta().id;
            let verb = room.verb().unwrap_or("");
            let eases = eases_hand(id, verb);
            if verb.starts_with("HOLD") || verb.starts_with("CLICK") || verb.is_empty() {
                assert!(!eases, "{id} ({verb}) must present the raw hand");
            }
            if room_keeps_drag_after_release(id) && id != "attention" && id != "strange-loop" {
                assert!(!eases, "{id} reads raw samples and must not ease");
            }
            if eases {
                if id == "attention" || id == "strange-loop" {
                    assert_eq!(release_mode(id, verb), ReleaseMode::Fling, "{id}");
                } else {
                    assert_eq!(release_mode(id, verb), ReleaseMode::Dial, "{id}");
                }
                eased += 1;
            }
        }
        assert!(eased > 100, "the dial rooms are the bulk of the catalog");
    }

    #[test]
    fn fling_rooms_keep_the_full_release_sequence() {
        let mut inputs = Vec::new();
        assert!(record_pointer_down(&mut inputs, (0.1, 0.2), 0.0));
        assert!(record_pointer_move(&mut inputs, (0.4, 0.5), 0.1));
        assert!(record_pointer_up(
            &mut inputs,
            (0.8, 0.7),
            0.3,
            ReleaseMode::Fling
        ));
        assert_eq!(inputs.len(), 3);
        assert!(matches!(inputs[2], RoomInput::PointerUp { .. }));
    }

    #[test]
    fn route_lab_completed_drags_preserve_the_road_edit_and_delivery_order() {
        let room = numinous_core::rooms::route_lab::RouteLab::new();
        let mode = release_mode("route-lab", room.verb().expect("route controls"));
        assert_eq!(mode, ReleaseMode::Fling);
        let mut inputs = Vec::new();
        record_pointer_down(&mut inputs, (0.1, 0.75), 0.0);
        record_pointer_move(&mut inputs, (0.99, 0.75), 0.1);
        let edited = room.status_input(0.1, &inputs).expect("edited road");
        assert!(edited.contains("BD=9"), "{edited}");
        record_pointer_up(&mut inputs, (0.99, 0.75), 0.2, mode);
        assert_eq!(
            room.status_input(0.2, &inputs).as_deref(),
            Some(edited.as_str())
        );

        record_pointer_down(&mut inputs, (0.05, 0.40), 0.3);
        record_pointer_move(&mut inputs, (0.25, 0.40), 0.4);
        let selected = room.status_input(0.4, &inputs).expect("selected order");
        assert!(selected.contains("ORDER=ABDC"), "{selected}");
        assert!(selected.contains("BD=9"), "{selected}");
        record_pointer_up(&mut inputs, (0.25, 0.40), 0.5, mode);
        assert_eq!(
            room.status_input(0.5, &inputs).as_deref(),
            Some(selected.as_str())
        );
        assert_eq!(inputs.len(), 6);
    }

    #[test]
    fn route_lab_bottom_buttons_act_once_on_click_and_never_on_a_held_move() {
        let room = numinous_core::rooms::route_lab::RouteLab::new();
        let mode = release_mode("route-lab", room.verb().expect("route controls"));
        let mut inputs = Vec::new();
        record_pointer_down(&mut inputs, (0.05, 0.40), 0.0);
        let initial = room.status_input(0.0, &inputs);
        record_pointer_move(&mut inputs, (0.75, 0.90), 0.1);
        record_pointer_up(&mut inputs, (0.75, 0.90), 0.2, mode);
        assert_eq!(room.status_input(0.2, &inputs), initial);
        assert!(!room.goal_met(0.2, &inputs));

        record_pointer_down(&mut inputs, (0.75, 0.90), 0.3);
        let improved = room.status_input(0.3, &inputs);
        assert!(room.goal_met(0.3, &inputs));
        record_pointer_move(&mut inputs, (0.25, 0.90), 0.4);
        record_pointer_up(&mut inputs, (0.25, 0.90), 0.5, mode);
        assert_eq!(room.status_input(0.5, &inputs), improved);

        record_pointer_down(&mut inputs, (0.75, 0.90), 0.6);
        record_pointer_up(&mut inputs, (0.75, 0.90), 0.7, mode);
        assert_eq!(room.status_input(0.7, &inputs), improved);

        record_pointer_down(&mut inputs, (0.25, 0.90), 0.8);
        record_pointer_move(&mut inputs, (0.75, 0.90), 0.9);
        record_pointer_up(&mut inputs, (0.75, 0.90), 1.0, mode);
        assert_eq!(room.status_input(1.0, &inputs), initial);
        assert!(!room.goal_met(1.0, &inputs));
    }

    #[test]
    fn gesture_recording_normalizes_bounds_and_rejects_bad_points() {
        let mut inputs = Vec::new();
        assert!(record_pointer_down(&mut inputs, (-0.5, 1.5), 0.0));
        assert_eq!(
            inputs.last(),
            Some(&numinous_core::RoomInput::PointerDown {
                x: 0.0,
                y: 1.0,
                t: 0.0
            })
        );
        assert!(!record_pointer_move(&mut inputs, (f64::NAN, 0.5), 0.1));
        assert!(!record_pointer_up(
            &mut inputs,
            (0.5, f64::INFINITY),
            0.2,
            ReleaseMode::Dial
        ));
        assert_eq!(inputs.len(), 1);
        for i in 0..numinous_core::MAX_ROOM_INPUTS + 9 {
            record_pointer_move(&mut inputs, (0.5, 0.5), i as f64 * 0.001);
        }
        assert_eq!(inputs.len(), numinous_core::MAX_ROOM_INPUTS);
    }

    #[test]
    fn a_cancel_closes_only_an_open_gesture() {
        let mut inputs = Vec::new();
        assert!(!cancel_open_gesture(&mut inputs, 0.1), "nothing to cancel");
        record_pointer_down(&mut inputs, (0.5, 0.5), 0.1);
        assert!(cancel_open_gesture(&mut inputs, 0.8));
        assert_eq!(
            inputs.last(),
            Some(&numinous_core::RoomInput::PointerCancel)
        );
        assert_eq!(
            inputs[inputs.len() - 2],
            numinous_core::RoomInput::PointerMove {
                x: 0.5,
                y: 0.5,
                t: 0.8,
            },
            "cancellation records when the stationary hold actually ended"
        );
        assert!(
            !cancel_open_gesture(&mut inputs, 0.9),
            "a closed gesture is not re-cancelled"
        );
        record_pointer_down(&mut inputs, (0.6, 0.5), 0.2);
        record_pointer_up(&mut inputs, (0.6, 0.5), 0.3, ReleaseMode::Dial);
        assert!(
            !cancel_open_gesture(&mut inputs, 0.4),
            "a released gesture is not cancelled"
        );
    }

    #[test]
    fn reset_room_view_clears_gesture_state_too() {
        let mut t = 0.7;
        let mut room_card = 3;
        let mut pokes = vec![(0.1, 0.2)];
        let mut inputs = vec![numinous_core::RoomInput::PointerCancel];
        reset_room_view(&mut t, &mut room_card, &mut pokes, &mut inputs);
        assert!(pokes.is_empty());
        assert!(inputs.is_empty());
    }

    #[test]
    fn room_card_tick_saturates() {
        let mut room_card = 1;
        tick_room_card(&mut room_card, false);
        assert_eq!(room_card, 0);
        tick_room_card(&mut room_card, false);
        assert_eq!(room_card, 0);
    }

    #[test]
    fn obscured_room_card_keeps_its_full_visible_lifetime() {
        let mut room_card = ROOM_CARD_FRAMES;
        tick_room_card(&mut room_card, true);
        assert_eq!(room_card, ROOM_CARD_FRAMES);
        tick_room_card(&mut room_card, false);
        assert_eq!(room_card, ROOM_CARD_FRAMES - 1);
    }
}

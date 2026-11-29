//! Rule 30: elementary CA chaos from one black cell.
//!
//! Wolfram Rule 30 from a single seed: structured randomness. See `docs/ROOMS.md`.

use super::{latest_hand, phase_unit};
use crate::room::{Room, RoomInput};
use crate::surface::Surface;

fn rule_byte(hand: Option<(f64, f64)>) -> u8 {
    if let Some((x, _)) = hand {
        (x * 255.0).round() as u8
    } else {
        // The named room grows one rule. Comparing other rules belongs to
        // the player's dial or the Cellular Automata gallery. Switching rules
        // on its own both misnamed the picture and strobed between densities.
        30
    }
}

fn seed_column(width: usize, seed: u64) -> usize {
    let width = width.max(1);
    (width / 2 + (seed % width as u64) as usize) % width
}

/// The neighborhood is read left to right as a three-bit number. Its
/// Wolfram output is the bit at that index, with 000 in the low bit.
fn output_bit(rule: u8, neighborhood: u8) -> u8 {
    (rule >> neighborhood) & 1
}

fn step(row: &[u8], rule: u8) -> Vec<u8> {
    let n = row.len();
    let mut next = vec![0u8; n];
    for i in 0..n {
        let l = row[(i + n - 1) % n];
        let c = row[i];
        let r = row[(i + 1) % n];
        let idx = (l << 2) | (c << 1) | r;
        next[i] = output_bit(rule, idx);
    }
    next
}

fn evolve(width: usize, rows: usize, rule: u8, seed_bit: usize) -> Vec<Vec<u8>> {
    let mut row = vec![0u8; width];
    row[seed_bit.min(width.saturating_sub(1))] = 1;
    let mut out = Vec::with_capacity(rows);
    out.push(row.clone());
    for _ in 1..rows {
        row = step(&row, rule);
        out.push(row.clone());
    }
    out
}

/// Show all eight neighborhoods, in Wolfram notation from 111 to 000,
/// with the chosen output directly underneath. Narrow renders still carry
/// the same eight bits in the room readout.
fn draw_rule_table(canvas: &mut dyn Surface, rule: u8) -> std::ops::Range<usize> {
    let (width, height) = canvas.draw_bounds();
    let text_cells = canvas.safe_char_aspect() < 0.75;
    let scale = (width / 240).min(height / 100).clamp(1, 4);
    let (pitch, letter_height) = if text_cells {
        (1, 1)
    } else {
        (6 * scale, 7 * scale)
    };
    // Keep the graphical key inside the picture, between the App's title
    // and footer. Terminal renders have their own unoccluded first row.
    let start = if text_cells { 0 } else { height / 3 };
    if width < 8 * pitch || height < 4 * letter_height {
        return 0..0;
    }
    let compact = width < 8 * 4 * pitch;
    let gap = if text_cells { 0 } else { scale };
    let first_y = start + gap;
    let output_y = first_y + letter_height + gap;
    let mut label = |x: usize, y: usize, text: &str| {
        if text_cells {
            for (offset, ch) in text.chars().enumerate() {
                canvas.plot((x + offset) as i32, y as i32, ch);
            }
        } else {
            crate::draw_text(canvas, text, x as i32, y as i32, scale as i32, '*');
        }
    };
    if compact {
        let left = (width - 8 * pitch) / 2;
        label(left, first_y, "111..000");
        label(left, output_y, &format!("{rule:08b}"));
    } else {
        for column in 0..8 {
            let neighborhood = 7 - column as u8;
            let left = (2 * column + 1) * width / 16 - 3 * pitch / 2;
            label(left, first_y, &format!("{neighborhood:03b}"));
            let output = if output_bit(rule, neighborhood) == 0 {
                "0"
            } else {
                "1"
            };
            label(left + pitch, output_y, output);
        }
    }
    start..output_y + letter_height + gap + 1
}

/// On the dial each live cell has its own bead. The space between cells
/// keeps neighboring generations distinct even when rule 255 fills the ring.
/// The named tour retains its connected blocks.
fn cell_span(index: usize, cells: usize, pixels: usize, beads: bool) -> std::ops::Range<i32> {
    let edge = |i| (i as f64 / cells as f64 * pixels as f64).round() as i32;
    let start = edge(index);
    let end = edge(index + 1);
    if !beads {
        return start..end.max(start + 1);
    }
    // A cell narrower than a pixel has no separate mark at this resolution.
    let span = end - start;
    let diameter = if span == 0 { 0 } else { (span / 2).max(1) };
    let inset = (span - diameter) / 2;
    start + inset..start + inset + diameter
}

fn draw(canvas: &mut dyn Surface, grid: &[Vec<u8>], selected: Option<u8>) {
    let (width, height) = canvas.draw_bounds();
    if width == 0 || height == 0 || grid.is_empty() {
        return;
    }
    let key = selected.map_or(0..0, |rule| draw_rule_table(canvas, rule));
    let rows_height = height - key.len();
    let beads = selected.is_some();
    // At icon sizes, even a one-pixel bead may fill its cell. Use the
    // secondary ink there so a change of the uniform background stays quiet.
    let ink = if !beads {
        '#'
    } else if canvas.safe_char_aspect() >= 0.75
        && width < 2 * grid[0].len()
        && rows_height < 2 * grid.len()
    {
        '+'
    } else {
        'o'
    };
    for (ry, row) in grid.iter().enumerate() {
        let ys = cell_span(ry, grid.len(), rows_height, beads);
        for (cx, &bit) in row.iter().enumerate() {
            if bit == 1 {
                let xs = cell_span(cx, row.len(), width, beads);
                for yy in ys.clone() {
                    let y = if yy < key.start as i32 {
                        yy
                    } else {
                        yy + key.len() as i32
                    };
                    for xx in xs.clone() {
                        canvas.plot(xx, y, ink);
                    }
                }
            }
        }
    }
}

/// Rule 30 / elementary CA room.
#[derive(Debug, Default)]
pub struct Rules30 {
    seed: u64,
}

impl Rules30 {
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

impl Room for Rules30 {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        let rule = rule_byte(None);
        let cols = 72usize;
        let rows = 36 + (phase_unit(t) * 20.0) as usize;
        let grid = evolve(cols, rows, rule, seed_column(cols, self.seed));
        draw(canvas, &grid, None);
    }

    /// The start of Rule 30's growing space-time history.
    fn postcard_t(&self) -> f64 {
        0.0
    }

    fn motif(&self) -> Option<crate::motifs::Motif> {
        Some(crate::motifs::Motif {
            key: "rule30",
            root: 82.41,
            tempo: 144,
            line: &[0, 7, 0, 12, 0, 5, 0, 14],
            encodes: "one seed bit becoming aperiodic weather",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: CHOOSE A RULE")
    }

    fn status(&self, _t: f64) -> Option<String> {
        let rule = rule_byte(None);
        Some(format!("rule={rule}  CA  DRAG:RULE"))
    }

    fn render_poked(&self, canvas: &mut dyn Surface, _t: f64, pokes: &[(f64, f64)]) {
        let hand = latest_hand(pokes);
        let rule = rule_byte(hand);
        let cols = 72;
        let seed_bit = hand.map_or_else(
            || seed_column(cols, self.seed),
            |(x, _)| (x * (cols - 1) as f64) as usize,
        );
        let grid = evolve(cols, 40, rule, seed_bit);
        draw(canvas, &grid, hand.map(|_| rule));
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let pokes = crate::pokes_from_inputs(inputs);
        let Some(hand) = latest_hand(&pokes) else {
            return self.status(t);
        };
        let rule = rule_byte(Some(hand));
        let name = if rule == 30 {
            "classic"
        } else if rule == 90 {
            "sierp"
        } else if rule == 110 {
            "univ"
        } else {
            "ECA"
        };
        // Elementary CA rule number in 0..255; class hint for famous ones.
        Some(format!("rule={rule}  {name}  111..000={rule:08b}"))
    }

    fn reveal(&self) -> &'static str {
        "Each cell reads its left neighbor, itself and its right neighbor. \
         The rule gives one output for each triple, from 111 down to 000. \
         Rule 30 writes 00011110. That small table grows an intricate pattern \
         from one lit cell."
    }
}

#[cfg(test)]
mod tests {
    use super::{Rules30, evolve, rule_byte};
    use crate::canvas::Canvas;
    use crate::room::{Room, RoomInput};

    #[test]
    fn the_postcard_is_rule_30() {
        let room = Rules30::new();
        let t = room.postcard_t();
        assert_eq!(rule_byte(None), 30);
        assert!(room.status(t).unwrap().starts_with("rule=30 "));
        // The center column from one cell, OEIS A051023, computed separately
        // from this file. Rule 54, which the postcard used to show, repeats
        // 1, 1, 0, 0 instead.
        const CENTER: [u8; 36] = [
            1, 1, 0, 1, 1, 1, 0, 0, 1, 1, 0, 0, 0, 1, 0, 1, 1, 0, 0, 1, 0, 0, 1, 1, 1, 0, 1, 0, 1,
            1, 1, 0, 0, 1, 1, 1,
        ];
        let grid = evolve(72, CENTER.len(), rule_byte(None), 36);
        let column: Vec<u8> = grid.iter().map(|row| row[36]).collect();
        assert_eq!(column, CENTER);
    }

    #[test]
    fn ambient_growth_keeps_rule_30_and_variation_moves_only_the_seed() {
        for seed in [0, 1, 17, u64::MAX] {
            for t in [0.0, 0.25, 0.5, 0.75, 1.0, f64::NAN] {
                assert!(
                    Rules30::new_with(seed)
                        .status(t)
                        .unwrap()
                        .starts_with("rule=30 ")
                );
            }
        }
        let mut original = Canvas::new(72, 40);
        let mut moved = Canvas::new(72, 40);
        Rules30::new().render(&mut original, 0.0);
        Rules30::new_with(17).render(&mut moved, 0.0);
        assert_ne!(original.to_text(), moved.to_text());
        assert_eq!(super::seed_column(72, 0), 36);
        assert_eq!(super::seed_column(72, u64::MAX), 51);
        assert_eq!(rule_byte(Some((90.0 / 255.0, 0.5))), 90);
    }

    #[test]
    fn status_invites() {
        let s = Rules30::new().status(0.0).unwrap();
        assert!(s.contains("DRAG") || s.contains("rule="));
        assert!(s.chars().count() <= 56);
    }

    #[test]
    fn rule_changes() {
        let r = Rules30::new();
        let o = r.status(0.0).unwrap();
        let a = r
            .status_input(
                0.0,
                &[RoomInput::PointerDown {
                    x: 0.9,
                    y: 0.5,
                    t: 0.0,
                }],
            )
            .unwrap();
        assert_ne!(o, a);
    }

    #[test]
    fn every_dial_position_displays_its_exact_table_and_space_time_history() {
        let room = Rules30::new();
        for rule in 0..=u8::MAX {
            let x = f64::from(rule) / 255.0;
            let hand = [RoomInput::PointerDown { x, y: 0.5, t: 0.0 }];
            let bits = format!("{rule:08b}");
            // This cyclic word contains every possible triple once, including
            // two across the seam. Its asymmetric order detects reflections.
            let indices = [4, 0, 1, 2, 5, 3, 7, 6];
            let expected = indices.map(|i| bits.as_bytes()[7 - i] - b'0');
            assert_eq!(super::step(&[0, 0, 0, 1, 0, 1, 1, 1], rule), expected);
            let status = room.status_input(0.0, &hand).unwrap();
            assert!(status.starts_with(&format!("rule={rule} ")));
            assert!(status.ends_with(&bits));
            // One character per cell leaves the three table rows and every
            // generation separately readable, including the initial seed.
            let mut canvas = Canvas::new(72, 43);
            room.render_input(&mut canvas, 0.0, &hand);
            for (col, output) in bits.chars().enumerate() {
                let label = format!("{:03b}", 7 - col);
                let left = (2 * col + 1) * 72 / 16 - 1;
                for (offset, digit) in label.chars().enumerate() {
                    assert_eq!(canvas.cell(left + offset, 0), Some(digit));
                }
                assert_eq!(canvas.cell(left + 1, 1), Some(output));
            }
            for (y, row) in evolve(72, 40, rule, (x * 71.0) as usize).iter().enumerate() {
                for (x, &bit) in row.iter().enumerate() {
                    assert_eq!(
                        canvas.cell(x, y + 3),
                        Some(if bit == 1 { 'o' } else { ' ' })
                    );
                }
            }
        }
    }

    #[test]
    fn a_narrow_terminal_keeps_the_output_word_above_the_trace() {
        let mut canvas = Canvas::new(16, 12);
        Rules30::new().render_poked(&mut canvas, 0.0, &[(110.0 / 255.0, 0.5)]);
        let text = canvas.to_text();
        let mut lines = text.lines();
        assert_eq!(lines.next().unwrap().trim(), "111..000");
        assert_eq!(lines.next().unwrap().trim(), "01101110");
        assert!(lines.any(|line| line.contains('o')));
    }

    #[test]
    fn the_latest_valid_dial_position_agrees_across_static_and_gesture_routes() {
        let room = Rules30::new_with(17);
        let x = 110.0 / 255.0;
        let down = RoomInput::PointerDown {
            x: 0.0,
            y: 0.5,
            t: 0.0,
        };
        let moved = RoomInput::PointerMove { x, y: 0.5, t: 0.2 };
        let up = RoomInput::PointerUp { x, y: 0.5, t: 0.8 };
        let mut single = Canvas::new(80, 45);
        room.render_poked(&mut single, 0.2, &[(x, 0.5)]);
        let long = vec![moved; crate::MAX_ROOM_INPUTS];
        for inputs in [
            &[down, moved][..],
            &[moved][..],
            &[down, moved, moved, up][..],
            &long,
        ] {
            let mut canvas = Canvas::new(80, 45);
            room.render_input(&mut canvas, 0.9, inputs);
            assert_eq!(canvas.to_text(), single.to_text());
            assert!(
                room.status_input(0.9, inputs)
                    .unwrap()
                    .starts_with("rule=110 ")
            );
        }
        let mut past_the_tail = vec![(x, 0.5)];
        past_the_tail.extend(vec![(f64::NAN, 0.5); crate::MAX_ROOM_POKES]);
        let mut stale = Canvas::new(80, 45);
        let mut empty = Canvas::new(80, 45);
        room.render_poked(&mut stale, 0.2, &past_the_tail);
        room.render_poked(&mut empty, 0.2, &[]);
        assert_eq!(stale.to_text(), empty.to_text());
    }

    #[test]
    fn rule30_grows() {
        let g = evolve(21, 5, 30, 10);
        assert_eq!(g[0][10], 1);
        assert!(g[4].contains(&1));
    }

    #[test]
    fn render_ink() {
        let mut c = Canvas::new(48, 28);
        Rules30::new().render(&mut c, 0.4);
        assert!(c.ink_count() > 20);
    }

    #[test]
    fn motif_ok() {
        assert!(Rules30::new().motif().unwrap().line.len() >= 6);
    }
}

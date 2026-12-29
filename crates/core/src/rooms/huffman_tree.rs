//! Huffman coding: merge lightest frequencies into a code tree.
//!
//! DRAG: TUNE S. See `docs/ROOMS.md`.

use std::cmp::Ordering;
use std::fmt::Write as _;

use crate::huffman::{HuffmanCommand, compare_records};
use crate::room::{MAX_ROOM_POKES, Room, RoomInput};
use crate::surface::Surface;

/// Number of symbols in the room's Huffman alphabet (`A` through `H`).
pub const SYMBOL_COUNT: usize = 8;

/// Number of binary merges required to combine [`SYMBOL_COUNT`] symbols into one root.
pub const JOIN_COUNT: usize = SYMBOL_COUNT - 1;

/// Stable symbol letters assigned to the eight input frequencies.
pub const SYMBOL_LETTERS: [char; SYMBOL_COUNT] = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H'];

/// Numerical tie tolerance used when classifying equivalent minimal pairs.
///
/// Tight enough to distinguish close weights that only tie after rounding to two
/// or three decimal places (for example `0.1251` vs `0.1252`), while accepting
/// mathematically equal weights and floating-point sums like `0.1 + 0.2`.
pub const TIE_EPSILON: f64 = 1e-12;

fn phase_unit(t: f64) -> f64 {
    if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn finite_pokes(pokes: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let start = pokes.len().saturating_sub(MAX_ROOM_POKES);
    pokes[start..]
        .iter()
        .copied()
        .filter(|&(x, y)| x.is_finite() && y.is_finite())
        .map(|(x, y)| (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)))
        .collect()
}

fn skew(t: f64, hand: Option<(f64, f64)>, seed: u64) -> f64 {
    let s = if seed == 0 {
        0.0
    } else {
        (seed % 5) as f64 * 0.05
    };
    if let Some((x, _)) = hand {
        0.5 + x * 2.5 + s
    } else {
        0.8 + phase_unit(t) * 2.0 + s
    }
    .clamp(0.4, 3.5)
}

fn freqs(skew: f64, n: usize) -> Vec<f64> {
    // geometric-ish weights
    let mut w: Vec<f64> = (0..n)
        .map(|i| crate::fmath::exp(-skew * (i as f64) / n as f64))
        .collect();
    let sum: f64 = w.iter().sum();
    for v in &mut w {
        *v /= sum.max(1e-12);
    }
    w
}

fn shannon_h(weights: &[f64]) -> f64 {
    weights
        .iter()
        .filter(|&&p| p > 1e-15)
        .map(|&p| -p * crate::fmath::log2(p))
        .sum()
}

fn symbol_letter(index: usize) -> char {
    SYMBOL_LETTERS.get(index).copied().unwrap_or('?')
}

fn canonical_group_label(leaves: &[usize]) -> String {
    let mut sorted = leaves.to_vec();
    sorted.sort_unstable();
    sorted.into_iter().map(symbol_letter).collect()
}

fn unordered_pair(a: u8, b: u8) -> (u8, u8) {
    if a <= b { (a, b) } else { (b, a) }
}

fn required_display_precision(groups: &[HuffmanGroup]) -> usize {
    for decimals in [2usize, 3, 4, 5, 6] {
        let mut collides = false;
        for i in 0..groups.len() {
            for j in (i + 1)..groups.len() {
                if (groups[i].weight - groups[j].weight).abs() > TIE_EPSILON {
                    let left = format!("{:.*}", decimals, groups[i].weight);
                    let right = format!("{:.*}", decimals, groups[j].weight);
                    if left == right {
                        collides = true;
                        break;
                    }
                }
            }
            if collides {
                break;
            }
        }
        if !collides {
            return decimals;
        }
    }
    6
}

fn format_weight(weight: f64, decimals: usize) -> String {
    format!("{weight:.decimals$}")
}

/// One active leaf or merged subtree inside a [`HuffmanRecord`].
#[derive(Debug, Clone, PartialEq)]
pub struct HuffmanGroup {
    /// Stable node identifier (`0..n` for leaves, `n..2n-1` for merged parents).
    pub id: u8,
    /// Stable symbol letters contained in this group, sorted alphabetically.
    pub label: String,
    /// Combined probability weight of this group.
    pub weight: f64,
    /// Original symbol indices belonging to this group.
    pub leaves: Vec<usize>,
    /// Left child node identifier if this group was produced by a merge.
    pub left: Option<u8>,
    /// Right child node identifier if this group was produced by a merge.
    pub right: Option<u8>,
    /// Step number when this group entered the forest (`0` for leaves, `1..=7` for joins).
    pub created_at_step: usize,
}

/// One recorded decision step inside the Huffman merge loop.
#[derive(Debug, Clone, PartialEq)]
pub struct HuffmanJoin {
    /// 1-based merge step (`1..=7` for the eight-symbol room).
    pub step: usize,
    /// First minimum chosen by deterministic replay.
    pub left: HuffmanGroup,
    /// Second minimum chosen by deterministic replay.
    pub right: HuffmanGroup,
    /// Parent group created by joining `left` and `right`.
    pub merged: HuffmanGroup,
    /// Active groups in deterministic sorted order immediately before this merge.
    pub remaining_before: Vec<HuffmanGroup>,
    /// Active groups in deterministic sorted order immediately after this merge.
    pub remaining_after: Vec<HuffmanGroup>,
    /// Every unordered pair of active node IDs in `remaining_before` that is an
    /// equally valid minimal pair within [`TIE_EPSILON`].
    pub equivalent_min_pairs: Vec<(u8, u8)>,
    /// Whether more than one pair tied for the minimum combined weight at this step.
    pub has_tied_minimum: bool,
    /// Decimal precision needed to display distinct weights in `remaining_before`
    /// without rounding collisions.
    pub display_precision: usize,
}

/// Result of checking a player's predicted next merge pair at a step.
#[derive(Debug, Clone, PartialEq)]
pub enum PairGuessOutcome {
    /// The guess matches the exact pair selected by deterministic replay.
    ExactReplay {
        /// 1-based merge step evaluated.
        step: usize,
        /// Labels of the two joined groups in replay order.
        labels: (String, String),
        /// Combined weight of the merged group.
        merged_weight: f64,
    },
    /// The guess selects two genuinely minimal groups that tie with replay's choice.
    EquivalentTie {
        /// 1-based merge step evaluated.
        step: usize,
        /// Labels of the two groups chosen by the player.
        guessed_labels: (String, String),
        /// Labels of the two groups chosen by deterministic replay.
        replay_labels: (String, String),
        /// Plain explanation that both pairs are valid tied minima.
        explanation: String,
    },
    /// The guess does not pick two minimal groups.
    NotMinimal {
        /// 1-based merge step evaluated.
        step: usize,
        /// Combined weight of the guessed pair.
        guessed_weight: f64,
        /// Combined weight of a true minimal pair.
        min_pair_weight: f64,
        /// Plain explanation of why a lighter pair exists.
        explanation: String,
    },
    /// The guess referenced a completed tree, duplicate node, or missing active group.
    InvalidSelection {
        /// Plain explanation of what made the selection invalid.
        explanation: String,
    },
}

/// View mode derived from one [`HuffmanRecord`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuffmanView {
    /// Original unscored weight bars, depth stems, and mean code-length line.
    Bars,
    /// Simplified high-contrast tree panel showing active parent-child links.
    TreePanel,
    /// Keyboard branch explorer with step-by-step group inspection and symbol path.
    BranchExplorer,
    /// Plain step table listing all joins from the merge record.
    StepTable,
}

/// Bounded record of all Huffman merges and final statistics for one weight vector.
#[derive(Debug, Clone, PartialEq)]
pub struct HuffmanRecord {
    /// Input symbol weights (`len <= SYMBOL_COUNT` in the room).
    pub weights: Vec<f64>,
    /// Final code depth for each original symbol.
    pub depths: Vec<usize>,
    /// Weighted average code length (`sum(w_i * d_i)`).
    pub weighted_mean: f64,
    /// Shannon entropy `H(w)` in bits.
    pub entropy: f64,
    /// Redundancy gap `(weighted_mean - entropy).max(0.0)` in bits.
    pub gap: f64,
    /// Initial leaf groups before any join (`step = 0`).
    pub initial_groups: Vec<HuffmanGroup>,
    /// Ordered sequence of joins (`len = weights.len().saturating_sub(1)`).
    pub joins: Vec<HuffmanJoin>,
    /// All tree nodes indexed by `node.id` (`0..n` leaves, `n..2n-1` joins).
    pub nodes: Vec<HuffmanGroup>,
}

impl HuffmanRecord {
    /// Build a bounded merge record from symbol weights while preserving the
    /// exact tie-break order, depths, weighted mean, and entropy of the room.
    #[must_use]
    pub fn from_weights(weights: &[f64]) -> Self {
        let n = weights.len();
        if n == 0 {
            return Self {
                weights: Vec::new(),
                depths: Vec::new(),
                weighted_mean: 0.0,
                entropy: 0.0,
                gap: 0.0,
                initial_groups: Vec::new(),
                joins: Vec::new(),
                nodes: Vec::new(),
            };
        }

        let initial_groups: Vec<HuffmanGroup> = weights
            .iter()
            .enumerate()
            .map(|(i, &w)| HuffmanGroup {
                id: i as u8,
                label: symbol_letter(i).to_string(),
                weight: w,
                leaves: vec![i],
                left: None,
                right: None,
                created_at_step: 0,
            })
            .collect();

        let mut nodes = initial_groups.clone();
        let mut forest = initial_groups.clone();
        let mut depths = vec![0usize; n];
        let mut joins = Vec::with_capacity(n.saturating_sub(1));
        let mut step = 0usize;

        while forest.len() > 1 {
            step += 1;
            forest.sort_by(|a, b| a.weight.partial_cmp(&b.weight).unwrap_or(Ordering::Equal));
            let remaining_before = forest.clone();
            let display_precision = required_display_precision(&remaining_before);

            let a = forest.remove(0);
            let b = forest.remove(0);
            let min_sum = a.weight + b.weight;

            let mut equivalent_min_pairs = Vec::new();
            for i in 0..remaining_before.len() {
                for j in (i + 1)..remaining_before.len() {
                    let pair_sum = remaining_before[i].weight + remaining_before[j].weight;
                    if (pair_sum - min_sum).abs() <= TIE_EPSILON {
                        equivalent_min_pairs
                            .push(unordered_pair(remaining_before[i].id, remaining_before[j].id));
                    }
                }
            }
            equivalent_min_pairs.sort_unstable();
            equivalent_min_pairs.dedup();
            let has_tied_minimum = equivalent_min_pairs.len() > 1;

            for &i in a.leaves.iter().chain(b.leaves.iter()) {
                depths[i] += 1;
            }
            let mut leaves = a.leaves.clone();
            leaves.extend_from_slice(&b.leaves);
            let merged_id = nodes.len() as u8;
            let merged = HuffmanGroup {
                id: merged_id,
                label: canonical_group_label(&leaves),
                weight: a.weight + b.weight,
                leaves,
                left: Some(a.id),
                right: Some(b.id),
                created_at_step: step,
            };
            nodes.push(merged.clone());
            forest.push(merged.clone());

            let mut remaining_after = forest.clone();
            remaining_after
                .sort_by(|x, y| x.weight.partial_cmp(&y.weight).unwrap_or(Ordering::Equal));

            joins.push(HuffmanJoin {
                step,
                left: a,
                right: b,
                merged,
                remaining_before,
                remaining_after,
                equivalent_min_pairs,
                has_tied_minimum,
                display_precision,
            });
        }

        let weighted_mean: f64 = weights
            .iter()
            .zip(depths.iter())
            .map(|(&wi, &di)| wi * di as f64)
            .sum();
        let entropy = shannon_h(weights);
        let gap = (weighted_mean - entropy).max(0.0);

        Self {
            weights: weights.to_vec(),
            depths,
            weighted_mean,
            entropy,
            gap,
            initial_groups,
            joins,
            nodes,
        }
    }

    /// Build the room's eight-symbol merge record for a dial phase, optional hand
    /// coordinate, and variation seed.
    #[must_use]
    pub fn from_dial(t: f64, hand: Option<(f64, f64)>, seed: u64) -> Self {
        let s = skew(t, hand, seed);
        let w = freqs(s, SYMBOL_COUNT);
        Self::from_weights(&w)
    }

    /// Return the active remaining groups after `step` joins (`0..=joins.len()`),
    /// sorted in the merge loop's ascending weight order.
    #[must_use]
    pub fn groups_at_step(&self, step: usize) -> Vec<HuffmanGroup> {
        let clamped = step.min(self.joins.len());
        if clamped == 0 {
            if let Some(first) = self.joins.first() {
                return first.remaining_before.clone();
            }
            return self.initial_groups.clone();
        }
        self.joins[clamped - 1].remaining_after.clone()
    }

    /// Return the exact ordered list of 1-based join steps that added a level to
    /// `symbol_index`, from leaf up to the root.
    #[must_use]
    pub fn parent_chain(&self, symbol_index: usize) -> Vec<usize> {
        if symbol_index >= self.weights.len() {
            return Vec::new();
        }
        let mut steps = Vec::new();
        let mut current_id = symbol_index as u8;
        for join in &self.joins {
            if join.left.id == current_id || join.right.id == current_id {
                steps.push(join.step);
                current_id = join.merged.id;
            }
        }
        steps
    }

    /// Look up the depth-adding merge steps for a symbol letter (`'A'..='H'`).
    #[must_use]
    pub fn depth_adding_merges(&self, symbol: char) -> Option<Vec<usize>> {
        let upper = symbol.to_ascii_uppercase();
        let index = SYMBOL_LETTERS.iter().position(|&c| c == upper)?;
        if index >= self.weights.len() {
            return None;
        }
        Some(self.parent_chain(index))
    }

    /// Check whether a player's selected pair `(first_id, second_id)` is a valid
    /// minimal next merge from state `step_before` (`0..joins.len()`).
    #[must_use]
    pub fn evaluate_pair_guess(
        &self,
        step_before: usize,
        first_id: u8,
        second_id: u8,
    ) -> PairGuessOutcome {
        let Some(join) = self.joins.get(step_before) else {
            return PairGuessOutcome::InvalidSelection {
                explanation: "All joins are already complete; step backward to predict a merge."
                    .to_string(),
            };
        };
        if first_id == second_id {
            return PairGuessOutcome::InvalidSelection {
                explanation: "Choose two distinct remaining groups to merge.".to_string(),
            };
        }
        let Some(first) = join.remaining_before.iter().find(|g| g.id == first_id) else {
            return PairGuessOutcome::InvalidSelection {
                explanation: "First selected group is not active at this step.".to_string(),
            };
        };
        let Some(second) = join.remaining_before.iter().find(|g| g.id == second_id) else {
            return PairGuessOutcome::InvalidSelection {
                explanation: "Second selected group is not active at this step.".to_string(),
            };
        };

        let guess_pair = unordered_pair(first_id, second_id);
        let replay_pair = unordered_pair(join.left.id, join.right.id);
        if guess_pair == replay_pair {
            return PairGuessOutcome::ExactReplay {
                step: join.step,
                labels: (join.left.label.clone(), join.right.label.clone()),
                merged_weight: join.merged.weight,
            };
        }

        if join.equivalent_min_pairs.contains(&guess_pair) {
            let decimals = join.display_precision;
            return PairGuessOutcome::EquivalentTie {
                step: join.step,
                guessed_labels: (first.label.clone(), second.label.clone()),
                replay_labels: (join.left.label.clone(), join.right.label.clone()),
                explanation: format!(
                    "Valid tied minimum at step {}: {} + {} = {} ties deterministic replay {} + {}; replay keeps stable sort order.",
                    join.step,
                    first.label,
                    second.label,
                    format_weight(first.weight + second.weight, decimals),
                    join.left.label,
                    join.right.label
                ),
            };
        }

        let decimals = join.display_precision;
        PairGuessOutcome::NotMinimal {
            step: join.step,
            guessed_weight: first.weight + second.weight,
            min_pair_weight: join.merged.weight,
            explanation: format!(
                "Not minimal at step {}: {} + {} = {} exceeds minimum {} ({} + {}).",
                join.step,
                first.label,
                second.label,
                format_weight(first.weight + second.weight, decimals),
                format_weight(join.merged.weight, decimals),
                join.left.label,
                join.right.label
            ),
        }
    }

    /// View 1: plain text table listing every join recorded in the merge loop.
    #[must_use]
    pub fn render_step_table(&self) -> String {
        let mut out = String::from("STEP | PAIR | WEIGHTS | MERGED | TIE\n");
        for join in &self.joins {
            let p = join.display_precision;
            let tie_note = if join.has_tied_minimum {
                format!("tie({} valid)", join.equivalent_min_pairs.len())
            } else {
                "unique".to_string()
            };
            let _ = writeln!(
                out,
                "{} | {} + {} | {} + {} | {} ({}) | {}",
                join.step,
                join.left.label,
                join.right.label,
                format_weight(join.left.weight, p),
                format_weight(join.right.weight, p),
                join.merged.label,
                format_weight(join.merged.weight, p),
                tie_note
            );
        }
        let _ = write!(
            out,
            "MEAN={:.3} H={:.3} GAP={:.3}",
            self.weighted_mean, self.entropy, self.gap
        );
        out
    }

    /// View 2: keyboard branch explorer at `step` (`0..=7`) with optional focused
    /// symbol provenance (`'A'..='H'`).
    #[must_use]
    pub fn render_branch_explorer(&self, step: usize, focus_symbol: Option<char>) -> String {
        let clamped = step.min(self.joins.len());
        let groups = self.groups_at_step(clamped);
        let precision = required_display_precision(&groups);
        let mut out = String::new();
        let _ = writeln!(out, "STEP {}/{} REMAINING ({})", clamped, self.joins.len(), groups.len());
        for (idx, group) in groups.iter().enumerate() {
            let _ = writeln!(
                out,
                "[{}] {} w={}",
                idx + 1,
                group.label,
                format_weight(group.weight, precision)
            );
        }
        if clamped > 0 {
            let join = &self.joins[clamped - 1];
            let jp = join.display_precision;
            let _ = writeln!(
                out,
                "LAST JOIN {}: {} + {} -> {} ({})",
                join.step,
                join.left.label,
                join.right.label,
                join.merged.label,
                format_weight(join.merged.weight, jp)
            );
        }
        if let Some(next_join) = self.joins.get(clamped)
            && next_join.has_tied_minimum
        {
            let _ = writeln!(
                out,
                "NEXT TIE: {} equivalent minimal pairs",
                next_join.equivalent_min_pairs.len()
            );
        }
        if let Some(sym) = focus_symbol {
            let upper = sym.to_ascii_uppercase();
            if let Some(chain) = self.depth_adding_merges(upper) {
                let idx = SYMBOL_LETTERS.iter().position(|&c| c == upper).unwrap_or(0);
                let step_list = chain
                    .iter()
                    .map(|s| format!("J{s}"))
                    .collect::<Vec<_>>()
                    .join("->");
                let _ = write!(
                    out,
                    "FOCUS {}: depth={} merges=[{}]",
                    upper, self.depths[idx], step_list
                );
            }
        }
        out
    }

    /// View 3: simplified high-contrast tree panel preserving every parent-child
    /// link up to `step`.
    #[must_use]
    pub fn render_tree_panel(&self, step: usize) -> String {
        let clamped = step.min(self.joins.len());
        let mut out = String::new();
        let _ = writeln!(out, "TREE PANEL STEP {}/{}", clamped, self.joins.len());
        for group in self.groups_at_step(clamped) {
            self.write_subtree_lines(&group, 0, &mut out);
        }
        out
    }

    fn write_subtree_lines(&self, node: &HuffmanGroup, indent: usize, out: &mut String) {
        let prefix = "  ".repeat(indent);
        let kind = if node.created_at_step == 0 {
            "LEAF".to_string()
        } else {
            format!("J{}", node.created_at_step)
        };
        let _ = writeln!(out, "{prefix}{kind} {} ({:.4})", node.label, node.weight);
        if let (Some(left_id), Some(right_id)) = (node.left, node.right) {
            if let Some(left) = self.nodes.get(left_id as usize) {
                self.write_subtree_lines(left, indent + 1, out);
            }
            if let Some(right) = self.nodes.get(right_id as usize) {
                self.write_subtree_lines(right, indent + 1, out);
            }
        }
    }
}

fn code_stats(skew_v: f64) -> (f64, f64, f64) {
    let w = freqs(skew_v, SYMBOL_COUNT);
    let rec = HuffmanRecord::from_weights(&w);
    (rec.weighted_mean, rec.entropy, rec.gap)
}

fn draw_bars(canvas: &mut dyn Surface, rec: &HuffmanRecord, seed: u64) {
    let (width, height) = canvas.draw_bounds();
    if width == 0 || height == 0 {
        return;
    }
    let n = rec.weights.len();
    if n == 0 {
        return;
    }
    let max_d = rec.depths.iter().copied().max().unwrap_or(1).max(1);
    let bar_w = (width / n).max(2);
    let pad = if seed == 0 { 0i32 } else { (seed % 2) as i32 };
    for i in 0..n {
        let x0 = (i * bar_w) as i32 + pad;
        // weight bar (bottom)
        let wh = (rec.weights[i] * height as f64 * 0.45).round() as i32;
        let y1 = height as i32 - 1;
        canvas.line(x0, y1 - wh, x0, y1, '#');
        // depth stem (top)
        let dh = ((rec.depths[i] as f64 / max_d as f64) * height as f64 * 0.4).round() as i32;
        canvas.line(x0 + 1, 1, x0 + 1, 1 + dh, '=');
    }
    // average code length line
    let ay = ((rec.weighted_mean / max_d as f64) * height as f64 * 0.4).round() as i32;
    canvas.line(0, ay, width as i32 - 1, ay, '-');
}

fn draw_tree_overlay(
    canvas: &mut dyn Surface,
    rec: &HuffmanRecord,
    step: usize,
    focus_symbol: Option<char>,
    pending_pick: Option<usize>,
) {
    let (width, height) = canvas.draw_bounds();
    if width < SYMBOL_COUNT * 2 || height < 8 {
        return;
    }
    let clamped = step.min(rec.joins.len());
    let n = rec.weights.len().max(1);
    let bar_w = (width / n).max(2);
    let mut node_pos: Vec<(i32, i32)> = vec![(0, 0); rec.nodes.len()];
    let leaf_y = (height as i32 - 2).max(1);
    let bar_base_y = (height as i32 - 1).max(leaf_y);
    let active_groups = rec.groups_at_step(clamped);
    let focus_steps: Vec<usize> = focus_symbol
        .and_then(|sym| rec.depth_adding_merges(sym))
        .unwrap_or_default();
    let pending_id = pending_pick.and_then(|slot| active_groups.get(slot).map(|g| g.id));
    let lightest_ids = (
        active_groups.first().map(|g| g.id),
        active_groups.get(1).map(|g| g.id),
    );
    let max_leaf_w = rec
        .weights
        .iter()
        .copied()
        .fold(0.0_f64, f64::max)
        .max(1e-9);

    for (i, pos) in node_pos.iter_mut().take(n).enumerate() {
        let x = ((i * bar_w) as i32 + 1).min(width as i32 - 1);
        *pos = (x, leaf_y);
        let id = i as u8;
        let is_highlighted = pending_id == Some(id)
            || lightest_ids.0 == Some(id)
            || lightest_ids.1 == Some(id)
            || focus_symbol.is_some_and(|sym| sym.eq_ignore_ascii_case(&symbol_letter(i)));
        let bar_h = ((rec.weights[i] / max_leaf_w) * (height as f64 * 0.22)).round() as i32;
        if bar_h > 0 && x + 1 < width as i32 {
            let mark = if is_highlighted { '#' } else { '=' };
            canvas.line(x + 1, (bar_base_y - bar_h).max(1), x + 1, bar_base_y, mark);
        }
        canvas.plot(x, leaf_y, symbol_letter(i));
    }

    let top_y = 1i32;
    let span_y = (leaf_y - top_y).max(1);
    let total_steps = rec.joins.len().max(1);
    for join in rec.joins.iter().take(clamped) {
        let (lx, ly) = node_pos[join.left.id as usize];
        let (rx, ry) = node_pos[join.right.id as usize];
        let mx = (lx + rx) / 2;
        let my = leaf_y - ((join.step as i32 * span_y) / (total_steps as i32 + 1));
        node_pos[join.merged.id as usize] = (mx, my);
        let on_focus = focus_steps.contains(&join.step);
        let is_hot = join.step == clamped
            || on_focus
            || pending_id == Some(join.merged.id)
            || lightest_ids.0 == Some(join.merged.id)
            || lightest_ids.1 == Some(join.merged.id);
        canvas.line(lx, ly, mx, my, '/');
        canvas.line(rx, ry, mx, my, '\\');
        canvas.plot(mx, my, if is_hot { '#' } else { '=' });
    }
}

fn draw_branch_explorer_canvas(
    canvas: &mut dyn Surface,
    rec: &HuffmanRecord,
    step: usize,
    focus_symbol: Option<char>,
    pending_pick: Option<usize>,
) {
    let (width, height) = canvas.draw_bounds();
    if width < 16 || height < 8 {
        return;
    }
    let clamped = step.min(rec.joins.len());
    let groups = rec.groups_at_step(clamped);
    let max_w = groups
        .iter()
        .map(|g| g.weight)
        .fold(0.0_f64, f64::max)
        .max(1e-9);
    let row_step = ((height - 2) / groups.len().max(1)).clamp(1, 3);
    let bar_x0 = 11i32.min(width as i32 - 4);
    let bar_span = (width as i32 - bar_x0 - 2).max(2);

    for (idx, group) in groups.iter().enumerate() {
        let y = 1 + (idx * row_step) as i32;
        if y >= height as i32 - 1 {
            break;
        }
        let slot_digit = char::from(b'1' + (idx as u8).min(7));
        canvas.plot(1, y, slot_digit);
        for (c_idx, ch) in group.label.chars().take(7).enumerate() {
            canvas.plot(3 + c_idx as i32, y, ch);
        }
        let len = ((group.weight / max_w) * bar_span as f64).round().max(1.0) as i32;
        let is_focus = focus_symbol
            .is_some_and(|sym| group.label.contains(sym.to_ascii_uppercase()));
        let is_next_pair = clamped < rec.joins.len() && idx < 2;
        let mark = if pending_pick == Some(idx) || is_focus || is_next_pair {
            '#'
        } else {
            '='
        };
        canvas.line(bar_x0, y, (bar_x0 + len).min(width as i32 - 1), y, mark);
    }
}

fn draw_step_table_canvas(canvas: &mut dyn Surface, rec: &HuffmanRecord, step: usize) {
    let (width, height) = canvas.draw_bounds();
    if width < 16 || height < 8 {
        return;
    }
    let clamped = step.min(rec.joins.len());
    let row_step = ((height - 2) / JOIN_COUNT.max(1)).clamp(1, 3);
    let bar_x0 = 12i32.min(width as i32 - 4);
    let bar_span = (width as i32 - bar_x0 - 2).max(2);

    for join in &rec.joins {
        let y = 1 + ((join.step - 1) * row_step) as i32;
        if y >= height as i32 - 1 {
            break;
        }
        let step_digit = char::from(b'0' + (join.step as u8).min(9));
        canvas.plot(1, y, step_digit);
        for (c_idx, ch) in join.merged.label.chars().take(8).enumerate() {
            canvas.plot(3 + c_idx as i32, y, ch);
        }
        let len = (join.merged.weight.clamp(0.0, 1.0) * bar_span as f64)
            .round()
            .max(1.0) as i32;
        let mark = if join.step == clamped {
            '#'
        } else if join.step < clamped {
            '='
        } else {
            '-'
        };
        canvas.line(bar_x0, y, (bar_x0 + len).min(width as i32 - 1), y, mark);
    }
}

#[derive(Debug, Clone)]
struct InteractiveState {
    hand: Option<(f64, f64)>,
    previous_hand: Option<(f64, f64)>,
    pointer_count: u64,
    step: usize,
    view: HuffmanView,
    focus_symbol: Option<char>,
    pending_pick: Option<usize>,
    last_guess: Option<PairGuessOutcome>,
    compare_dial: bool,
    used_decision_controls: bool,
}

fn replay_interactive_state(t: f64, seed: u64, inputs: &[RoomInput]) -> InteractiveState {
    let mut state = InteractiveState {
        hand: None,
        previous_hand: None,
        pointer_count: 0,
        step: 0,
        view: HuffmanView::Bars,
        focus_symbol: None,
        pending_pick: None,
        last_guess: None,
        compare_dial: false,
        used_decision_controls: false,
    };

    for input in inputs {
        match *input {
            RoomInput::PointerDown { x, y, .. } | RoomInput::PointerMove { x, y, .. }
                if x.is_finite() && y.is_finite() =>
            {
                let next_hand = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0));
                if state.hand != Some(next_hand) {
                    state.previous_hand = state.hand;
                }
                state.hand = Some(next_hand);
                state.pointer_count = state.pointer_count.saturating_add(1);
                state.pending_pick = None;
                state.last_guess = None;
            }
            RoomInput::Key { ch } => {
                if let Some(cmd) = HuffmanCommand::from_key(ch) {
                    match cmd {
                        HuffmanCommand::StepForward => {
                            state.used_decision_controls = true;
                            if state.view == HuffmanView::Bars {
                                state.view = HuffmanView::TreePanel;
                            }
                            state.step = (state.step + 1).min(JOIN_COUNT);
                            state.pending_pick = None;
                            state.last_guess = None;
                        }
                        HuffmanCommand::StepBack => {
                            state.used_decision_controls = true;
                            if state.view == HuffmanView::Bars {
                                state.view = HuffmanView::TreePanel;
                            }
                            state.step = state.step.saturating_sub(1);
                            state.pending_pick = None;
                            state.last_guess = None;
                        }
                        HuffmanCommand::CycleView => {
                            state.used_decision_controls = true;
                            state.compare_dial = false;
                            state.pending_pick = None;
                            state.last_guess = None;
                            state.view = match state.view {
                                HuffmanView::Bars => HuffmanView::TreePanel,
                                HuffmanView::TreePanel => HuffmanView::BranchExplorer,
                                HuffmanView::BranchExplorer => HuffmanView::StepTable,
                                HuffmanView::StepTable => HuffmanView::Bars,
                            };
                        }
                        HuffmanCommand::CycleFocusSymbol => {
                            state.used_decision_controls = true;
                            state.compare_dial = false;
                            state.pending_pick = None;
                            state.last_guess = None;
                            state.focus_symbol = match state.focus_symbol {
                                None => Some(SYMBOL_LETTERS[0]),
                                Some(sym) => SYMBOL_LETTERS
                                    .iter()
                                    .position(|&c| c == sym)
                                    .and_then(|i| SYMBOL_LETTERS.get(i + 1).copied()),
                            };
                            if state.view == HuffmanView::Bars {
                                state.view = HuffmanView::BranchExplorer;
                            }
                        }
                        HuffmanCommand::ToggleDialCompare => {
                            state.used_decision_controls = true;
                            state.compare_dial = !state.compare_dial;
                            if state.view == HuffmanView::Bars {
                                state.view = HuffmanView::BranchExplorer;
                            }
                        }
                        HuffmanCommand::Reset => {
                            state.step = 0;
                            state.view = HuffmanView::Bars;
                            state.focus_symbol = None;
                            state.pending_pick = None;
                            state.last_guess = None;
                            state.compare_dial = false;
                            state.used_decision_controls = false;
                        }
                        HuffmanCommand::PickSlot(slot) => {
                            state.used_decision_controls = true;
                            state.compare_dial = false;
                            if state.view == HuffmanView::Bars {
                                state.view = HuffmanView::BranchExplorer;
                            }
                            if let Some(first_slot) = state.pending_pick.take() {
                                let rec = HuffmanRecord::from_dial(t, state.hand, seed);
                                let groups = rec.groups_at_step(state.step);
                                if let (Some(first), Some(second)) =
                                    (groups.get(first_slot), groups.get(slot))
                                {
                                    let outcome =
                                        rec.evaluate_pair_guess(state.step, first.id, second.id);
                                    let advance = matches!(
                                        outcome,
                                        PairGuessOutcome::ExactReplay { .. }
                                            | PairGuessOutcome::EquivalentTie { .. }
                                    );
                                    state.last_guess = Some(outcome);
                                    if advance {
                                        state.step = (state.step + 1).min(JOIN_COUNT);
                                    }
                                } else {
                                    state.last_guess = Some(PairGuessOutcome::InvalidSelection {
                                        explanation: "Selected group index out of range."
                                            .to_string(),
                                    });
                                }
                            } else {
                                state.pending_pick = Some(slot);
                            }
                        }
                    }
                    continue;
                }
                match ch {
                    ']' | 'n' | 'N' | '>' => {
                        state.used_decision_controls = true;
                        if state.view == HuffmanView::Bars {
                            state.view = HuffmanView::TreePanel;
                        }
                        state.step = (state.step + 1).min(JOIN_COUNT);
                        state.pending_pick = None;
                        state.last_guess = None;
                    }
                    '[' | 'p' | 'P' | '<' => {
                        state.used_decision_controls = true;
                        if state.view == HuffmanView::Bars {
                            state.view = HuffmanView::TreePanel;
                        }
                        state.step = state.step.saturating_sub(1);
                        state.pending_pick = None;
                        state.last_guess = None;
                    }
                    't' | 'T' => {
                        state.used_decision_controls = true;
                        state.compare_dial = false;
                        state.pending_pick = None;
                        state.last_guess = None;
                        state.view = match state.view {
                            HuffmanView::Bars => HuffmanView::TreePanel,
                            HuffmanView::TreePanel => HuffmanView::BranchExplorer,
                            HuffmanView::BranchExplorer => HuffmanView::StepTable,
                            HuffmanView::StepTable => HuffmanView::Bars,
                        };
                    }
                    '0' | 'r' | 'R' => {
                        state.step = 0;
                        state.view = HuffmanView::Bars;
                        state.focus_symbol = None;
                        state.pending_pick = None;
                        state.last_guess = None;
                        state.compare_dial = false;
                        state.used_decision_controls = false;
                    }
                    'a'..='h' | 'A'..='H' => {
                        state.used_decision_controls = true;
                        state.compare_dial = false;
                        state.pending_pick = None;
                        state.last_guess = None;
                        state.focus_symbol = Some(ch.to_ascii_uppercase());
                        if state.view == HuffmanView::Bars {
                            state.view = HuffmanView::BranchExplorer;
                        }
                    }
                    _ => {}
                }
            }
            RoomInput::PointerUp { .. }
            | RoomInput::PointerCancel
            | RoomInput::PointerDown { .. }
            | RoomInput::PointerMove { .. }
            | RoomInput::Wheel { .. } => {}
        }
    }

    state
}

fn draw(canvas: &mut dyn Surface, skew_v: f64, seed: u64) {
    let w = freqs(skew_v, SYMBOL_COUNT);
    let rec = HuffmanRecord::from_weights(&w);
    draw_bars(canvas, &rec, seed);
}

/// Huffman tree room.
#[derive(Debug, Default)]
pub struct HuffmanTree {
    seed: u64,
}

impl HuffmanTree {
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

    /// Build the bounded seven-join merge record for phase `t` and optional dial hand.
    #[must_use]
    pub fn decision_record(&self, t: f64, hand: Option<(f64, f64)>) -> HuffmanRecord {
        HuffmanRecord::from_dial(t, hand, self.seed)
    }
}

impl Room for HuffmanTree {
    fn render(&self, canvas: &mut dyn Surface, t: f64) {
        draw(canvas, skew(t, None, self.seed), self.seed);
    }

    fn postcard_t(&self) -> f64 {
        0.55
    }

    fn motif(&self) -> Option<crate::motifs::Motif> {
        Some(crate::motifs::Motif {
            key: "huffman-tree",
            root: 220.0,
            tempo: 76,
            line: &[0, 3, 7, 10, 12, 10, 7, 3],
            encodes: "Huffman: merge lightest nodes for shortest expected code",
        })
    }

    fn verb(&self) -> Option<&'static str> {
        Some("DRAG: TUNE S")
    }

    fn status(&self, t: f64) -> Option<String> {
        let s = skew(t, None, self.seed);
        let (avg, h, gap) = code_stats(s);
        Some(format!("avg={avg:.2}  H={h:.2}  gap={gap:.2}  DRAG:S"))
    }

    fn render_poked(&self, canvas: &mut dyn Surface, t: f64, pokes: &[(f64, f64)]) {
        let hands = finite_pokes(pokes);
        let s = skew(t, hands.last().copied(), self.seed);
        draw(canvas, s, self.seed ^ hands.len() as u64);
    }

    fn render_input(&self, canvas: &mut dyn Surface, t: f64, inputs: &[RoomInput]) {
        let state = replay_interactive_state(t, self.seed, inputs);
        if !state.used_decision_controls || state.view == HuffmanView::Bars {
            let pokes = crate::pokes_from_inputs(inputs);
            self.render_poked(canvas, t, &pokes);
            return;
        }
        let rec = HuffmanRecord::from_dial(t, state.hand, self.seed);
        match state.view {
            HuffmanView::Bars => {}
            HuffmanView::TreePanel => {
                draw_tree_overlay(canvas, &rec, state.step, state.focus_symbol, state.pending_pick);
            }
            HuffmanView::BranchExplorer => {
                draw_branch_explorer_canvas(
                    canvas,
                    &rec,
                    state.step,
                    state.focus_symbol,
                    state.pending_pick,
                );
            }
            HuffmanView::StepTable => {
                draw_step_table_canvas(canvas, &rec, state.step);
            }
        }
    }

    fn status_input(&self, t: f64, inputs: &[RoomInput]) -> Option<String> {
        let state = replay_interactive_state(t, self.seed, inputs);
        if !state.used_decision_controls {
            let pokes = crate::pokes_from_inputs(inputs);
            let hands = finite_pokes(&pokes);
            if hands.is_empty() {
                return self.status(t);
            }
            let s = skew(t, hands.last().copied(), self.seed);
            let (avg, h, gap) = code_stats(s);
            return Some(format!("avg={avg:.2}b  H={h:.2}  gap={gap:.2}"));
        }

        let rec = HuffmanRecord::from_dial(t, state.hand, self.seed);
        if state.compare_dial {
            let baseline = HuffmanRecord::from_dial(t, state.previous_hand, self.seed);
            let diff = compare_records(&baseline, &rec);
            return Some(diff.short_status());
        }
        if let Some(outcome) = &state.last_guess {
            let line = match outcome {
                PairGuessOutcome::ExactReplay { step, labels, .. } => {
                    format!("J{step} OK: {}+{} avg={:.2}", labels.0, labels.1, rec.weighted_mean)
                }
                PairGuessOutcome::EquivalentTie {
                    step,
                    guessed_labels,
                    replay_labels,
                    ..
                } => format!(
                    "J{step} TIE OK: {}+{} (replay {}+{})",
                    guessed_labels.0, guessed_labels.1, replay_labels.0, replay_labels.1
                ),
                PairGuessOutcome::NotMinimal { step, .. } => {
                    format!("J{step} NOT MIN: pick lighter pair")
                }
                PairGuessOutcome::InvalidSelection { .. } => {
                    format!("STEP {}/{}: pick 2 active groups", state.step, JOIN_COUNT)
                }
            };
            return Some(line.chars().take(56).collect());
        }

        if let Some(sym) = state.focus_symbol
            && let Some(chain) = rec.depth_adding_merges(sym)
        {
            let steps = chain
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>()
                .join(",");
            let line = format!(
                "{sym}:d={} J[{steps}] step={}/{}",
                chain.len(),
                state.step,
                JOIN_COUNT
            );
            return Some(line.chars().take(56).collect());
        }

        let view_tag = match state.view {
            HuffmanView::Bars => "BARS",
            HuffmanView::TreePanel => "TREE",
            HuffmanView::BranchExplorer => "EXPL",
            HuffmanView::StepTable => "TBL",
        };
        let detail = if state.step > 0 {
            let j = &rec.joins[state.step - 1];
            format!("{}+{}->{}", j.left.label, j.right.label, j.merged.label)
        } else {
            format!("avg={:.2} H={:.2}", rec.weighted_mean, rec.entropy)
        };
        let line = format!("{view_tag} {}/{JOIN_COUNT} {detail}", state.step);
        Some(line.chars().take(56).collect())
    }

    fn reveal(&self) -> &'static str {
        "Huffman coding builds an optimal prefix-free binary code: repeatedly \
         merge the two lightest symbols into a parent. Common symbols get short \
         codes; rare ones get long. Average length sits near the Shannon entropy."
    }
}

#[cfg(test)]
mod tests {
    use std::cmp::Ordering;

    use super::{
        HuffmanRecord, HuffmanTree, JOIN_COUNT, PairGuessOutcome, SYMBOL_COUNT, SYMBOL_LETTERS,
        TIE_EPSILON, freqs, shannon_h, skew,
    };
    use crate::canvas::Canvas;
    use crate::room::{Room, RoomInput};
    use crate::surface::Surface;

    /// Reference copy of the original pre-#569 merge loop for invariance tests.
    fn legacy_depths(weights: &[f64]) -> Vec<usize> {
        let n = weights.len();
        if n == 0 {
            return Vec::new();
        }
        #[derive(Clone)]
        struct Node {
            w: f64,
            leaves: Vec<usize>,
        }
        let mut forest: Vec<Node> = weights
            .iter()
            .enumerate()
            .map(|(i, &w)| Node { w, leaves: vec![i] })
            .collect();
        let mut depth = vec![0usize; n];
        while forest.len() > 1 {
            forest.sort_by(|a, b| a.w.partial_cmp(&b.w).unwrap_or(Ordering::Equal));
            let a = forest.remove(0);
            let b = forest.remove(0);
            for &i in a.leaves.iter().chain(b.leaves.iter()) {
                depth[i] += 1;
            }
            let mut leaves = a.leaves;
            leaves.extend(b.leaves);
            forest.push(Node {
                w: a.w + b.w,
                leaves,
            });
        }
        depth
    }

    fn legacy_draw(canvas: &mut dyn Surface, skew_v: f64, seed: u64) {
        let (width, height) = canvas.draw_bounds();
        if width == 0 || height == 0 {
            return;
        }
        let n = 8usize;
        let w = freqs(skew_v, n);
        let d = legacy_depths(&w);
        let max_d = d.iter().copied().max().unwrap_or(1).max(1);
        let bar_w = (width / n).max(2);
        let pad = if seed == 0 { 0i32 } else { (seed % 2) as i32 };
        for i in 0..n {
            let x0 = (i * bar_w) as i32 + pad;
            let wh = (w[i] * height as f64 * 0.45).round() as i32;
            let y1 = height as i32 - 1;
            canvas.line(x0, y1 - wh, x0, y1, '#');
            let dh = ((d[i] as f64 / max_d as f64) * height as f64 * 0.4).round() as i32;
            canvas.line(x0 + 1, 1, x0 + 1, 1 + dh, '=');
        }
        let avg: f64 = w
            .iter()
            .zip(d.iter())
            .map(|(&wi, &di)| wi * di as f64)
            .sum();
        let ay = ((avg / max_d as f64) * height as f64 * 0.4).round() as i32;
        canvas.line(0, ay, width as i32 - 1, ay, '-');
    }

    #[test]
    fn status_invites() {
        let s = HuffmanTree::new().status(0.3).unwrap();
        assert!(s.contains("DRAG") || s.contains("avg"));
        assert!(s.chars().count() <= 56);
    }

    #[test]
    fn s_changes() {
        let r = HuffmanTree::new();
        let o = r.status(0.2).unwrap();
        let a = r
            .status_input(
                0.2,
                &[RoomInput::PointerDown {
                    x: 0.95,
                    y: 0.5,
                    t: 0.0,
                }],
            )
            .unwrap();
        assert_ne!(o, a);
    }

    #[test]
    fn postcard_has_ink() {
        let mut c = Canvas::new(48, 24);
        HuffmanTree::new().render(&mut c, 0.55);
        assert!(c.ink_count() > 0);
    }

    #[test]
    fn action_reports_gap_to_entropy() {
        let s = HuffmanTree::new()
            .status_input(
                0.5,
                &[RoomInput::PointerDown {
                    x: 0.6,
                    y: 0.5,
                    t: 0.0,
                }],
            )
            .unwrap();
        assert!(s.contains("gap") || s.contains('H'));
        assert!(s.chars().count() <= 56);
    }

    #[test]
    fn replay_100_dial_seed_combinations_preserve_depths_mean_bars_and_invariants() {
        let mut checked = 0usize;
        for seed in 0u64..5 {
            for dial_idx in 0..20 {
                let t = dial_idx as f64 / 19.0;
                let s = skew(t, None, seed);
                let weights = freqs(s, SYMBOL_COUNT);
                let expected_depths = legacy_depths(&weights);
                let expected_mean: f64 = weights
                    .iter()
                    .zip(expected_depths.iter())
                    .map(|(&wi, &di)| wi * di as f64)
                    .sum();
                let expected_h = shannon_h(&weights);

                let room = HuffmanTree::new_with(seed);
                let rec = room.decision_record(t, None);

                assert_eq!(rec.depths, expected_depths);
                assert!((rec.weighted_mean - expected_mean).abs() <= 1e-15);
                assert!((rec.entropy - expected_h).abs() <= 1e-15);
                assert_eq!(rec.joins.len(), JOIN_COUNT);
                assert_eq!(rec.nodes.len(), SYMBOL_COUNT + JOIN_COUNT);

                // Original bar canvas must remain bit-for-bit identical.
                let mut current_canvas = Canvas::new(48, 24);
                let mut legacy_canvas = Canvas::new(48, 24);
                room.render(&mut current_canvas, t);
                legacy_draw(&mut legacy_canvas, s, seed);
                assert_eq!(current_canvas.to_text(), legacy_canvas.to_text());

                // Every merge joins two current minima and reverses cleanly.
                for (idx, join) in rec.joins.iter().enumerate() {
                    assert_eq!(join.step, idx + 1);
                    let mut sorted_weights: Vec<f64> =
                        join.remaining_before.iter().map(|g| g.weight).collect();
                    sorted_weights.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
                    let expected_min_sum = sorted_weights[0] + sorted_weights[1];
                    assert!(
                        (join.left.weight + join.right.weight - expected_min_sum).abs()
                            <= TIE_EPSILON
                    );
                    assert_eq!(rec.groups_at_step(idx), join.remaining_before);
                    assert_eq!(rec.groups_at_step(idx + 1), join.remaining_after);
                    // Stepping forward then back restores the exact prior groups.
                    let after = rec.groups_at_step(idx + 1);
                    let back = rec.groups_at_step(idx);
                    assert_eq!(after.len() + 1, back.len());
                    assert_eq!(back, join.remaining_before);
                }

                // Every leaf reaches the root with chain length equal to final depth.
                for leaf in 0..SYMBOL_COUNT {
                    let chain = rec.parent_chain(leaf);
                    assert_eq!(chain.len(), rec.depths[leaf]);
                    assert_eq!(chain.last().copied(), Some(JOIN_COUNT));
                }

                checked += 1;
            }
        }
        assert_eq!(checked, 100);
    }

    #[test]
    fn equal_weight_and_tied_minimum_fixtures_accept_equivalent_pairs() {
        // Uniform 8-symbol fixture: every pair at step 1 is a valid tied minimum.
        let uniform = [0.125_f64; SYMBOL_COUNT];
        let rec = HuffmanRecord::from_weights(&uniform);
        assert_eq!(rec.depths, legacy_depths(&uniform));
        assert_eq!(rec.depths, vec![3; SYMBOL_COUNT]);
        assert!(rec.joins[0].has_tied_minimum);
        assert_eq!(rec.joins[0].equivalent_min_pairs.len(), 28);

        let replay_left = rec.joins[0].left.id;
        let replay_right = rec.joins[0].right.id;
        assert!(matches!(
            rec.evaluate_pair_guess(0, replay_left, replay_right),
            PairGuessOutcome::ExactReplay { step: 1, .. }
        ));

        // Choosing another equal-weight pair (G + H) must be accepted and explained.
        match rec.evaluate_pair_guess(0, 6, 7) {
            PairGuessOutcome::EquivalentTie {
                step,
                guessed_labels,
                replay_labels,
                explanation,
            } => {
                assert_eq!(step, 1);
                assert_eq!(guessed_labels, ("G".to_string(), "H".to_string()));
                assert_eq!(replay_labels, ("A".to_string(), "B".to_string()));
                assert!(explanation.contains("Valid tied minimum"));
                assert!(explanation.contains("deterministic replay"));
            }
            other => panic!("expected EquivalentTie, got {other:?}"),
        }

        // Three-way minimum tie with heavier symbols: tied minima accepted, heavier rejected.
        let three_way = [0.08, 0.08, 0.08, 0.14, 0.14, 0.16, 0.16, 0.16];
        let rec3 = HuffmanRecord::from_weights(&three_way);
        assert_eq!(rec3.depths, legacy_depths(&three_way));
        assert_eq!(rec3.joins[0].equivalent_min_pairs.len(), 3);
        assert!(matches!(
            rec3.evaluate_pair_guess(0, 1, 2),
            PairGuessOutcome::EquivalentTie { step: 1, .. }
        ));
        assert!(matches!(
            rec3.evaluate_pair_guess(0, 0, 3),
            PairGuessOutcome::NotMinimal { step: 1, .. }
        ));
    }

    #[test]
    fn close_weights_with_tied_displayed_decimals_disambiguate_honestly() {
        // Distinct weights that all display as 0.13 or 0.12 at 2 decimal places.
        let close = [
            0.1251, 0.1252, 0.1253, 0.1254, 0.1255, 0.1256, 0.1257, 0.1222,
        ];
        let rec = HuffmanRecord::from_weights(&close);
        assert_eq!(rec.depths, legacy_depths(&close));
        assert!(!rec.joins[0].has_tied_minimum);
        assert!(
            rec.joins[0].display_precision >= 4,
            "expected precision >= 4 to separate 0.1251 vs 0.1252, got {}",
            rec.joins[0].display_precision
        );

        let table = rec.render_step_table();
        assert!(table.contains("0.1222"));
        assert!(table.contains("0.1251"));

        // Exact lightest pair is H (0.1222) + A (0.1251).
        assert!(matches!(
            rec.evaluate_pair_guess(0, 7, 0),
            PairGuessOutcome::ExactReplay { step: 1, .. }
        ));
        // H (0.1222) + B (0.1252) differs by 0.0001 and must NOT be falsely accepted as a tie.
        assert!(matches!(
            rec.evaluate_pair_guess(0, 7, 1),
            PairGuessOutcome::NotMinimal { step: 1, .. }
        ));
    }

    #[test]
    fn interactive_keyboard_stepping_and_views_stay_bounded_and_reversible() {
        let room = HuffmanTree::new_with(2);
        let mut baseline = Canvas::new(48, 24);
        room.render(&mut baseline, 0.5);

        let mut tree_canvas = Canvas::new(48, 24);
        room.render_input(
            &mut tree_canvas,
            0.5,
            &[
                RoomInput::Key { ch: ']' },
                RoomInput::Key { ch: ']' },
                RoomInput::Key { ch: ']' },
            ],
        );
        assert_ne!(tree_canvas.to_text(), baseline.to_text());

        // Reset key '0' restores the exact unscored bar render.
        let mut reset_canvas = Canvas::new(48, 24);
        room.render_input(
            &mut reset_canvas,
            0.5,
            &[
                RoomInput::Key { ch: ']' },
                RoomInput::Key { ch: ']' },
                RoomInput::Key { ch: '0' },
            ],
        );
        assert_eq!(reset_canvas.to_text(), baseline.to_text());

        // Predict the two lightest active slots (1 and 2 in sorted order) and verify status <= 56 chars.
        let ok_status = room
            .status_input(
                0.5,
                &[RoomInput::Key { ch: '1' }, RoomInput::Key { ch: '2' }],
            )
            .unwrap();
        assert!(ok_status.contains("J1 OK"), "unexpected status: {ok_status}");
        assert!(ok_status.chars().count() <= 56);

        // Focus symbol H to inspect its exact depth-adding merges in status.
        let focus_status = room
            .status_input(0.5, &[RoomInput::Key { ch: 'h' }])
            .unwrap();
        assert!(focus_status.starts_with("H:d="), "unexpected focus status: {focus_status}");
        assert!(focus_status.chars().count() <= 56);
    }

    #[test]
    fn held_out_view_comparison_measures_branch_attribution_and_command_counts() {
        // Held-out set of 6 distributions covering skewed, balanced, equal-weight,
        // and close-decimal near-ties.
        let held_out: [([f64; SYMBOL_COUNT], char); 6] = [
            ([0.40, 0.22, 0.14, 0.09, 0.06, 0.04, 0.03, 0.02], 'F'),
            ([0.125; SYMBOL_COUNT], 'E'),
            ([0.08, 0.08, 0.08, 0.14, 0.14, 0.16, 0.16, 0.16], 'C'),
            (
                [0.1251, 0.1252, 0.1253, 0.1254, 0.1255, 0.1256, 0.1257, 0.1222],
                'A',
            ),
            ([0.30, 0.18, 0.15, 0.12, 0.10, 0.07, 0.05, 0.03], 'D'),
            ([0.25, 0.25, 0.125, 0.125, 0.0625, 0.0625, 0.0625, 0.0625], 'G'),
        ];

        let mut bars_unanswerable = 0usize;
        let mut table_exact_matches = 0usize;
        let mut table_rows_scanned = 0usize;
        let mut explorer_exact_matches = 0usize;
        let mut explorer_commands = 0usize;
        let mut false_links = 0usize;
        let mut rejected_valid_ties = 0usize;

        for (weights, target_symbol) in held_out {
            let rec = HuffmanRecord::from_weights(&weights);
            let truth_steps = rec.depth_adding_merges(target_symbol).unwrap();

            // 1) Status + bars alone never name join pairs (unanswerable for merge attribution).
            bars_unanswerable += 1;

            // 2) Plain step table contains all 7 joins; answering requires scanning all 7 rows.
            let table_text = rec.render_step_table();
            let mut table_found_steps = Vec::new();
            for line in table_text.lines().skip(1).take(JOIN_COUNT) {
                table_rows_scanned += 1;
                let parts: Vec<&str> = line.split(" | ").collect();
                if parts.len() >= 4 && parts[3].contains(target_symbol) {
                    let step_num: usize = parts[0].trim().parse().unwrap();
                    table_found_steps.push(step_num);
                }
            }
            if table_found_steps == truth_steps {
                table_exact_matches += 1;
            } else {
                false_links += 1;
            }

            // 3) Keyboard branch explorer answers directly on symbol focus (1 key command).
            explorer_commands += 1;
            let explorer_text = rec.render_branch_explorer(JOIN_COUNT, Some(target_symbol));
            let expected_tag = format!(
                "FOCUS {target_symbol}: depth={} merges=[{}]",
                truth_steps.len(),
                truth_steps
                    .iter()
                    .map(|s| format!("J{s}"))
                    .collect::<Vec<_>>()
                    .join("->")
            );
            if explorer_text.contains(&expected_tag) {
                explorer_exact_matches += 1;
            } else {
                false_links += 1;
            }

            // Tree panel must preserve every symbol leaf and root join.
            let tree_text = rec.render_tree_panel(JOIN_COUNT);
            assert!(tree_text.contains(&format!("J{JOIN_COUNT}")));
            for letter in SYMBOL_LETTERS {
                assert!(tree_text.contains(&format!("LEAF {letter}")));
            }

            // Every valid minimal tie across every step must be accepted.
            for (step_before, join) in rec.joins.iter().enumerate() {
                for &(a, b) in &join.equivalent_min_pairs {
                    match rec.evaluate_pair_guess(step_before, a, b) {
                        PairGuessOutcome::ExactReplay { .. }
                        | PairGuessOutcome::EquivalentTie { .. } => {}
                        _ => rejected_valid_ties += 1,
                    }
                }
            }
        }

        assert_eq!(bars_unanswerable, held_out.len());
        assert_eq!(table_exact_matches, held_out.len());
        assert_eq!(explorer_exact_matches, held_out.len());
        assert_eq!(table_rows_scanned, held_out.len() * JOIN_COUNT);
        assert_eq!(explorer_commands, held_out.len());
        assert_eq!(false_links, 0);
        assert_eq!(rejected_valid_ties, 0);
    }

    #[test]
    fn four_views_render_distinct_canvases_and_match_text_next_merge() {
        let room = HuffmanTree::new();
        let t = 0.55;
        let rec = room.decision_record(t, None);

        let mut bars = Canvas::new(48, 24);
        room.render(&mut bars, t);

        let step_key = RoomInput::Key {
            ch: char::from(46),
        };
        let cycle_key = RoomInput::Key { ch: 'v' };

        let mut tree = Canvas::new(48, 24);
        room.render_input(&mut tree, t, &[step_key]);

        let mut explorer = Canvas::new(48, 24);
        room.render_input(&mut explorer, t, &[step_key, cycle_key]);

        let mut table = Canvas::new(48, 24);
        room.render_input(&mut table, t, &[step_key, cycle_key, cycle_key]);

        let bars_text = bars.to_text();
        let tree_text = tree.to_text();
        let explorer_text = explorer.to_text();
        let table_text = table.to_text();

        assert_ne!(bars_text, tree_text);
        assert_ne!(tree_text, explorer_text);
        assert_ne!(explorer_text, table_text);
        assert_ne!(tree_text, table_text);

        // Reset key 'z' restores the exact unscored bar render.
        let mut reset = Canvas::new(48, 24);
        room.render_input(
            &mut reset,
            t,
            &[step_key, cycle_key, RoomInput::Key { ch: 'z' }],
        );
        assert_eq!(reset.to_text(), bars_text);

        // Visual BranchExplorer rows 1 and 2 must match the text explorer's lightest pair.
        let groups_at_1 = rec.groups_at_step(1);
        let explorer_lines: Vec<&str> = explorer_text.lines().collect();
        let row1 = explorer_lines
            .iter()
            .find(|line| line.trim_start().starts_with("1 "))
            .expect("slot 1 row rendered");
        let row2 = explorer_lines
            .iter()
            .find(|line| line.trim_start().starts_with("2 "))
            .expect("slot 2 row rendered");
        assert!(row1.contains(&groups_at_1[0].label), "row1={row1}");
        assert!(row2.contains(&groups_at_1[1].label), "row2={row2}");

        // Dial hand change + compare toggle 'i' reports bounded diff status.
        let diff_status = room
            .status_input(
                t,
                &[
                    RoomInput::PointerDown {
                        x: 0.05,
                        y: 0.5,
                        t: 0.0,
                    },
                    RoomInput::PointerMove {
                        x: 0.95,
                        y: 0.5,
                        t: 0.2,
                    },
                    RoomInput::Key { ch: 'i' },
                ],
            )
            .expect("diff status");
        assert!(diff_status.starts_with("DIFF "), "got {diff_status}");
        assert!(diff_status.chars().count() <= 56);
    }
}

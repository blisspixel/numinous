//! Bounded Huffman seven-decision commands, dial-change explanations, local
//! tactile diagrams with a separate key, and picture/text parity checks (#569).
//!
//! Kept outside `crates/core/src/rooms/` so `HuffmanCommand` key literals do
//! not collide with `raster::room_palettes` mark-role scanning, and so App,
//! CLI, and study harnesses can consume the exact same deterministic types.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::rooms::huffman_tree::{
    HuffmanGroup, HuffmanRecord, JOIN_COUNT, PairGuessOutcome, SYMBOL_COUNT, SYMBOL_LETTERS,
    TIE_EPSILON,
};

/// Minimum center-to-center spacing in millimeters between tactile nodes.
pub const MIN_TACTILE_NODE_SPACING_MM: f64 = 10.0;

/// Minimum outer margin in millimeters around a local tactile diagram sheet.
pub const MIN_TACTILE_MARGIN_MM: f64 = 12.0;

/// Minimum Euclidean length in millimeters for every parent-child tactile link.
pub const MIN_TACTILE_LINK_LENGTH_MM: f64 = 10.0;

/// Standard landscape tactile sheet width in millimeters (swell-paper friendly).
pub const DEFAULT_TACTILE_WIDTH_MM: f64 = 250.0;

/// Standard landscape tactile sheet height in millimeters (swell-paper friendly).
pub const DEFAULT_TACTILE_HEIGHT_MM: f64 = 180.0;

/// Explicit provenance label separating machine link checks from human studies.
pub const TACTILE_MACHINE_PROVENANCE: &str =
    "machine-link-check-only (does not certify human tactile or screen-reader accessibility)";

/// Non-colliding keyboard commands owned by the `huffman-tree` room during
/// ordinary App play.
///
/// Mirrors [`crate::BifurcationCommand`] by avoiding all global App shortcuts
/// (`q`, `m`, `n`, `p`, `e`, `r`, `k`, `j`, `l`, `w`, `s`, `a`, `d`, `u`, `f`,
/// `h`, `x`, `y`, `b`, `o`, `[`, `]`, `-`, `=`, `0`, `9`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HuffmanCommand {
    /// Step backward one join (`step -> step - 1`, key `,`).
    StepBack,
    /// Step forward one join (`step -> step + 1`, key `.`).
    StepForward,
    /// Cycle the four views (`Bars -> TreePanel -> BranchExplorer -> StepTable`, key `v`).
    CycleView,
    /// Cycle the focused symbol (`None -> A -> ... -> H -> None`, key `c`).
    CycleFocusSymbol,
    /// Toggle dial-turn comparison explaining which merge first diverged (key `i`).
    ToggleDialCompare,
    /// Reset back to the unscored original bar view (key `z`).
    Reset,
    /// Select 0-based active remaining group slot `0..8` for pair prediction (keys `1`..`8`).
    PickSlot(usize),
}

impl HuffmanCommand {
    /// Decode one ASCII keyboard key into a non-colliding App Huffman command.
    #[must_use]
    pub const fn from_key(ch: char) -> Option<Self> {
        match ch.to_ascii_lowercase() {
            ',' => Some(Self::StepBack),
            '.' => Some(Self::StepForward),
            'v' => Some(Self::CycleView),
            'c' => Some(Self::CycleFocusSymbol),
            'i' => Some(Self::ToggleDialCompare),
            'z' => Some(Self::Reset),
            '1'..='8' => Some(Self::PickSlot((ch as u8 - b'1') as usize)),
            _ => None,
        }
    }

    /// True if `ch` is one of the non-colliding `huffman-tree` room keys.
    #[must_use]
    pub const fn accepts_key(ch: char) -> bool {
        Self::from_key(ch).is_some()
    }
}

/// Explanation of how turning the dial (or moving the hand) changed the seven
/// Huffman merge decisions and resulting symbol code lengths.
#[derive(Debug, Clone, PartialEq)]
pub struct HuffmanDialDiff {
    /// First 1-based merge step whose unordered pair of merged symbol groups changed.
    pub first_diverging_step: Option<usize>,
    /// Unordered canonical pair labels merged at `first_diverging_step` before the turn.
    pub before_pair: Option<(String, String)>,
    /// Unordered canonical pair labels merged at `first_diverging_step` after the turn.
    pub after_pair: Option<(String, String)>,
    /// Symbols whose final code length changed: `(symbol, old_depth, new_depth)`.
    pub changed_depths: Vec<(char, usize, usize)>,
    /// Change in weighted average code length (`after - before`).
    pub mean_delta: f64,
    /// Change in Shannon entropy (`after - before`).
    pub entropy_delta: f64,
    /// Change in redundancy gap (`after - before`).
    pub gap_delta: f64,
}

fn canonical_pair(left: &HuffmanGroup, right: &HuffmanGroup) -> (String, String) {
    if left.label <= right.label {
        (left.label.clone(), right.label.clone())
    } else {
        (right.label.clone(), left.label.clone())
    }
}

/// Compare two [`HuffmanRecord`]s to explain which first merge step diverged
/// and which symbol code lengths changed after a dial turn or hand move.
#[must_use]
pub fn compare_records(before: &HuffmanRecord, after: &HuffmanRecord) -> HuffmanDialDiff {
    let mut first_diverging_step = None;
    let mut before_pair = None;
    let mut after_pair = None;

    let steps = before.joins.len().min(after.joins.len());
    for idx in 0..steps {
        let bp = canonical_pair(&before.joins[idx].left, &before.joins[idx].right);
        let ap = canonical_pair(&after.joins[idx].left, &after.joins[idx].right);
        if bp != ap {
            first_diverging_step = Some(idx + 1);
            before_pair = Some(bp);
            after_pair = Some(ap);
            break;
        }
    }

    let mut changed_depths = Vec::new();
    let count = before
        .depths
        .len()
        .min(after.depths.len())
        .min(SYMBOL_COUNT);
    for idx in 0..count {
        if before.depths[idx] != after.depths[idx] {
            changed_depths.push((SYMBOL_LETTERS[idx], before.depths[idx], after.depths[idx]));
        }
    }

    HuffmanDialDiff {
        first_diverging_step,
        before_pair,
        after_pair,
        changed_depths,
        mean_delta: after.weighted_mean - before.weighted_mean,
        entropy_delta: after.entropy - before.entropy,
        gap_delta: after.gap - before.gap,
    }
}

impl HuffmanDialDiff {
    /// True when the dial turn changed at least one merge decision or code depth.
    #[must_use]
    pub fn has_structural_change(&self) -> bool {
        self.first_diverging_step.is_some() || !self.changed_depths.is_empty()
    }

    /// Plain-text multi-clause summary explaining how the dial turn affected merges and depths.
    #[must_use]
    pub fn render_summary(&self) -> String {
        match (
            self.first_diverging_step,
            &self.before_pair,
            &self.after_pair,
        ) {
            (Some(step), Some(bp), Some(ap)) => {
                let depths = if self.changed_depths.is_empty() {
                    "same code depths".to_string()
                } else {
                    self.changed_depths
                        .iter()
                        .map(|(ch, old, new)| format!("{ch} {old}->{new}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                format!(
                    "First change at J{step}: {}+{} became {}+{}; depths: {depths}; d_avg={:+.3}, d_gap={:+.3}",
                    bp.0, bp.1, ap.0, ap.1, self.mean_delta, self.gap_delta
                )
            }
            _ => format!(
                "Same {JOIN_COUNT} merges and depths; d_avg={:+.3}, d_H={:+.3}, d_gap={:+.3}",
                self.mean_delta, self.entropy_delta, self.gap_delta
            ),
        }
    }

    /// Compact single-line readout (`<= 56` chars) for App and CLI status bars.
    #[must_use]
    pub fn short_status(&self) -> String {
        let line = match (
            self.first_diverging_step,
            &self.before_pair,
            &self.after_pair,
        ) {
            (Some(step), Some(bp), Some(ap)) => {
                if let Some((ch, old, new)) = self.changed_depths.first() {
                    format!(
                        "DIFF J{step} {}+{}->{} +{} {ch}:{old}->{new}",
                        bp.0, bp.1, ap.0, ap.1
                    )
                    .replace(" +", "+")
                } else {
                    format!("DIFF J{step} {}+{} to {}+{} same d", bp.0, bp.1, ap.0, ap.1)
                }
            }
            _ => format!("DIFF same 7 joins d_avg={:+.2}", self.mean_delta),
        };
        line.chars().take(56).collect()
    }
}

/// One placed node inside a local tactile Huffman diagram (millimeters).
#[derive(Debug, Clone, PartialEq)]
pub struct TactileNode {
    /// Node identifier matching [`HuffmanGroup::id`].
    pub id: u8,
    /// Short tactile tag (`A`..`H` for leaves, `J1`..`J7` for merges).
    pub tag: String,
    /// Canonical symbol group label (stored in the separate key).
    pub label: String,
    /// Probability weight of this node.
    pub weight: f64,
    /// Horizontal center in millimeters.
    pub x_mm: f64,
    /// Vertical center in millimeters.
    pub y_mm: f64,
    /// Step number (`0` for leaves, `1..=7` for merges).
    pub step: usize,
}

/// One parent-child link inside a local tactile Huffman diagram.
#[derive(Debug, Clone, PartialEq)]
pub struct TactileLink {
    /// 1-based merge step creating this link.
    pub step: usize,
    /// Child node identifier.
    pub child_id: u8,
    /// Parent merge node identifier.
    pub parent_id: u8,
    /// Branch bit label (`'0'` for left minimum, `'1'` for right minimum).
    pub branch: char,
    /// Euclidean segment length in millimeters.
    pub length_mm: f64,
}

/// Failure modes when a requested tactile sheet cannot preserve all links cleanly.
#[derive(Debug, Clone, PartialEq)]
pub enum TactileLayoutError {
    /// Width or height is non-finite or too small to keep minimum tactile margins and spacing.
    InsufficientSize {
        /// Requested sheet width in millimeters.
        width_mm: f64,
        /// Requested sheet height in millimeters.
        height_mm: f64,
        /// Minimum required width in millimeters for the active alphabet.
        min_width_mm: f64,
        /// Minimum required height in millimeters for the active step count.
        min_height_mm: f64,
    },
    /// Two distinct tactile nodes fell closer than [`MIN_TACTILE_NODE_SPACING_MM`].
    NodeCollision {
        /// First colliding node tag.
        first_tag: String,
        /// Second colliding node tag.
        second_tag: String,
        /// Measured center-to-center distance in millimeters.
        distance_mm: f64,
    },
    /// A parent-child link collapsed below [`MIN_TACTILE_LINK_LENGTH_MM`].
    LinkTooShort {
        /// Parent merge tag.
        parent_tag: String,
        /// Child node tag.
        child_tag: String,
        /// Measured link length in millimeters.
        length_mm: f64,
    },
}

/// Local high-contrast monochrome tactile diagram paired with a separate text key.
#[derive(Debug, Clone, PartialEq)]
pub struct TactileDiagram {
    /// Sheet width in millimeters.
    pub width_mm: f64,
    /// Sheet height in millimeters.
    pub height_mm: f64,
    /// Merge step rendered (`0..=JOIN_COUNT`).
    pub step: usize,
    /// Placed tactile nodes (`SYMBOL_COUNT + step`).
    pub nodes: Vec<TactileNode>,
    /// Preserved parent-child links (`2 * step`).
    pub links: Vec<TactileLink>,
    /// Minimum measured distance between any two distinct placed nodes in millimeters.
    pub min_node_spacing_mm: f64,
    /// Minimum measured link length in millimeters (`None` when `step == 0`).
    pub min_link_length_mm: Option<f64>,
    /// Standalone monochrome high-contrast SVG for local swell-paper or embosser output.
    pub svg: String,
    /// Separate plain-text key mapping short tags (`A`..`H`, `J1`..`J7`) to full weights and merges.
    pub separate_key: String,
    /// Explicit machine-check provenance notice (never claiming human accessibility).
    pub provenance: &'static str,
}

/// Build a local monochrome tactile SVG diagram and separate plain-text key only
/// if the requested sheet dimensions preserve every parent-child link without
/// node collisions or collapsed edges.
///
/// # Errors
/// Returns [`TactileLayoutError`] if the sheet is too small, any two nodes
/// collide below [`MIN_TACTILE_NODE_SPACING_MM`], or any link collapses below
/// [`MIN_TACTILE_LINK_LENGTH_MM`].
pub fn render_tactile_diagram(
    record: &HuffmanRecord,
    step: usize,
    width_mm: f64,
    height_mm: f64,
) -> Result<TactileDiagram, TactileLayoutError> {
    let clamped = step.min(record.joins.len());
    let leaf_count = record.weights.len();
    let min_width_mm = 2.0 * MIN_TACTILE_MARGIN_MM
        + (leaf_count.saturating_sub(1) as f64) * MIN_TACTILE_NODE_SPACING_MM;
    let layer_count = clamped.max(1);
    let min_height_mm =
        2.0 * MIN_TACTILE_MARGIN_MM + (layer_count as f64) * MIN_TACTILE_NODE_SPACING_MM;

    if !width_mm.is_finite()
        || !height_mm.is_finite()
        || width_mm < min_width_mm
        || height_mm < min_height_mm
    {
        return Err(TactileLayoutError::InsufficientSize {
            width_mm,
            height_mm,
            min_width_mm,
            min_height_mm,
        });
    }

    let inner_w = width_mm - 2.0 * MIN_TACTILE_MARGIN_MM;
    let inner_h = height_mm - 2.0 * MIN_TACTILE_MARGIN_MM;
    let base_y = height_mm - MIN_TACTILE_MARGIN_MM;

    let mut nodes: Vec<TactileNode> = Vec::with_capacity(leaf_count + clamped);
    for (i, &w) in record.weights.iter().enumerate() {
        let frac = if leaf_count > 1 {
            i as f64 / (leaf_count - 1) as f64
        } else {
            0.5
        };
        let x_mm = MIN_TACTILE_MARGIN_MM + frac * inner_w;
        let tag = SYMBOL_LETTERS.get(i).copied().unwrap_or('?').to_string();
        nodes.push(TactileNode {
            id: i as u8,
            tag: tag.clone(),
            label: tag,
            weight: w,
            x_mm,
            y_mm: base_y,
            step: 0,
        });
    }

    let mut links = Vec::with_capacity(clamped * 2);
    let total_layers = clamped.max(1) as f64;
    for join in record.joins.iter().take(clamped) {
        let left = &nodes[join.left.id as usize];
        let right = &nodes[join.right.id as usize];
        let mx = 0.5 * (left.x_mm + right.x_mm);
        let my = base_y - (join.step as f64 / total_layers) * inner_h;
        let parent_tag = format!("J{}", join.step);

        let left_len = crate::fmath::hypot(mx - left.x_mm, my - left.y_mm);
        if left_len < MIN_TACTILE_LINK_LENGTH_MM {
            return Err(TactileLayoutError::LinkTooShort {
                parent_tag,
                child_tag: left.tag.clone(),
                length_mm: left_len,
            });
        }
        let right_len = crate::fmath::hypot(mx - right.x_mm, my - right.y_mm);
        if right_len < MIN_TACTILE_LINK_LENGTH_MM {
            return Err(TactileLayoutError::LinkTooShort {
                parent_tag,
                child_tag: right.tag.clone(),
                length_mm: right_len,
            });
        }

        links.push(TactileLink {
            step: join.step,
            child_id: join.left.id,
            parent_id: join.merged.id,
            branch: '0',
            length_mm: left_len,
        });
        links.push(TactileLink {
            step: join.step,
            child_id: join.right.id,
            parent_id: join.merged.id,
            branch: '1',
            length_mm: right_len,
        });

        nodes.push(TactileNode {
            id: join.merged.id,
            tag: parent_tag,
            label: join.merged.label.clone(),
            weight: join.merged.weight,
            x_mm: mx,
            y_mm: my,
            step: join.step,
        });
    }

    let mut min_node_spacing_mm = f64::INFINITY;
    for i in 0..nodes.len() {
        for j in (i + 1)..nodes.len() {
            let dist =
                crate::fmath::hypot(nodes[i].x_mm - nodes[j].x_mm, nodes[i].y_mm - nodes[j].y_mm);
            if dist < MIN_TACTILE_NODE_SPACING_MM {
                return Err(TactileLayoutError::NodeCollision {
                    first_tag: nodes[i].tag.clone(),
                    second_tag: nodes[j].tag.clone(),
                    distance_mm: dist,
                });
            }
            if dist < min_node_spacing_mm {
                min_node_spacing_mm = dist;
            }
        }
    }
    if !min_node_spacing_mm.is_finite() {
        min_node_spacing_mm = 0.0;
    }

    let min_link_length_mm = links.iter().map(|l| l.length_mm).reduce(f64::min);

    let mut svg = String::new();
    let _ = writeln!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width_mm:.1}mm\" height=\"{height_mm:.1}mm\" viewBox=\"0 0 {width_mm:.1} {height_mm:.1}\">"
    );
    let _ = writeln!(
        svg,
        "  <title>Huffman tree step {clamped} of {JOIN_COUNT} tactile diagram (see separate key)</title>"
    );
    let _ = writeln!(
        svg,
        "  <rect x=\"0\" y=\"0\" width=\"{width_mm:.1}\" height=\"{height_mm:.1}\" fill=\"#ffffff\"/>"
    );
    for link in &links {
        let child = &nodes[link.child_id as usize];
        let parent = &nodes[link.parent_id as usize];
        let dash = if link.branch == '0' {
            ""
        } else {
            " stroke-dasharray=\"3.0 2.0\""
        };
        let _ = writeln!(
            svg,
            "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#000000\" stroke-width=\"1.2\"{dash} data-step=\"{}\" data-branch=\"{}\"/>",
            child.x_mm, child.y_mm, parent.x_mm, parent.y_mm, link.step, link.branch
        );
    }
    for node in &nodes {
        let shape = if node.step == 0 {
            format!(
                "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"3.2\" fill=\"#ffffff\" stroke=\"#000000\" stroke-width=\"1.2\"/>",
                node.x_mm, node.y_mm
            )
        } else {
            format!(
                "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"6.4\" height=\"6.4\" fill=\"#000000\" stroke=\"#000000\" stroke-width=\"1.0\"/>",
                node.x_mm - 3.2,
                node.y_mm - 3.2
            )
        };
        let _ = writeln!(svg, "  {shape}");
        let label_y = if node.step == 0 {
            node.y_mm + 7.5
        } else {
            node.y_mm - 5.0
        };
        let _ = writeln!(
            svg,
            "  <text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"4.5\" fill=\"#000000\">{}</text>",
            node.x_mm, label_y, node.tag
        );
    }
    let _ = writeln!(svg, "</svg>");

    let mut separate_key = String::new();
    let _ = writeln!(
        separate_key,
        "HUFFMAN TACTILE DIAGRAM SEPARATE KEY (STEP {clamped}/{JOIN_COUNT})"
    );
    let _ = writeln!(separate_key, "PROVENANCE: {TACTILE_MACHINE_PROVENANCE}");
    let _ = writeln!(
        separate_key,
        "ENCODING: solid line = branch 0 (left minimum); dashed line = branch 1 (right minimum); circle = leaf; square = merge."
    );
    let _ = writeln!(separate_key, "LEAVES:");
    for (idx, node) in nodes.iter().take(leaf_count).enumerate() {
        let chain = record
            .parent_chain(idx)
            .iter()
            .map(|s| format!("J{s}"))
            .collect::<Vec<_>>()
            .join("->");
        let _ = writeln!(
            separate_key,
            "  {}  weight={:.4}  depth={}  merges=[{}]",
            node.tag, node.weight, record.depths[idx], chain
        );
    }
    let _ = writeln!(separate_key, "MERGES SHOWN ({clamped}):");
    for join in record.joins.iter().take(clamped) {
        let p = join.display_precision;
        let tie = if join.has_tied_minimum {
            format!("tie({} valid)", join.equivalent_min_pairs.len())
        } else {
            "unique".to_string()
        };
        let _ = writeln!(
            separate_key,
            "  J{} = {} ({:.p$}) + {} ({:.p$}) -> {} ({:.p$}) [{}]",
            join.step,
            join.left.label,
            join.left.weight,
            join.right.label,
            join.right.weight,
            join.merged.label,
            join.merged.weight,
            tie
        );
    }

    Ok(TactileDiagram {
        width_mm,
        height_mm,
        step: clamped,
        nodes,
        links,
        min_node_spacing_mm,
        min_link_length_mm,
        svg,
        separate_key,
        provenance: TACTILE_MACHINE_PROVENANCE,
    })
}

/// Classification of an answer explaining which merges added a level to a named symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributionVerdict {
    /// Exact merge step chain and partner identities match the record.
    Exact,
    /// Step chain length matches, but a sibling/partner at one merge was swapped.
    SiblingSwap,
    /// Step chain length matches the final depth, but the listed merge steps are wrong.
    RightDepthWrongReason,
    /// Step chain length does not even match the symbol's final depth.
    WrongDepth,
    /// The evaluated view does not expose merge identities at all (for example bars + status).
    Unanswerable,
}

/// Classify a proposed explanation `(proposed_steps, proposed_first_partner)` for
/// why `symbol` received its final Huffman depth.
#[must_use]
pub fn audit_branch_explanation(
    record: &HuffmanRecord,
    symbol: char,
    proposed_steps: Option<&[usize]>,
    proposed_first_partner: Option<&str>,
) -> AttributionVerdict {
    let Some(steps) = proposed_steps else {
        return AttributionVerdict::Unanswerable;
    };
    let Some(truth_steps) = record.depth_adding_merges(symbol) else {
        return AttributionVerdict::WrongDepth;
    };
    if steps.len() != truth_steps.len() {
        return AttributionVerdict::WrongDepth;
    }
    if steps != truth_steps.as_slice() {
        return AttributionVerdict::RightDepthWrongReason;
    }
    if let Some(partner) = proposed_first_partner
        && let Some(&first_step) = truth_steps.first()
        && let Some(join) = record.joins.get(first_step.saturating_sub(1))
    {
        let upper = symbol.to_ascii_uppercase().to_string();
        let expected_partner = if join.left.label == upper {
            join.right.label.as_str()
        } else if join.right.label == upper {
            join.left.label.as_str()
        } else {
            ""
        };
        if !expected_partner.is_empty() && partner != expected_partner {
            return AttributionVerdict::SiblingSwap;
        }
    }
    AttributionVerdict::Exact
}

/// Machine-checked parity and study audit report for a held-out Huffman benchmark.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HuffmanStudyReport {
    /// Number of held-out distributions evaluated.
    pub cases: usize,
    /// Number of cases where bars + status alone could not name merge pairs.
    pub bars_unanswerable: usize,
    /// Exact branch attribution matches from the plain step table.
    pub table_exact: usize,
    /// Exact branch attribution matches from the keyboard branch explorer.
    pub explorer_exact: usize,
    /// Sibling-swap errors detected across audited explanations.
    pub sibling_swaps: usize,
    /// Right-depth-for-wrong-reason errors detected across audited explanations.
    pub right_depth_wrong_reason: usize,
    /// False parent-child links detected in any rendered view (must stay 0).
    pub false_links: usize,
    /// Valid minimal ties wrongly rejected by [`HuffmanRecord::evaluate_pair_guess`] (must stay 0).
    pub rejected_valid_ties: usize,
    /// Steps where picture and text views disagreed on the next minimal merge (must stay 0).
    pub picture_text_mismatches: usize,
    /// Whether the report wrongly claims human accessibility from machine checks alone.
    pub claims_human_accessibility: bool,
}

/// Fail-closed validation error for [`validate_study_report`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StudyValidationError {
    /// One or more false parent-child links were found.
    FalseLinksDetected(usize),
    /// One or more valid tied minimal pairs were wrongly rejected.
    RejectedValidTies(usize),
    /// Visual and textual views disagreed on the predicted next merge.
    PictureTextMismatch(usize),
    /// Report attempted to certify human accessibility solely from machine checks.
    UnverifiedHumanAccessibilityClaim,
}

/// Enforce the hard stop conditions from `#569`: stop on any false link,
/// rejected valid tie, picture/text parity drift, or unverified human
/// accessibility claim.
///
/// # Errors
/// Returns [`StudyValidationError`] if any invariant is violated.
pub fn validate_study_report(report: &HuffmanStudyReport) -> Result<(), StudyValidationError> {
    if report.false_links > 0 {
        return Err(StudyValidationError::FalseLinksDetected(report.false_links));
    }
    if report.rejected_valid_ties > 0 {
        return Err(StudyValidationError::RejectedValidTies(
            report.rejected_valid_ties,
        ));
    }
    if report.picture_text_mismatches > 0 {
        return Err(StudyValidationError::PictureTextMismatch(
            report.picture_text_mismatches,
        ));
    }
    if report.claims_human_accessibility {
        return Err(StudyValidationError::UnverifiedHumanAccessibilityClaim);
    }
    Ok(())
}

/// Verify that two unordered node-ID sets from a picture view and a text view
/// predict equivalent minimal next merges at `step` (`0..joins.len()`).
#[must_use]
pub fn next_merge_pair_matches_record(
    record: &HuffmanRecord,
    step: usize,
    picture_pair: (u8, u8),
    text_pair: (u8, u8),
) -> bool {
    let pic_ok = matches!(
        record.evaluate_pair_guess(step, picture_pair.0, picture_pair.1),
        PairGuessOutcome::ExactReplay { .. } | PairGuessOutcome::EquivalentTie { .. }
    );
    let txt_ok = matches!(
        record.evaluate_pair_guess(step, text_pair.0, text_pair.1),
        PairGuessOutcome::ExactReplay { .. } | PairGuessOutcome::EquivalentTie { .. }
    );
    let pic_set: BTreeSet<u8> = [picture_pair.0, picture_pair.1].into_iter().collect();
    let txt_set: BTreeSet<u8> = [text_pair.0, text_pair.1].into_iter().collect();
    pic_ok && txt_ok && pic_set == txt_set
}

/// Extract the two lightest active group IDs from a `render_branch_explorer`
/// text output at `step` so tests can verify exact text-to-record parity.
#[must_use]
pub fn parse_lightest_pair_from_explorer_text(
    record: &HuffmanRecord,
    step: usize,
    explorer_text: &str,
) -> Option<(u8, u8)> {
    let groups = record.groups_at_step(step);
    let mut parsed_labels = Vec::new();
    for line in explorer_text.lines() {
        if let Some(rest) = line.strip_prefix('[')
            && let Some((_, after_bracket)) = rest.split_once("] ")
            && let Some((label, _)) = after_bracket.split_once(" w=")
        {
            parsed_labels.push(label.trim());
        }
    }
    if parsed_labels.len() < 2 {
        return None;
    }
    let first = groups.iter().find(|g| g.label == parsed_labels[0])?.id;
    let second = groups.iter().find(|g| g.label == parsed_labels[1])?.id;
    let _ = TIE_EPSILON;
    Some((first, second))
}

#[cfg(test)]
mod tests {
    use super::{
        AttributionVerdict, DEFAULT_TACTILE_HEIGHT_MM, DEFAULT_TACTILE_WIDTH_MM, HuffmanCommand,
        HuffmanStudyReport, MIN_TACTILE_LINK_LENGTH_MM, MIN_TACTILE_NODE_SPACING_MM,
        StudyValidationError, TACTILE_MACHINE_PROVENANCE, TactileLayoutError,
        audit_branch_explanation, compare_records, next_merge_pair_matches_record,
        parse_lightest_pair_from_explorer_text, render_tactile_diagram, validate_study_report,
    };
    use crate::rooms::huffman_tree::{HuffmanRecord, HuffmanTree, JOIN_COUNT, SYMBOL_COUNT};

    #[test]
    fn huffman_command_keys_decode_and_avoid_global_app_shortcuts() {
        for key in [',', '.', 'v', 'V', 'c', 'C', 'i', 'I', 'z', 'Z', '1', '8'] {
            assert!(
                HuffmanCommand::accepts_key(key),
                "expected accept for {key:?}"
            );
        }
        for reserved in [
            'q', 'm', 'n', 'p', 'e', 'r', 'k', 'j', 'l', 'w', 's', 'a', 'd', 'u', 'f', 'h', 'x',
            'y', 'b', 'o', '[', ']', '-', '=', '0', '9',
        ] {
            assert!(
                !HuffmanCommand::accepts_key(reserved),
                "reserved global key {reserved:?} must not be intercepted"
            );
        }
    }

    #[test]
    fn dial_perturbation_identifies_exact_diverging_merge_and_depth_change() {
        let room = HuffmanTree::new();
        let mut found_structural_flip = false;
        let samples = 40usize;
        for idx in 0..samples {
            let t0 = idx as f64 / samples as f64;
            let t1 = (idx + 1) as f64 / samples as f64;
            let before = room.decision_record(t0, None);
            let after = room.decision_record(t1, None);
            let diff = compare_records(&before, &after);
            if diff.has_structural_change() {
                found_structural_flip = true;
                let step = diff.first_diverging_step.expect("diverging step present");
                assert!((1..=JOIN_COUNT).contains(&step));
                let summary = diff.render_summary();
                assert!(summary.contains(&format!("First change at J{step}")));
                assert!(diff.short_status().chars().count() <= 56);
                for &(sym, old_d, new_d) in &diff.changed_depths {
                    assert_ne!(old_d, new_d);
                    assert!(summary.contains(&format!("{sym} {old_d}->{new_d}")));
                }
            }
        }
        assert!(
            found_structural_flip,
            "turning the Huffman dial across [0, 1] must cross at least one structural merge flip"
        );
    }

    #[test]
    fn tactile_diagram_preserves_all_links_and_refuses_undersized_sheets() {
        let rec = HuffmanRecord::from_dial(0.55, None, 0);
        let diagram = render_tactile_diagram(
            &rec,
            JOIN_COUNT,
            DEFAULT_TACTILE_WIDTH_MM,
            DEFAULT_TACTILE_HEIGHT_MM,
        )
        .expect("standard tactile sheet fits all 14 links");
        assert_eq!(diagram.nodes.len(), SYMBOL_COUNT + JOIN_COUNT);
        assert_eq!(diagram.links.len(), JOIN_COUNT * 2);
        assert!(diagram.min_node_spacing_mm >= MIN_TACTILE_NODE_SPACING_MM);
        assert!(
            diagram
                .min_link_length_mm
                .is_some_and(|len| len >= MIN_TACTILE_LINK_LENGTH_MM)
        );
        assert!(diagram.svg.contains("<svg "));
        assert!(diagram.svg.contains("data-branch=\"0\""));
        assert!(diagram.svg.contains("data-branch=\"1\""));
        assert!(diagram.separate_key.contains("SEPARATE KEY"));
        assert!(diagram.separate_key.contains(TACTILE_MACHINE_PROVENANCE));
        assert_eq!(diagram.provenance, TACTILE_MACHINE_PROVENANCE);

        // Planted negative control: undersized tactile sheet must fail closed.
        let too_small = render_tactile_diagram(&rec, JOIN_COUNT, 40.0, 30.0);
        assert!(matches!(
            too_small,
            Err(TactileLayoutError::InsufficientSize { .. })
        ));
    }

    #[test]
    fn planted_negative_controls_catch_wrong_reason_sibling_swap_and_bad_reports() {
        let weights = [0.40, 0.22, 0.14, 0.09, 0.06, 0.04, 0.03, 0.02];
        let rec = HuffmanRecord::from_weights(&weights);
        let truth = rec.depth_adding_merges('H').expect("H exists");
        assert_eq!(
            audit_branch_explanation(&rec, 'H', Some(&truth), Some("G")),
            AttributionVerdict::Exact
        );
        // Planted negative control 1: bars + status provide no steps -> Unanswerable.
        assert_eq!(
            audit_branch_explanation(&rec, 'H', None, None),
            AttributionVerdict::Unanswerable
        );
        // Planted negative control 2: right depth, wrong merge step chain!
        let mut wrong_steps = truth.clone();
        wrong_steps[0] = if wrong_steps[0] == 1 { 2 } else { 1 };
        assert_eq!(
            audit_branch_explanation(&rec, 'H', Some(&wrong_steps), None),
            AttributionVerdict::RightDepthWrongReason
        );
        // Planted negative control 3: sibling swap on first join partner!
        assert_eq!(
            audit_branch_explanation(&rec, 'H', Some(&truth), Some("A")),
            AttributionVerdict::SiblingSwap
        );
        // Planted negative control 4: study validator stops on false links, rejected ties,
        // picture/text drift, and unverified human accessibility claims.
        let base = HuffmanStudyReport {
            cases: 6,
            bars_unanswerable: 6,
            table_exact: 6,
            explorer_exact: 6,
            sibling_swaps: 0,
            right_depth_wrong_reason: 0,
            false_links: 0,
            rejected_valid_ties: 0,
            picture_text_mismatches: 0,
            claims_human_accessibility: false,
        };
        assert!(validate_study_report(&base).is_ok());
        assert_eq!(
            validate_study_report(&HuffmanStudyReport {
                false_links: 1,
                ..base.clone()
            }),
            Err(StudyValidationError::FalseLinksDetected(1))
        );
        assert_eq!(
            validate_study_report(&HuffmanStudyReport {
                rejected_valid_ties: 1,
                ..base.clone()
            }),
            Err(StudyValidationError::RejectedValidTies(1))
        );
        assert_eq!(
            validate_study_report(&HuffmanStudyReport {
                picture_text_mismatches: 1,
                ..base.clone()
            }),
            Err(StudyValidationError::PictureTextMismatch(1))
        );
        assert_eq!(
            validate_study_report(&HuffmanStudyReport {
                claims_human_accessibility: true,
                ..base
            }),
            Err(StudyValidationError::UnverifiedHumanAccessibilityClaim)
        );
    }

    #[test]
    fn explorer_text_and_record_predict_identical_next_merge_at_every_step() {
        let rec = HuffmanRecord::from_dial(0.55, None, 0);
        for step in 0..JOIN_COUNT {
            let text = rec.render_branch_explorer(step, None);
            let text_pair = parse_lightest_pair_from_explorer_text(&rec, step, &text)
                .expect("two lightest groups parsed from branch explorer");
            let groups = rec.groups_at_step(step);
            let pic_pair = (groups[0].id, groups[1].id);
            assert!(next_merge_pair_matches_record(
                &rec, step, pic_pair, text_pair
            ));
        }
    }
}

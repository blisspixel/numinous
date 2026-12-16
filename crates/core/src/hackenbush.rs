//! Hackenbush: cut grass, and the grass turns out to be made of numbers.
//!
//! Red-blue stalks grow from a ground line. On your turn you cut one segment
//! of YOUR color; everything above the cut falls. When you have nothing left
//! to cut, you lose. The trapdoor: Conway proved every position is worth a
//! NUMBER, often a fraction like 3/4, and perfect play is just arithmetic.
//! The Order plays Blue by computing those numbers. Win, and it hands you
//! the whole idea. See `docs/PLAYFUL.md`.

use crate::rng::SplitMix64;

/// Decorrelates hackenbush seeds from other seeded systems.
const GRASS_MIX: u64 = 0x6EA5_5000_0000_0001;
/// Dyadic values are held in units of 1/65536 (heights stay small).
pub const UNIT: i64 = 65_536;

/// One segment of grass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    /// Yours.
    Red,
    /// The Order's.
    Blue,
}

impl Color {
    /// The opposing color.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Red => Self::Blue,
            Self::Blue => Self::Red,
        }
    }

    /// Human-readable color name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Red => "Red",
            Self::Blue => "Blue",
        }
    }

    /// Lowercase protocol identifier for this color.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Blue => "blue",
        }
    }

    /// Single-letter board mark (`R` or `B`).
    #[must_use]
    pub const fn short(self) -> char {
        match self {
            Self::Red => 'R',
            Self::Blue => 'B',
        }
    }

    /// Parse a color name (`red`, `r`, `blue`, `b`, case-insensitive).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "red" | "r" => Some(Self::Red),
            "blue" | "b" => Some(Self::Blue),
            _ => None,
        }
    }
}

/// A position: stalks of segments, each growing up from the ground.
pub type Stalks = Vec<Vec<Color>>;

/// Structured consequence of one legal Hackenbush cut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CutReport {
    /// 0-based stalk index that was cut.
    pub stalk: usize,
    /// 0-based segment height that was cut.
    pub height: usize,
    /// Color of the cut segment.
    pub color: Color,
    /// Segments strictly above the cut that fell with it, from lowest to highest.
    pub fallen: Vec<Color>,
    /// Number of segments remaining on that stalk after the cut.
    pub remaining_height: usize,
}

impl CutReport {
    /// Plain-text description naming the stalk, cut height, color, and every
    /// segment above the cut that fell.
    #[must_use]
    pub fn describe(&self, actor: &str) -> String {
        describe_cut(self, actor)
    }
}

/// Plain-text narration of a cut and the exact segments above it that fell.
#[must_use]
pub fn describe_cut(report: &CutReport, actor: &str) -> String {
    let verb = if actor == "You" { "cut" } else { "cuts" };
    let stalk = report.stalk + 1;
    let height = report.height + 1;
    let color = report.color.name();
    if report.fallen.is_empty() {
        format!("{actor} {verb} stalk {stalk} at height {height} ({color}); nothing above falls.")
    } else {
        let count = report.fallen.len();
        let (noun, fall_verb) = if count == 1 {
            ("segment", "falls")
        } else {
            ("segments", "fall")
        };
        let list: Vec<&str> = report.fallen.iter().map(|c| c.name()).collect();
        format!(
            "{actor} {verb} stalk {stalk} at height {height} ({color}); \
             {count} {noun} above {fall_verb} ({}).",
            list.join(", ")
        )
    }
}

/// The Berlekamp sign-expansion value of one stalk, in UNITs: the first run
/// of one color counts whole units; after the first color change each
/// further segment is worth half the previous, signed by its color.
#[must_use]
pub fn stalk_value(stalk: &[Color]) -> i64 {
    let mut value = 0i64;
    let mut unit = UNIT;
    let mut changed = false;
    let mut previous: Option<Color> = None;
    for &color in stalk {
        let sign = match color {
            Color::Red => 1,
            Color::Blue => -1,
        };
        if let Some(prev) = previous
            && (prev != color || changed)
        {
            changed = true;
            unit /= 2;
        }
        value += sign * unit;
        previous = Some(color);
    }
    value
}

/// The whole position's value: the sum of its stalks.
#[must_use]
pub fn value(stalks: &Stalks) -> i64 {
    stalks.iter().map(|s| stalk_value(s)).sum()
}

/// Cut segment `height` (0-based) of `stalk`: it and everything above fall.
/// False if there is no such segment or it is not `color`.
pub fn cut(stalks: &mut Stalks, stalk: usize, height: usize, color: Color) -> bool {
    cut_with_report(stalks, stalk, height, color).is_some()
}

/// Cut segment `height` (0-based) of `stalk`, returning a structured
/// [`CutReport`] naming the cut and every segment strictly above it that fell.
/// Returns `None` without modifying `stalks` if the cut is illegal.
pub fn cut_with_report(
    stalks: &mut Stalks,
    stalk: usize,
    height: usize,
    color: Color,
) -> Option<CutReport> {
    let s = stalks.get_mut(stalk)?;
    if s.get(height) != Some(&color) {
        return None;
    }
    let fallen = s[height + 1..].to_vec();
    s.truncate(height);
    Some(CutReport {
        stalk,
        height,
        color,
        fallen,
        remaining_height: height,
    })
}

/// Whether `color` has any segment left to cut.
#[must_use]
pub fn can_move(stalks: &Stalks, color: Color) -> bool {
    stalks.iter().any(|s| s.contains(&color))
}

/// The Order's move: try every Blue cut and keep the one that leaves the
/// position most negative (Blue's arithmetic is its strategy, plainly).
#[must_use]
pub fn order_move(stalks: &Stalks) -> Option<(usize, usize)> {
    let mut best: Option<((usize, usize), i64)> = None;
    for (i, s) in stalks.iter().enumerate() {
        for (h, &c) in s.iter().enumerate() {
            if c != Color::Blue {
                continue;
            }
            let mut trial = stalks.clone();
            trial[i].truncate(h);
            let v = value(&trial);
            if best.is_none_or(|(_, bv)| v < bv) {
                best = Some(((i, h), v));
            }
        }
    }
    best.map(|(m, _)| m)
}

/// A fresh seeded garden: three to five mixed stalks with total value
/// positive, so Red (you, moving first) can win with perfect play.
#[must_use]
pub fn new_garden(seed: u64) -> Stalks {
    let mut rng = SplitMix64::new(seed ^ GRASS_MIX);
    loop {
        let count = 3 + rng.below(3) as usize;
        let stalks: Stalks = (0..count)
            .map(|_| {
                (0..2 + rng.below(4))
                    .map(|_| {
                        if rng.below(2) == 0 {
                            Color::Red
                        } else {
                            Color::Blue
                        }
                    })
                    .collect()
            })
            .collect();
        let v = value(&stalks);
        if v > 0 && can_move(&stalks, Color::Red) && can_move(&stalks, Color::Blue) && v <= 2 * UNIT
        {
            return stalks;
        }
    }
}

/// The idea, handed over in full when it has been earned.
#[must_use]
pub fn the_secret() -> &'static str {
    "Every garden you just played was secretly a number. One red blade is worth \
     1. Red with blue on top is worth exactly 1/2, blue on that, 1/4. Add the \
     stalks up: if the total is positive, Red wins no matter who moves. Conway \
     followed this idea past every fraction into numbers no one had ever seen, \
     the surreal numbers, and they came out of children's games. You were doing \
     arithmetic with them the whole time."
}

/// The two bounded stages of the "Balance the garden" cancellation encounter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BalanceStage {
    /// Stage 1: two Red-Blue stalks (`+1/2` each) and one Blue stalk (`-1`),
    /// summing to exact zero so the first player loses under optimal play.
    Balanced,
    /// Stage 2: remove one Red-Blue stalk (`+1/2` and `-1`), leaving `-1/2` so
    /// Blue wins regardless of who moves first.
    MinusHalf,
}

impl BalanceStage {
    /// Stable protocol identifier for this stage.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Balanced => "balance",
            Self::MinusHalf => "balance_minus_half",
        }
    }

    /// Parse a stage identifier (`balance` or `balance_minus_half`).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "balance" => Some(Self::Balanced),
            "balance_minus_half" => Some(Self::MinusHalf),
            _ => None,
        }
    }

    /// Short title for this stage.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Balanced => "Balance the garden (stage 1)",
            Self::MinusHalf => "Remove one half-stalk (stage 2)",
        }
    }

    /// Opening stalks for this stage.
    #[must_use]
    pub fn stalks(self) -> Stalks {
        match self {
            Self::Balanced => vec![
                vec![Color::Red, Color::Blue],
                vec![Color::Red, Color::Blue],
                vec![Color::Blue],
            ],
            Self::MinusHalf => vec![vec![Color::Red, Color::Blue], vec![Color::Blue]],
        }
    }

    /// Non-spoiling description shown before play (never reveals the dyadic
    /// values upfront).
    #[must_use]
    pub const fn prompt(self) -> &'static str {
        match self {
            Self::Balanced => {
                "Two Red-Blue stalks and one Blue stalk stand on the ground. Both sides have \
                 legal cuts. Predict who wins under optimal play: 'red' (Red wins regardless of \
                 starter), 'blue' (Blue wins regardless of starter), or 'second' (Second player \
                 wins regardless of who starts). Then choose who moves first and cut."
            }
            Self::MinusHalf => {
                "One of the Red-Blue stalks is gone, leaving one Red-Blue stalk and one Blue \
                 stalk. Predict who wins under optimal play now: 'red' (Red wins regardless of \
                 starter), 'blue' (Blue wins regardless of starter), or 'second' (Second player \
                 wins regardless of who starts). Then choose who moves first and cut."
            }
        }
    }

    /// True optimal-play outcome class for this stage.
    #[must_use]
    pub const fn truth_prediction(self) -> BalancePrediction {
        match self {
            Self::Balanced => BalancePrediction::SecondPlayerWins,
            Self::MinusHalf => BalancePrediction::BlueWins,
        }
    }

    /// Plain-English verdict comparing a player's prediction against this
    /// stage's true optimal-play outcome class, shared across CLI and MCP.
    #[must_use]
    pub fn prediction_verdict(self, prediction: BalancePrediction) -> String {
        let truth = self.truth_prediction();
        let lead = if prediction == truth {
            "Your prediction matched."
        } else {
            "The garden surprised your prediction."
        };
        format!(
            "{lead} Prediction: {}. Optimal play: {}.",
            prediction.label(),
            truth.label()
        )
    }

    /// Post-play dyadic arithmetic reveal, shown only after play finishes.
    #[must_use]
    pub const fn reveal(self) -> &'static str {
        match self {
            Self::Balanced => {
                "Arithmetic reveal: each Red-with-Blue-on-top stalk is worth +1/2, and the lone \
                 Blue stalk is worth -1. Together they cancel cleanly: +1/2 + 1/2 - 1 = 0. \
                 At value 0, whoever moves first must worsen their own side, so the second \
                 player wins under optimal play even though both sides have legal cuts."
            }
            Self::MinusHalf => {
                "Arithmetic reveal: removing one +1/2 stalk breaks the cancellation: \
                 +1/2 - 1 = -1/2. Because the sum is negative, Blue wins regardless of who \
                 moves first."
            }
        }
    }

    /// Compact equation string revealed only after play finishes.
    #[must_use]
    pub const fn equation(self) -> &'static str {
        match self {
            Self::Balanced => "+1/2 + 1/2 - 1 = 0",
            Self::MinusHalf => "+1/2 - 1 = -1/2",
        }
    }
}

/// Player prediction before playing a "Balance the garden" stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BalancePrediction {
    /// Red wins regardless of who moves first.
    RedWins,
    /// Blue wins regardless of who moves first.
    BlueWins,
    /// Whoever moves second wins (the first player loses).
    SecondPlayerWins,
}

impl BalancePrediction {
    /// Parse a prediction (`red`, `r`, `blue`, `b`, `second`, `s`, `2`).
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "red" | "r" => Some(Self::RedWins),
            "blue" | "b" => Some(Self::BlueWins),
            "second" | "second_player" | "second-player" | "s" | "2" => {
                Some(Self::SecondPlayerWins)
            }
            _ => None,
        }
    }

    /// Lowercase protocol identifier.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RedWins => "red",
            Self::BlueWins => "blue",
            Self::SecondPlayerWins => "second",
        }
    }

    /// Plain-English label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::RedWins => "Red wins regardless of starter",
            Self::BlueWins => "Blue wins regardless of starter",
            Self::SecondPlayerWins => "Second player wins (first player loses)",
        }
    }
}

/// Failure when replaying a Hackenbush move list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayError {
    /// One 1-based `(stalk, height)` cut is not a legal Red segment.
    IllegalRedCut {
        /// 0-based index of the illegal move in the caller's move list.
        move_index: usize,
        /// 1-based stalk number supplied by the caller.
        stalk: usize,
        /// 1-based height supplied by the caller.
        height: usize,
    },
}

/// One recorded cut in a replay, pairing the structural report with narration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayCut {
    /// Structured cut and fall details.
    pub report: CutReport,
    /// Plain-text cut and fall narration.
    pub description: String,
}

/// Stateless replay result for one "Balance the garden" encounter run.
///
/// The player always cuts Red and the Order always cuts Blue. Choosing
/// `starter = Color::Blue` lets the Order take the opening Blue cut first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceReplay {
    /// Encounter stage.
    pub stage: BalanceStage,
    /// Side that moved first.
    pub starter: Color,
    /// Remaining garden after all replayed cuts.
    pub stalks: Stalks,
    /// Winner once the side to move has no legal cut, or `None` if in progress.
    pub winner: Option<Color>,
    /// Chronological cut-and-fall log across both sides.
    pub cuts: Vec<ReplayCut>,
    /// Number of caller moves supplied after the game had already ended.
    pub ignored_moves: usize,
}

impl BalanceReplay {
    /// Post-play arithmetic reveal, available only once the game has ended.
    #[must_use]
    pub const fn reveal(&self) -> Option<&'static str> {
        if self.winner.is_some() {
            Some(self.stage.reveal())
        } else {
            None
        }
    }

    /// Whether a caller prediction matches the true optimal-play outcome class
    /// of this stage, available once the game has ended.
    #[must_use]
    pub fn prediction_correct(&self, prediction: BalancePrediction) -> Option<bool> {
        self.winner
            .map(|_| prediction == self.stage.truth_prediction())
    }

    /// Plain-English verdict comparing `prediction` against this stage's true
    /// optimal-play outcome class, available once the game has ended.
    #[must_use]
    pub fn prediction_verdict(&self, prediction: BalancePrediction) -> Option<String> {
        self.winner
            .map(|_| self.stage.prediction_verdict(prediction))
    }
}

/// Stateless replay result for a standard seeded Hackenbush garden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeededReplay {
    /// Seed that generated the opening garden.
    pub seed: u64,
    /// Remaining garden after all replayed cuts.
    pub stalks: Stalks,
    /// Winner once the side to move has no legal cut, or `None` if in progress.
    pub winner: Option<Color>,
    /// Chronological cut-and-fall log across both sides.
    pub cuts: Vec<ReplayCut>,
    /// Order-only cut descriptions (retained for backwards-compatible callers).
    pub order_narration: Vec<String>,
    /// Number of caller moves supplied after the game had already ended.
    pub ignored_moves: usize,
}

/// Replay a standard seeded Hackenbush garden where Red moves first.
///
/// `moves` are 1-based `(stalk, height)` pairs for Red.
///
/// # Errors
///
/// Returns [`ReplayError::IllegalRedCut`] if any move before termination is
/// out of range or targets a non-Red segment.
pub fn replay_seeded(seed: u64, moves: &[(usize, usize)]) -> Result<SeededReplay, ReplayError> {
    let mut stalks = new_garden(seed);
    let mut cuts = Vec::new();
    let mut order_narration = Vec::new();
    for (index, &(stalk, height)) in moves.iter().enumerate() {
        let Some(si) = stalk.checked_sub(1) else {
            return Err(ReplayError::IllegalRedCut {
                move_index: index,
                stalk,
                height,
            });
        };
        let Some(hi) = height.checked_sub(1) else {
            return Err(ReplayError::IllegalRedCut {
                move_index: index,
                stalk,
                height,
            });
        };
        let Some(red_report) = cut_with_report(&mut stalks, si, hi, Color::Red) else {
            return Err(ReplayError::IllegalRedCut {
                move_index: index,
                stalk,
                height,
            });
        };
        let red_desc = describe_cut(&red_report, "You");
        cuts.push(ReplayCut {
            report: red_report,
            description: red_desc,
        });
        if !can_move(&stalks, Color::Blue) {
            return Ok(SeededReplay {
                seed,
                stalks,
                winner: Some(Color::Red),
                cuts,
                order_narration,
                ignored_moves: moves.len() - index - 1,
            });
        }
        let (bi, bh) = order_move(&stalks).expect("blue has a legal move");
        let blue_report =
            cut_with_report(&mut stalks, bi, bh, Color::Blue).expect("order move is legal");
        let blue_desc = describe_cut(&blue_report, "The Order");
        order_narration.push(blue_desc.clone());
        cuts.push(ReplayCut {
            report: blue_report,
            description: blue_desc,
        });
        if !can_move(&stalks, Color::Red) {
            return Ok(SeededReplay {
                seed,
                stalks,
                winner: Some(Color::Blue),
                cuts,
                order_narration,
                ignored_moves: moves.len() - index - 1,
            });
        }
    }
    Ok(SeededReplay {
        seed,
        stalks,
        winner: None,
        cuts,
        order_narration,
        ignored_moves: 0,
    })
}

/// Replay a "Balance the garden" stage with `starter` moving first.
///
/// The player always cuts Red (`moves` are 1-based `(stalk, height)` Red cuts)
/// and the Order always cuts Blue using optimal dyadic evaluation. When
/// `starter == Color::Blue`, the Order takes its opening cut immediately before
/// the first Red move.
///
/// # Errors
///
/// Returns [`ReplayError::IllegalRedCut`] if any Red move before termination
/// is out of range or targets a non-Red segment.
pub fn replay_balance(
    stage: BalanceStage,
    starter: Color,
    moves: &[(usize, usize)],
) -> Result<BalanceReplay, ReplayError> {
    let mut stalks = stage.stalks();
    let mut cuts = Vec::new();
    if starter == Color::Blue {
        if let Some((bi, bh)) = order_move(&stalks) {
            let blue_report =
                cut_with_report(&mut stalks, bi, bh, Color::Blue).expect("order move is legal");
            let blue_desc = describe_cut(&blue_report, "The Order");
            cuts.push(ReplayCut {
                report: blue_report,
                description: blue_desc,
            });
        }
        if !can_move(&stalks, Color::Red) {
            return Ok(BalanceReplay {
                stage,
                starter,
                stalks,
                winner: Some(Color::Blue),
                cuts,
                ignored_moves: moves.len(),
            });
        }
    }
    for (index, &(stalk, height)) in moves.iter().enumerate() {
        let Some(si) = stalk.checked_sub(1) else {
            return Err(ReplayError::IllegalRedCut {
                move_index: index,
                stalk,
                height,
            });
        };
        let Some(hi) = height.checked_sub(1) else {
            return Err(ReplayError::IllegalRedCut {
                move_index: index,
                stalk,
                height,
            });
        };
        let Some(red_report) = cut_with_report(&mut stalks, si, hi, Color::Red) else {
            return Err(ReplayError::IllegalRedCut {
                move_index: index,
                stalk,
                height,
            });
        };
        let red_desc = describe_cut(&red_report, "You");
        cuts.push(ReplayCut {
            report: red_report,
            description: red_desc,
        });
        if !can_move(&stalks, Color::Blue) {
            return Ok(BalanceReplay {
                stage,
                starter,
                stalks,
                winner: Some(Color::Red),
                cuts,
                ignored_moves: moves.len() - index - 1,
            });
        }
        let (bi, bh) = order_move(&stalks).expect("blue has a legal move");
        let blue_report =
            cut_with_report(&mut stalks, bi, bh, Color::Blue).expect("order move is legal");
        let blue_desc = describe_cut(&blue_report, "The Order");
        cuts.push(ReplayCut {
            report: blue_report,
            description: blue_desc,
        });
        if !can_move(&stalks, Color::Red) {
            return Ok(BalanceReplay {
                stage,
                starter,
                stalks,
                winner: Some(Color::Blue),
                cuts,
                ignored_moves: moves.len() - index - 1,
            });
        }
    }
    Ok(BalanceReplay {
        stage,
        starter,
        stalks,
        winner: None,
        cuts,
        ignored_moves: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::{Color::*, UNIT, can_move, cut, new_garden, order_move, stalk_value, value};

    #[test]
    fn stalk_values_match_conway() {
        assert_eq!(stalk_value(&[Red]), UNIT, "one red blade is 1");
        assert_eq!(stalk_value(&[Red, Red]), 2 * UNIT, "two reds are 2");
        assert_eq!(stalk_value(&[Red, Blue]), UNIT / 2, "red-blue is 1/2");
        assert_eq!(stalk_value(&[Red, Blue, Blue]), UNIT / 4, "and 1/4");
        assert_eq!(stalk_value(&[Red, Blue, Red]), 3 * UNIT / 4, "and 3/4");
        assert_eq!(stalk_value(&[Blue, Red]), -UNIT / 2, "mirrored, negated");
        assert_eq!(stalk_value(&[]), 0);
    }

    #[test]
    fn positive_gardens_are_red_wins_under_the_order_vs_itself() {
        // Red plays the same greedy arithmetic as Blue; from value > 0 with
        // Red to move, Red must take the last cut. The theorem, exercised.
        for seed in 0..12 {
            let mut stalks = new_garden(seed);
            assert!(value(&stalks) > 0);
            let mut red_turn = true;
            loop {
                let color = if red_turn { Red } else { Blue };
                if !can_move(&stalks, color) {
                    break;
                }
                let mv = if red_turn {
                    // Red mirrors the Order: most positive result.
                    let mut best: Option<((usize, usize), i64)> = None;
                    for (i, s) in stalks.iter().enumerate() {
                        for (h, &c) in s.iter().enumerate() {
                            if c != Red {
                                continue;
                            }
                            let mut trial = stalks.clone();
                            trial[i].truncate(h);
                            let v = value(&trial);
                            if best.is_none_or(|(_, bv)| v > bv) {
                                best = Some(((i, h), v));
                            }
                        }
                    }
                    best.map(|(m, _)| m)
                } else {
                    order_move(&stalks)
                };
                let (i, h) = mv.expect("a legal move exists");
                assert!(cut(&mut stalks, i, h, color));
                red_turn = !red_turn;
            }
            assert!(!red_turn, "Blue ran out first: Red took the last cut");
        }
    }

    #[test]
    fn cuts_drop_everything_above_and_refuse_wrong_colors() {
        let mut stalks = vec![vec![Red, Blue, Red]];
        assert!(!cut(&mut stalks, 0, 1, Red), "that segment is blue");
        assert!(!cut(&mut stalks, 0, 9, Red), "no such height");
        assert!(!cut(&mut stalks, 9, 0, Red), "no such stalk");
        assert!(cut(&mut stalks, 0, 1, Blue));
        assert_eq!(stalks[0], vec![Red], "everything above fell");
    }

    #[test]
    fn the_secret_hands_over_the_surreals() {
        assert!(super::the_secret().contains("surreal"));
        assert!(super::the_secret().contains("1/2"));
    }

    #[test]
    fn cut_report_describes_cut_and_exact_fallen_segments() {
        let mut stalks = vec![vec![Red, Blue, Red]];
        let report = super::cut_with_report(&mut stalks, 0, 0, Red).expect("legal red cut");
        assert_eq!(report.stalk, 0);
        assert_eq!(report.height, 0);
        assert_eq!(report.color, Red);
        assert_eq!(report.fallen, vec![Blue, Red]);
        assert_eq!(report.remaining_height, 0);
        assert_eq!(
            report.describe("You"),
            "You cut stalk 1 at height 1 (Red); 2 segments above fall (Blue, Red)."
        );

        let mut single_fall = vec![vec![Red, Blue]];
        let one = super::cut_with_report(&mut single_fall, 0, 0, Red).expect("legal cut");
        assert_eq!(
            one.describe("You"),
            "You cut stalk 1 at height 1 (Red); 1 segment above falls (Blue)."
        );

        let mut top_cut = vec![vec![Red, Blue]];
        let none = super::cut_with_report(&mut top_cut, 0, 1, Blue).expect("legal blue cut");
        assert!(none.fallen.is_empty());
        assert_eq!(
            none.describe("The Order"),
            "The Order cuts stalk 1 at height 2 (Blue); nothing above falls."
        );
    }

    #[test]
    fn balance_stage_one_lets_second_player_win_and_withholds_reveal_until_finish() {
        use super::{BalancePrediction, BalanceStage, replay_balance};

        // Opening prompt must not spoil the dyadic values.
        let prompt = BalanceStage::Balanced.prompt();
        assert!(!prompt.contains("+1/2"));
        assert!(!prompt.contains("= 0"));

        // Red moves first in the balanced garden: Red loses regardless of cut.
        let opened = replay_balance(BalanceStage::Balanced, Red, &[]).expect("open");
        assert_eq!(opened.winner, None);
        assert_eq!(opened.reveal(), None, "no reveal before play completes");
        let red_first =
            replay_balance(BalanceStage::Balanced, Red, &[(1, 1), (2, 1)]).expect("replay");
        assert_eq!(red_first.winner, Some(Blue));
        assert!(red_first.reveal().unwrap().contains("+1/2 + 1/2 - 1 = 0"));
        assert_eq!(
            red_first.prediction_correct(BalancePrediction::SecondPlayerWins),
            Some(true)
        );
        assert_eq!(
            red_first.prediction_correct(BalancePrediction::RedWins),
            Some(false)
        );

        // Blue moves first in the balanced garden: Red (moving second) can win!
        let blue_opens = replay_balance(BalanceStage::Balanced, Blue, &[]).expect("blue opens");
        assert_eq!(blue_opens.winner, None);
        assert_eq!(blue_opens.cuts.len(), 1);
        assert_eq!(blue_opens.cuts[0].report.color, Blue);
        // Order cut stalk 1 height 2 (leaving [R], [R, B], [B]). Red cuts stalk 2 height 1
        // (dropping its Blue) and then stalk 1 height 1 to win.
        let red_wins =
            replay_balance(BalanceStage::Balanced, Blue, &[(2, 1), (1, 1)]).expect("red wins");
        assert_eq!(red_wins.winner, Some(Red));
        assert!(red_wins.reveal().unwrap().contains("second player wins"));
    }

    #[test]
    fn balance_stage_two_makes_blue_win_from_both_starters() {
        use super::{BalancePrediction, BalanceStage, replay_balance};

        let red_first = replay_balance(BalanceStage::MinusHalf, Red, &[(1, 1)]).expect("red first");
        assert_eq!(red_first.winner, Some(Blue));
        assert!(red_first.reveal().unwrap().contains("+1/2 - 1 = -1/2"));
        assert_eq!(
            red_first.prediction_correct(BalancePrediction::BlueWins),
            Some(true)
        );

        let blue_first =
            replay_balance(BalanceStage::MinusHalf, Blue, &[(1, 1)]).expect("blue first");
        assert_eq!(blue_first.winner, Some(Blue));
        assert_eq!(blue_first.cuts.len(), 3);
        assert!(
            blue_first.cuts[0]
                .description
                .contains("nothing above falls")
        );
    }

    #[test]
    fn color_and_prediction_parsers_roundtrip() {
        use super::{BalancePrediction, BalanceStage, Color};
        assert_eq!(Color::parse("RED"), Some(Color::Red));
        assert_eq!(Color::parse("b"), Some(Color::Blue));
        assert_eq!(Color::parse("green"), None);
        assert_eq!(BalanceStage::parse("balance"), Some(BalanceStage::Balanced));
        assert_eq!(
            BalanceStage::parse("balance_minus_half"),
            Some(BalanceStage::MinusHalf)
        );
        assert_eq!(
            BalancePrediction::parse("second"),
            Some(BalancePrediction::SecondPlayerWins)
        );
        assert_eq!(
            BalancePrediction::parse("2"),
            Some(BalancePrediction::SecondPlayerWins)
        );
    }

    #[test]
    fn balance_prompts_clarify_choices_without_spoiling_and_verdict_names_both_labels() {
        use super::{BalancePrediction, BalanceStage, replay_balance};

        for stage in [BalanceStage::Balanced, BalanceStage::MinusHalf] {
            let prompt = stage.prompt();
            assert!(prompt.contains("'red' (Red wins regardless of starter)"));
            assert!(prompt.contains("'blue' (Blue wins regardless of starter)"));
            assert!(prompt.contains("'second' (Second player wins regardless of who starts)"));
            assert!(!prompt.contains("+1/2"));
            assert!(!prompt.contains("-1/2"));
            assert!(!prompt.contains("= 0"));
            assert!(!prompt.contains("-1"));
        }

        let in_progress = replay_balance(BalanceStage::Balanced, Red, &[]).expect("open");
        assert_eq!(
            in_progress.prediction_verdict(BalancePrediction::SecondPlayerWins),
            None,
            "verdict stays withheld until play completes"
        );

        let finished =
            replay_balance(BalanceStage::Balanced, Red, &[(1, 1), (2, 1)]).expect("finish");
        let matched = finished
            .prediction_verdict(BalancePrediction::SecondPlayerWins)
            .expect("matched verdict");
        assert_eq!(
            matched,
            "Your prediction matched. Prediction: Second player wins (first player loses). Optimal play: Second player wins (first player loses)."
        );

        let missed = finished
            .prediction_verdict(BalancePrediction::RedWins)
            .expect("missed verdict");
        assert_eq!(
            missed,
            "The garden surprised your prediction. Prediction: Red wins regardless of starter. Optimal play: Second player wins (first player loses)."
        );

        let stage2_miss =
            BalanceStage::MinusHalf.prediction_verdict(BalancePrediction::SecondPlayerWins);
        assert_eq!(
            stage2_miss,
            "The garden surprised your prediction. Prediction: Second player wins (first player loses). Optimal play: Blue wins regardless of starter."
        );
    }
}

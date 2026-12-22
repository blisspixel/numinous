//! Munch: eat the numbers that fit the rule. Number Munchers, reborn.
//!
//! A seeded grid of numbers and a rule from primes, composites, Fibonacci
//! numbers, squares, varied multiples, and digit sums. Eat the right ones for
//! points, bite a wrong one and it costs you, clear the board perfectly for a
//! bonus. The same seed and round give the same board to a human in a terminal
//! and an agent over MCP, so scores are directly comparable. See
//! `docs/PLAYFUL.md`.

use crate::rng::SplitMix64;

/// Decorrelates the munch seed from other seeded systems.
const MUNCH_MIX: u64 = 0x0EA7_0EA7_0EA7_0EA7;
/// Board dimensions.
pub const COLS: usize = 6;
/// Board rows.
pub const ROWS: usize = 5;
/// Total cells on a Munch board (`ROWS * COLS`).
pub const BOARD_CELLS: usize = ROWS * COLS;
/// Points for eating a number that fits the rule.
pub const HIT_POINTS: i64 = 10;
/// Points lost for biting a number that does not.
pub const MISS_PENALTY: i64 = 5;
/// Bonus for a perfect round: every fit eaten, nothing else touched.
pub const PERFECT_BONUS: i64 = 20;
/// First round that deals from the complete rule family deck.
pub const FULL_DECK_ROUND: u64 = 4;

/// The rule a round asks you to munch by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// Numbers divisible only by themselves and one.
    Primes,
    /// Multiples of `n`.
    MultiplesOf(u64),
    /// Perfect squares.
    Squares,
    /// Numbers whose digits sum to `n`.
    DigitSum(u64),
    /// Numbers with at least two prime factors (not prime, not one).
    Composites,
    /// Fibonacci numbers.
    Fibonacci,
}

impl Rule {
    /// The rule, as the board announces it.
    #[must_use]
    pub fn describe(self) -> String {
        match self {
            Rule::Primes => "Eat the PRIMES".to_string(),
            Rule::MultiplesOf(n) => format!("Eat the MULTIPLES OF {n}"),
            Rule::Squares => "Eat the PERFECT SQUARES".to_string(),
            Rule::DigitSum(n) => format!("Eat where the DIGITS SUM TO {n}"),
            Rule::Composites => "Eat the COMPOSITES (not prime, not one)".to_string(),
            Rule::Fibonacci => "Eat the FIBONACCI NUMBERS".to_string(),
        }
    }

    /// Lowercase phrase explaining why a badly bitten number missed this rule.
    #[must_use]
    pub fn miss_label(self) -> String {
        match self {
            Rule::Primes => "not prime".to_string(),
            Rule::MultiplesOf(n) => format!("not multiples of {n}"),
            Rule::Squares => "not perfect squares".to_string(),
            Rule::DigitSum(n) => format!("digits do not sum to {n}"),
            Rule::Composites => "not composite".to_string(),
            Rule::Fibonacci => "not Fibonacci numbers".to_string(),
        }
    }

    /// Does `value` fit the rule?
    #[must_use]
    pub fn fits(self, value: u64) -> bool {
        match self {
            Rule::Primes => is_prime(value),
            Rule::MultiplesOf(n) => value.is_multiple_of(n),
            Rule::Squares => {
                let root = value.isqrt();
                root * root == value
            }
            Rule::DigitSum(n) => {
                let mut sum = 0;
                let mut v = value;
                while v > 0 {
                    sum += v % 10;
                    v /= 10;
                }
                sum == n
            }
            Rule::Composites => value > 1 && !is_prime(value),
            Rule::Fibonacci => {
                matches!(value, 1 | 2 | 3 | 5 | 8 | 13 | 21 | 34 | 55 | 89)
            }
        }
    }
}

/// One board: a grid of numbers and the rule to munch by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    /// The numbers, row-major, `ROWS` x `COLS`.
    pub numbers: Vec<u64>,
    /// The rule for this round.
    pub rule: Rule,
}

/// The graded outcome of a set of bites, dense enough to learn from: not just
/// the counts but the numbers themselves, so a player (or an agent mining its
/// own trajectory) can see exactly which judgments were wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Munched {
    /// Right bites: numbers eaten that fit the rule.
    pub hits: u32,
    /// Wrong bites: numbers eaten that do not fit.
    pub bad_bites: u32,
    /// Fits left on the board uneaten.
    pub left_behind: u32,
    /// The score: hits and bonus minus penalties, floored at zero.
    pub score: i64,
    /// The numbers wrongly eaten (the bad judgments, by value).
    pub wrongly_eaten: Vec<u64>,
    /// The fitting numbers left uneaten (the misses, by value).
    pub missed: Vec<u64>,
}

impl Munched {
    /// Human-readable count summary shared by the CLI and MCP faces, using
    /// singular `1 bad bite` and plural `{n} bad bites` otherwise.
    #[must_use]
    pub fn counts_summary(&self) -> String {
        let bad_label = if self.bad_bites == 1 {
            "bad bite"
        } else {
            "bad bites"
        };
        format!(
            "{} eaten, {} {bad_label}, {} left behind",
            self.hits, self.bad_bites, self.left_behind
        )
    }
}

/// Trial-division primality, plenty for board-sized numbers.
fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}

/// Build the deterministic board for `seed` and `round`.
///
/// Boards always contain at least one number that fits, so there is always
/// something to eat.
#[must_use]
pub fn build_board(seed: u64, round: u64) -> Board {
    let mut rng = SplitMix64::new(seed ^ MUNCH_MIX ^ round.wrapping_mul(0x9E37_79B9));
    // The ramp: round zero is head math on small numbers (twos, fives,
    // squares up to thirty); the middle rounds bring primes and bigger
    // numbers; from round four the full deck plays and judgment is the game.
    let (rule, max) = match round {
        0 | 1 => (
            match rng.below(3) {
                0 => Rule::MultiplesOf(2),
                1 => Rule::MultiplesOf(5),
                _ => Rule::Squares,
            },
            30,
        ),
        2 | 3 => (
            match rng.below(4) {
                0 => Rule::Primes,
                1 => Rule::MultiplesOf(3),
                2 => Rule::MultiplesOf(4),
                _ => Rule::Squares,
            },
            60,
        ),
        FULL_DECK_ROUND.. => (
            match rng.below(7) {
                0 => Rule::Primes,
                1 => Rule::MultiplesOf(2 + rng.below(4)), // 2..=5
                2 => Rule::Squares,
                3 => Rule::MultiplesOf(6 + rng.below(4)), // 6..=9
                4 => Rule::DigitSum(5 + rng.below(9)),    // 5..=13
                5 => Rule::Composites,
                _ => Rule::Fibonacci,
            },
            99,
        ),
    };
    // Density band (panel munch variety): enough targets to play, not a full
    // board of fits that turns grading into bookkeeping. Deterministic: same
    // seed and round always settle on the same re-roll path. Sparse rules
    // (digit-sum, high primes) may fall through to the edible floor.
    let cells = ROWS * COLS;
    let min_fits = 3; // at least a small handful to chase
    let max_fits = (cells * 2 / 3).max(min_fits); // at most two-thirds
    for _ in 0..96 {
        let numbers: Vec<u64> = (0..cells).map(|_| 1 + rng.below(max)).collect();
        let fits = numbers.iter().filter(|&&n| rule.fits(n)).count();
        if fits >= min_fits && fits <= max_fits {
            return Board { numbers, rule };
        }
    }
    // Fail closed with a legal board: any fit is better than an empty plate.
    loop {
        let numbers: Vec<u64> = (0..cells).map(|_| 1 + rng.below(max)).collect();
        if numbers.iter().any(|&n| rule.fits(n)) {
            return Board { numbers, rule };
        }
    }
}

/// The shared-board score key for a Munch deal. One key means one board for
/// every mind on every face (the scoreboard's whole promise); this format
/// was once rebuilt by hand in each face, which is how a shared leaderboard
/// stops being shared. The parameters are the same concrete types
/// [`build_board`] takes, so a caller cannot smuggle a differently
/// formatted value into the persisted identity.
#[must_use]
pub fn score_key(seed: u64, round: u64) -> String {
    format!("munch seed:{seed} board:{round}")
}

/// Whether a graded run is a clean win: every fit eaten, nothing wrong
/// bitten, and at least one real hit. The journey's win hangs on this rule,
/// and three faces once each restated it inline.
#[must_use]
pub fn clean_win(outcome: &Munched) -> bool {
    outcome.left_behind == 0 && outcome.bad_bites == 0 && outcome.hits > 0
}

/// Validate 1-based cell numbers against `board`, returning 0-based indices.
///
/// Rejects any cell number below `1` or above `board.numbers.len()`.
pub fn validate_one_based_bites(board: &Board, one_based: &[u64]) -> Result<Vec<usize>, String> {
    let max_cell = board.numbers.len() as u64;
    let invalid: Vec<u64> = one_based
        .iter()
        .copied()
        .filter(|&n| n < 1 || n > max_cell)
        .collect();
    if !invalid.is_empty() {
        let listed: Vec<String> = invalid.iter().map(u64::to_string).collect();
        let plural = if invalid.len() == 1 { "" } else { "s" };
        return Err(format!(
            "Cell number{plural} {} out of range; valid cells on this board are 1 to {max_cell}.",
            listed.join(", ")
        ));
    }
    Ok(one_based.iter().map(|&n| (n - 1) as usize).collect())
}

/// Parse whitespace-separated 1-based cell numbers from CLI input against `board`.
///
/// Empty/whitespace lines yield `Ok(Vec::new())`. Non-numeric tokens or cells
/// outside `1..=board.numbers.len()` fail with an explicit range error.
pub fn parse_one_based_bite_tokens(board: &Board, line: &str) -> Result<Vec<usize>, String> {
    let max_cell = board.numbers.len();
    let mut parsed = Vec::new();
    for token in line.split_whitespace() {
        let Ok(cell) = token.parse::<u64>() else {
            return Err(format!(
                "Invalid bite '{}'; enter cell numbers from 1 to {max_cell}.",
                crate::echoable_id(token)
            ));
        };
        parsed.push(cell);
    }
    validate_one_based_bites(board, &parsed)
}

/// Grade a set of bites (indices into the board, duplicates ignored).
#[must_use]
pub fn grade(board: &Board, bites: &[usize]) -> Munched {
    let mut eaten = vec![false; board.numbers.len()];
    for &bite in bites {
        if bite < eaten.len() {
            eaten[bite] = true;
        }
    }
    let mut hits = 0u32;
    let mut wrongly_eaten = Vec::new();
    let mut missed = Vec::new();
    for (i, &value) in board.numbers.iter().enumerate() {
        match (board.rule.fits(value), eaten[i]) {
            (true, true) => hits += 1,
            (true, false) => missed.push(value),
            (false, true) => wrongly_eaten.push(value),
            (false, false) => {}
        }
    }
    let bad_bites = wrongly_eaten.len() as u32;
    let left_behind = missed.len() as u32;
    let mut score = i64::from(hits) * HIT_POINTS - i64::from(bad_bites) * MISS_PENALTY;
    if left_behind == 0 && bad_bites == 0 && hits > 0 {
        score += PERFECT_BONUS;
    }
    Munched {
        hits,
        bad_bites,
        left_behind,
        score: score.max(0),
        wrongly_eaten,
        missed,
    }
}

/// The board as a text grid with 1-based cell numbers, for any face to print.
#[must_use]
pub fn board_text(board: &Board) -> String {
    let mut out = String::new();
    for row in 0..ROWS {
        let cells: Vec<String> = (0..COLS)
            .map(|col| {
                let i = row * COLS + col;
                let value = board.numbers.get(i).copied().unwrap_or(0);
                format!("[{:>2}]{value:>3}", i + 1)
            })
            .collect();
        out.push_str(&cells.join("  "));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn one_key_means_one_board_for_every_mind() {
        // The scoreboard's promise, pinned at the source all three faces
        // now share. If this format changes, every existing score file's
        // keys orphan, so it changes here knowingly or not at all.
        assert_eq!(super::score_key(7, 0), "munch seed:7 board:0");
    }

    #[test]
    fn a_clean_win_eats_everything_and_only_what_fits() {
        let graded = |hits: u32, bad_bites: u32, left_behind: u32| super::Munched {
            hits,
            bad_bites,
            left_behind,
            score: 0,
            wrongly_eaten: Vec::new(),
            missed: Vec::new(),
        };
        assert!(super::clean_win(&graded(3, 0, 0)));
        assert!(
            !super::clean_win(&graded(3, 1, 0)),
            "a wrong bite spoils it"
        );
        assert!(
            !super::clean_win(&graded(3, 0, 1)),
            "a fit left behind spoils it"
        );
        assert!(
            !super::clean_win(&graded(0, 0, 0)),
            "an empty run is not a win"
        );
    }

    #[test]
    fn the_deeper_rules_judge_correctly() {
        use super::Rule;
        assert!(Rule::DigitSum(9).fits(45), "4 + 5 = 9");
        assert!(!Rule::DigitSum(9).fits(46));
        assert!(Rule::Composites.fits(91), "91 = 7 x 13, the classic trap");
        assert!(!Rule::Composites.fits(89), "89 is prime");
        assert!(!Rule::Composites.fits(1), "one is neither");
        assert!(Rule::Fibonacci.fits(89));
        assert!(!Rule::Fibonacci.fits(90));
        for round in 2..30 {
            let board = super::build_board(7, round);
            assert!(board.numbers.iter().any(|&n| board.rule.fits(n)));
        }
    }

    #[test]
    fn the_opening_rounds_are_head_math() {
        use super::Rule;
        for seed in 0..12 {
            for round in 0..2 {
                let board = super::build_board(seed, round);
                assert!(
                    board.numbers.iter().all(|&n| n <= 30),
                    "small numbers first"
                );
                assert!(
                    matches!(
                        board.rule,
                        Rule::MultiplesOf(2) | Rule::MultiplesOf(5) | Rule::Squares
                    ),
                    "gentle rules first: {:?}",
                    board.rule
                );
            }
            let board = super::build_board(seed, 2);
            assert!(board.numbers.iter().all(|&n| n <= 60), "then the middle");
        }
    }

    use super::{Board, Rule, build_board, grade, is_prime};

    #[test]
    fn rules_judge_correctly() {
        assert!(Rule::Primes.fits(97) && !Rule::Primes.fits(91));
        assert!(Rule::MultiplesOf(7).fits(49) && !Rule::MultiplesOf(7).fits(50));
        assert!(Rule::Squares.fits(81) && !Rule::Squares.fits(80));
        assert!(is_prime(2) && !is_prime(1));
    }

    #[test]
    fn boards_are_deterministic_and_always_edible() {
        for round in 0..20 {
            let a = build_board(7, round);
            let b = build_board(7, round);
            assert_eq!(a, b);
            assert!(a.numbers.iter().any(|&n| a.rule.fits(n)));
            assert_eq!(a.numbers.len(), super::ROWS * super::COLS);
        }
    }

    #[test]
    fn boards_prefer_a_playable_target_density() {
        let cells = super::ROWS * super::COLS;
        let max_fits = (cells * 2 / 3).max(3);
        let mut banded = 0usize;
        let mut total = 0usize;
        for seed in 0..24 {
            for round in 0..12 {
                let board = build_board(seed, round);
                let fits = board
                    .numbers
                    .iter()
                    .filter(|&&n| board.rule.fits(n))
                    .count();
                assert!(fits >= 1, "always edible: seed {seed} round {round}");
                assert!(
                    fits <= max_fits,
                    "too dense: seed {seed} round {round} fits {fits}"
                );
                if fits >= 3 {
                    banded += 1;
                }
                total += 1;
            }
        }
        // Soft density: most boards should offer a handful of targets.
        assert!(
            banded * 100 / total >= 85,
            "only {banded}/{total} boards met the min-target preference"
        );
    }

    #[test]
    fn grading_scores_hits_penalties_and_perfection() {
        let board = Board {
            numbers: vec![2, 4, 5, 9], // primes: 2 and 5
            rule: Rule::Primes,
        };
        // Perfect: both primes, nothing else.
        let perfect = grade(&board, &[0, 2]);
        assert_eq!(perfect.hits, 2);
        assert_eq!(perfect.score, 2 * 10 + 20);
        // One right, one wrong bite, one prime left behind.
        let sloppy = grade(&board, &[0, 1]);
        assert_eq!(
            (sloppy.hits, sloppy.bad_bites, sloppy.left_behind),
            (1, 1, 1)
        );
        assert_eq!(sloppy.score, 10 - 5);
        // Dense feedback: the exact numbers, not just the counts.
        assert_eq!(sloppy.wrongly_eaten, vec![4]);
        assert_eq!(sloppy.missed, vec![5]);
        // All wrong bites floor at zero, never negative.
        let awful = grade(&board, &[1, 3]);
        assert_eq!(awful.score, 0);
        // Out-of-range and duplicate bites are ignored.
        let weird = grade(&board, &[0, 0, 99]);
        assert_eq!(weird.hits, 1);
    }

    #[test]
    fn the_board_prints_every_cell() {
        let board = build_board(1, 0);
        let text = super::board_text(&board);
        assert_eq!(text.lines().count(), super::ROWS);
        assert!(text.contains("[ 1]") && text.contains("[30]"));
    }

    #[test]
    fn miss_labels_read_naturally_for_every_rule_kind() {
        let cases = [
            (Rule::Primes, "not prime"),
            (Rule::MultiplesOf(2), "not multiples of 2"),
            (Rule::Squares, "not perfect squares"),
            (Rule::DigitSum(7), "digits do not sum to 7"),
            (Rule::Composites, "not composite"),
            (Rule::Fibonacci, "not Fibonacci numbers"),
        ];
        for (rule, expected) in cases {
            let label = rule.miss_label();
            assert_eq!(label, expected);
            assert!(!label.contains("Eat the"), "no duplicate verb in {label}");
        }
    }

    #[test]
    fn one_based_bite_validation_rejects_out_of_range_and_non_numeric_inputs() {
        let board = build_board(7, 0);
        assert_eq!(super::BOARD_CELLS, 30);
        assert_eq!(
            super::validate_one_based_bites(&board, &[1, 30]).unwrap(),
            vec![0, 29]
        );
        let over = super::validate_one_based_bites(&board, &[3, 31]).unwrap_err();
        assert!(over.contains("31"), "{over}");
        assert!(over.contains("1 to 30"), "{over}");
        let under = super::validate_one_based_bites(&board, &[0]).unwrap_err();
        assert!(under.contains('0'), "{under}");
        assert!(
            super::parse_one_based_bite_tokens(&board, "")
                .unwrap()
                .is_empty()
        );
        assert!(super::parse_one_based_bite_tokens(&board, "999").is_err());
        assert!(super::parse_one_based_bite_tokens(&board, "abc").is_err());
        assert_eq!(
            super::parse_one_based_bite_tokens(&board, " 1 15 30 ").unwrap(),
            vec![0, 14, 29]
        );
    }

    #[test]
    fn counts_summary_uses_singular_for_exactly_one_bad_bite() {
        let make = |bad_bites: u32| super::Munched {
            hits: 2,
            bad_bites,
            left_behind: 5,
            score: 0,
            wrongly_eaten: Vec::new(),
            missed: Vec::new(),
        };
        assert_eq!(
            make(0).counts_summary(),
            "2 eaten, 0 bad bites, 5 left behind"
        );
        assert_eq!(
            make(1).counts_summary(),
            "2 eaten, 1 bad bite, 5 left behind"
        );
        assert_eq!(
            make(2).counts_summary(),
            "2 eaten, 2 bad bites, 5 left behind"
        );
    }
}

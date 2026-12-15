//! Independent exhaustive normal-play game-tree oracle for tiny Red-Blue
//! Hackenbush stalk gardens.
//!
//! This module intentionally does not import or call the production evaluator
//! (`hackenbush::stalk_value`, `hackenbush::value`), the Order policy
//! (`hackenbush::order_move`), or the seeded garden generator
//! (`hackenbush::new_garden`). It solves normal-play outcomes directly from
//! the rules of play: on a player's turn, choose any segment of their color on
//! any stalk, truncate that stalk at that height so everything above falls,
//! and hand the turn to the other player; a player with no legal cut loses.
//!
//! Reference: Berlekamp, Conway, and Guy, *Winning Ways for Your Mathematical
//! Plays*, Vol. 1, Chapter 1.

use std::collections::HashMap;

use crate::hackenbush::{Color, Stalks};

/// Maximum stalk height supported within `hackenbush::UNIT = 65_536` (`2^16`)
/// exact dyadic fixed-point precision without underflow.
pub const MAX_ORACLE_STALK_HEIGHT: usize = 16;

/// Normal-play outcome class of a partisan game under optimal play from both
/// starting sides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutcomeClass {
    /// Red (Left) wins regardless of who moves first (positive value `> 0`).
    RedAlways,
    /// Blue (Right) wins regardless of who moves first (negative value `< 0`).
    BlueAlways,
    /// Whoever moves second wins (zero value `== 0`; first player loses).
    SecondPlayer,
    /// Whoever moves first wins (fuzzy / confused with zero; never occurs for
    /// Red-Blue Hackenbush stalks, which are always numbers).
    FirstPlayer,
}

/// Swap every segment color on a single stalk (`Red <-> Blue`).
#[must_use]
pub fn mirror_stalk(stalk: &[Color]) -> Vec<Color> {
    stalk.iter().map(|&color| opponent(color)).collect()
}

/// Swap every segment color across all stalks in a garden (`Red <-> Blue`).
#[must_use]
pub fn mirror_garden(stalks: &[Vec<Color>]) -> Stalks {
    stalks.iter().map(|stalk| mirror_stalk(stalk)).collect()
}

/// Exhaustively determine the normal-play winner for a tiny disjoint-stalk
/// Red-Blue Hackenbush garden when `starter` moves first.
///
/// The solver recursively enumerates every legal truncation until the player to
/// move has no segment of their color left. Memoization canonicalizes disjoint
/// stalks by dropping empty stalks and sorting, which depends only on the
/// commutativity of disjoint graph components and never consults dyadic values.
#[must_use]
pub fn exhaustive_normal_play_winner(stalks: &[Vec<Color>], starter: Color) -> Color {
    let mut memo = HashMap::new();
    let canonical = canonicalize(stalks);
    solve_winner(canonical, starter, &mut memo)
}

/// Classify a tiny disjoint-stalk garden by evaluating both starting sides via
/// [`exhaustive_normal_play_winner`].
#[must_use]
pub fn outcome_class(stalks: &[Vec<Color>]) -> OutcomeClass {
    let red_starts = exhaustive_normal_play_winner(stalks, Color::Red);
    let blue_starts = exhaustive_normal_play_winner(stalks, Color::Blue);
    match (red_starts, blue_starts) {
        (Color::Red, Color::Red) => OutcomeClass::RedAlways,
        (Color::Blue, Color::Blue) => OutcomeClass::BlueAlways,
        (Color::Blue, Color::Red) => OutcomeClass::SecondPlayer,
        (Color::Red, Color::Blue) => OutcomeClass::FirstPlayer,
    }
}

fn opponent(color: Color) -> Color {
    match color {
        Color::Red => Color::Blue,
        Color::Blue => Color::Red,
    }
}

fn color_rank(color: Color) -> u8 {
    match color {
        Color::Red => 0,
        Color::Blue => 1,
    }
}

fn canonicalize(stalks: &[Vec<Color>]) -> Vec<Vec<u8>> {
    let mut normalized: Vec<Vec<u8>> = stalks
        .iter()
        .filter(|stalk| !stalk.is_empty())
        .map(|stalk| stalk.iter().map(|&c| color_rank(c)).collect())
        .collect();
    normalized.sort();
    normalized
}

fn solve_winner(
    stalks: Vec<Vec<u8>>,
    turn: Color,
    memo: &mut HashMap<(Vec<Vec<u8>>, u8), Color>,
) -> Color {
    let turn_rank = color_rank(turn);
    let key = (stalks, turn_rank);
    if let Some(&winner) = memo.get(&key) {
        return winner;
    }
    let next_turn = opponent(turn);
    let mut turn_can_win = false;
    'search: for stalk_index in 0..key.0.len() {
        for height in 0..key.0[stalk_index].len() {
            if key.0[stalk_index][height] != turn_rank {
                continue;
            }
            let mut next_stalks = Vec::with_capacity(key.0.len());
            for (idx, stalk) in key.0.iter().enumerate() {
                if idx == stalk_index {
                    if height > 0 {
                        next_stalks.push(stalk[..height].to_vec());
                    }
                } else {
                    next_stalks.push(stalk.clone());
                }
            }
            next_stalks.sort();
            if solve_winner(next_stalks, next_turn, memo) == turn {
                turn_can_win = true;
                break 'search;
            }
        }
    }
    let winner = if turn_can_win { turn } else { next_turn };
    memo.insert(key, winner);
    winner
}

#[cfg(test)]
mod tests {
    use super::{
        MAX_ORACLE_STALK_HEIGHT, OutcomeClass, exhaustive_normal_play_winner, mirror_garden,
        mirror_stalk, outcome_class,
    };
    use crate::hackenbush::{Color, Stalks, value};

    fn all_stalks_of_height(height: usize) -> Vec<Vec<Color>> {
        let count = 1usize << height;
        let mut out = Vec::with_capacity(count);
        for mask in 0..count {
            let mut stalk = Vec::with_capacity(height);
            for bit in 0..height {
                stalk.push(if (mask >> bit) & 1 == 0 {
                    Color::Red
                } else {
                    Color::Blue
                });
            }
            out.push(stalk);
        }
        out
    }

    fn expected_class_from_value(v: i64) -> OutcomeClass {
        match v.cmp(&0) {
            std::cmp::Ordering::Greater => OutcomeClass::RedAlways,
            std::cmp::Ordering::Less => OutcomeClass::BlueAlways,
            std::cmp::Ordering::Equal => OutcomeClass::SecondPlayer,
        }
    }

    #[test]
    fn exhaustive_tree_matches_dyadic_value_across_single_and_paired_stalks() {
        // Every single stalk up to height 5.
        for height in 0..=5 {
            for stalk in all_stalks_of_height(height) {
                let garden = vec![stalk];
                let class = outcome_class(&garden);
                assert_ne!(
                    class,
                    OutcomeClass::FirstPlayer,
                    "Red-Blue Hackenbush stalks are always numbers: {garden:?}"
                );
                assert_eq!(
                    class,
                    expected_class_from_value(value(&garden)),
                    "single stalk mismatch for {garden:?}"
                );
            }
        }

        // Every unordered pair of non-empty stalks up to height 3 (14 stalks -> 105 pairs).
        let mut pool = Vec::new();
        for height in 1..=3 {
            pool.extend(all_stalks_of_height(height));
        }
        for i in 0..pool.len() {
            for j in i..pool.len() {
                let garden = vec![pool[i].clone(), pool[j].clone()];
                let class = outcome_class(&garden);
                assert_ne!(class, OutcomeClass::FirstPlayer);
                assert_eq!(
                    class,
                    expected_class_from_value(value(&garden)),
                    "pair mismatch for {garden:?}"
                );
            }
        }
    }

    #[test]
    fn exhaustive_tree_verifies_zero_cancellations_and_balance_encounter_stages() {
        use Color::{Blue, Red};

        // Stage 1: +1/2 + 1/2 - 1 = 0 -> first player loses under optimal play.
        let balanced: Stalks = vec![vec![Red, Blue], vec![Red, Blue], vec![Blue]];
        assert_eq!(value(&balanced), 0);
        assert_eq!(
            exhaustive_normal_play_winner(&balanced, Red),
            Blue,
            "Red starting in a zero garden loses"
        );
        assert_eq!(
            exhaustive_normal_play_winner(&balanced, Blue),
            Red,
            "Blue starting in a zero garden loses"
        );
        assert_eq!(outcome_class(&balanced), OutcomeClass::SecondPlayer);

        // Stage 2: +1/2 - 1 = -1/2 -> Blue wins regardless of who starts.
        let minus_half: Stalks = vec![vec![Red, Blue], vec![Blue]];
        assert!(value(&minus_half) < 0);
        assert_eq!(exhaustive_normal_play_winner(&minus_half, Red), Blue);
        assert_eq!(exhaustive_normal_play_winner(&minus_half, Blue), Blue);
        assert_eq!(outcome_class(&minus_half), OutcomeClass::BlueAlways);

        // Additional fractional cancellations summing to exact zero, positive, and negative.
        let zero_gardens: Vec<Stalks> = vec![
            vec![],
            vec![vec![Red], vec![Blue]],
            vec![
                vec![Red, Blue, Blue],
                vec![Red, Blue, Blue],
                vec![Red, Blue],
                vec![Blue],
            ],
            vec![vec![Red, Blue, Red], vec![Red, Blue, Blue], vec![Blue]],
            vec![vec![Red, Red], vec![Blue, Red], vec![Blue, Red], vec![Blue]],
            vec![vec![Red, Blue, Red, Blue], vec![Blue, Red, Blue, Red]],
        ];
        for garden in zero_gardens {
            assert_eq!(value(&garden), 0, "expected zero value for {garden:?}");
            assert_eq!(
                outcome_class(&garden),
                OutcomeClass::SecondPlayer,
                "expected second-player win for {garden:?}"
            );
        }

        // Fixed-point boundary check: stalk of height 16 (R followed by 15 B) has value +2^-15 > 0.
        let mut deep_positive = vec![Red];
        deep_positive.resize(MAX_ORACLE_STALK_HEIGHT, Blue);
        assert_eq!(deep_positive.len(), MAX_ORACLE_STALK_HEIGHT);
        let deep_garden = vec![deep_positive];
        assert!(value(&deep_garden) > 0);
        assert_eq!(outcome_class(&deep_garden), OutcomeClass::RedAlways);
    }

    #[test]
    fn metamorphic_color_swap_flips_outcomes_and_negates_value() {
        use Color::{Blue, Red};
        let fixtures: Vec<Stalks> = vec![
            vec![vec![Red]],
            vec![vec![Blue]],
            vec![vec![Red, Blue]],
            vec![vec![Red, Blue], vec![Red, Blue], vec![Blue]],
            vec![vec![Red, Blue], vec![Blue]],
            vec![vec![Red, Blue, Red], vec![Blue]],
            vec![vec![Red, Red, Blue], vec![Blue, Blue]],
            vec![vec![Red, Blue, Blue], vec![Blue, Red, Red], vec![Red]],
        ];

        for garden in fixtures {
            let swapped = mirror_garden(&garden);
            assert_eq!(
                value(&swapped),
                -value(&garden),
                "color swap must negate dyadic value for {garden:?}"
            );
            let r_win = exhaustive_normal_play_winner(&garden, Red);
            let b_win = exhaustive_normal_play_winner(&garden, Blue);
            let swap_b_win = exhaustive_normal_play_winner(&swapped, Blue);
            let swap_r_win = exhaustive_normal_play_winner(&swapped, Red);
            assert_eq!(
                swap_b_win,
                super::opponent(r_win),
                "Red starting on G must mirror Blue starting on -G for {garden:?}"
            );
            assert_eq!(
                swap_r_win,
                super::opponent(b_win),
                "Blue starting on G must mirror Red starting on -G for {garden:?}"
            );
        }
    }

    #[test]
    fn metamorphic_adding_stalk_and_mirror_preserves_outcome_class() {
        use Color::{Blue, Red};
        let bases: Vec<Stalks> = vec![
            vec![],
            vec![vec![Red, Blue]],
            vec![vec![Blue, Red]],
            vec![vec![Red, Blue], vec![Blue]],
            vec![vec![Red, Blue], vec![Red, Blue], vec![Blue]],
        ];

        // Every non-empty stalk of height 1..=3.
        let mut probes = Vec::new();
        for height in 1..=3 {
            probes.extend(all_stalks_of_height(height));
        }

        for base in &bases {
            let base_class = outcome_class(base);
            let base_value = value(base);
            for stalk in &probes {
                let mut augmented = base.clone();
                augmented.push(stalk.clone());
                augmented.push(mirror_stalk(stalk));
                assert_eq!(
                    value(&augmented),
                    base_value,
                    "G + S + (-S) must preserve dyadic value"
                );
                assert_eq!(
                    outcome_class(&augmented),
                    base_class,
                    "G + S + (-S) must preserve exact game-tree outcome class for base={base:?}, S={stalk:?}"
                );
            }
        }
    }
}

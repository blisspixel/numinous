//! Pleccative Play: five-act route from Calculusphile's three-ray arithmetic
//! to the Eisenstein plane `Z[omega]`, plus the 42-tree associahedron challenge.
//!
//! Acts 1 through 3 explore a commutative, non-associative three-ray number
//! system (`+`, `-`, `P`) where same-ray weights add, distinct-ray weights
//! cancel by magnitude (`|m - n|`), exact ties vanish to `0`, and rotational
//! multiplication shifts ray indices modulo 3 (where `-` is a 120-degree turn).
//! Act 4 explicitly changes the addition rule to ordinary vector addition in the
//! Eisenstein integers `Z[omega]` with `1 + omega + omega^2 = 0`, where both
//! groupings coincide. Act 5 adds a versioned replay capsule (`NUMINOUS_PLECCATIVE 1`)
//! and the 42-node / 84-edge associahedron walk on six-term words `A B C A B C`
//! and `B C A B C A`.

use std::collections::VecDeque;
use std::fmt;

use crate::font;
use crate::sound::{Note, SoundSpec};
use crate::surface::Surface;

/// Replay format header and rule version for portable Pleccative capsules.
pub const PLECCATIVE_CAPSULE_HEADER: &str = "NUMINOUS_PLECCATIVE 1";

/// Maximum capsule byte length accepted on import.
pub const MAX_PLECCATIVE_CAPSULE_BYTES: usize = 8192;

/// Number of binary trees over 6 leaves (Catalan `C_5 = 42`).
pub const ASSOCIAHEDRON_NODE_COUNT: usize = 42;

/// Number of undirected single-rotation edges in the 6-leaf associahedron (`42 * 4 / 2 = 84`).
pub const ASSOCIAHEDRON_EDGE_COUNT: usize = 84;

/// Question posed in Act 3 before uncovering the third ray's geometric turn.
pub const RIDICULOUS_THIRD_OPTION_PROMPT: &str =
    "Three rays meet at zero: what's the ridiculous third option when left and right disagree?";

/// Error returned when parsing, validating, or stepping Pleccative state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PleccativeError {
    /// Checked integer arithmetic overflowed `u64` or `i64`.
    Overflow,
    /// Invalid token syntax in a ray expression or command.
    InvalidToken(String),
    /// Invalid or unsupported act number (`1..=5`).
    InvalidAct(u8),
    /// Invalid associahedron tree id or non-adjacent rotation step.
    InvalidTreeStep,
    /// Undo stack is empty.
    NothingToUndo,
    /// Capsule header, size, or field validation failed.
    InvalidCapsule(String),
}

impl fmt::Display for PleccativeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => write!(f, "integer overflow in pleccative arithmetic"),
            Self::InvalidToken(tok) => write!(f, "invalid three-ray token '{tok}'"),
            Self::InvalidAct(act) => write!(f, "invalid act {act}; expected 1..=5"),
            Self::InvalidTreeStep => write!(f, "tree move must follow one single rotation edge"),
            Self::NothingToUndo => write!(f, "no earlier tree step to undo"),
            Self::InvalidCapsule(reason) => write!(f, "invalid pleccative capsule: {reason}"),
        }
    }
}

impl std::error::Error for PleccativeError {}

/// The three directed rays around zero, spaced 120 degrees apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ray {
    /// Positive / `1` / `A` / `+` ray (0 degrees).
    Plus,
    /// Minus / `omega` / `B` / `-` ray (120 degrees).
    Minus,
    /// Third / `omega^2` / `C` / `P` ray (240 degrees).
    Plec,
}

impl Ray {
    /// All three rays in canonical index order.
    pub const ALL: [Self; 3] = [Self::Plus, Self::Minus, Self::Plec];

    /// Index modulo 3 (`0` = `+`, `1` = `-`, `2` = `P`).
    #[must_use]
    pub const fn index(self) -> u8 {
        match self {
            Self::Plus => 0,
            Self::Minus => 1,
            Self::Plec => 2,
        }
    }

    /// Construct a ray from its residue modulo 3.
    #[must_use]
    pub const fn from_index(index: u8) -> Self {
        match index % 3 {
            0 => Self::Plus,
            1 => Self::Minus,
            _ => Self::Plec,
        }
    }

    /// Signed token prefix (`"+"`, `"-"`, or `"P"`).
    #[must_use]
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Plus => "+",
            Self::Minus => "-",
            Self::Plec => "P",
        }
    }

    /// Unit-ray letter name (`"A"`, `"B"`, or `"C"`).
    #[must_use]
    pub const fn letter(self) -> &'static str {
        match self {
            Self::Plus => "A",
            Self::Minus => "B",
            Self::Plec => "C",
        }
    }

    /// Angle in radians around the origin (`0`, `2*pi/3`, `4*pi/3`).
    #[must_use]
    pub fn angle_rad(self) -> f64 {
        f64::from(self.index()) * (2.0 * std::f64::consts::PI / 3.0)
    }
}

/// An exact element of Calculusphile's three-ray number system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThreeRayValue {
    /// The shared center zero.
    Zero,
    /// Non-zero magnitude on one of the three rays (`mag >= 1`).
    OnRay {
        /// Direction ray.
        ray: Ray,
        /// Strictly positive magnitude.
        mag: u64,
    },
}

impl ThreeRayValue {
    /// Construct a canonical value (`mag == 0` normalizes to `Zero`).
    #[must_use]
    pub const fn new(ray: Ray, mag: u64) -> Self {
        if mag == 0 {
            Self::Zero
        } else {
            Self::OnRay { ray, mag }
        }
    }

    /// Unit magnitude along `ray`.
    #[must_use]
    pub const fn unit(ray: Ray) -> Self {
        Self::OnRay { ray, mag: 1 }
    }

    /// Unsigned magnitude (`0` for `Zero`).
    #[must_use]
    pub const fn magnitude(self) -> u64 {
        match self {
            Self::Zero => 0,
            Self::OnRay { mag, .. } => mag,
        }
    }

    /// Ray if non-zero.
    #[must_use]
    pub const fn ray(self) -> Option<Ray> {
        match self {
            Self::Zero => None,
            Self::OnRay { ray, .. } => Some(ray),
        }
    }

    /// Format compact signed ray token (`"0"`, `"+5"`, `"-3"`, `"P4"`).
    #[must_use]
    pub fn format_signed(self) -> String {
        match self {
            Self::Zero => "0".to_string(),
            Self::OnRay { ray, mag } => format!("{}{mag}", ray.prefix()),
        }
    }

    /// Parse tokens such as `"0"`, `"+5"`, `"-3"`, `"P4"`, `"A"`, `"B"`, `"C"`, `"A2"`, `"5"`.
    pub fn parse(raw: &str) -> Result<Self, PleccativeError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.len() > 32 {
            return Err(PleccativeError::InvalidToken(raw.to_string()));
        }
        if trimmed == "0" {
            return Ok(Self::Zero);
        }
        let mut chars = trimmed.chars();
        let first = chars
            .next()
            .ok_or_else(|| PleccativeError::InvalidToken(raw.to_string()))?;
        let (ray, rest) = match first {
            '+' | 'A' | 'a' => (Ray::Plus, chars.as_str()),
            '-' | 'B' | 'b' => (Ray::Minus, chars.as_str()),
            'P' | 'p' | 'C' | 'c' => (Ray::Plec, chars.as_str()),
            '0'..='9' => (Ray::Plus, trimmed),
            _ => return Err(PleccativeError::InvalidToken(raw.to_string())),
        };
        let mag = if rest.is_empty() {
            1
        } else {
            if !rest.bytes().all(|b| b.is_ascii_digit()) {
                return Err(PleccativeError::InvalidToken(raw.to_string()));
            }
            rest.parse::<u64>().map_err(|_| PleccativeError::Overflow)?
        };
        Ok(Self::new(ray, mag))
    }
}

impl fmt::Display for ThreeRayValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.format_signed())
    }
}

/// Binary three-ray cancellation addition (commutative, non-associative, checked `u64`).
///
/// Same-ray weights sum; distinct-ray weights cancel by magnitude so the larger
/// weight wins with `|m1 - m2|`, and ties cancel to `Zero`.
pub fn add_three_ray(
    lhs: ThreeRayValue,
    rhs: ThreeRayValue,
) -> Result<ThreeRayValue, PleccativeError> {
    match (lhs, rhs) {
        (ThreeRayValue::Zero, other) | (other, ThreeRayValue::Zero) => Ok(other),
        (ThreeRayValue::OnRay { ray: r1, mag: m1 }, ThreeRayValue::OnRay { ray: r2, mag: m2 }) => {
            if r1 == r2 {
                let sum = m1.checked_add(m2).ok_or(PleccativeError::Overflow)?;
                Ok(ThreeRayValue::new(r1, sum))
            } else if m1 > m2 {
                Ok(ThreeRayValue::new(r1, m1 - m2))
            } else if m2 > m1 {
                Ok(ThreeRayValue::new(r2, m2 - m1))
            } else {
                Ok(ThreeRayValue::Zero)
            }
        }
    }
}

/// Three-ray rotational multiplication (commutative, associative, distributive over `add_three_ray`).
///
/// Ray indices add modulo 3 (`-` is a 120-degree rotation `omega`), and magnitudes multiply.
pub fn mul_three_ray(
    lhs: ThreeRayValue,
    rhs: ThreeRayValue,
) -> Result<ThreeRayValue, PleccativeError> {
    match (lhs, rhs) {
        (ThreeRayValue::Zero, _) | (_, ThreeRayValue::Zero) => Ok(ThreeRayValue::Zero),
        (ThreeRayValue::OnRay { ray: r1, mag: m1 }, ThreeRayValue::OnRay { ray: r2, mag: m2 }) => {
            let prod = m1.checked_mul(m2).ok_or(PleccativeError::Overflow)?;
            Ok(ThreeRayValue::new(
                Ray::from_index(r1.index() + r2.index()),
                prod,
            ))
        }
    }
}

/// Exact Eisenstein integer `re + im * omega` in `Z[omega]`, where `1 + omega + omega^2 = 0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Eisenstein {
    /// Coordinate along `1` (`+` ray).
    pub re: i64,
    /// Coordinate along `omega` (`-` ray).
    pub im: i64,
}

impl Eisenstein {
    /// Additive identity `(0, 0)`.
    pub const ZERO: Self = Self { re: 0, im: 0 };

    /// Embed a three-ray value into `Z[omega]` (`1 -> (1,0)`, `omega -> (0,1)`, `omega^2 -> (-1,-1)`).
    pub fn from_three_ray(value: ThreeRayValue) -> Result<Self, PleccativeError> {
        match value {
            ThreeRayValue::Zero => Ok(Self::ZERO),
            ThreeRayValue::OnRay { ray, mag } => {
                let signed = i64::try_from(mag).map_err(|_| PleccativeError::Overflow)?;
                match ray {
                    Ray::Plus => Ok(Self { re: signed, im: 0 }),
                    Ray::Minus => Ok(Self { re: 0, im: signed }),
                    Ray::Plec => {
                        let neg = signed.checked_neg().ok_or(PleccativeError::Overflow)?;
                        Ok(Self { re: neg, im: neg })
                    }
                }
            }
        }
    }

    /// Componentwise checked vector addition in `Z[omega]`.
    pub fn checked_add(self, rhs: Self) -> Result<Self, PleccativeError> {
        Ok(Self {
            re: self
                .re
                .checked_add(rhs.re)
                .ok_or(PleccativeError::Overflow)?,
            im: self
                .im
                .checked_add(rhs.im)
                .ok_or(PleccativeError::Overflow)?,
        })
    }

    /// Checked ring multiplication using `omega^2 = -1 - omega`.
    pub fn checked_mul(self, rhs: Self) -> Result<Self, PleccativeError> {
        let ac = self
            .re
            .checked_mul(rhs.re)
            .ok_or(PleccativeError::Overflow)?;
        let bd = self
            .im
            .checked_mul(rhs.im)
            .ok_or(PleccativeError::Overflow)?;
        let ad = self
            .re
            .checked_mul(rhs.im)
            .ok_or(PleccativeError::Overflow)?;
        let bc = self
            .im
            .checked_mul(rhs.re)
            .ok_or(PleccativeError::Overflow)?;
        let re = ac.checked_sub(bd).ok_or(PleccativeError::Overflow)?;
        let im_sum = ad.checked_add(bc).ok_or(PleccativeError::Overflow)?;
        let im = im_sum.checked_sub(bd).ok_or(PleccativeError::Overflow)?;
        Ok(Self { re, im })
    }

    /// Cartesian coordinates on the triangular lattice (`1` at `(1, 0)`, `omega` at `(-1/2, sqrt(3)/2)`).
    #[must_use]
    pub fn cartesian(self) -> (f64, f64) {
        let re = self.re as f64;
        let im = self.im as f64;
        (re - 0.5 * im, im * (3.0_f64.sqrt() * 0.5))
    }

    /// Format basis coordinates as `(re, im)` with `1 + w + w^2 = 0`.
    #[must_use]
    pub fn label(self) -> String {
        format!("({}, {}) [1,w]", self.re, self.im)
    }
}

impl fmt::Display for Eisenstein {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.re, self.im)
    }
}

/// Left vs right parenthesization over three locked tokens, with visible intermediates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupingComparison {
    /// Locked left-to-right tokens.
    pub tokens: [ThreeRayValue; 3],
    /// Intermediate `t0 + t1` on the left path.
    pub left_mid: ThreeRayValue,
    /// Final `(t0 + t1) + t2` on the left path.
    pub left_result: ThreeRayValue,
    /// Intermediate `t1 + t2` on the right path.
    pub right_mid: ThreeRayValue,
    /// Final `t0 + (t1 + t2)` on the right path.
    pub right_result: ThreeRayValue,
    /// Whether the two parenthesizations disagree under three-ray addition.
    pub splits: bool,
    /// Intermediate `e0 + e1` on the unfolded Eisenstein plane.
    pub plane_left_mid: Eisenstein,
    /// Intermediate `e1 + e2` on the unfolded Eisenstein plane.
    pub plane_right_mid: Eisenstein,
    /// Shared associative result on `Z[omega]`.
    pub plane_result: Eisenstein,
}

impl GroupingComparison {
    /// Evaluate `[t0, t1, t2]` under both groupings in three-ray and Eisenstein arithmetic.
    pub fn evaluate(tokens: [ThreeRayValue; 3]) -> Result<Self, PleccativeError> {
        let left_mid = add_three_ray(tokens[0], tokens[1])?;
        let left_result = add_three_ray(left_mid, tokens[2])?;
        let right_mid = add_three_ray(tokens[1], tokens[2])?;
        let right_result = add_three_ray(tokens[0], right_mid)?;

        let e0 = Eisenstein::from_three_ray(tokens[0])?;
        let e1 = Eisenstein::from_three_ray(tokens[1])?;
        let e2 = Eisenstein::from_three_ray(tokens[2])?;
        let plane_left_mid = e0.checked_add(e1)?;
        let plane_right_mid = e1.checked_add(e2)?;
        let plane_left = plane_left_mid.checked_add(e2)?;
        let plane_right = e0.checked_add(plane_right_mid)?;
        debug_assert_eq!(plane_left, plane_right);

        Ok(Self {
            tokens,
            left_mid,
            left_result,
            right_mid,
            right_result,
            splits: left_result != right_result,
            plane_left_mid,
            plane_right_mid,
            plane_result: plane_left,
        })
    }

    /// Default Act 2 demonstration triple `[-3, +5, P4]`.
    #[must_use]
    pub fn default_split_tokens() -> [ThreeRayValue; 3] {
        [
            ThreeRayValue::new(Ray::Minus, 3),
            ThreeRayValue::new(Ray::Plus, 5),
            ThreeRayValue::new(Ray::Plec, 4),
        ]
    }

    /// Unit-ray demonstration triple `[A, B, C]` (`+1`, `-1`, `P1`).
    #[must_use]
    pub fn unit_rays_tokens() -> [ThreeRayValue; 3] {
        [
            ThreeRayValue::unit(Ray::Plus),
            ThreeRayValue::unit(Ray::Minus),
            ThreeRayValue::unit(Ray::Plec),
        ]
    }
}

/// Six-term alternating ray word for the 42-tree associahedron challenge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WordKind {
    /// `A B C A B C` (`+1, -1, P1, +1, -1, P1`).
    #[default]
    AbcAbc,
    /// `B C A B C A` (`-1, P1, +1, -1, P1, +1`).
    BcaBca,
}

impl WordKind {
    /// Short stable word identifier.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::AbcAbc => "abcabc",
            Self::BcaBca => "bcabca",
        }
    }

    /// Human-readable spaced word label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AbcAbc => "A B C A B C",
            Self::BcaBca => "B C A B C A",
        }
    }

    /// Parse word name (`"abcabc"` or `"bcabca"`).
    pub fn parse(raw: &str) -> Result<Self, PleccativeError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "abcabc" | "a b c a b c" => Ok(Self::AbcAbc),
            "bcabca" | "b c a b c a" => Ok(Self::BcaBca),
            other => Err(PleccativeError::InvalidCapsule(format!(
                "unknown word '{other}'"
            ))),
        }
    }

    /// The six unit ray tokens of this word.
    #[must_use]
    pub const fn leaves(self) -> [Ray; 6] {
        match self {
            Self::AbcAbc => [
                Ray::Plus,
                Ray::Minus,
                Ray::Plec,
                Ray::Plus,
                Ray::Minus,
                Ray::Plec,
            ],
            Self::BcaBca => [
                Ray::Minus,
                Ray::Plec,
                Ray::Plus,
                Ray::Minus,
                Ray::Plec,
                Ray::Plus,
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum BinTree {
    Leaf(usize),
    Node(Box<BinTree>, Box<BinTree>),
}

impl BinTree {
    fn all_trees(start: usize, end: usize) -> Vec<Self> {
        if end - start == 1 {
            return vec![Self::Leaf(start)];
        }
        let mut out = Vec::new();
        for split in (start + 1)..end {
            let lefts = Self::all_trees(start, split);
            let rights = Self::all_trees(split, end);
            for l in &lefts {
                for r in &rights {
                    out.push(Self::Node(Box::new(l.clone()), Box::new(r.clone())));
                }
            }
        }
        out
    }

    fn format_word(&self, leaves: &[Ray; 6], outer: bool) -> String {
        match self {
            Self::Leaf(i) => leaves[*i].letter().to_string(),
            Self::Node(l, r) => {
                let inner = format!(
                    "{} + {}",
                    l.format_word(leaves, false),
                    r.format_word(leaves, false)
                );
                if outer { inner } else { format!("({inner})") }
            }
        }
    }

    fn eval(&self, leaves: &[Ray; 6]) -> ThreeRayValue {
        match self {
            Self::Leaf(i) => ThreeRayValue::unit(leaves[*i]),
            Self::Node(l, r) => add_three_ray(l.eval(leaves), r.eval(leaves))
                .expect("6 unit tokens cannot overflow u64"),
        }
    }

    /// All binary trees reachable by exactly one associativity rotation at an internal node.
    fn one_step_rotations(&self) -> Vec<Self> {
        let mut out = Vec::new();
        self.collect_rotations(&mut out);
        out
    }

    fn collect_rotations(&self, out: &mut Vec<Self>) {
        let Self::Node(l, r) = self else {
            return;
        };
        // Right rotation: ((a + b) + c) -> (a + (b + c))
        if let Self::Node(ll, lr) = l.as_ref() {
            out.push(Self::Node(
                ll.clone(),
                Box::new(Self::Node(lr.clone(), r.clone())),
            ));
        }
        // Left rotation: (a + (b + c)) -> ((a + b) + c)
        if let Self::Node(rl, rr) = r.as_ref() {
            out.push(Self::Node(
                Box::new(Self::Node(l.clone(), rl.clone())),
                rr.clone(),
            ));
        }
        for sub_l in l.one_step_rotations() {
            out.push(Self::Node(Box::new(sub_l), r.clone()));
        }
        for sub_r in r.one_step_rotations() {
            out.push(Self::Node(l.clone(), Box::new(sub_r)));
        }
    }
}

/// Metadata for one of the 42 parenthesizations in the 6-term associahedron.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssociahedronNode {
    /// Canonical node index `0..42`.
    pub index: usize,
    /// Parenthesization expression over `A`, `B`, `C`.
    pub expression: String,
    /// Evaluated three-ray result.
    pub value: ThreeRayValue,
    /// Four single-rotation neighbor indices.
    pub neighbors: [usize; 4],
}

/// Exact 42-node / 84-edge associahedron graph over a 6-term word.
#[derive(Debug, Clone)]
pub struct AssociahedronGraph {
    /// Which word is being parenthesized.
    pub word: WordKind,
    /// All 42 canonical parenthesization nodes.
    pub nodes: Vec<AssociahedronNode>,
    /// All 84 undirected rotation edges `(u, v)` with `u < v`.
    pub edges: Vec<(usize, usize)>,
}

impl AssociahedronGraph {
    /// Build the exact 42-node / 84-edge graph for `word`.
    #[must_use]
    pub fn build(word: WordKind) -> Self {
        let trees = BinTree::all_trees(0, 6);
        debug_assert_eq!(trees.len(), ASSOCIAHEDRON_NODE_COUNT);
        let leaves = word.leaves();
        let exprs: Vec<String> = trees.iter().map(|t| t.format_word(&leaves, true)).collect();
        let mut nodes = Vec::with_capacity(trees.len());
        let mut edges = Vec::with_capacity(ASSOCIAHEDRON_EDGE_COUNT);

        for (i, tree) in trees.iter().enumerate() {
            let rotated = tree.one_step_rotations();
            let mut neigh_ids = [0usize; 4];
            debug_assert_eq!(rotated.len(), 4);
            for (slot, neighbor) in rotated.iter().enumerate() {
                let id = trees
                    .iter()
                    .position(|candidate| candidate == neighbor)
                    .expect("rotation produces a valid 6-leaf tree");
                neigh_ids[slot] = id;
                if i < id {
                    edges.push((i, id));
                }
            }
            neigh_ids.sort_unstable();
            nodes.push(AssociahedronNode {
                index: i,
                expression: exprs[i].clone(),
                value: tree.eval(&leaves),
                neighbors: neigh_ids,
            });
        }
        debug_assert_eq!(edges.len(), ASSOCIAHEDRON_EDGE_COUNT);
        Self { word, nodes, edges }
    }

    /// Breadth-first check that all 42 parenthesizations form a single connected component.
    #[must_use]
    pub fn is_connected(&self) -> bool {
        let mut seen = [false; ASSOCIAHEDRON_NODE_COUNT];
        let mut queue = VecDeque::new();
        seen[0] = true;
        queue.push_back(0usize);
        let mut count = 0usize;
        while let Some(u) = queue.pop_front() {
            count += 1;
            for &v in &self.nodes[u].neighbors {
                if !seen[v] {
                    seen[v] = true;
                    queue.push_back(v);
                }
            }
        }
        count == ASSOCIAHEDRON_NODE_COUNT
    }
}

/// Interactive challenge state over the 42-tree associahedron.
///
/// The full graph structure stays hidden until all 42 parenthesizations are
/// visited or the player explicitly unlocks post-play reveal.
#[derive(Debug, Clone)]
pub struct AssociahedronChallenge {
    graph: AssociahedronGraph,
    current: usize,
    visited: [bool; ASSOCIAHEDRON_NODE_COUNT],
    undo: Vec<usize>,
    revealed: bool,
}

impl AssociahedronChallenge {
    /// Start at canonical tree 0 (`A + ...`) on `word`.
    #[must_use]
    pub fn new(word: WordKind) -> Self {
        let mut visited = [false; ASSOCIAHEDRON_NODE_COUNT];
        visited[0] = true;
        Self {
            graph: AssociahedronGraph::build(word),
            current: 0,
            visited,
            undo: Vec::new(),
            revealed: false,
        }
    }

    /// Underlying associahedron word.
    #[must_use]
    pub const fn word(&self) -> WordKind {
        self.graph.word
    }

    /// Current tree index (`0..42`).
    #[must_use]
    pub const fn current_tree(&self) -> usize {
        self.current
    }

    /// Current parenthesized expression.
    #[must_use]
    pub fn current_expression(&self) -> &str {
        &self.graph.nodes[self.current].expression
    }

    /// Current three-ray evaluated value.
    #[must_use]
    pub fn current_value(&self) -> ThreeRayValue {
        self.graph.nodes[self.current].value
    }

    /// Four adjacent parenthesization node indices.
    #[must_use]
    pub fn neighbors(&self) -> [usize; 4] {
        self.graph.nodes[self.current].neighbors
    }

    /// Rotate to one of the four adjacent parenthesizations.
    pub fn rotate_to(&mut self, next: usize) -> Result<(), PleccativeError> {
        if next >= ASSOCIAHEDRON_NODE_COUNT || !self.neighbors().contains(&next) {
            return Err(PleccativeError::InvalidTreeStep);
        }
        if self.undo.len() < 256 {
            self.undo.push(self.current);
        }
        self.current = next;
        self.visited[next] = true;
        Ok(())
    }

    /// Undo the previous rotation.
    pub fn undo(&mut self) -> Result<(), PleccativeError> {
        let prev = self.undo.pop().ok_or(PleccativeError::NothingToUndo)?;
        self.current = prev;
        Ok(())
    }

    /// Count of distinct parenthesizations visited so far (`1..=42`).
    #[must_use]
    pub fn visited_count(&self) -> usize {
        self.visited.iter().filter(|&&v| v).count()
    }

    /// Distinct evaluated three-ray outcomes encountered among visited trees.
    #[must_use]
    pub fn distinct_values_seen(&self) -> Vec<ThreeRayValue> {
        let mut seen = Vec::new();
        for (i, &is_visited) in self.visited.iter().enumerate() {
            if is_visited {
                let val = self.graph.nodes[i].value;
                if !seen.contains(&val) {
                    seen.push(val);
                }
            }
        }
        seen
    }

    /// Reveal full 42-node / 84-edge graph metadata explicitly post-play.
    pub fn reveal(&mut self) {
        self.revealed = true;
    }

    /// Whether the full graph summary is currently unlocked.
    #[must_use]
    pub fn is_graph_revealed(&self) -> bool {
        self.revealed || self.visited_count() == ASSOCIAHEDRON_NODE_COUNT
    }

    /// Return the full associahedron graph only once completed or explicitly revealed.
    #[must_use]
    pub fn revealed_graph(&self) -> Option<&AssociahedronGraph> {
        self.is_graph_revealed().then_some(&self.graph)
    }

    /// Visited bitmask as `u64` (`bits 0..42`).
    #[must_use]
    pub fn visited_mask(&self) -> u64 {
        let mut mask = 0u64;
        for (i, &v) in self.visited.iter().enumerate() {
            if v {
                mask |= 1u64 << i;
            }
        }
        mask
    }

    /// Check visited flag for node `index`.
    #[must_use]
    pub fn is_visited(&self, index: usize) -> bool {
        index < ASSOCIAHEDRON_NODE_COUNT && self.visited[index]
    }
}

/// The five acts of Pleccative Play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PleccativeAct {
    /// Act 1: Weights on three rays (`+`, `-`, `P`), cancellation & ties.
    TheThirdRay = 1,
    /// Act 2: Locked three tokens, moving parentheses (`-3 + 5 + P4` -> `P2` vs `-2`).
    TheParenthesisSplit = 2,
    /// Act 3: Rotational multiplication (`-` = 120-deg turn) distributes over `+`.
    TheRotationDial = 3,
    /// Act 4: Explicit switch to the unfolded Eisenstein plane `Z[omega]`.
    UnfoldThePlane = 4,
    /// Act 5: Replayable rule workshop & hidden 42-tree associahedron challenge.
    RuleWorkshop = 5,
}

impl PleccativeAct {
    /// All five acts in sequence.
    pub const ALL: [Self; 5] = [
        Self::TheThirdRay,
        Self::TheParenthesisSplit,
        Self::TheRotationDial,
        Self::UnfoldThePlane,
        Self::RuleWorkshop,
    ];

    /// Construct from 1-based act number.
    pub fn from_number(n: u8) -> Result<Self, PleccativeError> {
        match n {
            1 => Ok(Self::TheThirdRay),
            2 => Ok(Self::TheParenthesisSplit),
            3 => Ok(Self::TheRotationDial),
            4 => Ok(Self::UnfoldThePlane),
            5 => Ok(Self::RuleWorkshop),
            other => Err(PleccativeError::InvalidAct(other)),
        }
    }

    /// 1-based act number (`1..=5`).
    #[must_use]
    pub const fn number(self) -> u8 {
        self as u8
    }

    /// Concise title.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::TheThirdRay => "Act 1: The Third Ray",
            Self::TheParenthesisSplit => "Act 2: The Parenthesis Split",
            Self::TheRotationDial => "Act 3: The Rotation Dial",
            Self::UnfoldThePlane => "Act 4: Unfold the Plane",
            Self::RuleWorkshop => "Act 5: Rule Workshop & 42-Tree Walk",
        }
    }

    /// What the player does and what the room reveals.
    #[must_use]
    pub const fn summary(self) -> &'static str {
        match self {
            Self::TheThirdRay => {
                "Put weights on three rays around zero: same rays add, distinct rays cancel by magnitude, ties vanish to 0."
            }
            Self::TheParenthesisSplit => {
                "Lock token order and move only the parentheses: (-3 + 5) + P4 gives P2, while -3 + (5 + P4) gives -2; for A, B, C you get C and A."
            }
            Self::TheRotationDial => {
                "Multiply by a unit on another ray: direction indices add mod 3 (- is a 120-degree turn) and lengths multiply, distributing over three-ray addition."
            }
            Self::UnfoldThePlane => {
                "Switch explicitly to ordinary vector addition on the Eisenstein lattice Z[omega] (1 + w + w^2 = 0): both groupings now land on the same point."
            }
            Self::RuleWorkshop => {
                "Explore all 42 parenthesizations and 84 rotations of A B C A B C or B C A B C A, and export a versioned NUMINOUS_PLECCATIVE 1 capsule."
            }
        }
    }
}

/// Hypothesis options for Act 3's prompt ("What's the ridiculous third option?").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThirdOptionGuess {
    /// Two non-zero numbers cancel cleanly only when paired in a third symmetric ray.
    ThirdRay,
    /// Only ordinary zero exists between plus and minus.
    Zero,
    /// Swap direction instead of rotating mod 3.
    Swap,
}

impl ThirdOptionGuess {
    /// Parse `"third_ray"`, `"zero"`, or `"swap"`.
    pub fn parse(raw: &str) -> Result<Self, PleccativeError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "third_ray" | "third-ray" | "third" | "p" => Ok(Self::ThirdRay),
            "zero" | "0" => Ok(Self::Zero),
            "swap" => Ok(Self::Swap),
            other => Err(PleccativeError::InvalidToken(other.to_string())),
        }
    }

    /// Canonical identifier.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::ThirdRay => "third_ray",
            Self::Zero => "zero",
            Self::Swap => "swap",
        }
    }
}

/// Complete stateless/interactive Pleccative Play session.
#[derive(Debug, Clone)]
pub struct PleccativeSession {
    /// Active act (`1..=5`).
    pub act: PleccativeAct,
    /// Pairwise Act 1 inputs (`x` and `y`).
    pub pair: (ThreeRayValue, ThreeRayValue),
    /// Locked three-token sequence for Acts 2-4.
    pub tokens: [ThreeRayValue; 3],
    /// Act 3 rotation multiplier dial.
    pub dial: ThreeRayValue,
    /// Optional Act 3 guess recorded without grading gate.
    pub third_option_guess: Option<ThirdOptionGuess>,
    /// Whether Act 4 Eisenstein plane mode is active.
    pub plane_mode: bool,
    /// Act 5 42-tree challenge state.
    pub challenge: AssociahedronChallenge,
}

impl Default for PleccativeSession {
    fn default() -> Self {
        Self::new()
    }
}

impl PleccativeSession {
    /// Open at Act 1 with canonical demonstration values.
    #[must_use]
    pub fn new() -> Self {
        Self {
            act: PleccativeAct::TheThirdRay,
            pair: (
                ThreeRayValue::new(Ray::Minus, 3),
                ThreeRayValue::new(Ray::Plus, 5),
            ),
            tokens: GroupingComparison::default_split_tokens(),
            dial: ThreeRayValue::unit(Ray::Minus),
            third_option_guess: None,
            plane_mode: false,
            challenge: AssociahedronChallenge::new(WordKind::AbcAbc),
        }
    }

    /// Move to another act (`1..=5`), syncing plane mode when entering Act 4.
    pub fn set_act(&mut self, act: PleccativeAct) {
        self.act = act;
        if act == PleccativeAct::UnfoldThePlane {
            self.plane_mode = true;
        }
    }

    /// Current pairwise result for Act 1.
    pub fn pair_sum(&self) -> Result<ThreeRayValue, PleccativeError> {
        add_three_ray(self.pair.0, self.pair.1)
    }

    /// Current grouping comparison for Acts 2 and 4.
    pub fn grouping(&self) -> Result<GroupingComparison, PleccativeError> {
        GroupingComparison::evaluate(self.tokens)
    }

    /// Act 3 rotated comparison checking distributivity `d * (t0 + t1) == (d*t0) + (d*t1)`.
    pub fn rotated_grouping(&self) -> Result<(GroupingComparison, bool), PleccativeError> {
        let rotated = [
            mul_three_ray(self.dial, self.tokens[0])?,
            mul_three_ray(self.dial, self.tokens[1])?,
            mul_three_ray(self.dial, self.tokens[2])?,
        ];
        let base_mid = add_three_ray(self.tokens[0], self.tokens[1])?;
        let scaled_sum = mul_three_ray(self.dial, base_mid)?;
        let comp = GroupingComparison::evaluate(rotated)?;
        let distributes = scaled_sum == comp.left_mid;
        Ok((comp, distributes))
    }

    /// Encode portable replay capsule (`NUMINOUS_PLECCATIVE 1`).
    #[must_use]
    pub fn encode_capsule(&self) -> String {
        let guess = self.third_option_guess.map_or("none", ThirdOptionGuess::id);
        let plane = u8::from(self.plane_mode);
        let revealed = u8::from(self.challenge.revealed);
        let mask = self.challenge.visited_mask();
        format!(
            "{PLECCATIVE_CAPSULE_HEADER}\n\
             act={}\n\
             pair={},{}\n\
             tokens={},{},{}\n\
             dial={}\n\
             guess={guess}\n\
             plane={plane}\n\
             word={}\n\
             tree={}\n\
             visited_mask={mask:011x}\n\
             revealed={revealed}\n",
            self.act.number(),
            self.pair.0,
            self.pair.1,
            self.tokens[0],
            self.tokens[1],
            self.tokens[2],
            self.dial,
            self.challenge.word().id(),
            self.challenge.current_tree(),
        )
    }

    /// Decode and strictly validate a `NUMINOUS_PLECCATIVE 1` capsule.
    pub fn decode_capsule(raw: &str) -> Result<Self, PleccativeError> {
        if raw.len() > MAX_PLECCATIVE_CAPSULE_BYTES {
            return Err(PleccativeError::InvalidCapsule(
                "capsule exceeds maximum byte length".into(),
            ));
        }
        let mut lines = raw.lines().filter(|l| !l.trim().is_empty());
        let Some(header) = lines.next() else {
            return Err(PleccativeError::InvalidCapsule("missing header".into()));
        };
        if header.trim() != PLECCATIVE_CAPSULE_HEADER {
            return Err(PleccativeError::InvalidCapsule(
                "unsupported capsule version header".into(),
            ));
        }
        let mut session = Self::new();
        let mut seen_word = WordKind::AbcAbc;
        let mut tree_id = 0usize;
        let mut visited_mask = 1u64;
        let mut revealed = false;

        for line in lines {
            let (key, val) = line.split_once('=').ok_or_else(|| {
                PleccativeError::InvalidCapsule(format!("malformed line '{line}'"))
            })?;
            match key.trim() {
                "act" => {
                    let n = val
                        .trim()
                        .parse::<u8>()
                        .map_err(|_| PleccativeError::InvalidAct(0))?;
                    session.act = PleccativeAct::from_number(n)?;
                }
                "pair" => {
                    let parts: Vec<&str> = val.split(',').collect();
                    if parts.len() != 2 {
                        return Err(PleccativeError::InvalidCapsule("pair needs 2 items".into()));
                    }
                    session.pair = (
                        ThreeRayValue::parse(parts[0])?,
                        ThreeRayValue::parse(parts[1])?,
                    );
                }
                "tokens" => {
                    let parts: Vec<&str> = val.split(',').collect();
                    if parts.len() != 3 {
                        return Err(PleccativeError::InvalidCapsule(
                            "tokens needs 3 items".into(),
                        ));
                    }
                    session.tokens = [
                        ThreeRayValue::parse(parts[0])?,
                        ThreeRayValue::parse(parts[1])?,
                        ThreeRayValue::parse(parts[2])?,
                    ];
                }
                "dial" => {
                    session.dial = ThreeRayValue::parse(val)?;
                }
                "guess" => {
                    session.third_option_guess = if val.trim() == "none" {
                        None
                    } else {
                        Some(ThirdOptionGuess::parse(val)?)
                    };
                }
                "plane" => {
                    session.plane_mode = match val.trim() {
                        "0" => false,
                        "1" => true,
                        _ => {
                            return Err(PleccativeError::InvalidCapsule(
                                "plane must be 0 or 1".into(),
                            ));
                        }
                    };
                }
                "word" => {
                    seen_word = WordKind::parse(val)?;
                }
                "tree" => {
                    tree_id = val
                        .trim()
                        .parse::<usize>()
                        .ok()
                        .filter(|&n| n < ASSOCIAHEDRON_NODE_COUNT)
                        .ok_or_else(|| {
                            PleccativeError::InvalidCapsule("tree index out of 0..42".into())
                        })?;
                }
                "visited_mask" => {
                    visited_mask = u64::from_str_radix(val.trim(), 16).map_err(|_| {
                        PleccativeError::InvalidCapsule("invalid hex visited_mask".into())
                    })?;
                    if visited_mask >= (1u64 << ASSOCIAHEDRON_NODE_COUNT) {
                        return Err(PleccativeError::InvalidCapsule(
                            "visited_mask sets bits above node 41".into(),
                        ));
                    }
                }
                "revealed" => {
                    revealed = match val.trim() {
                        "0" => false,
                        "1" => true,
                        _ => {
                            return Err(PleccativeError::InvalidCapsule(
                                "revealed must be 0 or 1".into(),
                            ));
                        }
                    };
                }
                other => {
                    return Err(PleccativeError::InvalidCapsule(format!(
                        "unknown key '{other}'"
                    )));
                }
            }
        }

        let mut challenge = AssociahedronChallenge::new(seen_word);
        challenge.current = tree_id;
        for (i, slot) in challenge.visited.iter_mut().enumerate() {
            *slot = (visited_mask & (1u64 << i)) != 0 || i == tree_id;
        }
        challenge.revealed = revealed;
        session.challenge = challenge;
        Ok(session)
    }
}

/// Deterministic `NO_COLOR`-safe rendering of `session` onto `surface`.
pub fn render_pleccative(session: &PleccativeSession, surface: &mut dyn Surface) {
    let (w, h) = surface.draw_bounds();
    if w < 12 || h < 8 {
        return;
    }
    let cx = (w / 2) as i32;
    let cy = (h / 2) as i32;
    let radius = ((w.min(h) as f64) * 0.34).max(3.0);

    // Draw the three 120-degree rays (+ right, - upper-left, P lower-left).
    for (ray, mark) in [(Ray::Plus, '*'), (Ray::Minus, '+'), (Ray::Plec, '~')] {
        let ang = ray.angle_rad();
        let ex = cx + (radius * crate::fmath::cos(ang)).round() as i32;
        let ey = cy - (radius * crate::fmath::sin(ang)).round() as i32;
        surface.line(cx, cy, ex, ey, mark);
    }

    if session.plane_mode {
        // Draw unfolded triangular Eisenstein lattice spokes in Z[omega].
        let step = (radius / 3.0).max(2.0);
        for du in -2i32..=2 {
            for dv in -2i32..=2 {
                let pt = Eisenstein {
                    re: i64::from(du),
                    im: i64::from(dv),
                };
                let (ux, uy) = pt.cartesian();
                let px = cx + (ux * step).round() as i32;
                let py = cy - (uy * step).round() as i32;
                surface.plot(px, py, '.');
            }
        }
        if let Ok(comp) = session.grouping() {
            let step = (radius / 4.0).max(1.5);
            let (ux, uy) = comp.plane_result.cartesian();
            let px = (cx + (ux * step).round() as i32).clamp(1, w as i32 - 2);
            let py = (cy - (uy * step).round() as i32).clamp(1, h as i32 - 2);
            surface.line(cx, cy, px, py, '#');
            surface.plot(px, py, '#');
        }
    } else if let Ok(comp) = session.grouping() {
        let plot_ray = |s: &mut dyn Surface, val: ThreeRayValue, glyph: char| match val {
            ThreeRayValue::Zero => s.plot(cx, cy, glyph),
            ThreeRayValue::OnRay { ray, mag } => {
                let r = (radius * (mag.min(8) as f64 / 8.0)).max(2.0);
                let px = cx + (r * crate::fmath::cos(ray.angle_rad())).round() as i32;
                let py = cy - (r * crate::fmath::sin(ray.angle_rad())).round() as i32;
                s.plot(px, py, glyph);
                s.line(cx, cy, px, py, glyph);
            }
        };
        plot_ray(surface, comp.left_result, 'L');
        plot_ray(surface, comp.right_result, 'R');
        surface.plot(cx, cy, '0');
    }

    if w >= 36 && h >= 18 {
        let header = format!(
            "PLECCATIVE ACT {} {}",
            session.act.number(),
            if session.plane_mode {
                "Z[W] PLANE"
            } else {
                "3-RAY"
            }
        );
        font::draw_text(surface, &header, 2, 1, 1, '#');
        if let Ok(comp) = session.grouping() {
            let summary = if session.plane_mode {
                format!("Z[W] BOTH={}", comp.plane_result.label())
            } else {
                format!("L={} R={}", comp.left_result, comp.right_result)
            };
            font::draw_text(surface, &summary, 2, (h as i32 - 9).max(9), 1, '#');
        }
    }
}

/// Audible pitch reflection of Pleccative Play (two split voices in 3-ray mode;
/// converging unison in unfolded Eisenstein mode).
#[must_use]
pub fn pleccative_sound(session: &PleccativeSession) -> SoundSpec {
    let base = 220.0_f32;
    let freq_for = |val: ThreeRayValue| -> f32 {
        match val {
            ThreeRayValue::Zero => base,
            ThreeRayValue::OnRay { ray, mag } => {
                let interval = match ray {
                    Ray::Plus => 1.0_f32,
                    Ray::Minus => 1.25_f32, // 120-deg major third
                    Ray::Plec => 1.5_f32,   // 240-deg fifth
                };
                let step = 1.0 + ((mag.min(8) as f32) - 1.0) * 0.04;
                base * interval * step
            }
        }
    };
    let notes = if session.plane_mode {
        let norm = session
            .grouping()
            .ok()
            .map(|c| {
                ((c.plane_result.re * c.plane_result.re - c.plane_result.re * c.plane_result.im
                    + c.plane_result.im * c.plane_result.im)
                    .abs() as f32)
                    .sqrt()
            })
            .unwrap_or(1.0);
        let plane_hz = (base * (1.0 + norm.min(6.0) * 0.125)).clamp(110.0, 880.0);
        vec![
            Note {
                freq: base,
                start: 0.0,
                dur: 0.35,
                amp: 0.18,
            },
            Note {
                freq: plane_hz,
                start: 0.15,
                dur: 0.45,
                amp: 0.20,
            },
            Note {
                freq: plane_hz,
                start: 0.65,
                dur: 0.55,
                amp: 0.22,
            },
        ]
    } else if let Ok(comp) = session.grouping() {
        vec![
            Note {
                freq: freq_for(comp.left_mid),
                start: 0.0,
                dur: 0.25,
                amp: 0.16,
            },
            Note {
                freq: freq_for(comp.left_result),
                start: 0.28,
                dur: 0.40,
                amp: 0.22,
            },
            Note {
                freq: freq_for(comp.right_mid),
                start: 0.72,
                dur: 0.25,
                amp: 0.16,
            },
            Note {
                freq: freq_for(comp.right_result),
                start: 1.00,
                dur: 0.45,
                amp: 0.22,
            },
        ]
    } else {
        vec![Note {
            freq: base,
            start: 0.0,
            dur: 0.3,
            amp: 0.15,
        }]
    };
    let duration = notes
        .iter()
        .map(|n| n.start + n.dur)
        .fold(0.5_f32, f32::max);
    SoundSpec { duration, notes }
}

/// Finite 10-element test domain: `{0}` union `{+, -, P} x {1, 2, 3}` (`10^3 = 1000` triples).
#[must_use]
pub fn bounded_test_domain() -> [ThreeRayValue; 10] {
    [
        ThreeRayValue::Zero,
        ThreeRayValue::new(Ray::Plus, 1),
        ThreeRayValue::new(Ray::Plus, 2),
        ThreeRayValue::new(Ray::Plus, 3),
        ThreeRayValue::new(Ray::Minus, 1),
        ThreeRayValue::new(Ray::Minus, 2),
        ThreeRayValue::new(Ray::Minus, 3),
        ThreeRayValue::new(Ray::Plec, 1),
        ThreeRayValue::new(Ray::Plec, 2),
        ThreeRayValue::new(Ray::Plec, 3),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::Canvas;

    /// Independent hand-authored cancellation table for all 100 pairs of [`bounded_test_domain`].
    fn reference_table_add(a: ThreeRayValue, b: ThreeRayValue) -> ThreeRayValue {
        const DOM: [ThreeRayValue; 10] = [
            ThreeRayValue::Zero,
            ThreeRayValue::OnRay {
                ray: Ray::Plus,
                mag: 1,
            },
            ThreeRayValue::OnRay {
                ray: Ray::Plus,
                mag: 2,
            },
            ThreeRayValue::OnRay {
                ray: Ray::Plus,
                mag: 3,
            },
            ThreeRayValue::OnRay {
                ray: Ray::Minus,
                mag: 1,
            },
            ThreeRayValue::OnRay {
                ray: Ray::Minus,
                mag: 2,
            },
            ThreeRayValue::OnRay {
                ray: Ray::Minus,
                mag: 3,
            },
            ThreeRayValue::OnRay {
                ray: Ray::Plec,
                mag: 1,
            },
            ThreeRayValue::OnRay {
                ray: Ray::Plec,
                mag: 2,
            },
            ThreeRayValue::OnRay {
                ray: Ray::Plec,
                mag: 3,
            },
        ];
        // Rows/cols match DOM[0..10]: 0, +1, +2, +3, -1, -2, -3, P1, P2, P3
        let row = DOM
            .iter()
            .position(|&x| x == a)
            .expect("in 10-element domain");
        let col = DOM
            .iter()
            .position(|&x| x == b)
            .expect("in 10-element domain");
        let table: [[&str; 10]; 10] = [
            ["0", "+1", "+2", "+3", "-1", "-2", "-3", "P1", "P2", "P3"],
            ["+1", "+2", "+3", "+4", "0", "-1", "-2", "0", "P1", "P2"],
            ["+2", "+3", "+4", "+5", "+1", "0", "-1", "+1", "0", "P1"],
            ["+3", "+4", "+5", "+6", "+2", "+1", "0", "+2", "+1", "0"],
            ["-1", "0", "+1", "+2", "-2", "-3", "-4", "0", "P1", "P2"],
            ["-2", "-1", "0", "+1", "-3", "-4", "-5", "-1", "0", "P1"],
            ["-3", "-2", "-1", "0", "-4", "-5", "-6", "-2", "-1", "0"],
            ["P1", "0", "+1", "+2", "0", "-1", "-2", "P2", "P3", "P4"],
            ["P2", "P1", "0", "+1", "P1", "0", "-1", "P3", "P4", "P5"],
            ["P3", "P2", "P1", "0", "P2", "P1", "0", "P4", "P5", "P6"],
        ];
        ThreeRayValue::parse(table[row][col]).expect("valid table entry")
    }

    #[test]
    fn three_ray_table_and_all_1000_triples_oracle() {
        let domain = bounded_test_domain();
        for &x in &domain {
            for &y in &domain {
                let got = add_three_ray(x, y).unwrap();
                let want = reference_table_add(x, y);
                assert_eq!(got, want, "table mismatch for {x} + {y}");
                assert_eq!(got, add_three_ray(y, x).unwrap(), "commutativity failed");
            }
        }
        let mut triples = 0usize;
        for &x in &domain {
            for &y in &domain {
                for &z in &domain {
                    triples += 1;
                    // Rotational multiplication is associative: (x * y) * z == x * (y * z).
                    let xy_z = mul_three_ray(mul_three_ray(x, y).unwrap(), z).unwrap();
                    let x_yz = mul_three_ray(x, mul_three_ray(y, z).unwrap()).unwrap();
                    assert_eq!(xy_z, x_yz, "mul associativity failed for ({x}, {y}, {z})");

                    // Rotational multiplication distributes over three-ray addition:
                    // x * (y + z) == (x * y) + (x * z).
                    let left = mul_three_ray(x, add_three_ray(y, z).unwrap()).unwrap();
                    let right =
                        add_three_ray(mul_three_ray(x, y).unwrap(), mul_three_ray(x, z).unwrap())
                            .unwrap();
                    assert_eq!(left, right, "distributivity failed for {x} * ({y} + {z})");

                    // Eisenstein plane Z[omega] addition is associative on all 1000 triples.
                    let ex = Eisenstein::from_three_ray(x).unwrap();
                    let ey = Eisenstein::from_three_ray(y).unwrap();
                    let ez = Eisenstein::from_three_ray(z).unwrap();
                    assert_eq!(
                        ex.checked_add(ey).unwrap().checked_add(ez).unwrap(),
                        ex.checked_add(ey.checked_add(ez).unwrap()).unwrap()
                    );
                }
            }
        }
        assert_eq!(triples, 1000);
    }

    #[test]
    fn canonical_splits_and_negative_controls_behave_honestly() {
        // #544 Act 2 witness 1: -3 + 5 + P4 -> P2 vs -2.
        let demo =
            GroupingComparison::evaluate(GroupingComparison::default_split_tokens()).unwrap();
        assert_eq!(demo.left_mid, ThreeRayValue::new(Ray::Plus, 2));
        assert_eq!(demo.left_result, ThreeRayValue::new(Ray::Plec, 2));
        assert_eq!(demo.right_mid, ThreeRayValue::new(Ray::Plus, 1));
        assert_eq!(demo.right_result, ThreeRayValue::new(Ray::Minus, 2));
        assert!(demo.splits);
        // Unfolded Eisenstein plane merges both groupings on 1 + w + w^2 = 0:
        // (0,3) + (5,0) + (-4,-4) = (1, -1).
        assert_eq!(demo.plane_result, Eisenstein { re: 1, im: -1 });

        // #544 Act 2 witness 2: A, B, C -> (C, A) vs Eisenstein 0.
        let abc = GroupingComparison::evaluate(GroupingComparison::unit_rays_tokens()).unwrap();
        assert_eq!(abc.left_mid, ThreeRayValue::Zero);
        assert_eq!(abc.left_result, ThreeRayValue::unit(Ray::Plec));
        assert_eq!(abc.right_mid, ThreeRayValue::Zero);
        assert_eq!(abc.right_result, ThreeRayValue::unit(Ray::Plus));
        assert!(abc.splits);
        assert_eq!(abc.plane_result, Eisenstein::ZERO);

        // Checked overflow negative control.
        let huge = ThreeRayValue::new(Ray::Plus, u64::MAX);
        assert_eq!(
            add_three_ray(huge, ThreeRayValue::unit(Ray::Plus)),
            Err(PleccativeError::Overflow)
        );
        assert_eq!(
            mul_three_ray(huge, ThreeRayValue::new(Ray::Minus, 2)),
            Err(PleccativeError::Overflow)
        );
        assert!(ThreeRayValue::parse("not-a-ray").is_err());

        // Corrupted rule negative control: replacing A + B with P1 breaks the table oracle.
        let corrupted = ThreeRayValue::unit(Ray::Plec);
        assert_ne!(
            corrupted,
            reference_table_add(
                ThreeRayValue::unit(Ray::Plus),
                ThreeRayValue::unit(Ray::Minus)
            )
        );
    }

    #[test]
    fn associahedron_has_42_trees_84_edges_is_connected_and_roundtrips() {
        for word in [WordKind::AbcAbc, WordKind::BcaBca] {
            let graph = AssociahedronGraph::build(word);
            assert_eq!(graph.nodes.len(), 42);
            assert_eq!(graph.edges.len(), 84);
            assert!(
                graph.is_connected(),
                "{word:?} associahedron must be connected"
            );
            for &(u, v) in &graph.edges {
                assert!(u < v);
                assert!(graph.nodes[u].neighbors.contains(&v));
                assert!(graph.nodes[v].neighbors.contains(&u));
            }
            let values: std::collections::BTreeSet<String> = graph
                .nodes
                .iter()
                .map(|n| n.value.format_signed())
                .collect();
            assert!(
                values.len() >= 3,
                "non-associative tree yields distinct outcomes"
            );
        }

        let mut challenge = AssociahedronChallenge::new(WordKind::AbcAbc);
        assert!(!challenge.is_graph_revealed());
        assert!(challenge.revealed_graph().is_none());
        let next = challenge.neighbors()[0];
        challenge.rotate_to(next).unwrap();
        assert_eq!(challenge.current_tree(), next);
        assert_eq!(challenge.visited_count(), 2);
        // Non-adjacent self-jump rejected cleanly.
        assert_eq!(
            challenge.rotate_to(next),
            Err(PleccativeError::InvalidTreeStep)
        );
        challenge.undo().unwrap();
        assert_eq!(challenge.current_tree(), 0);
        challenge.reveal();
        assert!(challenge.is_graph_revealed());
        assert_eq!(challenge.revealed_graph().unwrap().edges.len(), 84);
    }

    #[test]
    fn capsule_roundtrip_render_and_sound_are_safe() {
        let mut session = PleccativeSession::new();
        session.set_act(PleccativeAct::TheRotationDial);
        session.third_option_guess = Some(ThirdOptionGuess::ThirdRay);
        let step = session.challenge.neighbors()[1];
        session.challenge.rotate_to(step).unwrap();
        let capsule = session.encode_capsule();
        let decoded = PleccativeSession::decode_capsule(&capsule).unwrap();
        assert_eq!(decoded.encode_capsule(), capsule);

        assert!(PleccativeSession::decode_capsule("NUMINOUS_PLECCATIVE 99\n").is_err());
        let oversized = "x".repeat(MAX_PLECCATIVE_CAPSULE_BYTES + 1);
        assert!(PleccativeSession::decode_capsule(&oversized).is_err());

        let mut empty = Canvas::new(0, 0);
        render_pleccative(&decoded, &mut empty);
        let mut small = Canvas::new(64, 24);
        render_pleccative(&decoded, &mut small);
        assert!(small.ink_count() > 0);
        let sound = pleccative_sound(&decoded);
        assert!(!sound.notes.is_empty());
        assert!(
            sound
                .notes
                .iter()
                .all(|n| n.freq.is_finite() && n.freq > 0.0)
        );
    }
}

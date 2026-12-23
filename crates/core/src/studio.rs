//! The Studio's expression engine: type a function, get a curve.
//!
//! A small, safe evaluator for single-variable expressions in `x`, the seed of
//! the creative graphing calculator (Tier 1 of the extensibility model in
//! `docs/ARCHITECTURE.md`: no arbitrary code, just math). It parses `sin(3*x) +
//! x^2/2` into an AST and evaluates it, so a plotter, a quiz, or an authored room
//! can all share one safe language. See `docs/PLAYFUL.md`.

use std::f64::consts::{E, PI};

use crate::complex::Complex;
use crate::field::{self, FieldReading, height_measure, is_real_valued, phase_measure};
use crate::sound::{Note, SoundSpec};

/// Maximum accepted Studio source length for share files and links.
pub const MAX_STUDIO_SOURCE_CHARS: usize = 512;

/// The most graph expressions one overlay program may hold.
pub const MAX_PROGRAM_EXPRS: usize = 4;

/// Marks drawn for overlay graphs, in source order.
pub const PROGRAM_MARKS: [char; MAX_PROGRAM_EXPRS] = ['#', '*', '+', 'o'];

/// Largest step count `euclid(hits, steps)` will realize. A larger request
/// is undefined rather than silently truncated.
pub const MAX_EUCLID_STEPS: usize = 64;

/// Hit mark in the pattern-text view of a 0/1 step graph.
pub const PATTERN_HIT: char = 'x';

/// Rest mark in the pattern-text view of a 0/1 step graph.
pub const PATTERN_REST: char = '.';

/// Columns in the piano-roll reading when the creation is not a step pattern.
///
/// Matches the default sung-note count so the roll is the same melody the
/// faces already play.
pub const PIANO_ROLL_COLUMNS: usize = 32;

/// Root of the Studio melody map, in Hz. A0 of the sung range; 24 semitones
/// above it is the top of that map.
const PIANO_ROLL_ROOT_HZ: f32 = 220.0;

/// Maximum editable text for one scalar formula, one labeled parametric pair,
/// or one overlay program. Each expression keeps the per-source cap above;
/// this larger bound accounts for extra expressions and their separators.
pub const MAX_STUDIO_EDITOR_CHARS: usize = MAX_STUDIO_SOURCE_CHARS * MAX_PROGRAM_EXPRS + 16;

/// Curated Formula Jam recipes shared by App Random/Auto, CLI, and MCP.
/// Random discovery draws only from this bank, never free assembly.
pub const STUDIO_RECIPES: &[&str] = &[
    "sin(a*x) + x/3",
    "sin(x) + sin(2*x)/2",
    "cos(x)*sin(a*x)",
    "abs(sin(x))",
    "x^2/12 - 1",
    "sin(x) + cos(a*x)/2",
    "sin(3*x)/3 + sin(x)",
    "cos(x + a) + x/8",
    "abs(x)/3 - cos(x)",
    "sin(a*x) * cos(x)",
    "x/4 + sin(2*x)",
    "cos(x)^2 - sin(x)^2",
    "floor(3*sin(x))/3",
    "mod(x + pi, 2*pi) - pi",
    "min(max(x, -2), 2)",
    "max(abs(x) - a, 0)",
    "euclid(3,8)",
    "pat(x..x..x.)",
    "note(\"c e g\")",
];

/// How many curated recipes the bank holds.
#[must_use]
pub fn studio_recipe_count() -> usize {
    STUDIO_RECIPES.len()
}

/// Recipe at a wrapped index (App Random cursor and MCP/CLI discovery).
#[must_use]
pub fn studio_recipe(index: u64) -> &'static str {
    let count = STUDIO_RECIPES.len() as u64;
    debug_assert!(count > 0, "recipe bank is never empty");
    STUDIO_RECIPES[(index % count) as usize]
}

/// Deterministic Auto walk: bank entry after `step` advances from `seed`.
/// Stateless stand-in for the App's dwell-and-phrase Auto set.
#[must_use]
pub fn studio_auto_recipe(seed: u64, step: u64) -> &'static str {
    studio_recipe(seed.wrapping_add(step))
}

/// One bundled Studio experiment: a titled, portable capsule with a question.
///
/// These are garage doors after a touch of math, not a lobby. The `.num`
/// documents in `docs/experiments/` remain the source; this table is how a
/// packaged player opens them without a host path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StudioExperiment {
    /// Stable id, also accepted by [`StudioCreation::from_capsule`].
    pub id: &'static str,
    /// Family this experiment belongs to, for filtered lists.
    pub family: &'static str,
    /// Capsule title, matching the bundled `.num` document.
    pub title: &'static str,
    /// One nonspoiling question to try with this creation.
    pub invitation: &'static str,
    num_file: &'static str,
}

impl StudioExperiment {
    /// Parse the bundled capsule. The documents are repository invariants.
    #[must_use]
    pub fn creation(self) -> StudioCreation {
        StudioCreation::from_num_file(self.num_file).unwrap_or_else(|error| {
            panic!(
                "bundled Studio experiment '{}' must parse: {error}",
                self.id
            )
        })
    }
}

/// Bundled Studio experiments, family by family, in the order a player should
/// meet them.
pub const STUDIO_EXPERIMENTS: &[StudioExperiment] = &[
    StudioExperiment {
        id: "full-return",
        family: "returning-home",
        title: "A full return",
        invitation: "Count how many oscillations each coordinate makes before the whole motion repeats.",
        num_file: include_str!("../../../docs/experiments/full-return.num"),
    },
    StudioExperiment {
        id: "almost-home",
        family: "returning-home",
        title: "Almost home",
        invitation: "Compare its formula with the first creation. What changed, and what would count as evidence of repetition?",
        num_file: include_str!("../../../docs/experiments/almost-home.num"),
    },
    StudioExperiment {
        id: "same-place",
        family: "returning-home",
        title: "Same place, another direction",
        invitation: "Evaluate the point at t = 0 and t = 0.5. Would you expect its next move to be the same?",
        num_file: include_str!("../../../docs/experiments/same-place.num"),
    },
    StudioExperiment {
        id: "another-ratio",
        family: "returning-home",
        title: "Another ratio",
        invitation: "Change one frequency. What would count as a return now?",
        num_file: include_str!("../../../docs/experiments/another-ratio.num"),
    },
    StudioExperiment {
        id: "circle-to-ellipse",
        family: "shape-and-scale",
        title: "Circle to ellipse",
        invitation: "What changes between a = 1 and a = 4? How wide is the shape compared with its height?",
        num_file: include_str!("../../../docs/experiments/circle-to-ellipse.num"),
    },
    StudioExperiment {
        id: "uniform-circle",
        family: "shape-and-scale",
        title: "Uniform circle",
        invitation: "Change a from 1 to 4 again. Can the mathematical size change while the fitted picture looks the same?",
        num_file: include_str!("../../../docs/experiments/uniform-circle.num"),
    },
    StudioExperiment {
        id: "simple-zero",
        family: "three-readings",
        title: "A simple zero",
        invitation: "Follow the ramp around the origin. How many times does it go around before it meets itself?",
        num_file: include_str!("../../../docs/experiments/simple-zero.num"),
    },
    StudioExperiment {
        id: "a-pole",
        family: "three-readings",
        title: "A pole",
        invitation: "Compare its formula with A simple zero. Which way does the ramp run now?",
        num_file: include_str!("../../../docs/experiments/a-pole.num"),
    },
    StudioExperiment {
        id: "the-circle",
        family: "three-readings",
        title: "The circle",
        invitation: "A marked cell is a proved crossing, not a sample. What is a blank cell entitled to claim?",
        num_file: include_str!("../../../docs/experiments/the-circle.num"),
    },
    StudioExperiment {
        id: "the-bowl",
        family: "three-readings",
        title: "The bowl",
        invitation: "This is the same formula as The circle, read as height. Where does the bowl meet nothing?",
        num_file: include_str!("../../../docs/experiments/the-bowl.num"),
    },
    StudioExperiment {
        id: "extra-knob",
        family: "named-sliders",
        title: "An extra knob",
        invitation: "Change b. What moved, and what stayed the same?",
        num_file: include_str!("../../../docs/experiments/extra-knob.num"),
    },
    StudioExperiment {
        id: "live-ratio",
        family: "named-sliders",
        title: "A live ratio",
        invitation: "Change p or q. When does the path close again?",
        num_file: include_str!("../../../docs/experiments/live-ratio.num"),
    },
    StudioExperiment {
        id: "the-parts",
        family: "overlay",
        title: "The parts",
        invitation: "Two curves share one window. Which one oscillates, and which one is shifted?",
        num_file: include_str!("../../../docs/experiments/the-parts.num"),
    },
    StudioExperiment {
        id: "the-sum",
        family: "overlay",
        title: "The sum",
        invitation: "The third curve is their sum. Where does it sit when they cancel?",
        num_file: include_str!("../../../docs/experiments/the-sum.num"),
    },
    StudioExperiment {
        id: "tresillo",
        family: "euclidean",
        title: "Tresillo",
        invitation: "Three hits among eight steps. Are they equally spaced, or only as even as eight allows?",
        num_file: include_str!("../../../docs/experiments/tresillo.num"),
    },
    StudioExperiment {
        id: "three-against-five",
        family: "euclidean",
        title: "Three against five",
        invitation: "Two patterns share eight steps. Where do three hits and five hits land together?",
        num_file: include_str!("../../../docs/experiments/three-against-five.num"),
    },
    StudioExperiment {
        id: "closing-voices",
        family: "two-voices",
        title: "Closing voices",
        invitation: "These are the two oscillators of A full return. How many cycles does each complete in this window?",
        num_file: include_str!("../../../docs/experiments/closing-voices.num"),
    },
    StudioExperiment {
        id: "shorter-window",
        family: "two-voices",
        title: "A shorter window",
        invitation: "Same oscillators as Closing voices, on a shorter window. Do these cycle counts name the period?",
        num_file: include_str!("../../../docs/experiments/shorter-window.num"),
    },
    StudioExperiment {
        id: "wandering-voices",
        family: "two-voices",
        title: "Wandering voices",
        invitation: "Compare with Closing voices. What would a common period require of both cycle counts?",
        num_file: include_str!("../../../docs/experiments/wandering-voices.num"),
    },
    StudioExperiment {
        id: "major-triad",
        family: "notes",
        title: "A major triad",
        invitation: "Three named pitches. Which intervals sit between them, and what would a fourth pitch do?",
        num_file: include_str!("../../../docs/experiments/major-triad.num"),
    },
    StudioExperiment {
        id: "octave-climb",
        family: "notes",
        title: "An octave climb",
        invitation: "The last pitch is an octave above the first. Does the climb feel like a return?",
        num_file: include_str!("../../../docs/experiments/octave-climb.num"),
    },
    StudioExperiment {
        id: "same-song",
        family: "sampling",
        title: "Same song twice",
        invitation: "Sing nine notes: both curves share every one. Then sing seventeen. Which curve is the fourth note?",
        num_file: include_str!("../../../docs/experiments/same-song.num"),
    },
];

/// Look up a bundled experiment by id, or by `experiment:<id>`.
#[must_use]
pub fn studio_experiment(id: &str) -> Option<StudioCreation> {
    studio_experiment_meta(id).map(StudioExperiment::creation)
}

/// Metadata for a bundled experiment id, or `experiment:<id>`.
#[must_use]
pub fn studio_experiment_meta(id: &str) -> Option<StudioExperiment> {
    let id = id.strip_prefix("experiment:").unwrap_or(id);
    STUDIO_EXPERIMENTS
        .iter()
        .copied()
        .find(|experiment| experiment.id == id)
}

/// Bundled experiments, optionally restricted to one family.
///
/// # Errors
/// Returns a guiding message when `family` is not a known family name.
pub fn studio_experiments_in(family: Option<&str>) -> Result<Vec<StudioExperiment>, String> {
    match family {
        None => Ok(STUDIO_EXPERIMENTS.to_vec()),
        Some(name) => {
            let listed: Vec<StudioExperiment> = STUDIO_EXPERIMENTS
                .iter()
                .copied()
                .filter(|experiment| experiment.family == name)
                .collect();
            if listed.is_empty() {
                let mut families = Vec::new();
                for experiment in STUDIO_EXPERIMENTS {
                    if !families.contains(&experiment.family) {
                        families.push(experiment.family);
                    }
                }
                Err(format!(
                    "Unknown experiment family '{name}'. Known families: {}.",
                    families.join(", ")
                ))
            } else {
                Ok(listed)
            }
        }
    }
}

/// The Studio family a catalog room offers as an optional construction.
///
/// Lissajous owns Returning home. Other rooms stay quiet rather than
/// inheriting a family they do not ask.
#[must_use]
pub fn studio_construction_family(room_id: &str) -> Option<&'static str> {
    match crate::canonical_room_id(room_id) {
        "lissajous" => Some("returning-home"),
        _ => None,
    }
}

/// First bundled experiment in a room's construction family, if it has one.
#[must_use]
pub fn first_studio_construction(room_id: &str) -> Option<StudioExperiment> {
    let family = studio_construction_family(room_id)?;
    studio_experiments_in(Some(family))
        .ok()
        .and_then(|listed| listed.into_iter().next())
}

/// The bundled experiment whose formula and window match this creation, if any.
///
/// The window is part of the identity because Closing voices and A shorter
/// window share one pair of oscillators and differ only by the interval.
#[must_use]
pub fn studio_experiment_matching(creation: &StudioCreation) -> Option<StudioExperiment> {
    STUDIO_EXPERIMENTS.iter().copied().find(|experiment| {
        let bundled = experiment.creation();
        bundled.kind() == creation.kind()
            && bundled.source() == creation.source()
            && bundled.second_source() == creation.second_source()
            && bundled.extra_sources() == creation.extra_sources()
            && bundled.reading() == creation.reading()
            && bundled.xmin() == creation.xmin()
            && bundled.xmax() == creation.xmax()
    })
}

/// Neighbor in the same family, with no wrap. `delta` is typically -1 or 1.
///
/// After the last Returning home capsule, +1 opens the first two-voices
/// overlay. That is a transfer into the next contrast, not a wrap back to
/// A full return. PageUp from Closing voices returns to Another ratio.
#[must_use]
pub fn adjacent_studio_experiment(id: &str, delta: i32) -> Option<StudioExperiment> {
    let current = studio_experiment_meta(id)?;
    let family = studio_experiments_in(Some(current.family)).ok()?;
    let index = family
        .iter()
        .position(|experiment| experiment.id == current.id)?;
    let next = i32::try_from(index).ok()?.checked_add(delta)?;
    if next < 0 {
        return quest_predecessor(current.id);
    }
    family
        .get(usize::try_from(next).ok()?)
        .copied()
        .or_else(|| quest_successor(current.id))
}

fn quest_successor(id: &str) -> Option<StudioExperiment> {
    match id {
        "another-ratio" => studio_experiment_meta("closing-voices"),
        _ => None,
    }
}

fn quest_predecessor(id: &str) -> Option<StudioExperiment> {
    match id {
        "closing-voices" => studio_experiment_meta("another-ratio"),
        _ => None,
    }
}

/// Starter path after the last Returning home contrast.
///
/// Both frequencies are 1, so the trial reads period 1. The y ratio is not
/// a spoiler; changing it is the transfer.
#[must_use]
pub fn returning_home_transfer() -> StudioCreation {
    studio_experiment("another-ratio").expect("bundled another-ratio must parse")
}

/// Whether this creation is still the unedited transfer starter.
#[must_use]
pub fn is_returning_home_transfer(creation: &StudioCreation) -> bool {
    studio_experiment_matching(creation).is_some_and(|experiment| experiment.id == "another-ratio")
}

/// Next or previous creation in a construction family walk. No wrap.
#[must_use]
pub fn adjacent_construction_creation(
    creation: &StudioCreation,
    delta: i32,
) -> Option<StudioCreation> {
    let current = studio_experiment_matching(creation)?;
    adjacent_studio_experiment(current.id, delta).map(StudioExperiment::creation)
}

/// The most characters a capsule title or author may hold.
pub const MAX_META_TEXT_CHARS: usize = 64;
/// The most characters a capsule prose credit may hold.
///
/// Wider than a title so a fork's default sentence `After {title} by {author}`
/// always fits when both identity fields are at their own cap.
pub const MAX_CREDIT_CHARS: usize = 160;
/// The most bytes a recorded parent link may hold. Well under the whole-file
/// cap so a capsule with lineage still has room for its own expression.
const MAX_DESCENDS_BYTES: usize = 4096;

/// The mathematical form carried by a Studio capsule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudioKind {
    /// One graph, `y = f(x)`.
    Graph,
    /// One planar path, `x = f(t)` and `y = g(t)`.
    Parametric,
    /// One field over the plane, `f(x, y)` or `f(z)`.
    Field,
    /// Several graphs over one window, drawn together. The first sings.
    Program,
}

impl StudioKind {
    /// Stable lowercase capsule and protocol name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Graph => "graph",
            Self::Parametric => "parametric",
            Self::Field => "field",
            Self::Program => "program",
        }
    }

    #[must_use]
    fn parse(value: &str) -> Option<Self> {
        match value {
            "graph" => Some(Self::Graph),
            "parametric" => Some(Self::Parametric),
            "field" => Some(Self::Field),
            "program" => Some(Self::Program),
            _ => None,
        }
    }
}

/// A bounded pitch map stored with a Studio creation.
///
/// `Continuous` preserves every capsule and melody from versions 1 and 2.
/// The named scales quantize the same two-octave voice to semitone classes
/// relative to A, making the musical choice portable rather than face-local.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StudioScale {
    /// Preserve the continuous pitch curve.
    #[default]
    Continuous,
    /// Twelve equal-tempered pitch classes.
    Chromatic,
    /// Major scale: 0, 2, 4, 5, 7, 9, 11.
    Major,
    /// Natural minor scale: 0, 2, 3, 5, 7, 8, 10.
    Minor,
    /// Major pentatonic scale: 0, 2, 4, 7, 9.
    Pentatonic,
}

impl StudioScale {
    /// Stable lowercase capsule and protocol name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Continuous => "continuous",
            Self::Chromatic => "chromatic",
            Self::Major => "major",
            Self::Minor => "minor",
            Self::Pentatonic => "pentatonic",
        }
    }

    /// Parse a stable scale name.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "continuous" => Some(Self::Continuous),
            "chromatic" => Some(Self::Chromatic),
            "major" => Some(Self::Major),
            "minor" => Some(Self::Minor),
            "pentatonic" => Some(Self::Pentatonic),
            _ => None,
        }
    }

    /// Next scale in the App's bounded performance cycle.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Continuous => Self::Chromatic,
            Self::Chromatic => Self::Major,
            Self::Major => Self::Minor,
            Self::Minor => Self::Pentatonic,
            Self::Pentatonic => Self::Continuous,
        }
    }
}

/// Note surfaced when a parametric remix shares its parent's sung `y(t)`.
pub const PARAMETRIC_SONG_UNCHANGED_NOTE: &str =
    "note: y(t) is unchanged from the parent, so the song is the same";

/// A shareable Studio program plus its viewing parameters. The second capsule
/// version adds identity: an optional title, author, Visual Era, and parent
/// link. The third adds one paired parametric form and a stored pitch map.
/// The fourth adds editable prose credit, the sentence a forker writes so
/// honor is not only a machine `descends` link. The fifth adds a field over
/// the plane: a second independent variable, a stored 2D window, and which
/// reading of the field the plate asserts.
///
/// The metadata is data-only, per `docs/EXTENSIBILITY.md` Tier 1: every field
/// is capped, character-whitelisted, and interpreted by trusted engine code.
/// Serialization writes the lowest header version that carries the content,
/// so a capsule without metadata stays a `NUMINOUS_STUDIO 1` file that older
/// builds keep opening.
#[derive(Debug, Clone, PartialEq)]
pub struct StudioCreation {
    source: String,
    second_source: Option<String>,
    more_sources: Vec<String>,
    xmin: f64,
    xmax: f64,
    ymin: Option<f64>,
    ymax: Option<f64>,
    a: f64,
    sliders: Vec<crate::slider::StudioSlider>,
    scale: StudioScale,
    reading: Option<FieldReading>,
    title: Option<String>,
    author: Option<String>,
    credit: Option<String>,
    era: Option<crate::era::Era>,
    descends: Option<String>,
}

impl StudioCreation {
    /// Build a validated Studio creation.
    ///
    /// # Errors
    /// Returns a message if the source is empty, too large, contains control
    /// characters, does not parse, or if the range/parameter are not finite.
    pub fn new(source: impl Into<String>, xmin: f64, xmax: f64, a: f64) -> Result<Self, String> {
        let source = source.into().trim().to_string();
        validate_share_source(&source)?;
        parse(&source)?;
        validate_share_numbers(xmin, xmax, a)?;
        Self {
            source,
            second_source: None,
            more_sources: Vec::new(),
            xmin,
            xmax,
            ymin: None,
            ymax: None,
            a,
            sliders: Vec::new(),
            scale: StudioScale::Continuous,
            reading: None,
            title: None,
            author: None,
            credit: None,
            era: None,
            descends: None,
        }
        .bind_sliders()
    }

    /// Build a validated parametric creation over one bounded parameter
    /// interval. `t` is an alias for the expression engine's single input
    /// variable, so this adds a second expression without adding a second
    /// simultaneously varying variable or any executable surface.
    ///
    /// # Errors
    /// Returns a message if either source or any shared number is invalid.
    pub fn new_parametric(
        x_source: impl Into<String>,
        y_source: impl Into<String>,
        tmin: f64,
        tmax: f64,
        a: f64,
    ) -> Result<Self, String> {
        let x_source = x_source.into().trim().to_string();
        let y_source = y_source.into().trim().to_string();
        validate_share_source(&x_source)?;
        validate_share_source(&y_source)?;
        parse(&x_source)?;
        parse(&y_source)?;
        validate_share_numbers(tmin, tmax, a)?;
        Self {
            source: x_source,
            second_source: Some(y_source),
            more_sources: Vec::new(),
            xmin: tmin,
            xmax: tmax,
            ymin: None,
            ymax: None,
            a,
            sliders: Vec::new(),
            scale: StudioScale::Continuous,
            reading: None,
            title: None,
            author: None,
            credit: None,
            era: None,
            descends: None,
        }
        .bind_sliders()
    }

    /// Build a validated field over a requested rectangle of the plane.
    ///
    /// The stored window is the rectangle the player asked for. Fitting that
    /// rectangle to a plate's cell shape happens at draw time, so a circle
    /// saved from a tall terminal cell reopens as the same mathematics on
    /// square pixels. `reading` is which proposition the plate asserts, and
    /// it is part of the artifact: a proved curve and a phase wheel of the
    /// same formula are not two skins of one creation.
    ///
    /// # Errors
    /// Returns a message if the source is invalid, the window or parameter
    /// are not finite increasing rectangles, or a zero reading is asked of a
    /// field that leaves the real line.
    pub fn new_field(
        source: impl Into<String>,
        xmin: f64,
        xmax: f64,
        ymin: f64,
        ymax: f64,
        a: f64,
        reading: FieldReading,
    ) -> Result<Self, String> {
        let source = source.into().trim().to_string();
        validate_share_source(&source)?;
        let expression = parse_field(&source)?;
        validate_share_numbers(xmin, xmax, a)?;
        validate_share_numbers(ymin, ymax, a)?;
        if reading == FieldReading::Zero && !is_real_valued(&expression) {
            return Err(
                "the zero reading needs a real-valued field; this one leaves the real line, \
                 so read its phase instead"
                    .to_string(),
            );
        }
        Self {
            source,
            second_source: None,
            more_sources: Vec::new(),
            xmin,
            xmax,
            ymin: Some(ymin),
            ymax: Some(ymax),
            a,
            sliders: Vec::new(),
            scale: StudioScale::Continuous,
            reading: Some(reading),
            title: None,
            author: None,
            credit: None,
            era: None,
            descends: None,
        }
        .bind_sliders()
    }

    /// Build an overlay program: two to [`MAX_PROGRAM_EXPRS`] graphs that share
    /// one window, knob, sliders, and scale. Every graph sings in WAV; MIDI
    /// keeps the first expression.
    ///
    /// # Errors
    /// Returns a message when the count is out of range, a part is empty or
    /// not a graph, or the window and parameter are invalid.
    pub fn new_program(
        sources: impl IntoIterator<Item = impl Into<String>>,
        xmin: f64,
        xmax: f64,
        a: f64,
    ) -> Result<Self, String> {
        let sources: Vec<String> = sources
            .into_iter()
            .map(|source| source.into().trim().to_string())
            .collect();
        let sources = validate_program_sources(sources)?;
        validate_share_numbers(xmin, xmax, a)?;
        let (source, rest) = sources.split_first().expect("validated program length");
        Self {
            source: source.clone(),
            second_source: None,
            more_sources: rest.to_vec(),
            xmin,
            xmax,
            ymin: None,
            ymax: None,
            a,
            sliders: Vec::new(),
            scale: StudioScale::Continuous,
            reading: None,
            title: None,
            author: None,
            credit: None,
            era: None,
            descends: None,
        }
        .bind_sliders()
    }

    /// Change which truth a field plate asserts, keeping the formula and window.
    ///
    /// # Errors
    /// Returns a message when this is not a field, or when the new reading
    /// cannot be asked of this expression.
    pub fn with_reading(mut self, reading: FieldReading) -> Result<Self, String> {
        if self.kind() != StudioKind::Field {
            return Err("only a field creation has a reading".to_string());
        }
        let expression = parse_field(&self.source)?;
        if reading == FieldReading::Zero && !is_real_valued(&expression) {
            return Err(
                "the zero reading needs a real-valued field; this one leaves the real line, \
                 so read its phase instead"
                    .to_string(),
            );
        }
        self.reading = Some(reading);
        Ok(self)
    }

    /// Name the creation.
    ///
    /// # Errors
    /// Returns a message when the title is empty, longer than
    /// [`MAX_META_TEXT_CHARS`], or holds anything outside printable ASCII.
    pub fn with_title(mut self, title: &str) -> Result<Self, String> {
        let title = title.trim();
        validate_meta_text("title", title)?;
        self.title = Some(title.to_string());
        Ok(self)
    }

    /// Credit the creation.
    ///
    /// # Errors
    /// The same bounds as [`Self::with_title`].
    pub fn with_author(mut self, author: &str) -> Result<Self, String> {
        let author = author.trim();
        validate_meta_text("author", author)?;
        self.author = Some(author.to_string());
        Ok(self)
    }

    /// Take the name off, leaving the creation unnamed.
    ///
    /// Deleting a name is a decision, not an error, and it needs its own
    /// verb: [`Self::with_title`] refuses an empty string, so a face that
    /// mapped "the player cleared the field" onto "no title given" would
    /// silently keep the old name on a creation whose form showed none.
    #[must_use]
    pub fn without_title(mut self) -> Self {
        self.title = None;
        self
    }

    /// Take the signature off, leaving the creation unsigned.
    #[must_use]
    pub fn without_author(mut self) -> Self {
        self.author = None;
        self
    }

    /// Record the prose credit a forker writes for the parent.
    ///
    /// # Errors
    /// Returns a message when the credit is empty, longer than
    /// [`MAX_CREDIT_CHARS`], or holds anything outside printable ASCII.
    pub fn with_credit(mut self, credit: &str) -> Result<Self, String> {
        let credit = credit.trim();
        validate_credit_text(credit)?;
        self.credit = Some(credit.to_string());
        Ok(self)
    }

    /// Take the prose credit off, leaving the machine lineage to speak alone.
    #[must_use]
    pub fn without_credit(mut self) -> Self {
        self.credit = None;
        self
    }

    /// Apply an optional prose-credit edit without storing an empty field.
    ///
    /// An omitted edit keeps the current credit, including a fork suggestion.
    /// An explicitly empty or whitespace-only edit removes it. Other text is
    /// trimmed and validated by [`Self::with_credit`]. Machine lineage remains.
    ///
    /// # Errors
    /// Returns a message when nonempty credit is longer than
    /// [`MAX_CREDIT_CHARS`] or holds anything outside printable ASCII.
    pub fn with_credit_override(self, credit: Option<&str>) -> Result<Self, String> {
        match credit {
            None => Ok(self),
            Some(credit) if credit.trim().is_empty() => Ok(self.without_credit()),
            Some(credit) => self.with_credit(credit),
        }
    }

    /// The default sentence a fork offers: `After {title} by {author}`,
    /// omitting whichever identity the parent never recorded. Empty when the
    /// parent has neither, so a nameless parent is not invented.
    #[must_use]
    pub fn fork_credit_suggestion(&self) -> Option<String> {
        match (self.title(), self.author()) {
            (Some(title), Some(author)) => Some(format!("After {title} by {author}")),
            (Some(title), None) => Some(format!("After {title}")),
            (None, Some(author)) => Some(format!("After a creation by {author}")),
            (None, None) => None,
        }
    }

    fn with_suggested_fork_credit(self, parent: &Self) -> Self {
        match parent.fork_credit_suggestion() {
            Some(credit) => self.clone().with_credit(&credit).unwrap_or(self),
            None => self,
        }
    }

    /// Make a new creation that records this one as its parent.
    ///
    /// A fork keeps the parent's window, parameter, and recorded Visual Era,
    /// but it does not inherit the parent's title or author. Those fields
    /// identify the child and are present only when the caller supplies them.
    /// It offers prose credit from the parent's identity, which the caller
    /// may replace or clear. The source is copied unless the caller provides
    /// the remix expression.
    ///
    /// # Errors
    /// Returns a message when the replacement expression, child identity, or
    /// generated parent link does not satisfy the capsule bounds.
    pub fn fork(
        &self,
        source: Option<&str>,
        title: Option<&str>,
        author: Option<&str>,
    ) -> Result<Self, String> {
        if self.kind() == StudioKind::Field {
            return self.fork_field(source, None, title, author);
        }
        let mut child = match (self.kind(), source) {
            (StudioKind::Program, None) => {
                Self::new_program(self.graph_sources(), self.xmin, self.xmax, self.a)?
            }
            (StudioKind::Program, Some(source)) => {
                program_or_graph(source, self.xmin, self.xmax, self.a)?
            }
            (StudioKind::Graph, source) => {
                Self::new(source.unwrap_or(&self.source), self.xmin, self.xmax, self.a)?
            }
            (StudioKind::Parametric, None) => Self::new_parametric(
                &self.source,
                self.second_source.as_deref().expect("parametric y"),
                self.xmin,
                self.xmax,
                self.a,
            )?,
            (StudioKind::Parametric, Some(_)) => {
                return Err("a parametric fork needs both x(t) and y(t) replacements".to_string());
            }
            (StudioKind::Field, _) => unreachable!("field fork uses fork_field"),
        };
        child = child.with_scale(self.scale);
        if let Some(era) = self.era {
            child = child.with_era(era);
        }
        if let Some(title) = title {
            child = child.with_title(title)?;
        }
        if let Some(author) = author {
            child = child.with_author(author)?;
        }
        child = child.with_suggested_fork_credit(self);
        child = child.inherit_sliders(self)?;
        child.with_descends(&self.to_link())
    }

    /// Fork a field creation, optionally replacing the formula or the reading.
    /// The requested window, parameter, and era stay with the child.
    ///
    /// # Errors
    /// Returns a message for a non-field parent, an invalid replacement, or
    /// any invalid child field.
    pub fn fork_field(
        &self,
        source: Option<&str>,
        reading: Option<FieldReading>,
        title: Option<&str>,
        author: Option<&str>,
    ) -> Result<Self, String> {
        let Some(parent_reading) = self.reading else {
            return Err("the parent is not a field".to_string());
        };
        let ymin = self
            .ymin
            .ok_or_else(|| "the parent field has no ymin".to_string())?;
        let ymax = self
            .ymax
            .ok_or_else(|| "the parent field has no ymax".to_string())?;
        let mut child = Self::new_field(
            source.unwrap_or(&self.source),
            self.xmin,
            self.xmax,
            ymin,
            ymax,
            self.a,
            reading.unwrap_or(parent_reading),
        )?;
        if let Some(era) = self.era {
            child = child.with_era(era);
        }
        if let Some(title) = title {
            child = child.with_title(title)?;
        }
        if let Some(author) = author {
            child = child.with_author(author)?;
        }
        child = child.with_suggested_fork_credit(self);
        child = child.inherit_sliders(self)?;
        child.with_descends(&self.to_link())
    }

    /// Fork a parametric creation, optionally replacing both coordinate
    /// expressions. A pair is atomic: providing only one replacement is
    /// refused rather than silently mixing a new coordinate with an old one.
    ///
    /// # Errors
    /// Returns a message for a scalar parent, a partial replacement, or any
    /// invalid child field.
    pub fn fork_parametric(
        &self,
        x_source: Option<&str>,
        y_source: Option<&str>,
        title: Option<&str>,
        author: Option<&str>,
    ) -> Result<Self, String> {
        let Some(parent_y) = self.second_source.as_deref() else {
            return Err("the parent is a graph, not a parametric pair".to_string());
        };
        let (x_source, y_source) = match (x_source, y_source) {
            (None, None) => (self.source.as_str(), parent_y),
            (Some(x_source), Some(y_source)) => (x_source, y_source),
            _ => return Err("replace both x(t) and y(t), or neither".to_string()),
        };
        let mut child = Self::new_parametric(x_source, y_source, self.xmin, self.xmax, self.a)?
            .with_scale(self.scale);
        if let Some(era) = self.era {
            child = child.with_era(era);
        }
        if let Some(title) = title {
            child = child.with_title(title)?;
        }
        if let Some(author) = author {
            child = child.with_author(author)?;
        }
        child = child.with_suggested_fork_credit(self);
        child = child.inherit_sliders(self)?;
        child.with_descends(&self.to_link())
    }

    /// Record the Visual Era the creation was made in.
    #[must_use]
    pub fn with_era(mut self, era: crate::era::Era) -> Self {
        self.era = Some(era);
        self
    }

    /// Store the pitch map used when the creation sings.
    #[must_use]
    pub fn with_scale(mut self, scale: StudioScale) -> Self {
        self.scale = scale;
        self
    }

    /// Record the creation this one descends from, as its native link.
    ///
    /// The link is validated by opening it: a parent that cannot be reopened
    /// is not lineage, it is decoration. Links themselves never carry
    /// `descends` (see [`Self::to_link`]), so validation cannot recurse.
    ///
    /// # Errors
    /// Returns a message when the link is oversized or does not describe a
    /// valid creation.
    pub fn with_descends(mut self, link: &str) -> Result<Self, String> {
        let link = link.trim();
        if link.len() > MAX_DESCENDS_BYTES {
            return Err(format!(
                "Studio descends link is too large; limit is {MAX_DESCENDS_BYTES} bytes"
            ));
        }
        // The link text itself must be line-safe: the file format is one
        // field per line, and a control byte the link parser happens to
        // tolerate would split the written line and make the saved capsule
        // unreadable by every reopen path.
        if link.chars().any(char::is_control) {
            return Err("Studio descends link cannot contain control characters".to_string());
        }
        Self::from_link(link)
            .map_err(|error| format!("Studio descends link does not reopen: {error}"))?;
        self.descends = Some(link.to_string());
        Ok(self)
    }

    /// The graph expression, or the parametric x-coordinate expression.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The parametric y-coordinate expression, when this is a pair.
    #[must_use]
    pub fn second_source(&self) -> Option<&str> {
        self.second_source.as_deref()
    }

    /// Whether `self` and `parent` are parametric creations whose sung
    /// `y(t)` melody inputs (`y(t)`, `scale`, domain, `a`, and sliders) match.
    #[must_use]
    pub fn parametric_song_unchanged_from(&self, parent: &Self) -> bool {
        self.kind() == StudioKind::Parametric
            && parent.kind() == StudioKind::Parametric
            && self.second_source() == parent.second_source()
            && self.scale == parent.scale
            && self.xmin.to_bits() == parent.xmin.to_bits()
            && self.xmax.to_bits() == parent.xmax.to_bits()
            && self.a.to_bits() == parent.a.to_bits()
            && self.sliders == parent.sliders
    }

    /// Whether this parametric creation records a parent link whose sung
    /// `y(t)` melody inputs match its own.
    #[must_use]
    pub fn parametric_parent_song_unchanged(&self) -> bool {
        self.parametric_parent_song_unchanged_with(
            self.xmin,
            self.xmax,
            self.a,
            self.scale,
            &self.sliders,
        )
    }

    /// Whether this parametric creation with effective melody settings matches
    /// its recorded parent link (`y(t)`, `scale`, domain, `a`, and sliders).
    #[must_use]
    pub fn parametric_parent_song_unchanged_with(
        &self,
        xmin: f64,
        xmax: f64,
        a: f64,
        scale: StudioScale,
        sliders: &[crate::slider::StudioSlider],
    ) -> bool {
        if self.kind() != StudioKind::Parametric {
            return false;
        }
        let Some(parent) = self.descends().and_then(|link| Self::from_link(link).ok()) else {
            return false;
        };
        parent.kind() == StudioKind::Parametric
            && self.second_source() == parent.second_source()
            && scale == parent.scale
            && xmin.to_bits() == parent.xmin.to_bits()
            && xmax.to_bits() == parent.xmax.to_bits()
            && a.to_bits() == parent.a.to_bits()
            && sliders == parent.sliders.as_slice()
    }

    /// Graph expressions in an overlay program, first-seen order. Empty when
    /// this is not a program.
    #[must_use]
    pub fn extra_sources(&self) -> &[String] {
        &self.more_sources
    }

    /// Every graph expression this creation draws, first-seen order.
    #[must_use]
    pub fn graph_sources(&self) -> Vec<String> {
        let mut sources = vec![self.source.clone()];
        sources.extend(self.more_sources.iter().cloned());
        sources
    }

    /// Whether this capsule is one graph, one parametric path, one field, or
    /// an overlay program.
    #[must_use]
    pub fn kind(&self) -> StudioKind {
        if self.reading.is_some() {
            StudioKind::Field
        } else if self.second_source.is_some() {
            StudioKind::Parametric
        } else if !self.more_sources.is_empty() {
            StudioKind::Program
        } else {
            StudioKind::Graph
        }
    }

    /// One canonical editor-facing formula label.
    #[must_use]
    pub fn editor_source(&self) -> String {
        if !self.more_sources.is_empty() {
            return self.graph_sources().join(" & ");
        }
        match &self.second_source {
            Some(y_source) => format!("x(t)={}; y(t)={y_source}", self.source),
            None => self.source.clone(),
        }
    }

    /// Lower edge of a field window, when this is a field.
    #[must_use]
    pub const fn ymin(&self) -> Option<f64> {
        self.ymin
    }

    /// Upper edge of a field window, when this is a field.
    #[must_use]
    pub const fn ymax(&self) -> Option<f64> {
        self.ymax
    }

    /// Which truth a field plate asserts, when this is a field.
    #[must_use]
    pub const fn reading(&self) -> Option<FieldReading> {
        self.reading
    }

    /// Left edge of the graph x range or parametric t range.
    #[must_use]
    pub fn xmin(&self) -> f64 {
        self.xmin
    }

    /// Right edge of the graph x range or parametric t range.
    #[must_use]
    pub fn xmax(&self) -> f64 {
        self.xmax
    }

    /// Shared value for the parameter `a`.
    #[must_use]
    pub fn a(&self) -> f64 {
        self.a
    }

    /// Named sliders this formula binds, in first-seen order.
    #[must_use]
    pub fn sliders(&self) -> &[crate::slider::StudioSlider] {
        &self.sliders
    }

    /// Replace the named sliders. Every extra identifier in the formula must
    /// be present; a name the formula does not use is refused.
    ///
    /// # Errors
    /// Returns a message when the bindings do not match the formula.
    pub fn with_sliders(
        mut self,
        sliders: Vec<crate::slider::StudioSlider>,
    ) -> Result<Self, String> {
        let names = self.collect_slider_names()?;
        self.sliders = crate::slider::bind_sliders(&names, &sliders)?;
        Ok(self)
    }

    /// Copy matching parent sliders onto this child, keeping defaults for
    /// names the parent never bound.
    fn inherit_sliders(self, parent: &Self) -> Result<Self, String> {
        let names = self.collect_slider_names()?;
        let kept: Vec<crate::slider::StudioSlider> = parent
            .sliders
            .iter()
            .filter(|slider| names.iter().any(|name| name == slider.name()))
            .cloned()
            .collect();
        self.with_sliders(kept)
    }

    fn collect_slider_names(&self) -> Result<Vec<String>, String> {
        let first = if self.kind() == StudioKind::Field {
            parse_field(&self.source)?
        } else {
            parse(&self.source)?
        };
        let mut names = crate::slider::collect_slider_names(&first);
        if let Some(second) = &self.second_source {
            for name in crate::slider::collect_slider_names(&parse(second)?) {
                if !names.iter().any(|existing| existing == &name) {
                    names.push(name);
                }
            }
        }
        for extra in &self.more_sources {
            for name in crate::slider::collect_slider_names(&parse(extra)?) {
                if !names.iter().any(|existing| existing == &name) {
                    names.push(name);
                }
            }
        }
        Ok(names)
    }

    fn bind_sliders(self) -> Result<Self, String> {
        let names = self.collect_slider_names()?;
        let sliders = crate::slider::bind_sliders(&names, &[])?;
        Ok(Self { sliders, ..self })
    }

    /// Stored musical pitch map.
    #[must_use]
    pub const fn scale(&self) -> StudioScale {
        self.scale
    }

    /// Parse this creation into its reusable graph or parametric program.
    ///
    /// # Errors
    /// Returns a parser diagnostic if a constructor invariant has regressed.
    pub fn program(&self) -> Result<StudioProgram, String> {
        StudioProgram::from_creation(self)
    }

    /// Render this exact creation as text, including a parametric path when
    /// the capsule carries two coordinate expressions, or a field plate when
    /// it carries a reading.
    /// Graphs auto-scale y; parametric paths fit both coordinates with equal
    /// physical units, including the terminal character aspect. Fields draw
    /// the stored reading over the requested window, fitted to tall cells.
    ///
    /// # Errors
    /// Returns a parser, geometry, or all-undefined diagnostic.
    pub fn plot_text(&self, width: usize, height: usize) -> Result<StudioPlot, String> {
        if self.kind() == StudioKind::Field {
            return self.plot_field_text(width, height, 0.5);
        }
        let program = self.program()?;
        plot_program_text(
            &program,
            self.xmin,
            self.xmax,
            self.a,
            &self.sliders,
            width,
            height,
        )
        .map_err(|error| error.message().to_string())
    }

    /// Render this creation onto any [`crate::surface::Surface`] (ASCII canvas
    /// or RGBA pixel raster) using the creation's stored bounds and sliders.
    ///
    /// # Errors
    /// Returns a parser, field-drawing, or sampling diagnostic.
    pub fn render_surface(&self, surface: &mut dyn crate::surface::Surface) -> Result<(), String> {
        let (width, height) = surface.draw_bounds();
        if width < 2 || height < 2 {
            return Err("need width >= 2 and height >= 2".to_string());
        }
        if self.kind() == StudioKind::Field {
            let sample_w = width.min(160);
            let sample_h = height.min(120);
            let plate = self.plot_field_text(sample_w, sample_h, surface.char_aspect())?;
            for (row, line) in plate.text.lines().enumerate() {
                let y0 = row * height / sample_h;
                let y1 = ((row + 1) * height / sample_h).max(y0 + 1);
                for (col, mark) in line.chars().enumerate() {
                    if mark == ' ' {
                        continue;
                    }
                    let x0 = col * width / sample_w;
                    let x1 = ((col + 1) * width / sample_w).max(x0 + 1);
                    for py in y0..y1.min(height) {
                        for px in x0..x1.min(width) {
                            surface.plot(px as i32, py as i32, mark);
                        }
                    }
                }
            }
            return Ok(());
        }
        let program = self.program()?;
        plot_program_surface(
            &program,
            self.xmin,
            self.xmax,
            self.a,
            &self.sliders,
            surface,
        )
        .map(|_| ())
        .map_err(|error| error.message().to_string())
    }

    /// Render this field at a chosen character aspect.
    ///
    /// `char_aspect` is how wide a cell is compared with its height: half for
    /// a terminal, one for square pixels. The stored window is what was asked
    /// for; the returned plot reports the rectangle actually drawn.
    ///
    /// # Errors
    /// Returns a parser or field-drawing diagnostic.
    pub fn plot_field_text(
        &self,
        width: usize,
        height: usize,
        char_aspect: f64,
    ) -> Result<StudioPlot, String> {
        let reading = self
            .reading
            .ok_or_else(|| "only a field creation draws a field plate".to_string())?;
        let ymin = self
            .ymin
            .ok_or_else(|| "a field creation needs ymin".to_string())?;
        let ymax = self
            .ymax
            .ok_or_else(|| "a field creation needs ymax".to_string())?;
        let expression = parse_field(&self.source)?;
        let plate = field::draw_named(
            &expression,
            reading,
            (self.xmin, self.xmax),
            (ymin, ymax),
            self.a,
            &self.sliders,
            (width, height),
            char_aspect,
        )
        .map_err(|error| error.message().to_string())?;
        Ok(StudioPlot {
            text: plate.text,
            xmin: plate.x_bounds.0,
            xmax: plate.x_bounds.1,
            ymin: plate.y_bounds.0,
            ymax: plate.y_bounds.1,
            field_unresolved: plate.unresolved,
            field_undefined: plate.undefined,
        })
    }

    /// Render this exact creation's voice. A parametric creation sings its
    /// y-coordinate over `t`; the x-coordinate remains the visible path.
    /// Height and phase fields sing the stored reading along the real axis.
    /// The zero reading stays silent: it is a proof, not a sample. Overlay
    /// programs mix every graph; [`Self::to_midi_melody`] keeps the first graph.
    #[must_use]
    pub fn to_melody(&self, notes: usize) -> SoundSpec {
        match self.program() {
            Ok(program) => program.to_melody(
                self.xmin,
                self.xmax,
                notes,
                self.a,
                &self.sliders,
                self.scale,
            ),
            Err(_) => silent_spec(),
        }
    }

    /// MIDI voice of this creation. Overlay programs keep the first graph
    /// because the file is one channel of pitch bend. WAV mixes every graph.
    #[must_use]
    pub fn to_midi_melody(&self, notes: usize) -> SoundSpec {
        match self.program() {
            Ok(program) => program.to_midi_melody(
                self.xmin,
                self.xmax,
                notes,
                self.a,
                &self.sliders,
                self.scale,
            ),
            Err(_) => silent_spec(),
        }
    }

    /// Pattern-text view of integer 0/1 graphs, one row per overlay curve.
    ///
    /// Empty when this is not a step pattern: the window must be an integer
    /// span of 1 to [`MAX_EUCLID_STEPS`] steps, and every graph must stay 0
    /// or 1 across each step. This is a tracker reading of the same formula
    /// that draws, not a second document.
    #[must_use]
    pub fn pattern_rows(&self) -> Vec<String> {
        match self.kind() {
            StudioKind::Graph | StudioKind::Program => {}
            StudioKind::Parametric | StudioKind::Field => return Vec::new(),
        }
        let Ok(program) = self.program() else {
            return Vec::new();
        };
        let expressions: &[Expr] = match program.kind() {
            StudioKind::Program => program.overlay_expressions(),
            StudioKind::Graph => std::slice::from_ref(program.voice_expression()),
            StudioKind::Parametric | StudioKind::Field => return Vec::new(),
        };
        let mut rows = Vec::with_capacity(expressions.len());
        for expression in expressions {
            let Some(row) = pattern_row(expression, self.xmin, self.xmax, self.a, &self.sliders)
            else {
                return Vec::new();
            };
            rows.push(row);
        }
        rows
    }

    /// Piano-roll reading of the sung MIDI voice, pitch over time.
    ///
    /// Empty when the creation is silent. Step patterns use one column per
    /// step so the roll lines up with pattern text and the step grid. Other
    /// graphs use [`PIANO_ROLL_COLUMNS`]. This is a reading of the same
    /// notes [`Self::to_midi_melody`] sings, not a second document.
    #[must_use]
    pub fn piano_roll_text(&self) -> Option<String> {
        piano_roll_text(self, piano_roll_note_count(self))
    }

    /// Step count when the sung voice is a step reading: a 0/1 pattern row
    /// or named pitches over an integer window.
    ///
    /// `None` for a continuous graph, a path, or a field. A step reading is
    /// what the tracker text, the step grid, and the piano roll line up on,
    /// one column per step.
    #[must_use]
    pub fn step_count(&self) -> Option<usize> {
        named_note_step_samples(self)
            .map(|samples| samples.len())
            .or_else(|| {
                self.pattern_rows()
                    .first()
                    .map(|row| row.chars().count())
                    .filter(|count| (1..=MAX_EUCLID_STEPS).contains(count))
            })
    }

    /// Piano-roll mark rows, high pitch first, using `x` and `.`.
    ///
    /// Empty when the creation is silent. The App paints these cells with
    /// the same grid drawer the step-grid reading uses.
    #[must_use]
    pub fn piano_roll_marks(&self) -> Option<Vec<String>> {
        piano_roll(self, piano_roll_note_count(self))
            .map(|rows| rows.into_iter().map(|(_, marks)| marks).collect())
    }

    /// The creation's name, when it has one.
    #[must_use]
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// The creation's author, when recorded.
    #[must_use]
    pub fn author(&self) -> Option<&str> {
        self.author.as_deref()
    }

    /// The prose credit recorded for this creation, when present.
    #[must_use]
    pub fn credit(&self) -> Option<&str> {
        self.credit.as_deref()
    }

    /// The Visual Era the creation was made in, when recorded.
    #[must_use]
    pub fn era(&self) -> Option<crate::era::Era> {
        self.era
    }

    /// The link of the creation this one descends from, when recorded.
    #[must_use]
    pub fn descends(&self) -> Option<&str> {
        self.descends.as_deref()
    }

    fn has_meta(&self) -> bool {
        self.title.is_some()
            || self.author.is_some()
            || self.era.is_some()
            || self.descends.is_some()
    }

    /// Serialize to a `.num` Studio file, in the lowest format version that
    /// carries the content. Plain graphs stay version 1, identity makes them
    /// version 2, a parametric pair or stored scale uses version 3, prose
    /// credit uses version 4, a field uses version 5, named sliders use
    /// version 6, and overlay programs use version 7.
    #[must_use]
    pub fn to_num_file(&self) -> String {
        let version = if self.kind() == StudioKind::Program {
            7
        } else if !self.sliders.is_empty() {
            6
        } else if self.kind() == StudioKind::Field {
            5
        } else if self.credit.is_some() {
            4
        } else if self.kind() == StudioKind::Parametric || self.scale != StudioScale::Continuous {
            3
        } else if self.has_meta() {
            2
        } else {
            1
        };
        let mut out = format!("NUMINOUS_STUDIO {version}\n");
        if version < 3 {
            out.push_str(&format!(
                "expr={}\nxmin={}\nxmax={}\na={}\n",
                self.source,
                format_share_number(self.xmin),
                format_share_number(self.xmax),
                format_share_number(self.a)
            ));
        } else if self.kind() == StudioKind::Field {
            out.push_str(&format!(
                "kind=field\nexpr={}\nxmin={}\nxmax={}\nymin={}\nymax={}\nreading={}\na={}\n",
                self.source,
                format_share_number(self.xmin),
                format_share_number(self.xmax),
                format_share_number(self.ymin.expect("field has ymin")),
                format_share_number(self.ymax.expect("field has ymax")),
                self.reading.expect("field has reading").name(),
                format_share_number(self.a)
            ));
        } else {
            out.push_str(&format!("kind={}\n", self.kind().name()));
            match &self.second_source {
                Some(y_source) => out.push_str(&format!(
                    "xexpr={}\nyexpr={y_source}\ntmin={}\ntmax={}\na={}\n",
                    self.source,
                    format_share_number(self.xmin),
                    format_share_number(self.xmax),
                    format_share_number(self.a)
                )),
                None => {
                    out.push_str(&format!("expr={}\n", self.source));
                    for extra in &self.more_sources {
                        out.push_str(&format!("expr={extra}\n"));
                    }
                    out.push_str(&format!(
                        "xmin={}\nxmax={}\na={}\n",
                        format_share_number(self.xmin),
                        format_share_number(self.xmax),
                        format_share_number(self.a)
                    ));
                }
            }
            out.push_str(&format!("scale={}\n", self.scale.name()));
        }
        for slider in &self.sliders {
            out.push_str(&format!("slider={}\n", slider.to_file_value()));
        }
        if let Some(title) = &self.title {
            out.push_str(&format!("title={title}\n"));
        }
        if let Some(author) = &self.author {
            out.push_str(&format!("author={author}\n"));
        }
        if let Some(era) = self.era {
            out.push_str(&format!("era={}\n", era.name()));
        }
        if let Some(descends) = &self.descends {
            out.push_str(&format!("descends={descends}\n"));
        }
        if let Some(credit) = &self.credit {
            out.push_str(&format!("credit={credit}\n"));
        }
        out
    }

    /// Parse a `.num` Studio file, version 1 through 7.
    ///
    /// Version 1 rejects the metadata fields rather than ignoring them, so a
    /// file cannot claim the old header while smuggling new content. A header
    /// past version 7 is refused by name: a future capsule is a fact to
    /// report, not a guess to parse.
    ///
    /// # Errors
    /// Returns a message if the file is malformed or describes an invalid
    /// Studio expression.
    pub fn from_num_file(text: &str) -> Result<Self, String> {
        reject_oversized_share(text)?;
        let mut lines = text.lines();
        let version = match lines.next() {
            Some("NUMINOUS_STUDIO 1") => 1,
            Some("NUMINOUS_STUDIO 2") => 2,
            Some("NUMINOUS_STUDIO 3") => 3,
            Some("NUMINOUS_STUDIO 4") => 4,
            Some("NUMINOUS_STUDIO 5") => 5,
            Some("NUMINOUS_STUDIO 6") => 6,
            Some("NUMINOUS_STUDIO 7") => 7,
            Some(header) if header.starts_with("NUMINOUS_STUDIO ") => {
                return Err(
                    "this Studio .num file is from a newer Numinous; update to open it".to_string(),
                );
            }
            _ => return Err("not a Numinous Studio .num file".to_string()),
        };
        let mut kind: Option<StudioKind> = None;
        let mut source: Option<String> = None;
        let mut x_source: Option<String> = None;
        let mut y_source: Option<String> = None;
        let mut xmin: Option<f64> = None;
        let mut xmax: Option<f64> = None;
        let mut ymin: Option<f64> = None;
        let mut ymax: Option<f64> = None;
        let mut tmin: Option<f64> = None;
        let mut tmax: Option<f64> = None;
        let mut a: Option<f64> = None;
        let mut scale: Option<StudioScale> = None;
        let mut reading: Option<FieldReading> = None;
        let mut title: Option<String> = None;
        let mut author: Option<String> = None;
        let mut credit: Option<String> = None;
        let mut era: Option<crate::era::Era> = None;
        let mut descends: Option<String> = None;
        let mut sliders: Vec<crate::slider::StudioSlider> = Vec::new();
        let mut extra_exprs: Vec<String> = Vec::new();
        for line in lines {
            if line.trim().is_empty() {
                continue;
            }
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| format!("bad Studio .num line '{line}'"))?;
            match key {
                "kind" | "xexpr" | "yexpr" | "tmin" | "tmax" | "scale" if version < 3 => {
                    return Err(format!(
                        "Studio .num field '{key}' needs a NUMINOUS_STUDIO 3 header"
                    ));
                }
                "ymin" | "ymax" | "reading" if version < 5 => {
                    return Err(format!(
                        "Studio .num field '{key}' needs a NUMINOUS_STUDIO 5 header"
                    ));
                }
                "slider" if version < 6 => {
                    return Err(
                        "Studio .num field 'slider' needs a NUMINOUS_STUDIO 6 header".to_string(),
                    );
                }
                "kind" if value == "program" && version < 7 => {
                    return Err(
                        "Studio .num field 'kind=program' needs a NUMINOUS_STUDIO 7 header"
                            .to_string(),
                    );
                }
                "kind" if kind.is_none() => {
                    kind = Some(
                        StudioKind::parse(value)
                            .ok_or_else(|| format!("unknown Studio kind '{value}'"))?,
                    );
                }
                "expr" if source.is_none() => source = Some(value.to_string()),
                "expr" if version >= 7 => extra_exprs.push(value.to_string()),
                "xexpr" if x_source.is_none() => x_source = Some(value.to_string()),
                "yexpr" if y_source.is_none() => y_source = Some(value.to_string()),
                "xmin" if xmin.is_none() => xmin = Some(parse_share_number("xmin", value)?),
                "xmax" if xmax.is_none() => xmax = Some(parse_share_number("xmax", value)?),
                "ymin" if ymin.is_none() => ymin = Some(parse_share_number("ymin", value)?),
                "ymax" if ymax.is_none() => ymax = Some(parse_share_number("ymax", value)?),
                "tmin" if tmin.is_none() => tmin = Some(parse_share_number("tmin", value)?),
                "tmax" if tmax.is_none() => tmax = Some(parse_share_number("tmax", value)?),
                "a" if a.is_none() => a = Some(parse_share_number("a", value)?),
                "scale" if scale.is_none() => {
                    if version == 5 || kind == Some(StudioKind::Field) {
                        return Err("a field Studio capsule has no scale".to_string());
                    }
                    scale = Some(
                        StudioScale::parse(value)
                            .ok_or_else(|| format!("unknown Studio scale '{value}'"))?,
                    );
                }
                "reading" if reading.is_none() => {
                    reading = Some(
                        FieldReading::parse(value)
                            .ok_or_else(|| format!("unknown Studio reading '{value}'"))?,
                    );
                }
                "title" | "author" | "era" | "descends" if version < 2 => {
                    return Err(format!(
                        "Studio .num field '{key}' needs a NUMINOUS_STUDIO 2 header"
                    ));
                }
                "credit" if version < 4 => {
                    return Err(format!(
                        "Studio .num field '{key}' needs a NUMINOUS_STUDIO 4 header"
                    ));
                }
                "title" if title.is_none() => title = Some(value.to_string()),
                "author" if author.is_none() => author = Some(value.to_string()),
                "credit" if credit.is_none() => credit = Some(value.to_string()),
                "era" if era.is_none() => {
                    era = Some(
                        crate::era::Era::parse(value)
                            .ok_or_else(|| format!("unknown Studio era '{value}'"))?,
                    );
                }
                "descends" if descends.is_none() => descends = Some(value.to_string()),
                "slider" => sliders.push(crate::slider::StudioSlider::from_file_value(value)?),
                "kind" | "expr" | "xexpr" | "yexpr" | "xmin" | "xmax" | "ymin" | "ymax"
                | "tmin" | "tmax" | "a" | "scale" | "reading" | "title" | "author" | "era"
                | "descends" | "credit" => {
                    return Err(format!("duplicate Studio .num field '{key}'"));
                }
                other => return Err(format!("unknown Studio .num field '{other}'")),
            }
        }
        let a = a.ok_or_else(|| "missing a".to_string())?;
        let mut creation = if version < 3 {
            if ymin.is_some() || ymax.is_some() || reading.is_some() {
                return Err("graph Studio capsule mixes field fields".to_string());
            }
            Self::new(
                source.ok_or_else(|| "missing Studio expression".to_string())?,
                xmin.ok_or_else(|| "missing xmin".to_string())?,
                xmax.ok_or_else(|| "missing xmax".to_string())?,
                a,
            )?
        } else if version == 5 || kind == Some(StudioKind::Field) {
            let kind = kind.ok_or_else(|| "missing Studio kind".to_string())?;
            if kind != StudioKind::Field {
                return Err("a NUMINOUS_STUDIO 5 capsule needs kind=field".to_string());
            }
            if version < 5 {
                return Err(
                    "Studio .num field 'kind=field' needs a NUMINOUS_STUDIO 5 header".to_string(),
                );
            }
            if x_source.is_some()
                || y_source.is_some()
                || tmin.is_some()
                || tmax.is_some()
                || scale.is_some()
            {
                return Err("field Studio capsule mixes graph or parametric fields".to_string());
            }
            Self::new_field(
                source.ok_or_else(|| "missing Studio expression".to_string())?,
                xmin.ok_or_else(|| "missing xmin".to_string())?,
                xmax.ok_or_else(|| "missing xmax".to_string())?,
                ymin.ok_or_else(|| "missing ymin".to_string())?,
                ymax.ok_or_else(|| "missing ymax".to_string())?,
                a,
                reading.ok_or_else(|| "missing Studio reading".to_string())?,
            )?
        } else {
            let kind = kind.ok_or_else(|| "missing Studio kind".to_string())?;
            if kind == StudioKind::Field {
                return Err(
                    "Studio .num field 'kind=field' needs a NUMINOUS_STUDIO 5 header".to_string(),
                );
            }
            let scale = scale.ok_or_else(|| "missing Studio scale".to_string())?;
            if ymin.is_some() || ymax.is_some() || reading.is_some() {
                return Err("graph Studio capsule mixes field fields".to_string());
            }
            let creation = match kind {
                StudioKind::Graph => {
                    if x_source.is_some() || y_source.is_some() || tmin.is_some() || tmax.is_some()
                    {
                        return Err("graph Studio capsule mixes parametric fields".to_string());
                    }
                    if !extra_exprs.is_empty() {
                        return Err(
                            "extra expr lines need kind=program and a NUMINOUS_STUDIO 7 header"
                                .to_string(),
                        );
                    }
                    Self::new(
                        source.ok_or_else(|| "missing Studio expression".to_string())?,
                        xmin.ok_or_else(|| "missing xmin".to_string())?,
                        xmax.ok_or_else(|| "missing xmax".to_string())?,
                        a,
                    )?
                }
                StudioKind::Program => {
                    if version < 7 {
                        return Err(
                            "Studio .num field 'kind=program' needs a NUMINOUS_STUDIO 7 header"
                                .to_string(),
                        );
                    }
                    if x_source.is_some() || y_source.is_some() || tmin.is_some() || tmax.is_some()
                    {
                        return Err("program Studio capsule mixes parametric fields".to_string());
                    }
                    let mut sources =
                        vec![source.ok_or_else(|| "missing Studio expression".to_string())?];
                    sources.extend(extra_exprs);
                    Self::new_program(
                        sources,
                        xmin.ok_or_else(|| "missing xmin".to_string())?,
                        xmax.ok_or_else(|| "missing xmax".to_string())?,
                        a,
                    )?
                }
                StudioKind::Parametric => {
                    if source.is_some() || xmin.is_some() || xmax.is_some() {
                        return Err("parametric Studio capsule mixes graph fields".to_string());
                    }
                    if !extra_exprs.is_empty() {
                        return Err(
                            "parametric Studio capsule mixes overlay expr lines".to_string()
                        );
                    }
                    Self::new_parametric(
                        x_source.ok_or_else(|| "missing parametric x expression".to_string())?,
                        y_source.ok_or_else(|| "missing parametric y expression".to_string())?,
                        tmin.ok_or_else(|| "missing tmin".to_string())?,
                        tmax.ok_or_else(|| "missing tmax".to_string())?,
                        a,
                    )?
                }
                StudioKind::Field => unreachable!("field kind needs version 5"),
            };
            creation.with_scale(scale)
        };
        if !creation.sliders.is_empty() && version < 6 {
            return Err("named sliders need a NUMINOUS_STUDIO 6 header".to_string());
        }
        if !sliders.is_empty() {
            creation = creation.with_sliders(sliders)?;
        } else if version >= 6 && !creation.sliders.is_empty() {
            return Err(
                "a NUMINOUS_STUDIO 6 capsule that names sliders needs slider lines".to_string(),
            );
        }
        if let Some(title) = title {
            creation = creation.with_title(&title)?;
        }
        if let Some(author) = author {
            creation = creation.with_author(&author)?;
        }
        if let Some(credit) = credit {
            creation = creation.with_credit(&credit)?;
        }
        if let Some(era) = era {
            creation = creation.with_era(era);
        }
        if let Some(descends) = descends {
            creation = creation.with_descends(&descends)?;
        }
        Ok(creation)
    }

    /// Open portable capsule data supplied directly by a caller.
    ///
    /// Native links, `.num` text, and bundled experiment ids share one bounded
    /// input door. Filesystem paths are deliberately not accepted here: a face
    /// that owns path access must use [`Self::from_num_path`] and make that
    /// capability explicit.
    ///
    /// # Errors
    /// Returns a message when the input is neither a valid native link nor a
    /// valid `.num` document.
    pub fn from_capsule(input: &str) -> Result<Self, String> {
        if let Some(creation) = studio_experiment(input) {
            return Ok(creation);
        }
        if input.starts_with("numinous://") {
            Self::from_link(input)
        } else {
            Self::from_num_file(input)
        }
    }

    /// Load a `.num` file from disk without trusting its size.
    ///
    /// Reads at most one byte past [`MAX_SHARE_INPUT_BYTES`] so a huge file
    /// cannot drive a huge allocation, then hands the text to
    /// [`Self::from_num_file`], which re-checks the same bound at its own
    /// door; a parser must not trust its caller.
    ///
    /// # Errors
    /// Returns a [`NumFileError`] naming which door refused: the read, the
    /// byte cap, or the format.
    pub fn from_num_path(path: &std::path::Path) -> Result<Self, NumFileError> {
        use std::io::Read;
        let file = crate::persistence::open_regular_file(path).map_err(NumFileError::Io)?;
        let mut text = String::new();
        file.take(MAX_SHARE_INPUT_BYTES as u64 + 1)
            .read_to_string(&mut text)
            .map_err(NumFileError::Io)?;
        if text.len() > MAX_SHARE_INPUT_BYTES {
            return Err(NumFileError::TooLarge);
        }
        Self::from_num_file(&text).map_err(NumFileError::Invalid)
    }

    /// Produce a native `numinous://` Studio link for this creation.
    ///
    /// A link carries the creation and its identity (title, author, era,
    /// credit) but never `descends`: lineage nests links inside links, and a
    /// handoff format that can nest itself is a growth format. Lineage lives
    /// in `.num` files, where the byte cap bounds it flat.
    #[must_use]
    pub fn to_link(&self) -> String {
        let mut link = if self.kind() == StudioKind::Field {
            format!(
                "numinous://studio?kind=field&expr={}&xmin={}&xmax={}&ymin={}&ymax={}&reading={}&a={}",
                percent_encode(&self.source),
                format_share_number(self.xmin),
                format_share_number(self.xmax),
                format_share_number(self.ymin.expect("field has ymin")),
                format_share_number(self.ymax.expect("field has ymax")),
                self.reading.expect("field has reading").name(),
                format_share_number(self.a)
            )
        } else if self.kind() == StudioKind::Graph && self.scale == StudioScale::Continuous {
            format!(
                "numinous://studio?expr={}&xmin={}&xmax={}&a={}",
                percent_encode(&self.source),
                format_share_number(self.xmin),
                format_share_number(self.xmax),
                format_share_number(self.a)
            )
        } else {
            let mut link = format!("numinous://studio?kind={}", self.kind().name());
            match &self.second_source {
                Some(y_source) => link.push_str(&format!(
                    "&xexpr={}&yexpr={}&tmin={}&tmax={}&a={}",
                    percent_encode(&self.source),
                    percent_encode(y_source),
                    format_share_number(self.xmin),
                    format_share_number(self.xmax),
                    format_share_number(self.a)
                )),
                None => {
                    link.push_str(&format!(
                        "&expr={}&xmin={}&xmax={}&a={}",
                        percent_encode(&self.source),
                        format_share_number(self.xmin),
                        format_share_number(self.xmax),
                        format_share_number(self.a)
                    ));
                    for extra in &self.more_sources {
                        link.push_str(&format!("&expr={}", percent_encode(extra)));
                    }
                }
            }
            link.push_str(&format!("&scale={}", self.scale.name()));
            link
        };
        if let Some(title) = &self.title {
            link.push_str(&format!("&title={}", percent_encode(title)));
        }
        if let Some(author) = &self.author {
            link.push_str(&format!("&author={}", percent_encode(author)));
        }
        if let Some(credit) = &self.credit {
            link.push_str(&format!("&credit={}", percent_encode(credit)));
        }
        if let Some(era) = self.era {
            link.push_str(&format!("&era={}", percent_encode(era.name())));
        }
        for slider in &self.sliders {
            link.push_str(&format!(
                "&slider={}",
                percent_encode(&slider.to_file_value())
            ));
        }
        link
    }

    /// Parse a native `numinous://` Studio link.
    ///
    /// # Errors
    /// Returns a message if the link is malformed or describes an invalid
    /// Studio expression. A `descends` parameter is refused as unknown:
    /// links never carry lineage (see [`Self::to_link`]).
    pub fn from_link(link: &str) -> Result<Self, String> {
        reject_oversized_share(link)?;
        let query = link
            .strip_prefix("numinous://studio?")
            .or_else(|| link.strip_prefix("numinous://studio/?"))
            .ok_or_else(|| "not a Numinous Studio link".to_string())?;
        let mut kind: Option<StudioKind> = None;
        let mut source: Option<String> = None;
        let mut x_source: Option<String> = None;
        let mut y_source: Option<String> = None;
        let mut xmin: Option<f64> = None;
        let mut xmax: Option<f64> = None;
        let mut ymin: Option<f64> = None;
        let mut ymax: Option<f64> = None;
        let mut tmin: Option<f64> = None;
        let mut tmax: Option<f64> = None;
        let mut a: Option<f64> = None;
        let mut scale: Option<StudioScale> = None;
        let mut reading: Option<FieldReading> = None;
        let mut title: Option<String> = None;
        let mut author: Option<String> = None;
        let mut credit: Option<String> = None;
        let mut era: Option<crate::era::Era> = None;
        let mut sliders: Vec<crate::slider::StudioSlider> = Vec::new();
        let mut extra_exprs: Vec<String> = Vec::new();
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            let (key, value) = pair
                .split_once('=')
                .ok_or_else(|| format!("bad Studio link parameter '{pair}'"))?;
            match key {
                "kind" if kind.is_none() => {
                    let decoded = percent_decode(value)?;
                    kind = Some(
                        StudioKind::parse(&decoded)
                            .ok_or_else(|| format!("unknown Studio kind '{decoded}'"))?,
                    );
                }
                "expr" if source.is_none() => source = Some(percent_decode(value)?),
                "expr" => extra_exprs.push(percent_decode(value)?),
                "xexpr" if x_source.is_none() => x_source = Some(percent_decode(value)?),
                "yexpr" if y_source.is_none() => y_source = Some(percent_decode(value)?),
                "xmin" if xmin.is_none() => xmin = Some(parse_share_number("xmin", value)?),
                "xmax" if xmax.is_none() => xmax = Some(parse_share_number("xmax", value)?),
                "ymin" if ymin.is_none() => ymin = Some(parse_share_number("ymin", value)?),
                "ymax" if ymax.is_none() => ymax = Some(parse_share_number("ymax", value)?),
                "tmin" if tmin.is_none() => tmin = Some(parse_share_number("tmin", value)?),
                "tmax" if tmax.is_none() => tmax = Some(parse_share_number("tmax", value)?),
                "a" if a.is_none() => a = Some(parse_share_number("a", value)?),
                "scale" if scale.is_none() => {
                    let decoded = percent_decode(value)?;
                    scale = Some(
                        StudioScale::parse(&decoded)
                            .ok_or_else(|| format!("unknown Studio scale '{decoded}'"))?,
                    );
                }
                "reading" if reading.is_none() => {
                    let decoded = percent_decode(value)?;
                    reading = Some(
                        FieldReading::parse(&decoded)
                            .ok_or_else(|| format!("unknown Studio reading '{decoded}'"))?,
                    );
                }
                "title" if title.is_none() => title = Some(percent_decode(value)?),
                "author" if author.is_none() => author = Some(percent_decode(value)?),
                "credit" if credit.is_none() => credit = Some(percent_decode(value)?),
                "era" if era.is_none() => {
                    let decoded = percent_decode(value)?;
                    era = Some(
                        crate::era::Era::parse(&decoded)
                            .ok_or_else(|| format!("unknown Studio era '{decoded}'"))?,
                    );
                }
                "slider" => {
                    let decoded = percent_decode(value)?;
                    sliders.push(crate::slider::StudioSlider::from_file_value(&decoded)?);
                }
                "kind" | "xexpr" | "yexpr" | "xmin" | "xmax" | "ymin" | "ymax" | "tmin"
                | "tmax" | "a" | "scale" | "reading" | "title" | "author" | "era" | "credit" => {
                    return Err(format!("duplicate Studio link field '{key}'"));
                }
                other => return Err(format!("unknown Studio link field '{other}'")),
            }
        }
        let a = a.ok_or_else(|| "missing a".to_string())?;
        if !extra_exprs.is_empty() && kind != Some(StudioKind::Program) {
            return Err("extra expr parameters need kind=program".to_string());
        }
        let mut creation = match kind {
            None => {
                if x_source.is_some()
                    || y_source.is_some()
                    || tmin.is_some()
                    || tmax.is_some()
                    || scale.is_some()
                    || ymin.is_some()
                    || ymax.is_some()
                    || reading.is_some()
                {
                    return Err("Studio link needs kind for version 3 fields".to_string());
                }
                Self::new(
                    source.ok_or_else(|| "missing Studio expression".to_string())?,
                    xmin.ok_or_else(|| "missing xmin".to_string())?,
                    xmax.ok_or_else(|| "missing xmax".to_string())?,
                    a,
                )?
            }
            Some(StudioKind::Graph) => {
                if x_source.is_some()
                    || y_source.is_some()
                    || tmin.is_some()
                    || tmax.is_some()
                    || ymin.is_some()
                    || ymax.is_some()
                    || reading.is_some()
                {
                    return Err("graph Studio link mixes parametric or field fields".to_string());
                }
                Self::new(
                    source.ok_or_else(|| "missing Studio expression".to_string())?,
                    xmin.ok_or_else(|| "missing xmin".to_string())?,
                    xmax.ok_or_else(|| "missing xmax".to_string())?,
                    a,
                )?
                .with_scale(scale.ok_or_else(|| "missing Studio scale".to_string())?)
            }
            Some(StudioKind::Program) => {
                if x_source.is_some()
                    || y_source.is_some()
                    || tmin.is_some()
                    || tmax.is_some()
                    || ymin.is_some()
                    || ymax.is_some()
                    || reading.is_some()
                {
                    return Err("program Studio link mixes parametric or field fields".to_string());
                }
                let mut sources =
                    vec![source.ok_or_else(|| "missing Studio expression".to_string())?];
                sources.extend(extra_exprs);
                Self::new_program(
                    sources,
                    xmin.ok_or_else(|| "missing xmin".to_string())?,
                    xmax.ok_or_else(|| "missing xmax".to_string())?,
                    a,
                )?
                .with_scale(scale.ok_or_else(|| "missing Studio scale".to_string())?)
            }
            Some(StudioKind::Parametric) => {
                if source.is_some()
                    || xmin.is_some()
                    || xmax.is_some()
                    || ymin.is_some()
                    || ymax.is_some()
                    || reading.is_some()
                {
                    return Err("parametric Studio link mixes graph or field fields".to_string());
                }
                Self::new_parametric(
                    x_source.ok_or_else(|| "missing parametric x expression".to_string())?,
                    y_source.ok_or_else(|| "missing parametric y expression".to_string())?,
                    tmin.ok_or_else(|| "missing tmin".to_string())?,
                    tmax.ok_or_else(|| "missing tmax".to_string())?,
                    a,
                )?
                .with_scale(scale.ok_or_else(|| "missing Studio scale".to_string())?)
            }
            Some(StudioKind::Field) => {
                if x_source.is_some()
                    || y_source.is_some()
                    || tmin.is_some()
                    || tmax.is_some()
                    || scale.is_some()
                {
                    return Err("field Studio link mixes graph or parametric fields".to_string());
                }
                Self::new_field(
                    source.ok_or_else(|| "missing Studio expression".to_string())?,
                    xmin.ok_or_else(|| "missing xmin".to_string())?,
                    xmax.ok_or_else(|| "missing xmax".to_string())?,
                    ymin.ok_or_else(|| "missing ymin".to_string())?,
                    ymax.ok_or_else(|| "missing ymax".to_string())?,
                    a,
                    reading.ok_or_else(|| "missing Studio reading".to_string())?,
                )?
            }
        };
        if !sliders.is_empty() {
            creation = creation.with_sliders(sliders)?;
        }
        if let Some(title) = title {
            creation = creation.with_title(&title)?;
        }
        if let Some(author) = author {
            creation = creation.with_author(&author)?;
        }
        if let Some(credit) = credit {
            creation = creation.with_credit(&credit)?;
        }
        if let Some(era) = era {
            creation = creation.with_era(era);
        }
        Ok(creation)
    }
}

/// The most bytes a shared `.num` file or `numinous://` link may hold. Four
/// fields, one a 512-char expression, need only a few hundred bytes; this cap
/// is generous headroom. A hostile input parser must bound its own byte count
/// rather than trust its caller, so this check lives at the door of both
/// import paths, not only in the faces that happen to read files. Public so a
/// face that reads a `.num` from disk can name the same number in its own
/// error copy instead of keeping a twin constant that drifts.
pub const MAX_SHARE_INPUT_BYTES: usize = 8 * 1024;

/// Why a `.num` file failed to load from disk.
///
/// Typed rather than a message because the faces speak differently about the
/// same refusal: the terminal face prints the path and the io error, the App
/// shows one short footer line. One loader with named reasons keeps the byte
/// cap and the read order in one place instead of one bounded reader per face,
/// which is the kind of second copy that drifts.
#[derive(Debug)]
pub enum NumFileError {
    /// The file could not be opened or read as UTF-8 text.
    Io(std::io::Error),
    /// The file holds more than [`MAX_SHARE_INPUT_BYTES`] bytes.
    TooLarge,
    /// The bytes read do not describe a valid Studio creation.
    Invalid(String),
}

/// The widest a share's x-range or parameter may reach. Well past any real
/// plot, and far below the point where the f64-to-pixel casts would matter,
/// so this is defense in depth, not a correctness fix.
const MAX_SHARE_MAGNITUDE: f64 = 1e12;

fn reject_oversized_share(text: &str) -> Result<(), String> {
    if text.len() > MAX_SHARE_INPUT_BYTES {
        return Err(format!(
            "Studio share is too large; limit is {MAX_SHARE_INPUT_BYTES} bytes"
        ));
    }
    Ok(())
}

fn validate_program_sources(sources: Vec<String>) -> Result<Vec<String>, String> {
    if !(2..=MAX_PROGRAM_EXPRS).contains(&sources.len()) {
        return Err(format!(
            "an overlay program needs 2 to {MAX_PROGRAM_EXPRS} graph expressions"
        ));
    }
    for source in &sources {
        validate_share_source(source)?;
        let expression = parse(source)?;
        if uses_field_vocabulary(&expression) {
            return Err(
                "an overlay program is graphs over x, not a field; omit y, z, i, re, im, arg, and conj"
                    .to_string(),
            );
        }
    }
    Ok(sources)
}

fn program_or_graph(source: &str, xmin: f64, xmax: f64, a: f64) -> Result<StudioCreation, String> {
    if let Some(parts) = split_program_editor(source) {
        StudioCreation::new_program(parts, xmin, xmax, a)
    } else {
        StudioCreation::new(source, xmin, xmax, a)
    }
}

/// Split editor text on `&` when it is an overlay program. `None` when the
/// source has no overlay separator.
fn split_program_editor(source: &str) -> Option<Vec<String>> {
    if !source.contains('&') {
        return None;
    }
    Some(
        source
            .split('&')
            .map(|part| part.trim().to_string())
            .collect(),
    )
}

fn validate_share_source(source: &str) -> Result<(), String> {
    if source.is_empty() {
        return Err("Studio expression is empty".to_string());
    }
    if source.chars().count() > MAX_STUDIO_SOURCE_CHARS {
        return Err(format!(
            "Studio expression is too long; limit is {MAX_STUDIO_SOURCE_CHARS} characters"
        ));
    }
    if source.chars().any(char::is_control) {
        return Err("Studio expression cannot contain control characters".to_string());
    }
    Ok(())
}

/// Bound a capsule title or author: short, printable ASCII only, so a name
/// cannot steer a terminal, hide a control byte, or smuggle a line break
/// past the line-oriented file format.
fn validate_meta_text(name: &str, value: &str) -> Result<(), String> {
    if value.is_empty() {
        return Err(format!("Studio {name} is empty"));
    }
    if value.chars().count() > MAX_META_TEXT_CHARS {
        return Err(format!(
            "Studio {name} is too long; limit is {MAX_META_TEXT_CHARS} characters"
        ));
    }
    if !value.chars().all(|c| (' '..='~').contains(&c)) {
        return Err(format!("Studio {name} may hold only printable ASCII"));
    }
    Ok(())
}

fn validate_credit_text(value: &str) -> Result<(), String> {
    if value.is_empty() {
        return Err("Studio credit is empty".to_string());
    }
    if value.chars().count() > MAX_CREDIT_CHARS {
        return Err(format!(
            "Studio credit is too long; limit is {MAX_CREDIT_CHARS} characters"
        ));
    }
    if !value.chars().all(|c| (' '..='~').contains(&c)) {
        return Err("Studio credit may hold only printable ASCII".to_string());
    }
    Ok(())
}

fn validate_share_numbers(xmin: f64, xmax: f64, a: f64) -> Result<(), String> {
    if !xmin.is_finite() || !xmax.is_finite() || !a.is_finite() {
        return Err("Studio share numbers must be finite".to_string());
    }
    if xmin.abs() > MAX_SHARE_MAGNITUDE
        || xmax.abs() > MAX_SHARE_MAGNITUDE
        || a.abs() > MAX_SHARE_MAGNITUDE
    {
        return Err(format!(
            "Studio share numbers must be within {MAX_SHARE_MAGNITUDE:e} in magnitude"
        ));
    }
    if xmax <= xmin {
        return Err("Studio share needs xmax > xmin".to_string());
    }
    Ok(())
}

fn format_share_number(value: f64) -> String {
    value.to_string()
}

fn parse_share_number(name: &str, value: &str) -> Result<f64, String> {
    value
        .parse::<f64>()
        .map_err(|_| format!("bad Studio number for {name}: '{value}'"))
}

fn percent_encode(source: &str) -> String {
    let mut out = String::new();
    for byte in source.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn percent_decode(source: &str) -> Result<String, String> {
    let bytes = source.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                let hi = bytes
                    .get(i + 1)
                    .copied()
                    .ok_or_else(|| "truncated percent escape".to_string())?;
                let lo = bytes
                    .get(i + 2)
                    .copied()
                    .ok_or_else(|| "truncated percent escape".to_string())?;
                let value = hex_value(hi)
                    .and_then(|h| hex_value(lo).map(|l| h * 16 + l))
                    .ok_or_else(|| "bad percent escape".to_string())?;
                out.push(value);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| "Studio link is not valid UTF-8".to_string())
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// A parsed expression tree over one input variable, written as `x` for a
/// graph or `t` for a parametric coordinate.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// A literal number (also holds folded constants like pi).
    Num(f64),
    /// The variable `x`, or `t` in a parametric pair. In a field it is the
    /// real coordinate of the sampled point.
    Var,
    /// The imaginary coordinate `y` of a sampled field point. A field leaf:
    /// a curve has no second coordinate to read, so it has no real value.
    VarIm,
    /// The whole sampled point `z` of a field. A field leaf, for the same
    /// reason: a point of the plane is not a number on the line.
    Point,
    /// The imaginary unit `i`. A field leaf.
    ImagUnit,
    /// The adjustable parameter `a`.
    Param,
    /// A named slider: an extra finite parameter the formula bound.
    Slider(String),
    /// Unary negation.
    Neg(Box<Expr>),
    /// A binary operation.
    Bin(Op, Box<Expr>, Box<Expr>),
    /// A function call, e.g. `sin(...)`.
    Call(Func, Box<Expr>),
    /// A two-argument function call, e.g. `min(..., ...)`.
    PairCall(PairFunc, Box<Expr>, Box<Expr>),
    /// An explicit step pattern, `pat(x..x..x.)` or the editor form `x..x..x.`.
    ///
    /// Each mark is one step: `x` is a hit, `.` is a rest. The sample at `x`
    /// is 1 on a hit and 0 on a rest, wrapping like `euclid`.
    Pattern(Vec<bool>),
    /// Named MIDI pitches, `note("c e g")`.
    ///
    /// Each entry is one step: `Some` is a MIDI note number, `None` is a
    /// rest. The sample at `x` is that MIDI number, wrapping like `pat`.
    /// A rest is undefined rather than the root.
    Notes(Vec<Option<u8>>),
}

/// A parsed Studio program ready for repeated drawing or sound generation.
#[derive(Debug, Clone, PartialEq)]
pub enum StudioProgram {
    /// One graph, `y = f(x)`.
    Graph {
        /// Canonical source without a `y =` label.
        source: String,
        /// Parsed expression.
        expression: Expr,
    },
    /// One planar path, `x = f(t)` and `y = g(t)`.
    Parametric {
        /// Canonical x-coordinate source without its label.
        x_source: String,
        /// Parsed x-coordinate expression.
        x_expression: Expr,
        /// Canonical y-coordinate source without its label.
        y_source: String,
        /// Parsed y-coordinate expression.
        y_expression: Expr,
    },
    /// One field over the plane.
    Field {
        /// Canonical source.
        source: String,
        /// Parsed field expression.
        expression: Expr,
        /// Which truth about the field the plate and voice use.
        reading: FieldReading,
    },
    /// Several graphs over one window. Every graph sings in WAV; MIDI keeps
    /// the first expression.
    Program {
        /// Canonical sources, first-seen order.
        sources: Vec<String>,
        /// Parsed expressions in the same order.
        expressions: Vec<Expr>,
    },
}

impl StudioProgram {
    /// Parse the App's one-line editor form. A scalar is ordinary expression
    /// text. A parametric pair is exactly `x(t)=...; y(t)=...`, with flexible
    /// ASCII whitespace around labels and the separator.
    ///
    /// # Errors
    /// Returns the same bounded expression diagnostics as a capsule import,
    /// plus a short pair-form diagnostic when only half a pair is present.
    pub fn from_editor(source: &str) -> Result<Self, String> {
        let source = source.trim();
        if source.chars().count() > MAX_STUDIO_EDITOR_CHARS {
            return Err(format!(
                "Studio editor text is too long; limit is {MAX_STUDIO_EDITOR_CHARS} characters"
            ));
        }
        if source.contains('&') && source.contains(';') {
            return Err(
                "overlay programs use '&' between graphs; parametric pairs use one ';'".to_string(),
            );
        }
        if let Some(parts) = split_program_editor(source) {
            return Self::program(parts);
        }
        if !source.contains(';') {
            validate_share_source(source)?;
            let field = parse_field(source)?;
            if uses_field_vocabulary(&field) {
                return Ok(Self::Field {
                    source: source.to_string(),
                    expression: field,
                    reading: FieldReading::default(),
                });
            }
            return Ok(Self::Graph {
                source: source.to_string(),
                expression: parse(source)?,
            });
        }
        let mut parts = source.split(';');
        let first = parts.next().unwrap_or_default().trim();
        let second = parts.next().unwrap_or_default().trim();
        if parts.next().is_some() {
            return Err("parametric Studio text needs exactly one ';' separator".to_string());
        }
        let x_source = strip_coordinate_label(first, 'x')?;
        let y_source = strip_coordinate_label(second, 'y')?;
        Self::parametric(&x_source, &y_source)
    }

    /// Parse an overlay program of graphs.
    ///
    /// # Errors
    /// Returns a diagnostic when the count or any part is invalid.
    pub fn program(sources: impl IntoIterator<Item = impl Into<String>>) -> Result<Self, String> {
        let sources = validate_program_sources(
            sources
                .into_iter()
                .map(|source| source.into().trim().to_string())
                .collect(),
        )?;
        let expressions = sources
            .iter()
            .map(|source| parse(source))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::Program {
            sources,
            expressions,
        })
    }

    /// Parse a graph program.
    ///
    /// # Errors
    /// Returns an expression validation or parser diagnostic.
    pub fn graph(source: &str) -> Result<Self, String> {
        validate_share_source(source)?;
        Ok(Self::Graph {
            source: source.to_string(),
            expression: parse(source)?,
        })
    }

    /// Parse a field program.
    ///
    /// # Errors
    /// Returns an expression validation or parser diagnostic.
    pub fn field(source: &str) -> Result<Self, String> {
        Self::field_with_reading(source, FieldReading::default())
    }

    /// Parse a field program with a stored reading.
    ///
    /// # Errors
    /// Returns an expression validation or parser diagnostic.
    pub fn field_with_reading(source: &str, reading: FieldReading) -> Result<Self, String> {
        validate_share_source(source)?;
        Ok(Self::Field {
            source: source.to_string(),
            expression: parse_field(source)?,
            reading,
        })
    }

    /// Keep this program's formula and bind a field reading.
    ///
    /// Graphs, pairs, and overlay programs ignore the reading.
    #[must_use]
    pub fn with_reading(self, reading: FieldReading) -> Self {
        match self {
            Self::Field {
                source, expression, ..
            } => Self::Field {
                source,
                expression,
                reading,
            },
            other => other,
        }
    }

    /// Stored field reading, when this program is a field.
    #[must_use]
    pub const fn reading(&self) -> Option<FieldReading> {
        match self {
            Self::Field { reading, .. } => Some(*reading),
            _ => None,
        }
    }

    /// Parse a parametric pair.
    ///
    /// # Errors
    /// Returns an expression validation or parser diagnostic for either
    /// coordinate.
    pub fn parametric(x_source: &str, y_source: &str) -> Result<Self, String> {
        validate_share_source(x_source)?;
        validate_share_source(y_source)?;
        Ok(Self::Parametric {
            x_source: x_source.to_string(),
            x_expression: parse(x_source)?,
            y_source: y_source.to_string(),
            y_expression: parse(y_source)?,
        })
    }

    /// Parse the program stored in one already-validated creation.
    ///
    /// # Errors
    /// Returns a parser diagnostic if an invariant has regressed.
    pub fn from_creation(creation: &StudioCreation) -> Result<Self, String> {
        match creation.kind() {
            StudioKind::Field => {
                Self::field_with_reading(creation.source(), creation.reading().unwrap_or_default())
            }
            StudioKind::Parametric => Self::parametric(
                creation.source(),
                creation
                    .second_source()
                    .ok_or_else(|| "parametric creation is missing y(t)".to_string())?,
            ),
            StudioKind::Graph => Self::graph(creation.source()),
            StudioKind::Program => Self::program(creation.graph_sources()),
        }
    }

    /// Mathematical form of this program.
    #[must_use]
    pub fn kind(&self) -> StudioKind {
        match self {
            Self::Graph { .. } => StudioKind::Graph,
            Self::Parametric { .. } => StudioKind::Parametric,
            Self::Field { .. } => StudioKind::Field,
            Self::Program { .. } => StudioKind::Program,
        }
    }

    /// Canonical editor text.
    #[must_use]
    pub fn editor_source(&self) -> String {
        match self {
            Self::Graph { source, .. } | Self::Field { source, .. } => source.clone(),
            Self::Parametric {
                x_source, y_source, ..
            } => format!("x(t)={x_source}; y(t)={y_source}"),
            Self::Program { sources, .. } => sources.join(" & "),
        }
    }

    /// Source fields without editor labels.
    #[must_use]
    pub fn sources(&self) -> (&str, Option<&str>) {
        match self {
            Self::Graph { source, .. } | Self::Field { source, .. } => (source, None),
            Self::Parametric {
                x_source, y_source, ..
            } => (x_source, Some(y_source)),
            Self::Program { sources, .. } => (sources[0].as_str(), None),
        }
    }

    /// Evaluate one graph input or parametric time into a planar point.
    #[must_use]
    pub fn point(&self, input: f64, a: f64) -> Option<(f64, f64)> {
        self.point_named(input, a, &[])
    }

    /// Evaluate one input with named sliders bound.
    #[must_use]
    pub fn point_named(
        &self,
        input: f64,
        a: f64,
        sliders: &[crate::slider::StudioSlider],
    ) -> Option<(f64, f64)> {
        let point = match self {
            Self::Graph { expression, .. } => (input, eval_named(expression, input, a, sliders)),
            Self::Parametric {
                x_expression,
                y_expression,
                ..
            } => (
                eval_named(x_expression, input, a, sliders),
                eval_named(y_expression, input, a, sliders),
            ),
            Self::Field { .. } => return None,
            Self::Program { expressions, .. } => {
                (input, eval_named(&expressions[0], input, a, sliders))
            }
        };
        (point.0.is_finite() && point.1.is_finite()).then_some(point)
    }

    /// Overlay graph expressions, in source order. Empty when this is not a
    /// program of graphs.
    #[must_use]
    pub fn overlay_expressions(&self) -> &[Expr] {
        match self {
            Self::Program { expressions, .. } => expressions,
            _ => &[],
        }
    }

    /// Lead expression when this program sings. Graphs sing their y value;
    /// parametric paths sing their y coordinate over `t`. Height and phase
    /// fields sing along the real axis. Overlay programs keep this first
    /// graph for MIDI; [`Self::to_melody`] mixes every graph.
    #[must_use]
    pub fn voice_expression(&self) -> &Expr {
        match self {
            Self::Graph { expression, .. } | Self::Field { expression, .. } => expression,
            Self::Parametric { y_expression, .. } => y_expression,
            Self::Program { expressions, .. } => &expressions[0],
        }
    }

    /// WAV and live voice. Overlay programs mix every graph. Height and
    /// phase fields sing along the real axis; the zero reading is silent.
    #[must_use]
    pub fn to_melody(
        &self,
        xmin: f64,
        xmax: f64,
        notes: usize,
        a: f64,
        sliders: &[crate::slider::StudioSlider],
        scale: StudioScale,
    ) -> SoundSpec {
        match self {
            Self::Field {
                expression,
                reading,
                ..
            } => field_to_melody(expression, *reading, xmin, xmax, notes, a, sliders, scale),
            Self::Program { expressions, .. } => {
                mix_overlay_melodies(expressions, xmin, xmax, notes, a, sliders, scale)
            }
            _ => to_melody_with_scale_named(
                self.voice_expression(),
                xmin,
                xmax,
                notes,
                a,
                sliders,
                scale,
            ),
        }
    }

    /// MIDI voice. Overlay programs keep the first graph. A field's MIDI
    /// is the same real-axis voice as its WAV.
    #[must_use]
    pub fn to_midi_melody(
        &self,
        xmin: f64,
        xmax: f64,
        notes: usize,
        a: f64,
        sliders: &[crate::slider::StudioSlider],
        scale: StudioScale,
    ) -> SoundSpec {
        match self {
            Self::Field {
                expression,
                reading,
                ..
            } => field_to_melody(expression, *reading, xmin, xmax, notes, a, sliders, scale),
            _ => to_melody_with_scale_named(
                self.voice_expression(),
                xmin,
                xmax,
                notes,
                a,
                sliders,
                scale,
            ),
        }
    }

    /// Unique slider names this program binds, in first-seen order.
    #[must_use]
    pub fn slider_names(&self) -> Vec<String> {
        match self {
            Self::Graph { expression, .. } | Self::Field { expression, .. } => {
                crate::slider::collect_slider_names(expression)
            }
            Self::Parametric {
                x_expression,
                y_expression,
                ..
            } => {
                let mut names = crate::slider::collect_slider_names(x_expression);
                for name in crate::slider::collect_slider_names(y_expression) {
                    if !names.iter().any(|existing| existing == &name) {
                        names.push(name);
                    }
                }
                names
            }
            Self::Program { expressions, .. } => {
                let mut names = Vec::new();
                for expression in expressions {
                    for name in crate::slider::collect_slider_names(expression) {
                        if !names.iter().any(|existing| existing == &name) {
                            names.push(name);
                        }
                    }
                }
                names
            }
        }
    }
}

/// Whether a parsed expression uses the field grammar's extra vocabulary.
///
/// `y`, `z`, `i`, `re`, `im`, `arg`, and `conj` are the leaves and readers a
/// curve cannot name. A formula that never uses them is a graph even when
/// parsed as a field, so `sin(x)` stays a graph.
#[must_use]
pub fn uses_field_vocabulary(expression: &Expr) -> bool {
    match expression {
        Expr::VarIm | Expr::Point | Expr::ImagUnit => true,
        Expr::Call(Func::Re | Func::Im | Func::Arg | Func::Conj, _) => true,
        Expr::Num(_)
        | Expr::Var
        | Expr::Param
        | Expr::Slider(_)
        | Expr::Pattern(_)
        | Expr::Notes(_) => false,
        Expr::Neg(inner) | Expr::Call(_, inner) => uses_field_vocabulary(inner),
        Expr::Bin(_, lhs, rhs) | Expr::PairCall(_, lhs, rhs) => {
            uses_field_vocabulary(lhs) || uses_field_vocabulary(rhs)
        }
    }
}

fn strip_coordinate_label(source: &str, coordinate: char) -> Result<String, String> {
    let prefix = format!("{coordinate}(t)=");
    let mut rest = source.trim_start_matches(|c: char| c.is_ascii_whitespace());
    for expected in [coordinate, '(', 't', ')', '='] {
        let Some(after) = rest.strip_prefix(expected) else {
            return Err(format!("parametric Studio text needs '{prefix}...'"));
        };
        rest = after.trim_start_matches(|c: char| c.is_ascii_whitespace());
    }
    let value = rest.trim_end_matches(|c: char| c.is_ascii_whitespace());
    if value.is_empty() {
        return Err(format!("parametric {coordinate}(t) expression is empty"));
    }
    Ok(value.to_string())
}

/// A binary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// Addition.
    Add,
    /// Subtraction.
    Sub,
    /// Multiplication.
    Mul,
    /// Division.
    Div,
    /// Exponentiation.
    Pow,
}

/// A supported single-argument function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Func {
    /// Sine.
    Sin,
    /// Cosine.
    Cos,
    /// Tangent.
    Tan,
    /// Hyperbolic tangent.
    Tanh,
    /// Natural exponential.
    Exp,
    /// Natural logarithm.
    Ln,
    /// Absolute value.
    Abs,
    /// Square root.
    Sqrt,
    /// Greatest integer less than or equal to the argument.
    Floor,
    /// Real part.
    Re,
    /// Imaginary part.
    Im,
    /// Principal argument, in `(-pi, pi]`. The origin has none.
    Arg,
    /// Complex conjugate.
    Conj,
}

/// A supported two-argument function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairFunc {
    /// Euclidean remainder. A finite result is nonnegative.
    Mod,
    /// The lesser of two defined values.
    Min,
    /// The greater of two defined values.
    Max,
    /// Euclidean rhythm: `hits` onsets spread as evenly as possible over `steps`.
    Euclid,
}

/// One sample of `euclid(hits, steps)` at `x`.
///
/// The step index is `floor(x)` wrapped into `n = floor(steps)` positions.
/// An onset sits at index `i` when `(i * k) rem n < k`, with `k` the floored
/// hit count clamped into `[0, n]`. That residue test puts an onset at 0 and
/// spreads the rest as evenly as an integer placement allows. Nonfinite
/// input, `n < 1`, or `n` above [`MAX_EUCLID_STEPS`] is undefined.
pub(crate) fn euclid_pulse(x: f64, hits: f64, steps: f64) -> f64 {
    if !x.is_finite() || !hits.is_finite() || !steps.is_finite() {
        return f64::NAN;
    }
    let n = steps.floor();
    if n < 1.0 || n > MAX_EUCLID_STEPS as f64 {
        return f64::NAN;
    }
    let k = hits.floor().clamp(0.0, n);
    let i = x.floor().rem_euclid(n);
    if (i * k).rem_euclid(n) < k { 1.0 } else { 0.0 }
}

/// One sample of `pat(x..x..x.)` at `x`.
///
/// The step index is `floor(x)` wrapped into `n` positions, the length of
/// the mark string. A hit is 1, a rest is 0. Nonfinite input or an empty
/// pattern is undefined.
pub(crate) fn pattern_pulse(x: f64, hits: &[bool]) -> f64 {
    let n = hits.len();
    if !x.is_finite() || n == 0 || n > MAX_EUCLID_STEPS {
        return f64::NAN;
    }
    let i = x.floor().rem_euclid(n as f64);
    match hits.get(i as usize) {
        Some(true) => 1.0,
        Some(false) => 0.0,
        None => f64::NAN,
    }
}

/// One sample of `note("c e g")` at `x`.
///
/// The step index is `floor(x)` wrapped into `n` positions, the length of
/// the named melody. A pitch is its MIDI number. A rest is undefined.
/// Nonfinite input or an empty melody is undefined.
pub(crate) fn notes_pulse(x: f64, notes: &[Option<u8>]) -> f64 {
    let n = notes.len();
    if !x.is_finite() || n == 0 || n > MAX_EUCLID_STEPS {
        return f64::NAN;
    }
    let i = x.floor().rem_euclid(n as f64);
    match notes.get(i as usize) {
        Some(Some(midi)) => f64::from(*midi),
        Some(None) | None => f64::NAN,
    }
}

fn is_integer_value(value: f64) -> bool {
    value.is_finite() && value == value.trunc()
}

/// Pattern-text view of one 0/1 graph on an integer window.
///
/// Returns [`None`] when the window is not an integer span in
/// `1..=MAX_EUCLID_STEPS`, or when any step is not constantly 0 or 1.
#[must_use]
pub fn pattern_row(
    expr: &Expr,
    xmin: f64,
    xmax: f64,
    a: f64,
    sliders: &[crate::slider::StudioSlider],
) -> Option<String> {
    if !is_integer_value(xmin) || !is_integer_value(xmax) {
        return None;
    }
    let span = xmax - xmin;
    if span < 1.0 || span > MAX_EUCLID_STEPS as f64 {
        return None;
    }
    let start = xmin as i64;
    let count = span as usize;
    let mut marks = String::with_capacity(count);
    for offset in 0..count {
        let x = (start + offset as i64) as f64;
        let at_start = eval_named(expr, x, a, sliders);
        let at_mid = eval_named(expr, x + 0.5, a, sliders);
        if at_start != at_mid {
            return None;
        }
        let mark = if at_start == 1.0 {
            PATTERN_HIT
        } else if at_start == 0.0 {
            PATTERN_REST
        } else {
            return None;
        };
        marks.push(mark);
    }
    Some(marks)
}

/// Numbered step-grid caption of pattern rows.
///
/// The header is the 1-based step index, ones digit only, so an eight-step
/// tresillo is `12345678` over `x..x..x.`. Empty when there are no rows, or
/// when the rows disagree about how many steps they have. This is the same
/// reading as [`StudioCreation::pattern_rows`], not a second document.
#[must_use]
pub fn pattern_grid_text(rows: &[String]) -> Option<String> {
    let width = rows.first()?.chars().count();
    if width == 0 || rows.iter().any(|row| row.chars().count() != width) {
        return None;
    }
    let header: String = (1..=width)
        .map(|step| char::from_digit((step % 10) as u32, 10).unwrap_or('0'))
        .collect();
    let mut text = header;
    for row in rows {
        text.push('\n');
        text.push_str(row);
    }
    Some(text)
}

fn piano_roll_note_count(creation: &StudioCreation) -> usize {
    creation.step_count().unwrap_or(PIANO_ROLL_COLUMNS)
}

fn melody_semitone(freq: f32) -> Option<i32> {
    if !freq.is_finite() || freq <= 0.0 {
        return None;
    }
    let ratio = freq / PIANO_ROLL_ROOT_HZ;
    if !ratio.is_finite() || ratio <= 0.0 {
        return None;
    }
    let semitones = 12.0 * crate::fmath::log2_f32(ratio);
    if !semitones.is_finite() {
        return None;
    }
    Some(semitones.round() as i32)
}

/// Piano-roll rows of the sung MIDI voice: high pitch first.
///
/// Each row is a semitone offset from [`PIANO_ROLL_ROOT_HZ`] and a string of
/// tracker marks, one column per sung note. Empty when the creation is
/// silent or a frequency cannot be named as a semitone.
fn pattern_lead_samples(creation: &StudioCreation) -> Option<Vec<f64>> {
    if creation.pattern_rows().is_empty() {
        return None;
    }
    match creation.kind() {
        StudioKind::Graph | StudioKind::Program => {}
        StudioKind::Parametric | StudioKind::Field => return None,
    }
    let program = creation.program().ok()?;
    let xmin = creation.xmin();
    let xmax = creation.xmax();
    if !is_integer_value(xmin) || !is_integer_value(xmax) {
        return None;
    }
    let count = (xmax - xmin) as usize;
    if !(1..=MAX_EUCLID_STEPS).contains(&count) {
        return None;
    }
    let start = xmin as i64;
    let mut samples = Vec::with_capacity(count);
    for offset in 0..count {
        let y = eval_named(
            program.voice_expression(),
            (start + offset as i64) as f64,
            creation.a(),
            creation.sliders(),
        );
        if !y.is_finite() {
            return None;
        }
        samples.push(y);
    }
    Some(samples)
}

fn named_note_step_samples(creation: &StudioCreation) -> Option<Vec<f64>> {
    match creation.kind() {
        StudioKind::Graph | StudioKind::Program => {}
        StudioKind::Parametric | StudioKind::Field => return None,
    }
    let program = creation.program().ok()?;
    if !matches!(program.voice_expression(), Expr::Notes(_)) {
        return None;
    }
    if !is_integer_value(creation.xmin()) || !is_integer_value(creation.xmax()) {
        return None;
    }
    let count = (creation.xmax() - creation.xmin()) as usize;
    if !(1..=MAX_EUCLID_STEPS).contains(&count) {
        return None;
    }
    let start = creation.xmin() as i64;
    let mut samples = Vec::with_capacity(count);
    for offset in 0..count {
        samples.push(eval_named(
            program.voice_expression(),
            (start + offset as i64) as f64,
            creation.a(),
            creation.sliders(),
        ));
    }
    Some(samples)
}

fn midi_hz(midi: f64) -> Option<f32> {
    if !midi.is_finite() || !(0.0..=127.0).contains(&midi) {
        return None;
    }
    let freq = 440.0 * crate::fmath::powf_f32(2.0_f32, (midi as f32 - 69.0) / 12.0);
    (freq.is_finite() && freq > 0.0).then_some(freq)
}

fn spec_from_midi_samples(samples: &[f64]) -> SoundSpec {
    const STEP: f32 = 0.12;
    if samples.is_empty() {
        return SoundSpec {
            duration: STEP,
            notes: Vec::new(),
        };
    }
    let notes: Vec<Note> = samples
        .iter()
        .enumerate()
        .filter_map(|(i, &y)| {
            let freq = midi_hz(y)?;
            Some(Note {
                freq,
                start: i as f32 * STEP,
                dur: STEP * 1.4,
                amp: 0.3,
            })
        })
        .collect();
    SoundSpec {
        duration: samples.len() as f32 * STEP + 0.3,
        notes,
    }
}

fn piano_roll_from_midi_samples(samples: &[f64]) -> Option<Vec<(i32, String)>> {
    if samples.is_empty() || samples.len() > MAX_MELODY_NOTES {
        return None;
    }
    let mut pitches = Vec::with_capacity(samples.len());
    for &y in samples {
        if !y.is_finite() {
            pitches.push(None);
            continue;
        }
        pitches.push(Some(melody_semitone(midi_hz(y)?)?));
    }
    if pitches.iter().all(Option::is_none) {
        return None;
    }
    let mut unique: Vec<i32> = pitches.iter().copied().flatten().collect();
    unique.sort_unstable();
    unique.dedup();
    unique.reverse();
    let rows = unique
        .into_iter()
        .map(|pitch| {
            let marks: String = pitches
                .iter()
                .map(|step| {
                    if *step == Some(pitch) {
                        PATTERN_HIT
                    } else {
                        PATTERN_REST
                    }
                })
                .collect();
            (pitch, marks)
        })
        .collect();
    Some(rows)
}

fn piano_roll_spec(creation: &StudioCreation, notes: usize) -> Option<SoundSpec> {
    let spec = if let Some(samples) = named_note_step_samples(creation) {
        spec_from_midi_samples(&samples)
    } else if let Some(samples) = pattern_lead_samples(creation) {
        spec_from_samples(&samples, creation.scale())
    } else {
        creation.to_midi_melody(notes)
    };
    (!spec.notes.is_empty()).then_some(spec)
}

fn piano_roll(creation: &StudioCreation, notes: usize) -> Option<Vec<(i32, String)>> {
    if let Some(samples) = named_note_step_samples(creation) {
        return piano_roll_from_midi_samples(&samples);
    }
    let spec = piano_roll_spec(creation, notes)?;
    let pitches: Vec<i32> = spec
        .notes
        .iter()
        .map(|note| melody_semitone(note.freq))
        .collect::<Option<Vec<_>>>()?;
    if pitches.is_empty() || pitches.len() > MAX_MELODY_NOTES {
        return None;
    }
    let mut unique = pitches.clone();
    unique.sort_unstable();
    unique.dedup();
    unique.reverse();
    let rows = unique
        .into_iter()
        .map(|pitch| {
            let marks: String = pitches
                .iter()
                .map(|step| {
                    if *step == pitch {
                        PATTERN_HIT
                    } else {
                        PATTERN_REST
                    }
                })
                .collect();
            (pitch, marks)
        })
        .collect();
    Some(rows)
}

/// Labeled piano-roll caption of the sung MIDI voice.
///
/// The header is the 1-based note index, ones digit only, indented to the
/// pitch labels. Tresillo on eight steps is two rows: hits at 24 semitones
/// and rests at the root. Empty when the creation is silent. This is the
/// same reading as [`StudioCreation::piano_roll_text`], not a second document.
#[must_use]
pub fn piano_roll_text(creation: &StudioCreation, notes: usize) -> Option<String> {
    let rows = piano_roll(creation, notes)?;
    let width = rows.first()?.1.chars().count();
    if width == 0 || rows.iter().any(|(_, marks)| marks.chars().count() != width) {
        return None;
    }
    let label_width = rows
        .iter()
        .map(|(pitch, _)| pitch.to_string().len())
        .max()?;
    let header: String = (1..=width)
        .map(|step| char::from_digit((step % 10) as u32, 10).unwrap_or('0'))
        .collect();
    let indent = " ".repeat(label_width);
    let mut text = format!("{indent} {header}");
    for (pitch, marks) in &rows {
        text.push('\n');
        text.push_str(&format!("{pitch:label_width$} {marks}"));
    }
    Some(text)
}

/// Evaluate a parsed expression at variable `x` and parameter `a`.
///
/// Named sliders that are not in a table evaluate at one, the same default
/// `a` uses. Pass [`eval_named`] when the creation binds them.
#[must_use]
pub fn eval(expr: &Expr, x: f64, a: f64) -> f64 {
    eval_named(expr, x, a, &[])
}

/// Evaluate a parsed expression with named sliders bound.
#[must_use]
pub fn eval_named(expr: &Expr, x: f64, a: f64, sliders: &[crate::slider::StudioSlider]) -> f64 {
    match expr {
        Expr::Num(n) => *n,
        Expr::Var => x,
        Expr::Param => a,
        Expr::Slider(name) => crate::slider::slider_value(name, sliders),
        // A curve is parsed against a grammar that cannot produce these, so
        // they do not arise here. They are answered rather than ignored
        // because a point of the plane genuinely has no value on the line.
        Expr::VarIm | Expr::Point | Expr::ImagUnit => f64::NAN,
        Expr::Neg(inner) => -eval_named(inner, x, a, sliders),
        Expr::Bin(op, lhs, rhs) => {
            let (lhs, rhs) = (
                eval_named(lhs, x, a, sliders),
                eval_named(rhs, x, a, sliders),
            );
            match op {
                Op::Add => lhs + rhs,
                Op::Sub => lhs - rhs,
                Op::Mul => lhs * rhs,
                Op::Div => lhs / rhs,
                Op::Pow => crate::fmath::powf(lhs, rhs),
            }
        }
        Expr::Call(func, arg) => {
            let arg = eval_named(arg, x, a, sliders);
            match func {
                Func::Sin => crate::fmath::sin(arg),
                Func::Cos => crate::fmath::cos(arg),
                Func::Tan => crate::fmath::tan(arg),
                Func::Tanh => crate::fmath::tanh(arg),
                Func::Exp => crate::fmath::exp(arg),
                Func::Ln => crate::fmath::ln(arg),
                Func::Abs => arg.abs(),
                Func::Sqrt => arg.sqrt(),
                Func::Floor => arg.floor(),
                Func::Re | Func::Conj => arg,
                Func::Im => 0.0,
                Func::Arg => {
                    if arg > 0.0 {
                        0.0
                    } else if arg < 0.0 {
                        PI
                    } else {
                        f64::NAN
                    }
                }
            }
        }
        Expr::PairCall(func, lhs, rhs) => {
            let (lhs, rhs) = (
                eval_named(lhs, x, a, sliders),
                eval_named(rhs, x, a, sliders),
            );
            if lhs.is_nan() || rhs.is_nan() {
                return f64::NAN;
            }
            match func {
                PairFunc::Mod => lhs.rem_euclid(rhs),
                PairFunc::Min => lhs.min(rhs),
                PairFunc::Max => lhs.max(rhs),
                PairFunc::Euclid => euclid_pulse(x, lhs, rhs),
            }
        }
        Expr::Pattern(hits) => pattern_pulse(x, hits),
        Expr::Notes(notes) => notes_pulse(x, notes),
    }
}

/// Evaluate a parsed field expression at the plane point `z` and parameter `a`.
///
/// The parameter stays real: it is one dial, and a dial that could leave the
/// line would need two. Functions with no meaning off the line, `floor`,
/// `mod`, `min`, `max`, and `euclid`, refuse a value with an imaginary part rather than
/// invent an ordering for the plane, and a refusal reaches the renderer as an
/// undefined sample. `ln`, `sqrt`, and a fractional power take their principal
/// branch, so a field built on one really does carry the seam that branch has.
#[must_use]
pub fn eval_field(expr: &Expr, z: Complex, a: f64) -> Complex {
    eval_field_named(expr, z, a, &[])
}

/// Evaluate a parsed field expression with named sliders bound.
#[must_use]
pub fn eval_field_named(
    expr: &Expr,
    z: Complex,
    a: f64,
    sliders: &[crate::slider::StudioSlider],
) -> Complex {
    match expr {
        Expr::Num(n) => Complex::real(*n),
        Expr::Var => Complex::real(z.re),
        Expr::VarIm => Complex::real(z.im),
        Expr::Point => z,
        Expr::ImagUnit => Complex::I,
        Expr::Param => Complex::real(a),
        Expr::Slider(name) => Complex::real(crate::slider::slider_value(name, sliders)),
        Expr::Neg(inner) => -eval_field_named(inner, z, a, sliders),
        Expr::Bin(op, lhs, rhs) => {
            let (lhs, rhs) = (
                eval_field_named(lhs, z, a, sliders),
                eval_field_named(rhs, z, a, sliders),
            );
            match op {
                Op::Add => lhs + rhs,
                Op::Sub => lhs - rhs,
                Op::Mul => lhs * rhs,
                Op::Div => lhs / rhs,
                Op::Pow => lhs.powc(rhs),
            }
        }
        Expr::Call(func, arg) => {
            let arg = eval_field_named(arg, z, a, sliders);
            match func {
                Func::Sin => arg.sin(),
                Func::Cos => arg.cos(),
                Func::Tan => arg.tan(),
                Func::Tanh => arg.tanh(),
                Func::Exp => arg.exp(),
                Func::Ln => arg.ln(),
                Func::Abs => Complex::real(arg.abs()),
                Func::Sqrt => arg.sqrt(),
                Func::Floor => real_only(arg, f64::floor),
                Func::Re => Complex::real(arg.re),
                Func::Im => Complex::real(arg.im),
                Func::Arg => Complex::real(arg.arg()),
                Func::Conj => arg.conj(),
            }
        }
        Expr::PairCall(func, lhs, rhs) => {
            let (lhs, rhs) = (
                eval_field_named(lhs, z, a, sliders),
                eval_field_named(rhs, z, a, sliders),
            );
            if !lhs.is_real() || !rhs.is_real() || lhs.is_nan() || rhs.is_nan() {
                return Complex::UNDEFINED;
            }
            Complex::real(match func {
                PairFunc::Mod => lhs.re.rem_euclid(rhs.re),
                PairFunc::Min => lhs.re.min(rhs.re),
                PairFunc::Max => lhs.re.max(rhs.re),
                PairFunc::Euclid => euclid_pulse(z.re, lhs.re, rhs.re),
            })
        }
        Expr::Pattern(hits) => Complex::real(pattern_pulse(z.re, hits)),
        Expr::Notes(notes) => Complex::real(notes_pulse(z.re, notes)),
    }
}

/// Apply a function that only the real line defines, refusing anything else.
fn real_only(value: Complex, apply: fn(f64) -> f64) -> Complex {
    if value.is_real() {
        return Complex::real(apply(value.re));
    }
    Complex::UNDEFINED
}

/// The most notes a melody may hold. Each note is a fixed slice of time and a
/// sample buffer, so an unbounded count (a hostile `--notes`) would drive an
/// unbounded allocation; this bounds it to a couple of minutes of audio while
/// staying far above any real curve's detail.
pub const MAX_MELODY_NOTES: usize = 512;

/// Turn an expression into a melody: sample `y = f(x)` across `[xmin, xmax]` and
/// map each value to a pitch, stepping through time. You hear the curve.
#[must_use]
pub fn to_melody(expr: &Expr, xmin: f64, xmax: f64, notes: usize, a: f64) -> SoundSpec {
    to_melody_with_scale(expr, xmin, xmax, notes, a, StudioScale::Continuous)
}

/// Turn one expression into a melody through a named, portable pitch map.
#[must_use]
pub fn to_melody_with_scale(
    expr: &Expr,
    xmin: f64,
    xmax: f64,
    notes: usize,
    a: f64,
    scale: StudioScale,
) -> SoundSpec {
    to_melody_with_scale_named(expr, xmin, xmax, notes, a, &[], scale)
}

fn silent_spec() -> SoundSpec {
    SoundSpec {
        duration: 0.12,
        notes: Vec::new(),
    }
}

fn mix_overlay_melodies(
    expressions: &[Expr],
    xmin: f64,
    xmax: f64,
    notes: usize,
    a: f64,
    sliders: &[crate::slider::StudioSlider],
    scale: StudioScale,
) -> SoundSpec {
    let mut mixed = silent_spec();
    for expression in expressions {
        let voice = to_melody_with_scale_named(expression, xmin, xmax, notes, a, sliders, scale);
        mixed.duration = mixed.duration.max(voice.duration);
        mixed.notes.extend(voice.notes);
    }
    mixed
        .notes
        .sort_by(|left, right| left.start.total_cmp(&right.start));
    mixed
}

/// Height and phase along the real axis, using the plate's own numbers.
///
/// Time walks `x` through `[xmin, xmax]` at `y = 0`. Height is the doubling
/// ladder. Phase is the argument wheel. The zero reading is a proof about a
/// cell, not a sample, so it stays silent.
#[expect(
    clippy::too_many_arguments,
    reason = "a field voice is the formula, reading, window, count, knob, sliders, and scale"
)]
fn field_to_melody(
    expr: &Expr,
    reading: FieldReading,
    xmin: f64,
    xmax: f64,
    notes: usize,
    a: f64,
    sliders: &[crate::slider::StudioSlider],
    scale: StudioScale,
) -> SoundSpec {
    if reading == FieldReading::Zero {
        return silent_spec();
    }
    let notes = notes.clamp(1, MAX_MELODY_NOTES);
    let denom = (notes as f64 - 1.0).max(1.0);
    let samples: Vec<f32> = (0..notes)
        .filter_map(|i| {
            let x = xmin + (xmax - xmin) * i as f64 / denom;
            let value = eval_field_named(expr, Complex::real(x), a, sliders);
            let unit = match reading {
                FieldReading::Height => height_measure(value),
                FieldReading::Phase => phase_measure(value),
                FieldReading::Zero => None,
            }?;
            Some(unit as f32)
        })
        .collect();
    melody_from_norms(&samples, scale)
}

fn melody_from_norms(samples: &[f32], scale: StudioScale) -> SoundSpec {
    if samples.is_empty() {
        return silent_spec();
    }
    let step = 0.12_f32;
    let note_vec: Vec<Note> = samples
        .iter()
        .enumerate()
        .map(|(i, &norm)| {
            let semitones = quantized_semitones(norm.clamp(0.0, 1.0) * 24.0, scale);
            Note {
                freq: 220.0 * crate::fmath::powf_f32(2.0_f32, semitones / 12.0),
                start: i as f32 * step,
                dur: step * 1.4,
                amp: 0.3,
            }
        })
        .collect();
    SoundSpec {
        duration: note_vec.len() as f32 * step + 0.3,
        notes: note_vec,
    }
}

/// One step of the graph pitch map, in seconds.
const MELODY_STEP: f32 = 0.12;

fn melody_note(y: f64, index: usize, ymin: f64, ymax: f64, scale: StudioScale) -> Note {
    let amplitude_scale = ymin.abs().max(ymax.abs()).max(1.0);
    let scaled_min = ymin / amplitude_scale;
    let span = (ymax / amplitude_scale - scaled_min).max(f64::EPSILON);
    let norm = ((y / amplitude_scale - scaled_min) / span).clamp(0.0, 1.0) as f32;
    let semitones = quantized_semitones(norm * 24.0, scale);
    Note {
        freq: 220.0 * crate::fmath::powf_f32(2.0_f32, semitones / 12.0),
        start: index as f32 * MELODY_STEP,
        dur: MELODY_STEP * 1.4,
        amp: 0.3,
    }
}

/// Duration of a note immediately before a certified between-sample break.
///
/// Half a step (`0.06s`) sits strictly past the preceding note's envelope end
/// (`0.048s` into the current step) and strictly before the next note's onset
/// (`0.12s`), producing `60 ms` of exact silence across a certified break.
const MELODY_BREAK_DUR: f32 = MELODY_STEP * 0.5;

fn spec_from_samples(samples: &[f64], scale: StudioScale) -> SoundSpec {
    spec_from_samples_with_breaks(samples, &[], scale)
}

fn spec_from_samples_with_breaks(
    samples: &[f64],
    breaks: &[bool],
    scale: StudioScale,
) -> SoundSpec {
    let mut finite = samples.iter().copied().filter(|y| y.is_finite());
    let Some(first) = finite.next() else {
        return SoundSpec {
            duration: MELODY_STEP,
            notes: Vec::new(),
        };
    };
    let mut ymin = first;
    let mut ymax = first;
    for y in finite {
        ymin = ymin.min(y);
        ymax = ymax.max(y);
    }
    let mut note_vec = Vec::with_capacity(samples.len());
    for (index, &y) in samples.iter().enumerate() {
        if !y.is_finite() {
            continue;
        }
        let mut note = melody_note(y, index, ymin, ymax, scale);
        if breaks.get(index).copied().unwrap_or(false)
            && samples.get(index + 1).is_some_and(|next| next.is_finite())
        {
            note.dur = MELODY_BREAK_DUR;
        }
        note_vec.push(note);
    }
    SoundSpec {
        duration: samples.len() as f32 * MELODY_STEP + 0.3,
        notes: note_vec,
    }
}

fn push_axis_notes(
    notes: &mut Vec<Note>,
    samples: &[f64],
    breaks: &[bool],
    ymin: f64,
    ymax: f64,
    scale: StudioScale,
) {
    for (index, sample) in samples.iter().copied().enumerate() {
        if sample.is_finite() {
            let mut note = melody_note(sample, index, ymin, ymax, scale);
            if breaks.get(index).copied().unwrap_or(false)
                && samples.get(index + 1).is_some_and(|next| next.is_finite())
            {
                note.dur = MELODY_BREAK_DUR;
            }
            notes.push(note);
        }
    }
}

/// Sing a graph and its slope on one shared vertical axis.
///
/// Both columns are sampled on the same grid. Finite samples from either
/// column set one `ymin` and `ymax`, and each voice uses the graph pitch
/// map on that axis. A non-finite sample is omitted, and its grid index
/// stays put, so the two voices do not drift. Graph notes are written
/// first. The duration is one grid.
///
/// This is the live App voice for `sin(a*x)`. [`to_melody`] stays the
/// player's source, as do the postcard, the text preview, CLI `sing`, and
/// the MIDI file. Each sung voice uses the shared normalization. The pitch
/// interval is that normalization.
#[expect(
    clippy::too_many_arguments,
    reason = "a graph and its slope share one window, count, knob, slider table, and scale"
)]
#[must_use]
pub fn graph_and_slope_melody(
    graph: &Expr,
    slope: &Expr,
    xmin: f64,
    xmax: f64,
    notes: usize,
    a: f64,
    sliders: &[crate::slider::StudioSlider],
    scale: StudioScale,
) -> SoundSpec {
    let notes = notes.clamp(1, MAX_MELODY_NOTES);
    let denom = (notes as f64 - 1.0).max(1.0);
    let mut graph_samples = Vec::with_capacity(notes);
    let mut slope_samples = Vec::with_capacity(notes);
    for index in 0..notes {
        let x = xmin + (xmax - xmin) * index as f64 / denom;
        graph_samples.push(eval_named(graph, x, a, sliders));
        slope_samples.push(eval_named(slope, x, a, sliders));
    }
    let mut finite = graph_samples
        .iter()
        .chain(slope_samples.iter())
        .copied()
        .filter(|sample| sample.is_finite());
    let Some(first) = finite.next() else {
        return SoundSpec {
            duration: MELODY_STEP,
            notes: Vec::new(),
        };
    };
    let mut ymin = first;
    let mut ymax = first;
    for sample in finite {
        ymin = ymin.min(sample);
        ymax = ymax.max(sample);
    }
    let graph_breaks =
        crate::studio_gaps::analyze_graph_gaps(graph, xmin, xmax, notes, a, sliders).break_mask();
    let slope_breaks =
        crate::studio_gaps::analyze_graph_gaps(slope, xmin, xmax, notes, a, sliders).break_mask();
    let mut note_vec = Vec::new();
    push_axis_notes(
        &mut note_vec,
        &graph_samples,
        &graph_breaks,
        ymin,
        ymax,
        scale,
    );
    push_axis_notes(
        &mut note_vec,
        &slope_samples,
        &slope_breaks,
        ymin,
        ymax,
        scale,
    );
    note_vec.sort_by(|left, right| left.start.total_cmp(&right.start));
    SoundSpec {
        duration: notes as f32 * MELODY_STEP + 0.3,
        notes: note_vec,
    }
}

/// Turn one expression into a melody with named sliders bound.
#[must_use]
pub fn to_melody_with_scale_named(
    expr: &Expr,
    xmin: f64,
    xmax: f64,
    notes: usize,
    a: f64,
    sliders: &[crate::slider::StudioSlider],
    scale: StudioScale,
) -> SoundSpec {
    if let Expr::Notes(_) = expr {
        if is_integer_value(xmin) && is_integer_value(xmax) {
            let span = xmax - xmin;
            if span >= 1.0 && span <= MAX_EUCLID_STEPS as f64 {
                let start = xmin as i64;
                let count = span as usize;
                let samples: Vec<f64> = (0..count)
                    .map(|offset| eval_named(expr, (start + offset as i64) as f64, a, sliders))
                    .collect();
                return spec_from_midi_samples(&samples);
            }
        }
        let notes = notes.clamp(1, MAX_MELODY_NOTES);
        let denom = (notes as f64 - 1.0).max(1.0);
        let samples: Vec<f64> = (0..notes)
            .map(|i| eval_named(expr, xmin + (xmax - xmin) * i as f64 / denom, a, sliders))
            .collect();
        return spec_from_midi_samples(&samples);
    }
    let notes = notes.clamp(1, MAX_MELODY_NOTES);
    let denom = (notes as f64 - 1.0).max(1.0);
    let samples: Vec<f64> = (0..notes)
        .map(|i| eval_named(expr, xmin + (xmax - xmin) * i as f64 / denom, a, sliders))
        .collect();
    let breaks =
        crate::studio_gaps::analyze_graph_gaps(expr, xmin, xmax, notes, a, sliders).break_mask();
    spec_from_samples_with_breaks(&samples, &breaks, scale)
}

fn quantized_semitones(value: f32, scale: StudioScale) -> f32 {
    if scale == StudioScale::Continuous {
        return value;
    }
    let classes: &[i32] = match scale {
        StudioScale::Continuous => unreachable!("returned above"),
        StudioScale::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        StudioScale::Major => &[0, 2, 4, 5, 7, 9, 11],
        StudioScale::Minor => &[0, 2, 3, 5, 7, 8, 10],
        StudioScale::Pentatonic => &[0, 2, 4, 7, 9],
    };
    let value = value.clamp(0.0, 24.0);
    (0..=2)
        .flat_map(|octave| {
            classes
                .iter()
                .map(move |class| (octave * 12 + class) as f32)
        })
        .filter(|candidate| *candidate <= 24.0)
        .min_by(|left, right| {
            (left - value)
                .abs()
                .total_cmp(&(right - value).abs())
                .then_with(|| left.total_cmp(right))
        })
        .unwrap_or(0.0)
}

/// Plot `source` as ASCII over `[xmin, xmax]` at parameter `a`, auto-scaling y.
/// Returns the picture and the y range it covered.
///
/// # Errors
/// Returns a message if the expression does not parse, the ranges are invalid,
/// or the function is undefined across the whole range.
pub fn plot_text(
    source: &str,
    xmin: f64,
    xmax: f64,
    a: f64,
    width: usize,
    height: usize,
) -> Result<(String, f64, f64), String> {
    let expr = parse(source)?;
    plot_parsed_text(&expr, xmin, xmax, a, width, height)
        .map_err(|error| error.message().to_string())
}

/// Bounded text rendering and its planar bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct StudioPlot {
    /// Rendered character path.
    pub text: String,
    /// Lowest finite x-coordinate drawn.
    pub xmin: f64,
    /// Highest finite x-coordinate drawn.
    pub xmax: f64,
    /// Lowest finite y-coordinate drawn.
    pub ymin: f64,
    /// Highest finite y-coordinate drawn.
    pub ymax: f64,
    /// Unresolved cells reported by a Field zero-set plate (0 for non-fields and sampled readings).
    pub field_unresolved: usize,
    /// Undefined cells reported by a Field plate (0 for non-fields).
    pub field_undefined: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlotTextError {
    InvalidGeometry,
    Undefined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProgramPlotError {
    Sampling(PlotTextError),
    UnrepresentablePlanarRange,
}

impl ProgramPlotError {
    const fn message(self) -> &'static str {
        match self {
            Self::Sampling(error) => error.message(),
            Self::UnrepresentablePlanarRange => {
                "the planar coordinate range cannot be represented faithfully"
            }
        }
    }
}

fn plot_program_text(
    program: &StudioProgram,
    input_min: f64,
    input_max: f64,
    a: f64,
    sliders: &[crate::slider::StudioSlider],
    width: usize,
    height: usize,
) -> Result<StudioPlot, ProgramPlotError> {
    if width < 2 || height < 2 || input_max <= input_min {
        return Err(ProgramPlotError::Sampling(PlotTextError::InvalidGeometry));
    }
    let mut canvas = crate::canvas::Canvas::new(width, height);
    let (xmin, xmax, ymin, ymax) =
        plot_program_surface(program, input_min, input_max, a, sliders, &mut canvas)?;
    Ok(StudioPlot {
        text: canvas.to_text(),
        xmin,
        xmax,
        ymin,
        ymax,
        field_unresolved: 0,
        field_undefined: 0,
    })
}

fn plot_program_surface(
    program: &StudioProgram,
    input_min: f64,
    input_max: f64,
    a: f64,
    sliders: &[crate::slider::StudioSlider],
    surface: &mut dyn crate::surface::Surface,
) -> Result<(f64, f64, f64, f64), ProgramPlotError> {
    let (width, height) = surface.draw_bounds();
    if width < 2 || height < 2 || input_max <= input_min {
        return Err(ProgramPlotError::Sampling(PlotTextError::InvalidGeometry));
    }
    match program {
        StudioProgram::Graph { expression, .. } => {
            plot_parsed_surface_named(expression, input_min, input_max, a, sliders, surface)
                .map(|(ymin, ymax)| (input_min, input_max, ymin, ymax))
                .map_err(ProgramPlotError::Sampling)
        }
        StudioProgram::Parametric { .. } => {
            let sample_count = width.saturating_mul(4).clamp(64, 16_384);
            let denom = (sample_count - 1) as f64;
            let points: Vec<Option<(f64, f64)>> = (0..sample_count)
                .map(|index| {
                    let input = input_min + (input_max - input_min) * index as f64 / denom;
                    program.point_named(input, a, sliders)
                })
                .collect();
            let finite: Vec<(f64, f64)> = points.iter().flatten().copied().collect();
            if finite.is_empty() {
                return Err(ProgramPlotError::Sampling(PlotTextError::Undefined));
            }
            let xmin = finite
                .iter()
                .map(|point| point.0)
                .fold(f64::INFINITY, f64::min);
            let xmax = finite
                .iter()
                .map(|point| point.0)
                .fold(f64::NEG_INFINITY, f64::max);
            let ymin = finite
                .iter()
                .map(|point| point.1)
                .fold(f64::INFINITY, f64::min);
            let ymax = finite
                .iter()
                .map(|point| point.1)
                .fold(f64::NEG_INFINITY, f64::max);
            let projection = crate::PlanarProjection::fit(
                surface,
                (0, 0, width, height),
                (xmin, xmax),
                (ymin, ymax),
            )
            .ok_or(ProgramPlotError::UnrepresentablePlanarRange)?;
            let mut previous: Option<(i32, i32)> = None;
            for point in points {
                let Some((sx, sy)) = point.and_then(|(x, y)| projection.point(x, y)) else {
                    previous = None;
                    continue;
                };
                if let Some((px, py)) = previous {
                    surface.line(px, py, sx, sy, '#');
                } else {
                    surface.plot(sx, sy, '#');
                }
                previous = Some((sx, sy));
            }
            Ok((xmin, xmax, ymin, ymax))
        }
        StudioProgram::Field { .. } => {
            Err(ProgramPlotError::Sampling(PlotTextError::InvalidGeometry))
        }
        StudioProgram::Program { expressions, .. } => {
            plot_overlay_surface(expressions, input_min, input_max, a, sliders, surface)
                .map(|(ymin, ymax)| (input_min, input_max, ymin, ymax))
                .map_err(ProgramPlotError::Sampling)
        }
    }
}

fn plot_overlay_surface(
    expressions: &[Expr],
    xmin: f64,
    xmax: f64,
    a: f64,
    sliders: &[crate::slider::StudioSlider],
    surface: &mut dyn crate::surface::Surface,
) -> Result<(f64, f64), PlotTextError> {
    let (width, height) = surface.draw_bounds();
    if width < 2 || height < 2 || xmax <= xmin {
        return Err(PlotTextError::InvalidGeometry);
    }
    let curves: Vec<Vec<(usize, f64)>> = expressions
        .iter()
        .map(|expression| {
            (0..width)
                .map(|i| {
                    let x = xmin + (xmax - xmin) * i as f64 / (width as f64 - 1.0);
                    (i, eval_named(expression, x, a, sliders))
                })
                .filter(|(_, y)| y.is_finite())
                .collect()
        })
        .collect();
    let finite: Vec<(usize, f64)> = curves.iter().flatten().copied().collect();
    if finite.is_empty() {
        return Err(PlotTextError::Undefined);
    }
    let ymin = finite
        .iter()
        .map(|point| point.1)
        .fold(f64::INFINITY, f64::min);
    let ymax = finite
        .iter()
        .map(|point| point.1)
        .fold(f64::NEG_INFINITY, f64::max);
    for (index, (expression, samples)) in expressions.iter().zip(curves.iter()).enumerate() {
        let mark = PROGRAM_MARKS[index.min(PROGRAM_MARKS.len() - 1)];
        let breaks =
            crate::studio_gaps::analyze_graph_gaps(expression, xmin, xmax, width, a, sliders)
                .break_mask();
        paint_graph_samples(surface, samples, &breaks, ymin, ymax, mark);
    }
    Ok((ymin, ymax))
}

impl PlotTextError {
    const fn message(self) -> &'static str {
        match self {
            Self::InvalidGeometry => "need width >= 2, height >= 2, and xmax > xmin",
            Self::Undefined => "nothing to plot: the function is undefined across this range",
        }
    }
}

pub(crate) fn plot_parsed_text(
    expr: &Expr,
    xmin: f64,
    xmax: f64,
    a: f64,
    width: usize,
    height: usize,
) -> Result<(String, f64, f64), PlotTextError> {
    plot_parsed_text_named(expr, xmin, xmax, a, &[], width, height)
}

pub(crate) fn plot_parsed_text_named(
    expr: &Expr,
    xmin: f64,
    xmax: f64,
    a: f64,
    sliders: &[crate::slider::StudioSlider],
    width: usize,
    height: usize,
) -> Result<(String, f64, f64), PlotTextError> {
    let mut canvas = crate::canvas::Canvas::new(width, height);
    let (ymin, ymax) = plot_parsed_surface_named(expr, xmin, xmax, a, sliders, &mut canvas)?;
    Ok((canvas.to_text(), ymin, ymax))
}

fn plot_parsed_surface_named(
    expr: &Expr,
    xmin: f64,
    xmax: f64,
    a: f64,
    sliders: &[crate::slider::StudioSlider],
    surface: &mut dyn crate::surface::Surface,
) -> Result<(f64, f64), PlotTextError> {
    let (width, height) = surface.draw_bounds();
    if width < 2 || height < 2 || xmax <= xmin {
        return Err(PlotTextError::InvalidGeometry);
    }
    let samples: Vec<(usize, f64)> = (0..width)
        .map(|i| {
            let x = xmin + (xmax - xmin) * i as f64 / (width as f64 - 1.0);
            (i, eval_named(expr, x, a, sliders))
        })
        .filter(|(_, y)| y.is_finite())
        .collect();
    if samples.is_empty() {
        return Err(PlotTextError::Undefined);
    }
    let ymin = samples.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let ymax = samples
        .iter()
        .map(|p| p.1)
        .fold(f64::NEG_INFINITY, f64::max);
    let breaks =
        crate::studio_gaps::analyze_graph_gaps(expr, xmin, xmax, width, a, sliders).break_mask();
    paint_graph_samples(surface, &samples, &breaks, ymin, ymax, '#');
    Ok((ymin, ymax))
}

/// Map a finite sample `y` inside `[ymin, ymax]` to `[0.0, 1.0]` without
/// overflowing `ymax - ymin` when bounds span opposite floating-point extremes.
#[must_use]
pub fn normalized_graph_y(y: f64, ymin: f64, ymax: f64) -> f64 {
    if !y.is_finite() || !ymin.is_finite() || !ymax.is_finite() {
        return 0.5;
    }
    let scale = ymin.abs().max(ymax.abs()).max(1.0);
    let s_ymin = ymin / scale;
    let s_ymax = ymax / scale;
    let s_y = y / scale;
    let span = (s_ymax - s_ymin).max(1e-9 / scale);
    ((s_y - s_ymin) / span).clamp(0.0, 1.0)
}

/// Adjacent finite columns form a segment unless a skipped sample or a
/// certified discontinuity break separates them.
fn paint_graph_samples(
    surface: &mut dyn crate::surface::Surface,
    samples: &[(usize, f64)],
    breaks: &[bool],
    ymin: f64,
    ymax: f64,
    mark: char,
) {
    let bottom = surface.height() as f64 - 1.0;
    let mut previous: Option<(i32, i32)> = None;
    for &(column, y) in samples {
        let sx = column as i32;
        let norm = normalized_graph_y(y, ymin, ymax);
        let sy = (bottom - norm * bottom) as i32;
        if let Some((px, py)) = previous
            && px + 1 == sx
            && !breaks.get(px as usize).copied().unwrap_or(false)
        {
            surface.line(px, py, sx, sy, mark);
        } else {
            surface.plot(sx, sy, mark);
        }
        previous = Some((sx, sy));
    }
}

/// The most tokens an expression may hold. A real formula is tiny; this only
/// bites pathological input (a million parentheses), and it bounds both the
/// token vector and the AST that grows from it. Checked before any recursion
/// so a hostile expression is rejected at the door, not mid-descent.
pub const MAX_EXPR_TOKENS: usize = 4096;

/// The deepest the recursive-descent parser may nest. Every `(`, every `^`,
/// and every leading `-` adds a level, so this caps stack growth from
/// crafted input. A stack overflow in Rust aborts the process uncatchably,
/// so this guard is load-bearing on the MCP surface, not a nicety: the
/// `plot_expression` and `sing_expression` tools parse agent-supplied text.
const MAX_PARSE_DEPTH: usize = 64;

/// Parse an expression in `x`, or return a human-readable error.
///
/// # Errors
/// Returns a message describing the first problem (too many tokens, nesting
/// too deep, unexpected token, unknown name, unbalanced parentheses, or
/// trailing input).
pub fn parse(source: &str) -> Result<Expr, String> {
    parse_in(source, Grammar::Curve)
}

/// Parse a field expression over the complex plane.
///
/// The field grammar is the curve grammar plus the vocabulary a point of the
/// plane needs: `z` for the point itself, `y` for its imaginary coordinate
/// beside the `x` a curve already spells, `i` for the imaginary unit, and
/// `re`, `im`, `arg`, and `conj` for reading a value back apart. The curve
/// grammars share expression and bare-name checks, so an accepted curve keeps
/// its meaning when read as a field.
///
/// # Errors
/// Returns the same bounded parser diagnostics as [`parse`].
pub fn parse_field(source: &str) -> Result<Expr, String> {
    parse_in(source, Grammar::Field)
}

/// Which vocabulary an expression is read against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Grammar {
    /// One real variable and the parameter. What every saved curve uses.
    Curve,
    /// A point of the complex plane and the functions that read it.
    Field,
}

/// Whole-source tracker marks: `x..x..x.`.
///
/// A lone `x` stays the variable. A run of letters with no rest is not a
/// pattern. The form must include a `.` so variable names cannot be stolen.
fn tracker_pattern_from_source(source: &str) -> Result<Option<Vec<bool>>, String> {
    let compact: String = source.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.len() < 2 || !compact.contains('.') {
        return Ok(None);
    }
    if !compact
        .chars()
        .all(|mark| mark == PATTERN_HIT || mark == PATTERN_REST)
    {
        return Ok(None);
    }
    if compact.len() > MAX_EUCLID_STEPS {
        return Err(format!(
            "a tracker row may hold at most {MAX_EUCLID_STEPS} steps"
        ));
    }
    Ok(Some(
        compact.chars().map(|mark| mark == PATTERN_HIT).collect(),
    ))
}

fn parse_named_notes(text: &str, name_column: usize) -> Result<Expr, String> {
    let mut notes = Vec::new();
    for token in text.split_whitespace() {
        if notes.len() >= MAX_EUCLID_STEPS {
            return Err(format!(
                "note() may hold at most {MAX_EUCLID_STEPS} pitches at column {name_column}"
            ));
        }
        notes.push(parse_pitch_token(token, name_column)?);
    }
    if notes.is_empty() {
        return Err(format!(
            "note() needs at least one pitch at column {name_column}"
        ));
    }
    Ok(Expr::Notes(notes))
}

fn parse_pitch_token(token: &str, name_column: usize) -> Result<Option<u8>, String> {
    if token == "." {
        return Ok(None);
    }
    let mut chars = token.chars().peekable();
    let letter = chars
        .next()
        .ok_or_else(|| format!("note() expected a pitch at column {name_column}"))?;
    let base = match letter {
        'c' => 0,
        'd' => 2,
        'e' => 4,
        'f' => 5,
        'g' => 7,
        'a' => 9,
        'b' => 11,
        _ => {
            return Err(format!(
                "note() expected a pitch name at column {name_column}; found '{token}'"
            ));
        }
    };
    let accidental = match chars.peek() {
        Some('#') | Some('s') => {
            chars.next();
            1
        }
        Some('b') => {
            chars.next();
            -1
        }
        _ => 0,
    };
    let rest: String = chars.collect();
    let octave = if rest.is_empty() {
        4
    } else if rest.len() == 1 && rest.as_bytes()[0].is_ascii_digit() {
        i32::from(rest.as_bytes()[0] - b'0')
    } else {
        return Err(format!(
            "note() expected a pitch name at column {name_column}; found '{token}'"
        ));
    };
    let midi = (octave + 1) * 12 + base + accidental;
    if !(0..=127).contains(&midi) {
        return Err(format!(
            "note() pitch '{token}' is out of range at column {name_column}"
        ));
    }
    Ok(Some(midi as u8))
}

fn parse_in(source: &str, grammar: Grammar) -> Result<Expr, String> {
    let tokenized = tokenize(source)?;
    let tokens = tokenized.tokens;
    if tokens.len() > MAX_EXPR_TOKENS {
        return Err(format!(
            "expression is too complex; limit is {MAX_EXPR_TOKENS} tokens"
        ));
    }
    if let Some(hits) = tracker_pattern_from_source(source)? {
        return Ok(Expr::Pattern(hits));
    }
    let mut parser = Parser {
        tokens,
        columns: tokenized.columns,
        end_column: tokenized.end_column,
        pos: 0,
        grammar,
    };
    let expr = parser.expr(0)?;
    if parser.pos != parser.tokens.len() {
        return Err(format!(
            "unexpected trailing input at column {}",
            parser.current_column()
        ));
    }
    if let Expr::Slider(name) = &expr {
        let column = parser
            .tokens
            .iter()
            .zip(&parser.columns)
            .find_map(|(token, &column)| {
                matches!(token, Tok::Ident(identifier) if identifier == name).then_some(column)
            })
            .unwrap_or(1);
        return Err(format!(
            "unknown name '{name}' at column {column}; use a formula such as sin({name}*x) to introduce a named slider"
        ));
    }
    Ok(expr)
}

/// A token in an expression.
#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Comma,
    LParen,
    RParen,
    /// A tracker rest, and the decimal point when it is not part of a number.
    Dot,
    /// A quoted melody for `note("c e g")`.
    String(String),
}

impl Tok {
    fn diagnostic_name(&self) -> String {
        match self {
            Self::Num(_) => "number".to_string(),
            Self::Ident(name) => format!("name '{name}'"),
            Self::Plus => "'+'".to_string(),
            Self::Minus => "'-'".to_string(),
            Self::Star => "'*'".to_string(),
            Self::Slash => "'/'".to_string(),
            Self::Caret => "'^'".to_string(),
            Self::Comma => "','".to_string(),
            Self::LParen => "'('".to_string(),
            Self::RParen => "')'".to_string(),
            Self::Dot => "'.'".to_string(),
            Self::String(_) => "string".to_string(),
        }
    }
}

/// Split `source` into tokens.
struct Tokenized {
    tokens: Vec<Tok>,
    columns: Vec<usize>,
    end_column: usize,
}

fn tokenize(source: &str) -> Result<Tokenized, String> {
    let mut tokens = Vec::new();
    let mut columns = Vec::new();
    let chars: Vec<char> = source.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit()
            || (c == '.' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit())
        {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            let value = text
                .parse::<f64>()
                .map_err(|_| format!("bad number '{text}' at column {}", start + 1))?;
            tokens.push(Tok::Num(value));
            columns.push(start + 1);
        } else if c == '.' {
            tokens.push(Tok::Dot);
            columns.push(i + 1);
            i += 1;
        } else if c == '"' {
            let start = i;
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                if chars[i].is_control() {
                    return Err(format!(
                        "string cannot contain control characters at column {}",
                        start + 1
                    ));
                }
                i += 1;
            }
            if i >= chars.len() {
                return Err(format!("unclosed string at column {}", start + 1));
            }
            tokens.push(Tok::String(chars[start + 1..i].iter().collect()));
            columns.push(start + 1);
            i += 1;
        } else if c.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_alphanumeric() {
                i += 1;
            }
            tokens.push(Tok::Ident(chars[start..i].iter().collect()));
            columns.push(start + 1);
        } else {
            let column = i + 1;
            tokens.push(match c {
                '+' => Tok::Plus,
                '-' => Tok::Minus,
                '*' => Tok::Star,
                '/' => Tok::Slash,
                '^' => Tok::Caret,
                ',' => Tok::Comma,
                '(' => Tok::LParen,
                ')' => Tok::RParen,
                other => {
                    return Err(format!("unexpected character '{other}' at column {column}"));
                }
            });
            columns.push(column);
            i += 1;
        }
    }
    Ok(Tokenized {
        tokens,
        columns,
        end_column: chars.len() + 1,
    })
}

/// A recursive-descent parser over a token slice.
struct Parser {
    tokens: Vec<Tok>,
    columns: Vec<usize>,
    end_column: usize,
    pos: usize,
    grammar: Grammar,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> Option<Tok> {
        let tok = self.tokens.get(self.pos).cloned();
        if tok.is_some() {
            self.pos += 1;
        }
        tok
    }

    fn current_column(&self) -> usize {
        self.columns
            .get(self.pos)
            .copied()
            .unwrap_or(self.end_column)
    }

    fn expect_right_paren(&mut self, context: &str) -> Result<(), String> {
        let column = self.current_column();
        match self.peek() {
            Some(Tok::RParen) => {
                self.pos += 1;
                Ok(())
            }
            Some(token) => Err(format!(
                "expected ')' {context}at column {column}; found {}",
                token.diagnostic_name()
            )),
            None => Err(format!(
                "expression ended at column {column}; expected ')' {context}"
            )),
        }
    }

    fn expect_comma(&mut self, function: &str) -> Result<(), String> {
        let column = self.current_column();
        match self.peek() {
            Some(Tok::Comma) => {
                self.pos += 1;
                Ok(())
            }
            Some(token) => Err(format!(
                "expected ',' between arguments to {function} at column {column}; found {}",
                token.diagnostic_name()
            )),
            None => Err(format!(
                "expression ended at column {column}; expected ',' between arguments to {function}"
            )),
        }
    }

    /// Guard one level of recursion: fail before the stack, not with it. A
    /// crafted expression can nest arbitrarily deep through `(`, `^`, and
    /// unary `-`, and a Rust stack overflow aborts uncatchably, so every
    /// recursive descent checks its depth against [`MAX_PARSE_DEPTH`] first.
    fn deeper(depth: usize) -> Result<usize, String> {
        if depth >= MAX_PARSE_DEPTH {
            return Err(format!(
                "expression nests too deeply; limit is {MAX_PARSE_DEPTH} levels"
            ));
        }
        Ok(depth + 1)
    }

    /// expr := term (('+' | '-') term)*
    fn expr(&mut self, depth: usize) -> Result<Expr, String> {
        let depth = Self::deeper(depth)?;
        let mut left = self.term(depth)?;
        while let Some(op) = match self.peek() {
            Some(Tok::Plus) => Some(Op::Add),
            Some(Tok::Minus) => Some(Op::Sub),
            _ => None,
        } {
            self.pos += 1;
            let right = self.term(depth)?;
            left = Expr::Bin(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    /// term := unary (('*' | '/') unary)*
    fn term(&mut self, depth: usize) -> Result<Expr, String> {
        let mut left = self.unary(depth)?;
        while let Some(op) = match self.peek() {
            Some(Tok::Star) => Some(Op::Mul),
            Some(Tok::Slash) => Some(Op::Div),
            _ => None,
        } {
            self.pos += 1;
            let right = self.unary(depth)?;
            left = Expr::Bin(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    /// unary := '-' unary | power
    fn unary(&mut self, depth: usize) -> Result<Expr, String> {
        if matches!(self.peek(), Some(Tok::Minus)) {
            self.pos += 1;
            return Ok(Expr::Neg(Box::new(self.unary(Self::deeper(depth)?)?)));
        }
        self.power(depth)
    }

    /// power := atom ('^' unary)?  (right associative)
    fn power(&mut self, depth: usize) -> Result<Expr, String> {
        let base = self.atom(depth)?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.pos += 1;
            let exp = self.unary(Self::deeper(depth)?)?;
            return Ok(Expr::Bin(Op::Pow, Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    /// atom := number | name | name '(' expr (',' expr)? ')' | '(' expr ')'
    fn atom(&mut self, depth: usize) -> Result<Expr, String> {
        let column = self.current_column();
        match self.bump() {
            Some(Tok::Num(n)) => Ok(Expr::Num(n)),
            Some(Tok::LParen) => {
                let inner = self.expr(depth)?;
                self.expect_right_paren("")?;
                Ok(inner)
            }
            Some(Tok::Ident(name)) => self.ident(&name, depth, column),
            None => Err(format!(
                "expression ended at column {column}; expected a number, variable, function, or '('",
            )),
            Some(other) => Err(format!(
                "unexpected token {} at column {column}",
                other.diagnostic_name()
            )),
        }
    }

    /// `pat(x..x..x.)`: an explicit step pattern.
    fn pattern_call(&mut self, name_column: usize) -> Result<Expr, String> {
        self.pos += 1;
        let mut hits = Vec::new();
        loop {
            match self.peek() {
                Some(Tok::Ident(name))
                    if !name.is_empty() && name.chars().all(|mark| mark == PATTERN_HIT) =>
                {
                    hits.extend(std::iter::repeat_n(true, name.len()));
                    self.pos += 1;
                }
                Some(Tok::Dot) => {
                    hits.push(false);
                    self.pos += 1;
                }
                Some(Tok::RParen) => break,
                Some(other) => {
                    return Err(format!(
                        "pat() expected 'x' or '.' at column {}; found {}",
                        self.current_column(),
                        other.diagnostic_name()
                    ));
                }
                None => {
                    return Err(format!(
                        "expression ended at column {}; expected ')' after pat( ",
                        self.current_column()
                    ));
                }
            }
            if hits.len() > MAX_EUCLID_STEPS {
                return Err(format!(
                    "pat() may hold at most {MAX_EUCLID_STEPS} steps at column {name_column}"
                ));
            }
        }
        self.expect_right_paren("after pat( ")?;
        if hits.is_empty() {
            return Err(format!(
                "pat() needs at least one mark at column {name_column}"
            ));
        }
        Ok(Expr::Pattern(hits))
    }

    /// `note("c e g")`: named MIDI pitches over steps.
    fn note_call(&mut self, name_column: usize) -> Result<Expr, String> {
        self.pos += 1;
        let column = self.current_column();
        let text = match self.bump() {
            Some(Tok::String(text)) => text,
            Some(other) => {
                return Err(format!(
                    "note() expected a quoted melody at column {column}; found {}",
                    other.diagnostic_name()
                ));
            }
            None => {
                return Err(format!(
                    "expression ended at column {column}; expected a quoted melody after note( "
                ));
            }
        };
        self.expect_right_paren("after note( ")?;
        parse_named_notes(&text, name_column)
    }

    /// Resolve an identifier: the variable, a constant, or a function call.
    fn ident(&mut self, name: &str, depth: usize, name_column: usize) -> Result<Expr, String> {
        if name == "pat" && matches!(self.peek(), Some(Tok::LParen)) {
            return self.pattern_call(name_column);
        }
        if name == "note" && matches!(self.peek(), Some(Tok::LParen)) {
            return self.note_call(name_column);
        }
        if matches!(self.peek(), Some(Tok::LParen)) {
            let unary = match name {
                "sin" => Some(Func::Sin),
                "cos" => Some(Func::Cos),
                "tan" => Some(Func::Tan),
                "tanh" => Some(Func::Tanh),
                "exp" => Some(Func::Exp),
                "ln" | "log" => Some(Func::Ln),
                "abs" => Some(Func::Abs),
                "sqrt" => Some(Func::Sqrt),
                "floor" => Some(Func::Floor),
                "re" if self.grammar == Grammar::Field => Some(Func::Re),
                "im" if self.grammar == Grammar::Field => Some(Func::Im),
                "arg" if self.grammar == Grammar::Field => Some(Func::Arg),
                "conj" if self.grammar == Grammar::Field => Some(Func::Conj),
                _ => None,
            };
            let pair = match name {
                "mod" => Some(PairFunc::Mod),
                "min" => Some(PairFunc::Min),
                "max" => Some(PairFunc::Max),
                "euclid" => Some(PairFunc::Euclid),
                _ => None,
            };
            if unary.is_none() && pair.is_none() {
                return Err(format!("unknown function '{name}' at column {name_column}"));
            }
            self.pos += 1; // consume '('
            if let Some(func) = unary {
                let arg = self.expr(depth)?;
                self.expect_right_paren(&format!("after {name}( "))?;
                Ok(Expr::Call(func, Box::new(arg)))
            } else {
                let lhs = self.expr(depth)?;
                self.expect_comma(name)?;
                let rhs = self.expr(depth)?;
                self.expect_right_paren(&format!("after {name}( "))?;
                Ok(Expr::PairCall(
                    pair.expect("validated pair function"),
                    Box::new(lhs),
                    Box::new(rhs),
                ))
            }
        } else {
            match name {
                "x" | "t" => Ok(Expr::Var),
                "a" => Ok(Expr::Param),
                "pi" => Ok(Expr::Num(PI)),
                "e" => Ok(Expr::Num(E)),
                "y" if self.grammar == Grammar::Field => Ok(Expr::VarIm),
                "z" if self.grammar == Grammar::Field => Ok(Expr::Point),
                "i" if self.grammar == Grammar::Field => Ok(Expr::ImagUnit),
                other if crate::slider::is_slider_name(other) => {
                    Ok(Expr::Slider(other.to_string()))
                }
                other => Err(format!("unknown name '{other}' at column {name_column}")),
            }
        }
    }
}

#[cfg(test)]
#[path = "studio_tests.rs"]
mod tests;

//! App-local Studio input, parsing, audio, and drawing helpers.

use numinous_core::{
    Expr, FieldReading, GraphPartial, GraphSlope, HarmonicPartial, MAX_STUDIO_EDITOR_CHARS, Motion,
    PathClosure, Raster, SoundSpec, Spring, StudioCreation, StudioKind, StudioProgram, StudioScale,
    StudioSlider, Surface,
};

use crate::input_legend::{self, InputMode};

fn studio_scale(width: usize) -> i32 {
    (width as i32 / 450).clamp(1, 3)
}

/// Both Rust formats round-trip; choose the shorter one so tiny imports do
/// not fill the readout with zeros or lose their significant digits.
fn compact_number(value: f64) -> String {
    let decimal = value.to_string();
    let scientific = format!("{value:e}");
    if scientific.len() < decimal.len() {
        scientific
    } else {
        decimal
    }
}

fn fit_studio_line(text: &str, columns: usize) -> String {
    if text.chars().count() <= columns {
        return text.to_string();
    }
    let kept: String = text.chars().take(columns.saturating_sub(3)).collect();
    format!("{kept}{}", ".".repeat(columns.min(3)))
}

/// Keep the insertion point visible when an appended formula outgrows its row.
fn fit_editor_line(text: &str, columns: usize) -> String {
    let length = text.chars().count();
    if length <= columns {
        return text.to_string();
    }
    let prefix = ".".repeat(columns.min(3));
    let tail: String = text
        .chars()
        .skip(length.saturating_sub(columns.saturating_sub(prefix.len())))
        .collect();
    format!("{prefix}{tail}")
}

fn studio_footer_lines(
    mode: InputMode,
    copy: input_legend::ControllerCopy,
    columns: usize,
) -> Vec<String> {
    if columns == 0 {
        return Vec::new();
    }
    let text = input_legend::studio_controls_with_controller(mode, copy);
    let wrapped = numinous_core::wrap_text(&text, columns);
    let mut lines: Vec<_> = wrapped
        .iter()
        .take(2)
        .map(|line| fit_studio_line(line, columns))
        .collect();
    if wrapped.len() > lines.len()
        && let Some(last) = lines.last_mut()
    {
        *last = fit_studio_line(&format!("{last} ..."), columns);
    }
    lines
}

const DEFAULT_SOURCE: &str = "sin(a*x) + x/3";

/// Stiffness of the springs the drawn curve rides between knob steps, the
/// same feel as a room's dial under the hand (`hand_spring`).
const KNOB_STIFFNESS: f64 = 30.0;
/// Knobs step by a quarter, so a ten-thousandth is far below any visible
/// change in a curve.
const KNOB_TOLERANCE: f64 = 1e-4;

/// Target seconds a recipe holds before Auto checks a presentation-clock edge.
pub(crate) const AUTO_DWELL_SECONDS: f64 = 21.0;
/// Shared visual and audio duration for a curated recipe transition.
pub(crate) const RECIPE_MORPH_SECONDS: f64 = 0.6;
/// Presentation-clock grid for recipe changes after the dwell. These edges
/// belong to gallery phase and are independent of the melody's playhead.
const AUTO_PHASE_SLICES: f64 = 8.0;
const AUTO_PHASE_EDGE: f64 = 0.06;

/// App-local alias of the shared curated bank (core owns the list).
pub(crate) const STUDIO_RECIPES: &[&str] = numinous_core::STUDIO_RECIPES;

/// Short vocabulary for the Studio help overlay (never permanent chrome).
pub(crate) const STUDIO_HELP_LINES: &[&str] = &[
    "FORMULA JAM",
    "TYPE: BUILD A CURVE  (Y = ...)",
    "PAIR: X(T)=...; Y(T)=...  FIT, EQUAL UNITS",
    "OVERLAY: SIN(X) & COS(X)  SHARED WINDOW",
    "FIELD: Z, Y, I, RE IM ARG CONJ  SEEN FIRST",
    "ONE: SIN COS TAN TANH EXP LN ABS SQRT FLOOR",
    "TWO: MOD MIN MAX EUCLID PAT(X..X..X.) NOTE(\"C E G\")",
    "F2: RANDOM RECIPE FROM THE BANK",
    "F3: AUTO SET  (~21S)",
    "F4: NAME + SHARE  .NUM + LINK + PNG + MIDI + MUSICXML",
    "F5: GALLERY  THE SAVED WALL",
    "F6: CYCLE MUSICAL SCALE",
    "PGUP/PGDN: WALK A BUNDLED FAMILY",
    "F1: TOGGLE THIS HELP (OR START TYPING)",
    "TAB: NEXT KNOB OR CLOSE",
    "ESC: CLOSE STUDIO",
    "UP/DOWN: STEP THE SELECTED KNOB",
    "HOME: RESTORE 1 IF IN RANGE",
    "EDITING PAUSES AUTO",
];

/// A reopened `.num` creation whose saved window and knob survive editing.
///
/// While this is present the panel draws the saved window. Its parameter starts
/// at the saved value and changes only when the player adjusts it. The complete
/// capsule is kept, not just its numbers: an untouched reopen must re-share
/// with its title, author, and lineage intact, and rebuilding from the
/// window alone would silently strip them. It opens in a paused preview, the
/// hostile-input posture for shared content: the curve is drawn, the voice
/// waits for the player. An edit starts a remix through `fork_of`, so the
/// original identity becomes lineage while its numerical settings remain.
/// Only replacing the creation, such as drawing a recipe, releases them.
#[derive(Debug, Clone)]
struct OpenedCreation {
    creation: StudioCreation,
    paused: bool,
}

/// Why the Studio has nothing to share right now. Two different problems
/// must not wear one banner: telling a player to fix a formula that parses
/// fine points them at the wrong cause.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShareRefusal {
    /// The typed source does not parse; there is no curve to promise.
    UnparsedFormula,
    /// The formula is fine, but the recorded parent link cannot ride in a
    /// capsule's descends field.
    LineageTooLarge,
}

#[derive(Debug, Clone)]
struct CurveMorph {
    from: Expr,
    elapsed: f64,
}

impl CurveMorph {
    fn progress(&self) -> f64 {
        let linear = (self.elapsed / RECIPE_MORPH_SECONDS).clamp(0.0, 1.0);
        linear * linear * (3.0 - 2.0 * linear)
    }
}

/// The app-local Studio panel state.
#[derive(Debug, Clone)]
pub struct StudioPanel {
    source: String,
    expr: Option<Expr>,
    program: Option<StudioProgram>,
    error: Option<String>,
    scale: StudioScale,
    /// Which truth a field plate asserts. Unused for graphs and pairs.
    reading: FieldReading,
    /// Once a field, stay on the field grammar until a pair form or a recipe.
    field_locked: bool,
    /// Explicit parameter shared by the picture, melody, and portable creation.
    parameter: f64,
    /// Extra named knobs the formula binds, besides `a`.
    sliders: Vec<StudioSlider>,
    /// 0 is `a`; 1 and up select `sliders[n-1]`.
    selected_knob: usize,
    /// The springs the drawn curve rides between knob steps, indexed like
    /// `selected_knob`. Presentation only: the knobs, the voice, the share,
    /// and the postcard all read the exact values.
    knob_springs: Vec<Spring>,
    /// Recipe index for Random (advances each draw).
    recipe_cursor: u64,
    /// Auto set: calm recipe rotation while the player watches.
    auto_active: bool,
    /// Seconds on the current recipe under Auto.
    auto_elapsed: f64,
    /// Previous valid recipe while a curated transition is visible.
    morph: Option<CurveMorph>,
    /// Dismissible help overlay; open by default on first Studio entry.
    show_help: bool,
    /// Saved numerical settings and the original capsule for identity/lineage.
    opened: Option<OpenedCreation>,
    /// The parent link while this Studio session is a fork. Edits keep it,
    /// because edits are the remix; a fresh open or a recipe draw clears it,
    /// because those are a different creation, not a descent.
    fork_of: Option<String>,
}

impl Default for StudioPanel {
    fn default() -> Self {
        Self::new(DEFAULT_SOURCE).expect("default Studio source is within the portable limit")
    }
}

impl StudioPanel {
    /// Build a Studio panel from source text.
    pub fn new(source: &str) -> Result<Self, String> {
        if source.chars().count() > MAX_STUDIO_EDITOR_CHARS {
            return Err(format!(
                "Studio editor text is too long; limit is {MAX_STUDIO_EDITOR_CHARS} characters"
            ));
        }
        let mut panel = Self {
            source: source.to_string(),
            expr: None,
            program: None,
            error: None,
            scale: StudioScale::Continuous,
            reading: FieldReading::default(),
            field_locked: false,
            parameter: numinous_core::DEFAULT_STUDIO_PARAMETER,
            sliders: Vec::new(),
            selected_knob: 0,
            knob_springs: Vec::new(),
            // Start at 1 so the first Random draw is not the default recipe.
            recipe_cursor: 1,
            auto_active: false,
            auto_elapsed: 0.0,
            morph: None,
            // First contact shows Help once; F1 recalls it after dismiss.
            show_help: true,
            opened: None,
            fork_of: None,
        };
        let _ = panel.reparse();
        Ok(panel)
    }

    /// Reopen a saved creation exactly: its source, window, and knob.
    ///
    /// Opens as a paused preview. The curve draws over the saved window at the
    /// saved `a`; the voice waits for [`Self::confirm_opened`]. Help closes so
    /// the creation is what the player sees.
    pub fn open_creation(&mut self, creation: &StudioCreation) {
        self.pause_auto();
        self.morph = None;
        self.show_help = false;
        // Opening a creation is a fresh start, not a descent; the fork path
        // below sets its own parent after this clears.
        self.fork_of = None;
        self.source = creation.editor_source();
        self.scale = creation.scale();
        self.reading = creation.reading().unwrap_or_default();
        self.field_locked = creation.kind() == StudioKind::Field;
        // A validated creation always parses. If this seatbelt branch fires,
        // clear the old program so it cannot draw under the new window.
        match creation.program() {
            Ok(program) => {
                self.parameter = creation.a();
                self.sliders = creation.sliders().to_vec();
                self.selected_knob = 0;
                self.knob_springs.clear();
                self.expr = Some(program.voice_expression().clone());
                self.program = Some(program);
                self.error = None;
                self.opened = Some(OpenedCreation {
                    creation: creation.clone(),
                    paused: true,
                });
            }
            Err(message) => {
                self.expr = None;
                self.program = None;
                self.error = Some(message);
                self.opened = None;
            }
        }
    }

    /// Whether a reopened creation is waiting in its paused preview.
    pub(crate) fn opened_paused(&self) -> bool {
        self.opened.as_ref().is_some_and(|opened| opened.paused)
    }

    /// Whether a reopened creation still pins the window and knob.
    #[cfg(test)]
    pub(crate) fn opened_active(&self) -> bool {
        self.opened.is_some()
    }

    /// Test-only: inject a parent link the production fork path cannot make,
    /// so the refusal for an unshareable lineage stays proven even while no
    /// real `to_link` can exceed the descends cap.
    #[cfg(test)]
    pub(crate) fn force_fork_of(&mut self, link: String) {
        self.fork_of = Some(link);
    }

    /// Fork a creation: open it as the player's own, editable and singing,
    /// and remember whose it was.
    ///
    /// No paused preview here: the player browsed the wall and chose the
    /// fork gesture, and fork must be as cheap as play. The descent rides
    /// every share until the Studio moves to a wholly different creation;
    /// edits keep it, because edits are the remix.
    pub fn fork_creation(&mut self, creation: &StudioCreation) -> Option<SoundSpec> {
        self.open_creation(creation);
        self.fork_of = Some(creation.to_link());
        if let Some(opened) = self.opened.as_mut() {
            opened.paused = false;
        }
        self.current_sound()
    }

    /// Confirm the paused preview: the creation starts singing.
    ///
    /// A closure that names two frequencies returns those sustained tones.
    /// Every other creation returns the melody over the saved window at the
    /// saved knob. `None` means nothing is waiting to be confirmed.
    pub fn confirm_opened(&mut self) -> Option<SoundSpec> {
        let opened = self.opened.as_mut()?;
        if !opened.paused {
            return None;
        }
        opened.paused = false;
        self.current_sound()
    }

    /// Whether Auto is rotating the recipe bank.
    #[must_use]
    pub fn auto_active(&self) -> bool {
        self.auto_active
    }

    /// Whether the help overlay is visible.
    #[must_use]
    pub fn help_visible(&self) -> bool {
        self.show_help
    }

    /// Pause Auto (edits and explicit discovery controls call this).
    pub fn pause_auto(&mut self) {
        self.auto_active = false;
        self.auto_elapsed = 0.0;
    }

    /// Toggle Auto set. Resuming resets the dwell clock on the current recipe.
    pub fn toggle_auto(&mut self) {
        if self.auto_active {
            self.pause_auto();
        } else {
            self.auto_active = true;
            self.auto_elapsed = 0.0;
        }
    }

    /// Toggle the help overlay. Dismissal is remembered until recalled.
    pub fn toggle_help(&mut self) {
        self.show_help = !self.show_help;
    }

    /// Cycle the portable musical scale, or a field's reading, and return the
    /// new voice. Height and phase remix the plate and sing the real axis.
    /// Zero remixes the plate and returns silence: it is a proof.
    pub fn cycle_scale(&mut self) -> Option<SoundSpec> {
        self.show_help = false;
        self.pause_auto();
        self.morph = None;
        self.begin_remix();
        if self
            .program
            .as_ref()
            .is_some_and(|program| program.kind() == StudioKind::Field)
            || self.field_locked
        {
            let real_valued = self.program.as_ref().is_none_or(|program| {
                numinous_core::field_is_real_valued(program.voice_expression())
            });
            let mut next = self.reading.next();
            if next == FieldReading::Zero && !real_valued {
                next = next.next();
            }
            self.reading = next;
            if let Some(program) = self.program.take() {
                self.program = Some(program.with_reading(self.reading));
            }
            return self.current_sound();
        }
        self.scale = self.scale.next();
        self.current_sound()
    }

    /// Stable scale name for App status and tests.
    #[must_use]
    pub const fn scale_name(&self) -> &'static str {
        self.scale.name()
    }

    /// Whether the formula currently binds extra named sliders besides `a`.
    #[must_use]
    pub fn has_named_sliders(&self) -> bool {
        !self.sliders.is_empty()
    }

    /// Cycle which knob Up/Down will tune. 0 is `a`.
    pub fn cycle_knob(&mut self, delta: i32) -> bool {
        let count = self.sliders.len() + 1;
        if count <= 1 {
            return false;
        }
        let selected = i32::try_from(self.selected_knob).unwrap_or(0);
        let total = i32::try_from(count).unwrap_or(1);
        let wrapped = selected.wrapping_add(delta).rem_euclid(total);
        self.selected_knob = usize::try_from(wrapped).unwrap_or(0);
        true
    }

    /// Move the explicit parameter in quarter steps. An admitted change is
    /// one edit: it pauses Auto, ends a morph, and returns one replacement voice.
    /// The drawn curve glides to the new value unless `motion` is reduced.
    pub fn adjust_parameter(&mut self, steps: i32, motion: Motion) -> Option<SoundSpec> {
        if self.selected_knob == 0 {
            let sound = self.set_parameter(self.parameter + f64::from(steps) * 0.25, motion);
            if sound.is_some() {
                self.show_help = false;
            }
            return sound;
        }
        let index = self.selected_knob.checked_sub(1)?;
        let previous_slider = self.sliders.get(index)?.clone();
        let updated = previous_slider.clone().stepped(steps).ok()?;
        if updated.value() == previous_slider.value() {
            return None;
        }
        self.sliders[index] = updated.clone();
        if self.creation_for_parameter(self.parameter).is_err() {
            self.sliders[index] = previous_slider;
            return None;
        }
        self.sliders[index] = previous_slider;
        self.move_slider(index, updated, motion);
        self.show_help = false;
        self.pause_auto();
        self.morph = None;
        self.begin_remix();
        self.current_sound()
    }

    /// Return the parameter to the shared Studio default without replacing the
    /// formula, its window, or its lineage.
    pub fn reset_parameter(&mut self, motion: Motion) -> Option<SoundSpec> {
        if self.selected_knob == 0 {
            return self.set_parameter(numinous_core::DEFAULT_STUDIO_PARAMETER, motion);
        }
        let index = self.selected_knob.checked_sub(1)?;
        let previous_slider = self.sliders.get(index)?.clone();
        let updated = previous_slider
            .clone()
            .with_value(numinous_core::DEFAULT_SLIDER_VALUE)
            .ok()?;
        if updated.value() == previous_slider.value() {
            return None;
        }
        self.sliders[index] = updated.clone();
        if self.creation_for_parameter(self.parameter).is_err() {
            self.sliders[index] = previous_slider;
            return None;
        }
        self.sliders[index] = previous_slider;
        self.move_slider(index, updated, motion);
        self.pause_auto();
        self.morph = None;
        self.begin_remix();
        self.current_sound()
    }

    fn set_parameter(&mut self, parameter: f64, motion: Motion) -> Option<SoundSpec> {
        if parameter == self.parameter {
            return None;
        }
        // Core's capsule constructor owns numerical bounds. Use the last-good
        // program so an unfinished text edit need not disable this control.
        self.creation_for_parameter(parameter).ok()?;
        self.pause_auto();
        self.morph = None;
        self.begin_remix();
        let from = std::mem::replace(&mut self.parameter, parameter);
        self.knob_spring(0).retarget(from, parameter, motion);
        self.current_sound()
    }

    /// Write a named slider, leaving its drawn value to glide after it.
    fn move_slider(&mut self, index: usize, updated: StudioSlider, motion: Motion) {
        let from = self.sliders[index].value();
        let to = updated.value();
        self.sliders[index] = updated;
        self.knob_spring(index + 1).retarget(from, to, motion);
    }

    /// The spring for one knob, indexed like `selected_knob`.
    fn knob_spring(&mut self, knob: usize) -> &mut Spring {
        if self.knob_springs.len() <= knob {
            self.knob_springs
                .resize(knob + 1, Spring::new(KNOB_STIFFNESS, KNOB_TOLERANCE));
        }
        &mut self.knob_springs[knob]
    }

    /// Let `seconds` of presentation time pass for the knob springs.
    pub(crate) fn advance_knobs(&mut self, seconds: f64) {
        for spring in &mut self.knob_springs {
            spring.advance(seconds);
        }
    }

    /// `a` as the curve should be drawn this frame: the knob itself at rest.
    fn presented_parameter(&self) -> f64 {
        self.knob_springs
            .first()
            .map_or(self.parameter, |spring| spring.present(self.parameter))
    }

    /// The named sliders as the curve should be drawn this frame.
    fn presented_sliders(&self) -> Vec<StudioSlider> {
        self.sliders
            .iter()
            .enumerate()
            .map(|(index, slider)| match self.knob_springs.get(index + 1) {
                Some(spring) if !spring.is_settled() => slider
                    .clone()
                    .with_value(spring.present(slider.value()))
                    .unwrap_or_else(|_| slider.clone()),
                _ => slider.clone(),
            })
            .collect()
    }

    /// Neighbor in the current bundled family, if this creation still matches one.
    #[must_use]
    pub fn adjacent_experiment(&self, delta: i32) -> Option<numinous_core::StudioExperiment> {
        let creation = self.current_creation().ok()?;
        let current = numinous_core::studio_experiment_matching(&creation)?;
        numinous_core::adjacent_studio_experiment(current.id, delta)
    }

    /// Load the next curated recipe. Returns a melody when the recipe parses.
    /// Does not pause Auto (bank rotation is the Auto path too).
    pub fn load_random_recipe(&mut self) -> Option<SoundSpec> {
        if self.morph.is_some() {
            return None;
        }
        let previous_numbers = self.window_and_knob();
        let previous = if self
            .program
            .as_ref()
            .is_some_and(|program| program.kind() == StudioKind::Graph)
        {
            self.expr.clone()
        } else {
            None
        };
        let len = STUDIO_RECIPES.len() as u64;
        let index = (self.recipe_cursor % len) as usize;
        self.recipe_cursor = self.recipe_cursor.saturating_add(1);
        // A recipe draw replaces the whole creation, so any fork descent
        // ends here: the bank's curve does not descend from the wall's,
        // and a still-pinned reopen drops without becoming a parent.
        self.opened = None;
        self.fork_of = None;
        self.field_locked = false;
        self.reading = FieldReading::default();
        self.parameter = numinous_core::DEFAULT_STUDIO_PARAMETER;
        self.sliders.clear();
        self.selected_knob = 0;
        self.knob_springs.clear();
        self.source = STUDIO_RECIPES[index].to_string();
        self.auto_elapsed = 0.0;
        let spec = self.reparse();
        if spec.is_some()
            && previous_numbers == self.window_and_knob()
            && let Some(from) = previous
            && self.expr.as_ref().is_some_and(|current| current != &from)
        {
            // A different window or parameter would redraw the old formula
            // with the new numbers. Only blend curves from the same domain.
            self.morph = Some(CurveMorph { from, elapsed: 0.0 });
        }
        spec
    }

    /// Advance Auto when dwell and a presentation-clock edge are both ready.
    ///
    /// `phase` is the app gallery phase in [0, 1). After [`AUTO_DWELL_SECONDS`],
    /// the next recipe loads near a 1/8-phase edge. This is independent of the
    /// voice transport. Returns a new melody for the App to crossfade.
    pub fn tick_auto(&mut self, dt: f64, phase: f64) -> Option<SoundSpec> {
        if !(dt.is_finite() && dt > 0.0) {
            return None;
        }
        // App already bounds frame dt; cap runaway values without starving tests.
        let dt = dt.min(AUTO_DWELL_SECONDS);
        if !self.auto_active {
            return None;
        }
        self.auto_elapsed = (self.auto_elapsed + dt).min(AUTO_DWELL_SECONDS * 4.0);
        if self.auto_elapsed < AUTO_DWELL_SECONDS {
            return None;
        }
        let phase = if phase.is_finite() {
            phase.rem_euclid(1.0)
        } else {
            0.0
        };
        let edge = (phase * AUTO_PHASE_SLICES).fract();
        if edge > AUTO_PHASE_EDGE && edge < (1.0 - AUTO_PHASE_EDGE) {
            return None;
        }
        self.load_random_recipe()
    }

    /// Start a remix without changing the saved window or knob. A fork
    /// chosen on the wall keeps the parent it already set. The first edit
    /// also leaves the paused preview, including an invalid draft whose
    /// last-good expression remains available.
    fn begin_remix(&mut self) {
        if let Some(opened) = self.opened.as_mut() {
            opened.paused = false;
            if self.fork_of.is_none() {
                self.fork_of = Some(opened.creation.to_link());
            }
        }
    }

    /// Re-parse the Studio text, keeping the last good curve alive on errors.
    fn reparse(&mut self) -> Option<SoundSpec> {
        self.morph = None;
        let parsed =
            if self.field_locked && !self.source.contains(';') && !self.source.contains('&') {
                StudioProgram::field(&self.source)
            } else {
                StudioProgram::from_editor(&self.source)
            };
        match parsed {
            Ok(program) => {
                self.field_locked = program.kind() == StudioKind::Field;
                if !self.field_locked {
                    self.reading = FieldReading::default();
                } else if self.reading == FieldReading::Zero
                    && !numinous_core::field_is_real_valued(program.voice_expression())
                {
                    self.reading = FieldReading::Phase;
                }
                let program = program.with_reading(self.reading);
                self.expr = Some(program.voice_expression().clone());
                self.program = Some(program);
                self.error = None;
                self.sync_sliders();
                self.current_sound()
            }
            Err(message) => {
                self.error = Some(message);
                None
            }
        }
    }

    /// Remove one character and reparse. Editing pauses Auto.
    pub fn backspace(&mut self) -> Option<SoundSpec> {
        self.source.pop()?;
        self.show_help = false;
        self.pause_auto();
        self.begin_remix();
        self.reparse()
    }

    /// Append ordinary text and reparse. Editing pauses Auto.
    pub fn push_text(&mut self, text: &str) -> Option<SoundSpec> {
        if text.is_empty() || !self.can_append(text) {
            return None;
        }
        self.show_help = false;
        self.pause_auto();
        self.begin_remix();
        self.source.push_str(text);
        self.reparse()
    }

    /// Append a literal space. This preserves the current parse state, matching
    /// the old event-loop behavior. Editing pauses Auto. Returns whether the
    /// portable source bound admitted the space.
    pub fn push_space(&mut self) -> bool {
        if self.can_append(" ") {
            self.pause_auto();
            self.morph = None;
            self.begin_remix();
            self.source.push(' ');
            return true;
        }
        false
    }

    /// Two sustained sines when closure already named two frequencies.
    /// Absent for every other creation. The sampled melody stays on the
    /// creation.
    fn oscillator_tone_sound(&self) -> Option<SoundSpec> {
        let creation = self.current_creation().ok()?;
        numinous_core::PathClosure::of(&creation)
            .oscillator_tones()
            .and_then(|tones| tones.sound())
    }

    /// Slope of the open graph, when this slice recognizes one.
    ///
    /// Fields, parametric paths, and overlays are omitted. A recipe morph
    /// still names the destination formula here. The picture skips the
    /// second curve until the blend ends, because the blend is not the
    /// derivative.
    fn graph_slope(&self) -> Option<GraphSlope> {
        let program = self.program.as_ref()?;
        if program.kind() != StudioKind::Graph {
            return None;
        }
        GraphSlope::of_expression(program.voice_expression())
    }

    /// One tone per frequency of a parametric sum this slice can name.
    ///
    /// A path closure already owns its own tones, and this reading does not
    /// replace them. The capsule and its MIDI file stay the source.
    fn harmonic_partial_sound(&self) -> Option<SoundSpec> {
        let creation = self.current_creation().ok()?;
        HarmonicPartial::of(&creation)?.sound()
    }

    /// One tone per frequency of a two-, three-, four-, five-, six-, seven-, eight-, or nine-oscillator graph this slice can name.
    ///
    /// A slope this slice can name keeps its own voice. The capsule and its
    /// MIDI file stay the source.
    fn graph_partial_sound(&self) -> Option<SoundSpec> {
        self.graph_partial()?.sound()
    }

    /// The graph and its slope on one shared vertical axis.
    ///
    /// A refusal stays on the sampled melody, so a rhythm is not scolded
    /// by a second voice. The capsule and its MIDI file stay the source.
    fn slope_beside_sound(&self) -> Option<SoundSpec> {
        let GraphSlope::Derivative(derivative) = self.graph_slope()? else {
            return None;
        };
        let program = self.program.as_ref()?;
        let (xmin, xmax, a) = self.window_and_knob();
        Some(numinous_core::graph_and_slope_melody(
            program.voice_expression(),
            &derivative.expression,
            xmin,
            xmax,
            numinous_core::DEFAULT_MELODY_NOTES,
            a,
            &self.sliders,
            self.scale,
        ))
    }

    /// Render the last-good expression into the Studio voice.
    ///
    /// The picture, voice, and portable creation use one window and parameter.
    /// A reopened creation supplies its saved window; a fresh formula uses the
    /// shared defaults. Gallery playback never changes these numbers. When
    /// closure names two frequencies, the voice is those sustained tones.
    /// When a parametric path has a sum of oscillators this slice can name,
    /// the voice is one tone per recognized frequency. When the open graph
    /// has a slope this slice can name, the voice is that graph and its
    /// slope on one shared axis. When the open graph sums two, three, four,
    /// five, six, seven, eight, or nine oscillators and has no slope, the voice is one tone per recognized
    /// frequency. Otherwise it is the sampled melody. The capsule, the
    /// postcard, and the MIDI file stay the player's source.
    pub(crate) fn current_sound(&self) -> Option<SoundSpec> {
        if let Some(sound) = self.oscillator_tone_sound() {
            return Some(sound);
        }
        if let Some(sound) = self.harmonic_partial_sound() {
            return Some(sound);
        }
        if let Some(sound) = self.slope_beside_sound() {
            return Some(sound);
        }
        if let Some(sound) = self.graph_partial_sound() {
            return Some(sound);
        }
        let (xmin, xmax, a) = self.window_and_knob();
        if let Some(program) = &self.program {
            return Some(program.to_melody(
                xmin,
                xmax,
                numinous_core::DEFAULT_MELODY_NOTES,
                a,
                &self.sliders,
                self.scale,
            ));
        }
        let expr = self.expr.as_ref()?;
        Some(numinous_core::to_melody_with_scale_named(
            expr,
            xmin,
            xmax,
            numinous_core::DEFAULT_MELODY_NOTES,
            a,
            &self.sliders,
            self.scale,
        ))
    }

    /// Restore audio on entry without editing or confirming the creation.
    /// A paused preview submits silence so a room's voice cannot continue
    /// underneath a capsule the player has not chosen to hear.
    pub(crate) fn entry_sound(&self) -> Option<SoundSpec> {
        if self.opened.as_ref().is_some_and(|opened| opened.paused) {
            Some(SoundSpec {
                duration: 0.12,
                notes: Vec::new(),
            })
        } else {
            self.current_sound()
        }
    }

    /// Current UTF-8 byte length, used only to detect an admitted native edit.
    pub(crate) fn source_len(&self) -> usize {
        self.source.len()
    }

    /// One numerical state for the screen, sound, share, and postcard.
    fn window_and_knob(&self) -> (f64, f64, f64) {
        match &self.opened {
            Some(opened) => (
                opened.creation.xmin(),
                opened.creation.xmax(),
                self.parameter,
            ),
            None if self
                .program
                .as_ref()
                .is_some_and(|program| program.kind() == StudioKind::Field)
                || self.field_locked =>
            {
                (
                    numinous_core::DEFAULT_FIELD_MIN,
                    numinous_core::DEFAULT_FIELD_MAX,
                    self.parameter,
                )
            }
            None => (
                numinous_core::DEFAULT_STUDIO_XMIN,
                numinous_core::DEFAULT_STUDIO_XMAX,
                self.parameter,
            ),
        }
    }

    fn creation_for_parameter(&self, a: f64) -> Result<StudioCreation, ShareRefusal> {
        let program = self.program.as_ref().ok_or(ShareRefusal::UnparsedFormula)?;
        let (xmin, xmax, _) = self.window_and_knob();
        match program.kind() {
            StudioKind::Field => {
                let (ymin, ymax) = self.field_window();
                StudioCreation::new_field(
                    program.sources().0,
                    xmin,
                    xmax,
                    ymin,
                    ymax,
                    a,
                    self.reading,
                )
            }
            StudioKind::Parametric => {
                let (first, second) = program.sources();
                StudioCreation::new_parametric(first, second.expect("parametric y"), xmin, xmax, a)
                    .map(|creation| creation.with_scale(self.scale))
            }
            StudioKind::Graph => StudioCreation::new(program.sources().0, xmin, xmax, a)
                .map(|creation| creation.with_scale(self.scale)),
            StudioKind::Program => {
                StudioCreation::new_program(program.editor_source().split(" & "), xmin, xmax, a)
                    .map(|creation| creation.with_scale(self.scale))
            }
        }
        .and_then(|creation| {
            let names: Vec<String> = creation
                .sliders()
                .iter()
                .map(|slider| slider.name().to_string())
                .collect();
            let kept: Vec<numinous_core::StudioSlider> = self
                .sliders
                .iter()
                .filter(|slider| names.iter().any(|name| name == slider.name()))
                .cloned()
                .collect();
            creation.with_sliders(kept)
        })
        .map_err(|_| ShareRefusal::UnparsedFormula)
    }

    fn sync_sliders(&mut self) {
        if let Ok(creation) = self.creation_for_parameter(self.parameter) {
            // A typed edit can add, drop, or reorder named knobs, so any
            // glide in progress lands where it was going.
            self.knob_springs.clear();
            self.sliders = creation.sliders().to_vec();
            if self.selected_knob > self.sliders.len() {
                self.selected_knob = 0;
            }
        }
    }

    fn field_window(&self) -> (f64, f64) {
        match &self.opened {
            Some(opened) => (
                opened
                    .creation
                    .ymin()
                    .unwrap_or(numinous_core::DEFAULT_FIELD_MIN),
                opened
                    .creation
                    .ymax()
                    .unwrap_or(numinous_core::DEFAULT_FIELD_MAX),
            ),
            None => (
                numinous_core::DEFAULT_FIELD_MIN,
                numinous_core::DEFAULT_FIELD_MAX,
            ),
        }
    }

    /// The current Studio state as a shareable creation, or `None` while the
    /// typed source does not parse: an unparsed edit has no curve to promise,
    /// so it is refused rather than shared as whatever last happened to work.
    ///
    /// Numerical settings change only through an explicit edit or recipe draw.
    pub(crate) fn current_creation(&self) -> Result<StudioCreation, ShareRefusal> {
        if self.error.is_some() || self.program.is_none() {
            return Err(ShareRefusal::UnparsedFormula);
        }
        // An untouched reopen shares the very capsule that was opened,
        // identity and all: rebuilding it from the window alone would
        // silently strip the title, author, and lineage the format exists
        // to preserve. A fork deliberately does not take this path, because
        // a fork is a new creation descending from the parent, not the
        // parent wearing its own name.
        if self.fork_of.is_none()
            && let Some(opened) = &self.opened
        {
            return Ok(opened.creation.clone());
        }
        let mut creation = self.creation_for_parameter(self.parameter)?;
        if let Some(parent) = &self.fork_of {
            // A fork shares its descent, and a lineage that cannot ride is
            // its own refusal rather than a claim that the formula broke.
            creation = creation
                .with_descends(parent)
                .map_err(|_| ShareRefusal::LineageTooLarge)?;
            if let Ok(parent_creation) = StudioCreation::from_link(parent) {
                creation = match parent_creation.fork_credit_suggestion() {
                    Some(credit) => creation.clone().with_credit(&credit).unwrap_or(creation),
                    None => creation,
                };
            }
        }
        Ok(creation)
    }

    /// Render the current curve as a square postcard frame: title, formula,
    /// and the curve over the same window and knob a share would save.
    ///
    /// No footer, help, or cursor: a postcard is the creation, not the
    /// editing session around it. The postcard is the object built to
    /// escape the app, so when the creation carries a title it is the
    /// headline with the formula beneath it smaller, and an author signs
    /// the corner; identity rides the pixels, not only the capsule.
    pub(crate) fn postcard_rgba(
        &self,
        size: usize,
        era: numinous_core::Era,
        title: Option<&str>,
        author: Option<&str>,
    ) -> Vec<u8> {
        let mut raster = Raster::new(size, size);
        let scale = studio_scale(size).max(2);
        let typed = match self.program.as_ref().map(StudioProgram::kind) {
            Some(StudioKind::Parametric) => self.source.to_uppercase(),
            Some(StudioKind::Field) => format!("F = {}", self.source.to_uppercase()),
            _ => format!("Y = {}", self.source.to_uppercase()),
        };
        if let Some(title) = title {
            numinous_core::draw_text(&mut raster, &title.to_uppercase(), 10, 10, scale + 1, '#');
            numinous_core::draw_text(&mut raster, &typed, 10, 10 + 12 * (scale + 1), scale, '#');
        } else {
            numinous_core::draw_text(&mut raster, "NUMINOUS STUDIO", 10, 10, scale, '#');
            numinous_core::draw_text(&mut raster, &typed, 10, 10 + 12 * scale, scale + 1, '#');
        }
        if let Some(author) = author {
            let credit = format!("BY {}", author.to_uppercase());
            let credit_y = (size as i32 - 12 * scale).max(0);
            numinous_core::draw_text(&mut raster, &credit, 10, credit_y, scale, '#');
        }
        if let Some(program) = &self.program {
            let (xmin, xmax, a) = self.window_and_knob();
            // The postcard must match what creation.num reopens, so it
            // evaluates the settled expression directly rather than through
            // curve_value, whose recipe-morph blend is a 600 ms presentation
            // effect the capsule does not record. A share taken mid-morph
            // stays self-consistent instead of shipping a picture no reopen
            // can reproduce.
            let layout = numinous_app::studio_render::CurveLayout {
                width: size,
                height: size,
                top: f64::from(60 * scale),
                bottom_margin: f64::from(24 * scale),
            };
            if !self.paint_pattern_grid(&mut raster, layout) {
                match program.kind() {
                    StudioKind::Graph => {
                        let expr = program.voice_expression();
                        let breaks = numinous_core::analyze_graph_gaps(
                            expr,
                            xmin,
                            xmax,
                            size,
                            a,
                            &self.sliders,
                        )
                        .break_mask();
                        let _ = numinous_app::studio_render::draw_curve_with_breaks(
                            &mut raster,
                            layout,
                            xmin,
                            xmax,
                            &breaks,
                            |x| {
                                let value = numinous_core::eval_named(expr, x, a, &self.sliders);
                                value.is_finite().then_some(value)
                            },
                        );
                    }
                    StudioKind::Parametric => {
                        let _ = numinous_app::studio_render::draw_parametric(
                            &mut raster,
                            layout,
                            xmin,
                            xmax,
                            |input| program.point_named(input, a, &self.sliders),
                        );
                    }
                    StudioKind::Field => {
                        let (ymin, ymax) = self.field_window();
                        let _ = numinous_app::studio_render::draw_field(
                            &mut raster,
                            layout,
                            0,
                            program.voice_expression(),
                            self.reading,
                            xmin,
                            xmax,
                            ymin,
                            ymax,
                            a,
                            &self.sliders,
                        );
                    }
                    StudioKind::Program => {
                        let sliders = self.sliders.clone();
                        let breaks: Vec<Vec<bool>> = program
                            .overlay_expressions()
                            .iter()
                            .map(|expr| {
                                numinous_core::analyze_graph_gaps(
                                    expr,
                                    xmin,
                                    xmax,
                                    size,
                                    a,
                                    &self.sliders,
                                )
                                .break_mask()
                            })
                            .collect();
                        let mut curves: Vec<_> = program
                            .overlay_expressions()
                            .iter()
                            .map(|expr| {
                                let sliders = sliders.clone();
                                move |x: f64| {
                                    let value = numinous_core::eval_named(expr, x, a, &sliders);
                                    value.is_finite().then_some(value)
                                }
                            })
                            .collect();
                        let _ = numinous_app::studio_render::draw_overlay_with_breaks(
                            &mut raster,
                            layout,
                            xmin,
                            xmax,
                            &breaks,
                            &mut curves,
                        );
                    }
                }
            }
        }
        let mut rgba = raster.to_rgba();
        era.apply(&mut rgba, size, size);
        rgba
    }

    pub(crate) fn advance_morph(&mut self, dt: f64) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        let Some(morph) = self.morph.as_mut() else {
            return;
        };
        morph.elapsed = (morph.elapsed + dt).min(RECIPE_MORPH_SECONDS);
        if morph.elapsed >= RECIPE_MORPH_SECONDS {
            self.morph = None;
        }
    }

    fn harmonic_partial(&self) -> Option<HarmonicPartial> {
        let creation = self.current_creation().ok()?;
        HarmonicPartial::of(&creation)
    }

    fn draw_harmonic_partial(
        &self,
        raster: &mut Raster,
        layout: numinous_app::studio_render::CurveLayout,
        (xmin, xmax): (f64, f64),
        (a, sliders): (f64, &[StudioSlider]),
        program: &StudioProgram,
    ) -> bool {
        let Some(partial) = self.harmonic_partial() else {
            return false;
        };
        let path_sliders = sliders.to_vec();
        let partial_sliders = sliders.to_vec();
        let path = program.clone();
        numinous_app::studio_render::draw_parametric_pair(
            raster,
            layout,
            xmin,
            xmax,
            move |t| path.point_named(t, a, &path_sliders),
            move |t| partial.first_point(t, a, &partial_sliders),
        )
        .is_some()
    }

    fn draw_slope_curve(
        &self,
        raster: &mut Raster,
        layout: numinous_app::studio_render::CurveLayout,
        (xmin, xmax): (f64, f64),
        (a, sliders): (f64, &[StudioSlider]),
        program: &StudioProgram,
    ) -> bool {
        if self.morph.is_some() {
            return false;
        }
        let Some(GraphSlope::Derivative(derivative)) = self.graph_slope() else {
            return false;
        };
        let graph = program.voice_expression().clone();
        let slope = derivative.expression;
        let graph_sliders = sliders.to_vec();
        let slope_sliders = sliders.to_vec();
        numinous_app::studio_render::draw_two_curves(
            raster,
            layout,
            xmin,
            xmax,
            move |x| finite_sample(&graph, x, a, &graph_sliders),
            move |x| finite_sample(&slope, x, a, &slope_sliders),
        )
        .is_some()
    }

    fn graph_partial(&self) -> Option<GraphPartial> {
        if self.graph_slope().is_some() {
            return None;
        }
        let creation = self.current_creation().ok()?;
        GraphPartial::of(&creation)
    }

    fn draw_graph_partial(
        &self,
        raster: &mut Raster,
        layout: numinous_app::studio_render::CurveLayout,
        (xmin, xmax): (f64, f64),
        (a, sliders): (f64, &[StudioSlider]),
        program: &StudioProgram,
    ) -> bool {
        if self.morph.is_some() {
            return false;
        }
        let Some(partial) = self.graph_partial() else {
            return false;
        };
        let Some(first) = partial.terms.first().cloned() else {
            return false;
        };
        let graph = program.voice_expression().clone();
        let graph_sliders = sliders.to_vec();
        let first_sliders = sliders.to_vec();
        numinous_app::studio_render::draw_two_curves(
            raster,
            layout,
            xmin,
            xmax,
            move |x| finite_sample(&graph, x, a, &graph_sliders),
            move |x| finite_sample(&first, x, a, &first_sliders),
        )
        .is_some()
    }

    fn curve_value(&self, x: f64, a: f64, sliders: &[StudioSlider]) -> Option<f64> {
        let current = self
            .expr
            .as_ref()
            .map(|expr| numinous_core::eval_named(expr, x, a, sliders))
            .filter(|value| value.is_finite());
        let Some(morph) = &self.morph else {
            return current;
        };
        let previous = Some(numinous_core::eval_named(&morph.from, x, a, sliders))
            .filter(|value| value.is_finite());
        match (previous, current) {
            (Some(from), Some(to)) => Some(from + (to - from) * morph.progress()),
            (Some(from), None) => Some(from),
            (None, current) => current,
        }
    }

    fn can_append(&self, text: &str) -> bool {
        let current = self.source.chars().count();
        let Some(remaining) = MAX_STUDIO_EDITOR_CHARS.checked_sub(current) else {
            return false;
        };
        text.chars().take(remaining + 1).count() <= remaining
    }

    fn knob_status(&self) -> String {
        let a = compact_number(self.parameter);
        let mut parts = Vec::new();
        parts.push(if self.selected_knob == 0 {
            format!("[A {a}]")
        } else {
            format!("A {a}")
        });
        for (index, slider) in self.sliders.iter().enumerate() {
            let token = format!(
                "{} {}",
                slider.name().to_uppercase(),
                compact_number(slider.value())
            );
            if self.selected_knob == index + 1 {
                parts.push(format!("[{token}]"));
            } else {
                parts.push(token);
            }
        }
        parts.join("  ")
    }

    #[cfg(test)]
    fn status_lines(&self, mode: InputMode, columns: usize) -> [(String, char); 2] {
        self.status_lines_for_width(mode, columns, numinous_core::DEFAULT_PLOT_WIDTH)
    }

    fn status_lines_for_width(
        &self,
        mode: InputMode,
        columns: usize,
        sample_width: usize,
    ) -> [(String, char); 2] {
        let knob_line = self.knob_status();
        let paused = self.opened.as_ref().is_some_and(|opened| opened.paused);
        let primary = if paused {
            format!("{knob_line}  ENTER: PLAY")
        } else {
            format!("{knob_line}  SCALE {}", self.scale_name().to_uppercase())
        };
        let mut context = if let Some(error) = &self.error {
            format!("DRAFT: {}", error.to_uppercase())
        } else if let Some(closure) = self.closure_caption() {
            if paused {
                format!("SCALE {}  {closure}", self.scale_name().to_uppercase())
            } else {
                closure
            }
        } else if self.opened.is_some() {
            let (xmin, xmax, _) = self.window_and_knob();
            let domain = if self
                .program
                .as_ref()
                .is_some_and(|program| program.kind() == StudioKind::Parametric)
            {
                "T"
            } else if self
                .program
                .as_ref()
                .is_some_and(|program| program.kind() == StudioKind::Field)
            {
                "Z"
            } else {
                "X"
            };
            let state = if self.fork_of.is_some() {
                "REMIX"
            } else {
                "REOPENED"
            };
            let window = format!(
                "{state}  {domain} {} TO {}",
                compact_number(xmin),
                compact_number(xmax)
            );
            if paused {
                format!("SCALE {}  {window}", self.scale_name().to_uppercase())
            } else {
                window
            }
        } else {
            match mode {
                InputMode::KeyboardMouse => "UP/DOWN: A +/-0.25  HOME: A=1  F6: SCALE".to_string(),
                InputMode::Controller => "KEYBOARD F1: HELP  F6: SCALE".to_string(),
            }
        };
        // The mathematical reading comes before navigation and roll context,
        // so a compact window can still name the second curve it draws.
        let reading = if self.morph.is_none()
            && let Some(GraphSlope::Derivative(derivative)) = self.graph_slope()
        {
            Some(format!("SLOPE {}", derivative.source.to_ascii_uppercase()))
        } else if self.morph.is_none()
            && let Some(partial) = self.graph_partial()
        {
            Some(partial.status_caption().to_ascii_uppercase())
        } else {
            self.harmonic_partial()
                .map(|partial| partial.status_caption().to_ascii_uppercase())
        };
        if self.error.is_none()
            && let Some(reading) = reading
        {
            context = format!("{reading}  {context}");
        }
        if self.error.is_none()
            && self.morph.is_none()
            && let Some(gaps) = self.gap_caption(sample_width)
        {
            context = format!("{gaps}  {context}");
        }
        if let Ok(creation) = self.current_creation() {
            let rows = creation.pattern_rows();
            if !rows.is_empty() {
                context = format!("{context}  PATTERN {}", rows.join("  "));
            }
            if let Some(top) = creation
                .piano_roll_text()
                .as_deref()
                .and_then(|roll| roll.lines().nth(1))
            {
                context = format!("{context}  ROLL {top}");
            }
        }
        [
            (fit_studio_line(&primary, columns), '*'),
            (
                fit_studio_line(&context, columns),
                if self.error.is_some() { '-' } else { '*' },
            ),
        ]
    }

    fn paint_pattern_grid(
        &self,
        raster: &mut Raster,
        layout: numinous_app::studio_render::CurveLayout,
    ) -> bool {
        let Ok(creation) = self.current_creation() else {
            return false;
        };
        let rows = creation.pattern_rows();
        if rows.is_empty() {
            return false;
        }
        numinous_app::studio_render::draw_pattern_grid(raster, layout, &rows)
    }

    fn closure_caption(&self) -> Option<String> {
        let creation = self.current_creation().ok()?;
        PathClosure::of(&creation)
            .status_caption()
            .map(|caption| caption.to_ascii_uppercase())
    }

    fn gap_caption(&self, sample_width: usize) -> Option<String> {
        let creation = self.current_creation().ok()?;
        numinous_core::analyze_creation_gaps(&creation, sample_width)?.status_caption()
    }

    /// Draw the Studio panel into the raster.
    #[cfg(test)]
    pub(crate) fn draw(&self, raster: &mut Raster, mode: InputMode, width: usize, height: usize) {
        self.draw_with_controller(
            raster,
            mode,
            crate::input_legend::ControllerFace::Generic.into(),
            width,
            height,
        );
    }

    pub(crate) fn draw_with_controller(
        &self,
        raster: &mut Raster,
        mode: InputMode,
        copy: crate::input_legend::ControllerCopy,
        width: usize,
        height: usize,
    ) {
        let width = width.min(raster.width());
        let height = height.min(raster.height());
        let scale = studio_scale(width);
        let columns = width.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(mode, copy, columns);
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let title = if self.auto_active() {
            "THE STUDIO  AUTO"
        } else {
            "THE STUDIO"
        };
        numinous_core::draw_text(raster, title, 10, 10, scale, '#');
        let typed = if self
            .program
            .as_ref()
            .is_some_and(|program| program.kind() == StudioKind::Parametric)
            || self
                .source
                .trim_start()
                .to_ascii_lowercase()
                .starts_with("x(t)")
        {
            format!("{}_", self.source.to_uppercase())
        } else if self
            .program
            .as_ref()
            .is_some_and(|program| program.kind() == StudioKind::Field)
            || self.field_locked
        {
            format!("F = {}_", self.source.to_uppercase())
        } else {
            format!("Y = {}_", self.source.to_uppercase())
        };
        let editor_columns = width.saturating_sub(20) / (6 * (scale + 1) as usize);
        let typed = fit_editor_line(&typed, editor_columns);
        numinous_core::draw_text(raster, &typed, 10, 10 + 12 * scale, scale + 1, '#');
        for (index, (line, mark)) in self
            .status_lines_for_width(mode, columns, width)
            .iter()
            .enumerate()
        {
            numinous_core::draw_text(
                raster,
                line,
                10,
                10 + (34 + index as i32 * 10) * scale,
                scale,
                *mark,
            );
        }

        if let Some(program) = &self.program {
            // The curve rides the knob springs; the window does not move.
            let (xmin, xmax, _) = self.window_and_knob();
            let a = self.presented_parameter();
            let sliders = self.presented_sliders();
            let layout = numinous_app::studio_render::CurveLayout {
                width,
                height,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            };
            if !self.paint_pattern_grid(raster, layout) {
                let window = (xmin, xmax);
                let knobs = (a, sliders.as_slice());
                match program.kind() {
                    StudioKind::Graph => {
                        if !self.draw_slope_curve(raster, layout, window, knobs, program)
                            && !self.draw_graph_partial(raster, layout, window, knobs, program)
                        {
                            let breaks = if self.morph.is_none() {
                                numinous_core::analyze_graph_gaps(
                                    program.voice_expression(),
                                    xmin,
                                    xmax,
                                    width,
                                    a,
                                    &sliders,
                                )
                                .break_mask()
                            } else {
                                Vec::new()
                            };
                            let _ = numinous_app::studio_render::draw_curve_with_breaks(
                                raster,
                                layout,
                                xmin,
                                xmax,
                                &breaks,
                                |x| self.curve_value(x, a, &sliders),
                            );
                        }
                    }
                    StudioKind::Parametric => {
                        if !self.draw_harmonic_partial(raster, layout, window, knobs, program) {
                            let _ = numinous_app::studio_render::draw_parametric(
                                raster,
                                layout,
                                xmin,
                                xmax,
                                |input| program.point_named(input, a, &sliders),
                            );
                        }
                    }
                    StudioKind::Field => {
                        let (ymin, ymax) = self.field_window();
                        let _ = numinous_app::studio_render::draw_field(
                            raster,
                            layout,
                            0,
                            program.voice_expression(),
                            self.reading,
                            xmin,
                            xmax,
                            ymin,
                            ymax,
                            a,
                            &sliders,
                        );
                    }
                    StudioKind::Program => {
                        let breaks: Vec<Vec<bool>> = program
                            .overlay_expressions()
                            .iter()
                            .map(|expr| {
                                numinous_core::analyze_graph_gaps(
                                    expr, xmin, xmax, width, a, &sliders,
                                )
                                .break_mask()
                            })
                            .collect();
                        let mut curves: Vec<_> = program
                            .overlay_expressions()
                            .iter()
                            .map(|expr| {
                                let sliders = sliders.clone();
                                move |x: f64| {
                                    let value = numinous_core::eval_named(expr, x, a, &sliders);
                                    value.is_finite().then_some(value)
                                }
                            })
                            .collect();
                        let _ = numinous_app::studio_render::draw_overlay_with_breaks(
                            raster,
                            layout,
                            xmin,
                            xmax,
                            &breaks,
                            &mut curves,
                        );
                    }
                }
            }
        }

        if self.help_visible() && height > 40 {
            let help_top = 10 + 58 * scale;
            raster.clear_rows(
                help_top - 4,
                help_top + STUDIO_HELP_LINES.len() as i32 * 10 * scale + 4,
            );
            for (i, line) in STUDIO_HELP_LINES.iter().enumerate() {
                numinous_core::draw_text(
                    raster,
                    line,
                    10,
                    help_top + i as i32 * 10 * scale,
                    scale,
                    '*',
                );
            }
        }
        if height >= 20 {
            raster.clear_rows(height as i32 - footer_height, height as i32);
            for (index, line) in footer.iter().enumerate() {
                let rows_below = footer.len() - index - 1;
                numinous_core::draw_text(
                    raster,
                    line,
                    10,
                    height as i32 - (11 + 10 * rows_below as i32) * scale,
                    scale,
                    '#',
                );
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn source_for_test(&self) -> &str {
        &self.source
    }
}

/// Finite sample of one expression, or none when the value is not finite.
fn finite_sample(expr: &Expr, x: f64, a: f64, sliders: &[StudioSlider]) -> Option<f64> {
    let value = numinous_core::eval_named(expr, x, a, sliders);
    value.is_finite().then_some(value)
}

#[cfg(test)]
mod tests {
    use super::{
        AUTO_DWELL_SECONDS, MAX_STUDIO_EDITOR_CHARS, Motion, RECIPE_MORPH_SECONDS,
        STUDIO_HELP_LINES, STUDIO_RECIPES, StudioPanel, compact_number, fit_editor_line,
        fit_studio_line, studio_footer_lines, studio_scale,
    };
    use crate::input_legend::{
        self, ControllerAction, ControllerButton, ControllerCopy, ControllerFace, InputMode,
    };
    use numinous_core::{Raster, Surface};

    fn beside_voice(panel: &StudioPanel) -> numinous_core::SoundSpec {
        let (xmin, xmax, a) = panel.window_and_knob();
        let graph = panel
            .program
            .as_ref()
            .expect("last good graph")
            .voice_expression();
        let numinous_core::GraphSlope::Derivative(derivative) =
            numinous_core::GraphSlope::of_expression(graph).expect("sin(a*x) slope")
        else {
            panic!("sin(a*x) is a derivative in this slice");
        };
        numinous_core::graph_and_slope_melody(
            graph,
            &derivative.expression,
            xmin,
            xmax,
            numinous_core::DEFAULT_MELODY_NOTES,
            a,
            &panel.sliders,
            panel.scale,
        )
    }

    #[test]
    fn default_panel_has_a_curve_and_a_voice() {
        let mut panel = StudioPanel::default();
        let spec = panel.reparse().expect("melody");
        assert_eq!(panel.source, "sin(a*x) + x/3");
        assert!(panel.expr.is_some());
        assert!(panel.error.is_none());
        let creation = panel.current_creation().expect("creation");
        assert_eq!(creation.to_melody(32).notes.len(), 32);
        assert_eq!(spec, beside_voice(&panel));
        assert_eq!(spec.notes.len(), 64);
    }

    #[test]
    fn bad_edits_keep_the_last_good_curve_alive() {
        let mut panel = StudioPanel::new("x").expect("panel");
        assert!(panel.push_text("@").is_none());
        assert!(panel.error.is_some());
        assert!(panel.expr.is_some());
        let mut raster = Raster::new(120, 90);
        panel.draw(&mut raster, InputMode::KeyboardMouse, 120, 90);
        assert!(raster.lit_count() > 0, "last good curve should still draw");
    }

    #[test]
    fn draw_handles_tiny_and_mismatched_sizes() {
        let mut panel = StudioPanel::new("sin(x)").expect("panel");
        let mut zero = Raster::new(0, 0);
        panel.draw(&mut zero, InputMode::KeyboardMouse, 0, 0);
        assert_eq!(zero.lit_count(), 0);

        let mut one = Raster::new(1, 1);
        panel.draw(&mut one, InputMode::KeyboardMouse, 1, 1);

        let mut short = Raster::new(80, 20);
        panel.draw(&mut short, InputMode::KeyboardMouse, 500, 20);
        assert!(short.lit_count() > 0);

        let mut mismatched = Raster::new(24, 90);
        panel.draw(&mut mismatched, InputMode::KeyboardMouse, 200, 90);
        assert!(mismatched.lit_count() > 0);

        panel.toggle_auto();
        let mut auto = Raster::new(120, 90);
        panel.draw(&mut auto, InputMode::KeyboardMouse, 120, 90);
        assert!(auto.lit_count() > 0);

        panel.expr = None;
        let mut no_expression = Raster::new(120, 90);
        panel.draw(&mut no_expression, InputMode::KeyboardMouse, 120, 90);

        let non_finite = StudioPanel::new("1/0").expect("parseable non-finite expression");
        let mut no_samples = Raster::new(120, 90);
        non_finite.draw(&mut no_samples, InputMode::KeyboardMouse, 120, 90);
    }

    #[test]
    fn editing_operations_update_source_predictably() {
        let mut panel = StudioPanel::new("x").expect("panel");
        assert_eq!(panel.source_len(), 1);
        assert!(panel.push_space());
        assert_eq!(panel.source, "x ");
        assert!(panel.push_text("+ 1").is_some());
        assert_eq!(panel.source, "x + 1");
        assert!(panel.backspace().is_none());
        assert_eq!(panel.source, "x + ");
        assert!(panel.error.is_some());
        assert!(
            panel.current_sound().is_some(),
            "an invalid edit must retain a playable last-good expression"
        );
    }

    #[test]
    fn every_recipe_parses_and_random_cycles_the_bank() {
        for recipe in STUDIO_RECIPES {
            let panel = StudioPanel::new(recipe).expect("recipe must be portable");
            assert!(
                panel.error.is_none(),
                "recipe {recipe:?} must parse cleanly"
            );
            assert!(panel.expr.is_some(), "recipe {recipe:?} must yield an expr");
        }
        let mut panel = StudioPanel::default();
        let first = panel.source.clone();
        assert!(panel.load_random_recipe().is_some());
        assert_ne!(panel.source, first);
        panel.advance_morph(RECIPE_MORPH_SECONDS);
        // Cursor starts at 1 (second recipe); after remaining bank draws, wrap.
        for _ in 1..STUDIO_RECIPES.len() {
            assert!(panel.load_random_recipe().is_some());
            panel.advance_morph(RECIPE_MORPH_SECONDS);
        }
        assert_eq!(panel.source, STUDIO_RECIPES[0]);
    }

    #[test]
    fn help_names_the_complete_scalar_vocabulary() {
        let help = STUDIO_HELP_LINES.join("\n");
        for name in [
            "TANH",
            "FLOOR",
            "MOD",
            "MIN",
            "MAX",
            "EUCLID",
            "PAT(X..X..X.)",
            "NOTE(\"C E G\")",
        ] {
            assert!(help.contains(name), "help must name {name}");
        }
        assert!(
            help.contains("MIDI"),
            "F4 help must name the MIDI file the share writes"
        );
    }

    #[test]
    fn auto_waits_for_dwell_and_presentation_clock_edge_then_advances() {
        let mut panel = StudioPanel::default();
        let start = panel.source.clone();
        assert!(panel.tick_auto(1.0, 0.3).is_none(), "Auto is inactive");
        panel.toggle_auto();
        assert!(panel.auto_active());
        assert!(
            panel.tick_auto(f64::NAN, 0.3).is_none(),
            "bad time is inert"
        );
        // Phase 0.3 sits between 1/8 edges (0.3 * 8 = 2.4).
        assert!(panel.tick_auto(1.0, 0.3).is_none(), "dwell not met");
        assert_eq!(panel.source, start);
        // Dwell complete but between presentation-clock edges: still wait.
        assert!(
            panel.tick_auto(AUTO_DWELL_SECONDS, 0.3).is_none(),
            "a presentation-clock edge is still required"
        );
        assert_eq!(panel.source, start);
        // Near a presentation-clock edge after dwell: advance.
        let advanced = panel.tick_auto(0.1, f64::NAN);
        assert!(advanced.is_some(), "clock edge after dwell advances");
        assert_ne!(panel.source, start);
        assert!(panel.morph.is_some(), "Auto begins one recipe morph");
    }

    #[test]
    fn recipe_morph_interpolates_exact_endpoints_and_finishes_on_time() {
        let mut panel = StudioPanel::default();
        let (x, a) = (0.73, 0.41);
        let old = numinous_core::eval(panel.expr.as_ref().expect("opening expression"), x, a);

        assert!(panel.load_random_recipe().is_some());
        let new = numinous_core::eval(panel.expr.as_ref().expect("new expression"), x, a);
        assert!((old - new).abs() > 1.0e-3, "fixture must expose the morph");
        assert!(
            (panel
                .curve_value(x, a, &panel.sliders)
                .expect("morph start")
                - old)
                .abs()
                < 1.0e-12
        );

        panel.advance_morph(RECIPE_MORPH_SECONDS / 2.0);
        let halfway = panel
            .curve_value(x, a, &panel.sliders)
            .expect("halfway morph");
        assert!((halfway - (old + new) / 2.0).abs() < 1.0e-12);

        panel.advance_morph(RECIPE_MORPH_SECONDS / 2.0);
        assert!(panel.morph.is_none());
        assert!(
            (panel.curve_value(x, a, &panel.sliders).expect("morph end") - new).abs() < 1.0e-12
        );

        let invalid = numinous_core::parse("1/0").expect("parseable non-finite expression");
        let valid = panel.expr.clone().expect("valid target expression");
        panel.morph = Some(super::CurveMorph {
            from: valid.clone(),
            elapsed: RECIPE_MORPH_SECONDS / 2.0,
        });
        panel.expr = Some(invalid.clone());
        assert!(
            (panel
                .curve_value(x, a, &panel.sliders)
                .expect("finite previous")
                - new)
                .abs()
                < 1.0e-12
        );
        panel.morph = Some(super::CurveMorph {
            from: invalid,
            elapsed: RECIPE_MORPH_SECONDS / 2.0,
        });
        panel.expr = Some(valid);
        assert!(
            (panel
                .curve_value(x, a, &panel.sliders)
                .expect("finite current")
                - new)
                .abs()
                < 1.0e-12
        );
    }

    #[test]
    fn manual_edit_cancels_recipe_morph_and_invalid_time_cannot_advance_it() {
        let mut panel = StudioPanel::default();
        assert!(panel.load_random_recipe().is_some());
        assert!(panel.morph.is_some());

        panel.advance_morph(f64::NAN);
        assert_eq!(panel.morph.as_ref().expect("morph remains").elapsed, 0.0);

        assert!(panel.push_text("(").is_none());
        assert!(panel.morph.is_none());
        assert!(panel.current_sound().is_some());
    }

    #[test]
    fn presentation_time_advances_a_morph_without_advancing_auto() {
        let mut panel = StudioPanel::default();
        assert!(panel.load_random_recipe().is_some());
        let cursor = panel.recipe_cursor;

        panel.advance_morph(RECIPE_MORPH_SECONDS);

        assert!(panel.morph.is_none());
        panel.advance_morph(0.1);
        assert_eq!(panel.recipe_cursor, cursor);
        assert_eq!(panel.auto_elapsed, 0.0);
    }

    #[test]
    fn repeated_recipe_request_cannot_jump_an_active_morph() {
        let mut panel = StudioPanel::default();
        assert!(panel.load_random_recipe().is_some());
        let source = panel.source.clone();
        let cursor = panel.recipe_cursor;

        assert!(panel.load_random_recipe().is_none());
        assert_eq!(panel.source, source);
        assert_eq!(panel.recipe_cursor, cursor);
        assert_eq!(panel.morph.as_ref().expect("morph remains").elapsed, 0.0);
    }

    #[test]
    fn editing_pauses_auto_and_help_toggles() {
        let mut panel = StudioPanel::default();
        assert!(panel.help_visible(), "first contact shows help");
        panel.toggle_help();
        assert!(!panel.help_visible());
        panel.toggle_help();
        assert!(panel.help_visible());

        panel.toggle_auto();
        assert!(panel.auto_active());
        panel.toggle_auto();
        assert!(!panel.auto_active());
        panel.toggle_auto();
        assert!(panel.auto_active());
        let _ = panel.push_text("+0");
        assert!(
            !panel.auto_active(),
            "typing must pause Auto so the player owns the formula"
        );
        panel.toggle_auto();
        assert!(panel.auto_active());
        let _ = panel.backspace();
        assert!(!panel.auto_active());
    }

    #[test]
    fn a_reopened_creation_pins_window_and_knob_and_waits_paused() {
        let creation =
            numinous_core::StudioCreation::new("sin(a*x)", 0.0, 1.0, 0.25).expect("creation");
        let mut panel = StudioPanel::default();
        panel.toggle_auto();
        assert!(panel.auto_active());

        panel.open_creation(&creation);
        assert!(!panel.auto_active(), "a reopen pauses Auto");
        assert!(
            !panel.help_visible(),
            "the creation is what the player sees"
        );
        assert!(panel.opened_active());
        assert!(panel.opened_paused());
        assert_eq!(panel.source_for_test(), "sin(a*x)");

        // The live voice is the saved window at the saved knob. The capsule
        // melody stays the source alone.
        let expr = numinous_core::parse("sin(a*x)").expect("expr");
        let solo = numinous_core::to_melody(&expr, 0.0, 1.0, 32, 0.25);
        assert_eq!(creation.to_melody(32), solo);
        let beside = beside_voice(&panel);
        let ambient = StudioPanel::new("sin(a*x)").expect("ambient");
        assert_ne!(
            beside,
            beside_voice(&ambient),
            "the saved window is the one that sings"
        );
        assert_ne!(beside, solo, "the live voice is the pair");
        assert_eq!(panel.current_sound().expect("voice"), beside);
        assert!(
            panel.entry_sound().expect("paused").notes.is_empty(),
            "a paused reopen stays silent"
        );

        // Confirm starts the singing once; a second confirm has nothing left.
        assert_eq!(panel.confirm_opened().expect("confirmed melody"), beside);
        assert!(!panel.opened_paused());
        assert!(panel.opened_active(), "confirming does not release the pin");
        assert!(panel.confirm_opened().is_none());
    }

    #[test]
    fn an_edit_preserves_the_reopened_window_and_knob() {
        let creation =
            numinous_core::StudioCreation::new("sin(a*x)", 0.0, 1.0, 0.25).expect("creation");
        let mut panel = StudioPanel::default();
        panel.open_creation(&creation);
        assert!(panel.confirm_opened().is_some());
        let curve_band = |panel: &StudioPanel| {
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 70..200 * 4 * 120].to_vec()
        };
        let before = curve_band(&panel);

        let spec = panel.push_text("+sin(x)").expect("still parses");
        assert!(panel.opened_active());
        let edited = panel.current_creation().expect("edited creation");
        assert_eq!(spec, edited.to_melody(32));
        assert_ne!(
            curve_band(&panel),
            before,
            "the slope curve leaves when the source leaves the slope grammar"
        );
        assert_eq!(edited.source(), "sin(a*x)+sin(x)");
        assert_eq!((edited.xmin(), edited.xmax(), edited.a()), (0.0, 1.0, 0.25));
        assert_eq!(edited.descends(), Some(creation.to_link().as_str()));
        assert_eq!(Some(edited.to_melody(32)), panel.current_sound());
        let mut reopened = StudioPanel::default();
        reopened.open_creation(&edited);
        assert_eq!(
            panel.postcard_rgba(200, numinous_core::Era::Modern, None, None),
            reopened.postcard_rgba(200, numinous_core::Era::Modern, None, None),
            "the edited postcard must match the creation it saves"
        );
    }

    #[test]
    fn whitespace_keeps_reopened_settings_while_starting_a_remix() {
        let creation =
            numinous_core::StudioCreation::new("sin(a*x)", 0.0, 1.0, 0.25).expect("creation");
        let mut panel = StudioPanel::default();
        panel.open_creation(&creation);
        assert!(panel.opened_paused());
        assert!(panel.push_space());
        assert!(panel.opened_active());
        assert!(!panel.opened_paused());
        let edited = panel.current_creation().expect("whitespace edit");
        assert_eq!((edited.xmin(), edited.xmax(), edited.a()), (0.0, 1.0, 0.25));
        assert_eq!(edited.descends(), Some(creation.to_link().as_str()));
        assert_eq!(panel.current_sound(), Some(beside_voice(&panel)));

        // Recipe discovery intentionally replaces the complete creation.
        assert!(panel.load_random_recipe().is_some());
        assert!(!panel.opened_active());
        let recipe = panel.current_creation().expect("recipe");
        assert_eq!(recipe.xmin(), numinous_core::DEFAULT_STUDIO_XMIN);
        assert_eq!(recipe.xmax(), numinous_core::DEFAULT_STUDIO_XMAX);
        assert_eq!(recipe.a(), numinous_core::DEFAULT_STUDIO_PARAMETER);
        assert_eq!(recipe.descends(), None);
    }

    #[test]
    fn invalid_drafts_keep_the_last_good_capsule_math() {
        let creation =
            numinous_core::StudioCreation::new("sin(a*x)", 0.0, 1.0, 0.25).expect("creation");
        let mut panel = StudioPanel::default();
        panel.open_creation(&creation);
        assert!(panel.push_text("+").is_none());
        assert!(!panel.opened_paused());
        assert_eq!(panel.window_and_knob(), (0.0, 1.0, 0.25));
        assert_eq!(panel.current_sound(), Some(beside_voice(&panel)));
        assert_ne!(
            panel.current_sound(),
            Some(creation.to_melody(32)),
            "the last good graph still sings its slope"
        );
        assert_eq!(
            panel.current_creation(),
            Err(super::ShareRefusal::UnparsedFormula)
        );

        let scaled = creation.clone().with_scale(creation.scale().next());
        assert_eq!(panel.cycle_scale(), Some(beside_voice(&panel)));
        assert_ne!(panel.current_sound(), Some(scaled.to_melody(32)));
        assert_eq!(
            panel.current_creation(),
            Err(super::ShareRefusal::UnparsedFormula),
            "changing scale does not repair an invalid formula"
        );
        assert_eq!(panel.backspace(), Some(beside_voice(&panel)));
        assert_ne!(panel.current_sound(), Some(scaled.to_melody(32)));
        let repaired = panel.current_creation().expect("repaired formula");
        assert_eq!(
            (repaired.xmin(), repaired.xmax(), repaired.a()),
            (0.0, 1.0, 0.25)
        );
        assert_eq!(repaired.scale(), scaled.scale());
        assert_eq!(repaired.descends(), Some(creation.to_link().as_str()));
    }

    #[test]
    fn changing_a_reopened_scale_preserves_its_geometry() {
        let creation =
            numinous_core::StudioCreation::new("sin(a*x)", 0.0, 1.0, 0.25).expect("creation");
        let mut panel = StudioPanel::default();
        panel.open_creation(&creation);
        let before = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);

        let expected = creation.clone().with_scale(creation.scale().next());
        let sound = panel.cycle_scale().expect("scaled voice");
        assert_eq!(sound, beside_voice(&panel));
        assert_ne!(sound, expected.to_melody(32));
        assert_ne!(sound, creation.to_melody(32));
        assert!(!panel.opened_paused());
        let edited = panel.current_creation().expect("scale edit");
        assert_eq!(edited.source(), creation.source());
        assert_eq!((edited.xmin(), edited.xmax(), edited.a()), (0.0, 1.0, 0.25));
        assert_eq!(edited.scale(), expected.scale());
        assert_eq!(edited.descends(), Some(creation.to_link().as_str()));
        assert_eq!(
            panel.postcard_rgba(200, numinous_core::Era::Modern, None, None),
            before
        );
    }

    #[test]
    fn the_reopened_window_is_the_window_the_curve_draws() {
        // Same source, two saved windows: the curve band must differ, or the
        // reopen would only be echoing the numbers while drawing the ambient
        // window anyway.
        let narrow = numinous_core::StudioCreation::new("sin(x)", 0.0, 1.0, 1.0).expect("narrow");
        let wide = numinous_core::StudioCreation::new("sin(x)", -6.0, 6.0, 1.0).expect("wide");
        let curve_band = |creation: &numinous_core::StudioCreation| {
            let mut panel = StudioPanel::default();
            panel.open_creation(creation);
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            // Rows inside the curve area only, clear of chrome and footer,
            // so the difference cannot come from the reopened status line.
            raster.to_rgba()[200 * 4 * 70..200 * 4 * 120].to_vec()
        };
        assert_ne!(curve_band(&narrow), curve_band(&wide));
    }

    #[test]
    fn the_shared_creation_is_the_curve_on_screen() {
        use std::f64::consts::TAU;
        // Fresh Studio uses the shared numerical defaults for every output.
        let panel = StudioPanel::new("sin(a*x)").expect("panel");
        let creation = panel.current_creation().expect("creation");
        assert_eq!(creation.source(), "sin(a*x)");
        assert!((creation.xmin() + TAU).abs() < 1e-12);
        assert!((creation.xmax() - TAU).abs() < 1e-12);
        assert_eq!(creation.a(), numinous_core::DEFAULT_STUDIO_PARAMETER);
        assert_eq!(panel.current_sound(), Some(beside_voice(&panel)));
        assert_ne!(
            panel.current_sound(),
            Some(creation.to_melody(32)),
            "the live voice is the graph and its slope"
        );

        // A reopened pin shares its own saved window and knob.
        let saved = numinous_core::StudioCreation::new("sin(a*x)", 0.0, 2.0, 0.5).expect("saved");
        let mut reopened = StudioPanel::default();
        reopened.open_creation(&saved);
        let shared = reopened.current_creation().expect("shared");
        assert_eq!(shared, saved);

        // An unparsed edit has no curve to promise.
        let mut broken = StudioPanel::new("sin(a*x)").expect("panel");
        assert!(broken.push_text("(").is_none());
        assert_eq!(
            broken.current_creation(),
            Err(super::ShareRefusal::UnparsedFormula)
        );
    }

    #[test]
    fn a_knob_step_glides_the_drawn_curve_while_the_creation_stays_exact() {
        fn curve(panel: &StudioPanel) -> Vec<u8> {
            let mut raster = Raster::new(360, 240);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 360, 240);
            // Below the editor and readout lines: only the curve itself.
            raster.to_rgba()[360 * 4 * 90..].to_vec()
        }
        for (source, knob) in [("sin(a*x) + x/3", 0), ("sin(b*x)", 1)] {
            let mut gliding = StudioPanel::new(source).expect("formula");
            gliding.toggle_help();
            while gliding.selected_knob != knob {
                assert!(gliding.cycle_knob(1));
            }
            let mut landed = gliding.clone();
            let before = curve(&gliding);
            let voice = gliding.adjust_parameter(4, Motion::Full).expect("a step");
            assert_eq!(
                landed.adjust_parameter(4, Motion::Reduced),
                Some(voice),
                "{source}: the voice answers the exact knob at once"
            );
            // Everything that is kept or heard is exact immediately.
            assert_eq!(gliding.current_creation(), landed.current_creation());
            assert_eq!(gliding.knob_status(), landed.knob_status());
            assert_eq!(
                gliding.postcard_rgba(200, numinous_core::Era::Modern, None, None),
                landed.postcard_rgba(200, numinous_core::Era::Modern, None, None),
                "{source}: a postcard is never taken mid-glide"
            );
            // Only the drawn curve moves on the spring: reduced motion lands
            // at once, full motion starts where it was and arrives exactly.
            assert_eq!(curve(&gliding), before, "{source}: the curve jumped");
            assert_ne!(curve(&landed), before);
            gliding.advance_knobs(1.0 / 60.0);
            let between = curve(&gliding);
            assert_ne!(between, before, "{source}: the curve did not move");
            assert_ne!(between, curve(&landed), "{source}: the curve did not glide");
            gliding.advance_knobs(1.0);
            assert_eq!(curve(&gliding), curve(&landed), "{source}: never landed");
        }
    }

    #[test]
    fn named_sliders_tab_steps_and_home_and_reopen() {
        let mut panel = StudioPanel::new("sin(b*x)").expect("panel");
        assert_eq!(panel.sliders.len(), 1);
        assert_eq!(panel.selected_knob, 0);
        assert!(panel.cycle_knob(1));
        assert_eq!(panel.selected_knob, 1);
        let voice = panel.adjust_parameter(4, Motion::Full).expect("step b");
        assert_eq!(panel.sliders[0].value(), 2.0);
        let creation = panel.current_creation().expect("creation");
        assert!(creation.to_num_file().starts_with("NUMINOUS_STUDIO 6\n"));
        assert_eq!(creation.sliders()[0].value(), 2.0);
        assert_eq!(voice, creation.to_melody(32));
        assert!(panel.reset_parameter(Motion::Full).is_some());
        assert_eq!(panel.sliders[0].value(), 1.0);
        assert!(panel.cycle_knob(1));
        assert_eq!(panel.selected_knob, 0);
        assert!(!StudioPanel::new("sin(a*x)").expect("a only").cycle_knob(1));

        let saved = numinous_core::StudioCreation::new("sin(b*x)", -1.0, 1.0, 1.0)
            .expect("saved")
            .with_sliders(vec![
                numinous_core::StudioSlider::new("b", 2.0, 0.25, 8.0).expect("b"),
            ])
            .expect("bound");
        let mut reopened = StudioPanel::default();
        reopened.open_creation(&saved);
        assert_eq!(reopened.sliders[0].value(), 2.0);
        assert_eq!(
            reopened.current_sound().expect("voice"),
            saved.to_melody(32)
        );
        reopened.cycle_knob(1);
        assert!(reopened.reset_parameter(Motion::Full).is_some());
        assert_eq!(reopened.sliders[0].value(), 1.0);
        let ranged = numinous_core::StudioSlider::new("b", 3.0, 2.0, 8.0).expect("ranged");
        let mut blocked = StudioPanel::new("sin(b*x)").expect("blocked");
        blocked.sliders = vec![ranged];
        blocked.selected_knob = 1;
        assert!(blocked.reset_parameter(Motion::Full).is_none());
        assert_eq!(blocked.sliders[0].value(), 3.0);

        let extra = numinous_core::studio_experiment("extra-knob").expect("extra");
        let mut walk = StudioPanel::default();
        walk.open_creation(&extra);
        assert_eq!(
            walk.current_creation().expect("opened").title(),
            Some("An extra knob")
        );
        let ratio = walk.adjacent_experiment(1).expect("ratio");
        assert_eq!(ratio.id, "live-ratio");
    }

    #[test]
    fn overlay_programs_draw_and_share_as_version_seven() {
        let mut panel = StudioPanel::new("sin(x) & cos(x)").expect("panel");
        let creation = panel.current_creation().expect("creation");
        assert_eq!(creation.kind(), numinous_core::StudioKind::Program);
        assert!(creation.to_num_file().starts_with("NUMINOUS_STUDIO 7\n"));
        assert_eq!(creation.editor_source(), "sin(x) & cos(x)");
        let live = panel.current_sound().expect("live mix");
        assert_eq!(live, creation.to_melody(32));
        assert_eq!(live.notes.len(), 64);
        assert_eq!(
            creation.to_midi_melody(32).notes.len(),
            32,
            "MIDI stays the first graph"
        );
        let parts = numinous_core::studio_experiment("the-parts").expect("parts");
        panel.open_creation(&parts);
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("The parts")
        );
        let sum = panel.adjacent_experiment(1).expect("sum");
        assert_eq!(sum.id, "the-sum");
    }

    #[test]
    fn height_fields_sing_and_zero_stays_silent() {
        let bowl = numinous_core::studio_experiment("the-bowl").expect("the-bowl");
        let mut panel = StudioPanel::default();
        panel.open_creation(&bowl);
        let live = panel.current_sound().expect("height voice");
        assert_eq!(live, bowl.to_melody(32));
        assert!(!live.notes.is_empty());
        assert_eq!(panel.confirm_opened().expect("confirmed"), live);

        let circle = numinous_core::studio_experiment("the-circle").expect("the-circle");
        panel.open_creation(&circle);
        let silent = panel.current_sound().expect("zero voice");
        assert!(silent.notes.is_empty());
        let phase = panel.cycle_scale().expect("phase");
        assert!(!phase.notes.is_empty());
        let height = panel.cycle_scale().expect("height");
        assert!(!height.notes.is_empty());
        assert_ne!(phase, height);
        let zero = panel.cycle_scale().expect("zero");
        assert!(zero.notes.is_empty());
    }

    #[test]
    fn euclidean_rhythms_draw_and_walk_family() {
        let mut panel = StudioPanel::new("euclid(3,8)").expect("panel");
        let creation = panel.current_creation().expect("creation");
        assert_eq!(creation.source(), "euclid(3,8)");
        let three = numinous_core::studio_experiment("tresillo").expect("tresillo");
        assert_eq!(three.pattern_rows(), ["x..x..x."]);
        panel.open_creation(&three);
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("Tresillo")
        );
        assert_eq!(
            panel.current_creation().expect("opened").pattern_rows(),
            ["x..x..x."]
        );
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 80);
        assert!(context.contains("PATTERN x..x..x."), "{context}");
        let mut raster = Raster::new(240, 180);
        panel.draw(&mut raster, InputMode::KeyboardMouse, 240, 180);
        assert!(
            raster.lit_count() > 20,
            "the step grid has to mark tresillo's three hits"
        );
        let five = panel.adjacent_experiment(1).expect("five");
        assert_eq!(five.id, "three-against-five");
        assert_eq!(five.creation().kind(), numinous_core::StudioKind::Program);
        assert_eq!(five.creation().pattern_rows(), ["x..x..x.", "x.x.xx.x"]);
        let typed =
            numinous_core::StudioCreation::new("x..x..x.", 0.0, 8.0, 1.0).expect("typed tracker");
        let mut typed_panel = StudioPanel::default();
        typed_panel.open_creation(&typed);
        assert_eq!(
            typed_panel
                .current_creation()
                .expect("typed")
                .pattern_rows(),
            ["x..x..x."]
        );
        assert_eq!(typed_panel.source_for_test(), "x..x..x.");
        let mut typed_raster = Raster::new(240, 180);
        typed_panel.draw(&mut typed_raster, InputMode::KeyboardMouse, 240, 180);
        assert!(
            typed_raster.lit_count() > 20,
            "typed tracker marks draw the same cells"
        );
        let named = numinous_core::StudioCreation::new("pat(x..x..x.)", 0.0, 8.0, 1.0)
            .expect("named tracker");
        typed_panel.open_creation(&named);
        assert_eq!(
            typed_panel
                .current_creation()
                .expect("named")
                .pattern_rows(),
            ["x..x..x."]
        );
        let [_, (context, _)] = typed_panel.status_lines(InputMode::KeyboardMouse, 80);
        assert!(context.contains("ROLL 24 x..x..x."), "{context}");
        let triad = numinous_core::studio_experiment("major-triad").expect("triad");
        typed_panel.open_creation(&triad);
        let [_, (context, _)] = typed_panel.status_lines(InputMode::KeyboardMouse, 80);
        assert!(context.contains("ROLL 10 ..x"), "{context}");
        assert_eq!(typed_panel.source_for_test(), "note(\"c e g\")");
    }

    #[test]
    fn a_quantized_graph_names_the_piano_roll() {
        let mut panel = StudioPanel::new("sin(x)").expect("panel");
        panel.cycle_scale();
        assert_eq!(panel.scale_name(), "chromatic");
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 80);
        assert!(context.contains("ROLL"), "{context}");
        let marks = panel
            .current_creation()
            .expect("creation")
            .piano_roll_marks()
            .expect("roll");
        assert!(marks.iter().any(|row| row.contains('x')), "{marks:?}");
    }

    #[test]
    fn two_voices_draw_returning_home_oscillators() {
        let closing = numinous_core::studio_experiment("closing-voices").expect("closing");
        let mut panel = StudioPanel::default();
        panel.open_creation(&closing);
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("Closing voices")
        );
        let shorter = panel.adjacent_experiment(1).expect("shorter window");
        assert_eq!(shorter.id, "shorter-window");
        panel.open_creation(&shorter.creation());
        let wandering = panel.adjacent_experiment(1).expect("wandering");
        assert_eq!(wandering.id, "wandering-voices");
        assert_eq!(
            wandering.creation().kind(),
            numinous_core::StudioKind::Program
        );
    }

    #[test]
    fn explicit_parameter_matches_the_saved_picture_and_voice() {
        for source in ["sin(a*x)+x/3", "x(t)=cos(t); y(t)=sin(a*t)+t/3"] {
            let mut panel = StudioPanel::new(source).expect("panel");
            let original = panel.current_sound().expect("voice");
            let mut voices = Vec::new();
            for a in [0.0, 0.25, 1.25, -0.5] {
                let voice = panel
                    .set_parameter(a, Motion::Full)
                    .expect("changed parameter");
                let creation = panel.current_creation().expect("creation");
                assert_eq!(creation.a(), a);
                assert_eq!(creation.xmin(), numinous_core::DEFAULT_STUDIO_XMIN);
                assert_eq!(creation.xmax(), numinous_core::DEFAULT_STUDIO_XMAX);
                if source.starts_with("sin") {
                    assert_eq!(voice, beside_voice(&panel));
                    assert_ne!(voice, creation.to_melody(32));
                    assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
                } else {
                    assert_eq!(voice, creation.to_melody(32));
                    assert_eq!(voice.midi(), creation.to_melody(32).midi());
                }
                let mut reopened = StudioPanel::default();
                reopened.open_creation(&creation);
                assert_eq!(
                    panel.postcard_rgba(240, numinous_core::Era::Modern, None, None),
                    reopened.postcard_rgba(240, numinous_core::Era::Modern, None, None),
                );
                voices.push(voice);
            }
            assert!(voices.iter().all(|voice| voice != &original));
            assert!(voices.windows(2).all(|pair| pair[0] != pair[1]));
        }
    }

    #[test]
    fn parameter_edits_retain_exact_imports_and_refuse_out_of_bounds_noops() {
        for a in [1e12, -1e12, 1.0, 0.123_456_789_012_345_66] {
            let saved = numinous_core::StudioCreation::new("sin(a*x)+x/3", -2.0, 3.0, a)
                .expect("saved")
                .with_title("A kept experiment")
                .expect("title");
            let mut panel = StudioPanel::default();
            panel.open_creation(&saved);
            panel.toggle_auto();
            assert_eq!(panel.window_and_knob(), (-2.0, 3.0, a));
            for invalid in [
                f64::NAN,
                f64::INFINITY,
                -f64::INFINITY,
                1e12 + 0.25,
                -1e12 - 0.25,
            ] {
                assert!(panel.set_parameter(invalid, Motion::Full).is_none());
            }
            assert!(panel.adjust_parameter(0, Motion::Full).is_none());
            if a == 1.0 {
                assert!(panel.reset_parameter(Motion::Full).is_none());
            } else if a.abs() == 1e12 {
                assert!(
                    panel
                        .adjust_parameter(if a > 0.0 { 1 } else { -1 }, Motion::Full)
                        .is_none()
                );
            }
            assert!(panel.opened_paused());
            assert!(panel.auto_active());
            assert_eq!(panel.current_creation().expect("unchanged"), saved);

            let steps = if a > 0.0 { -1 } else { 1 };
            let voice = panel
                .adjust_parameter(steps, Motion::Full)
                .expect("one admitted step");
            let edited = panel.current_creation().expect("remix");
            assert_eq!(edited.a(), a + f64::from(steps) * 0.25);
            assert_eq!((edited.xmin(), edited.xmax()), (-2.0, 3.0));
            assert_eq!(edited.descends(), Some(saved.to_link().as_str()));
            assert_eq!(edited.title(), None);
            assert!(!panel.opened_paused());
            assert!(!panel.auto_active());
            assert_eq!(voice, beside_voice(&panel));
            assert_ne!(voice, edited.to_melody(32));
        }
    }

    #[test]
    fn parameter_edits_work_through_invalid_drafts_and_cancel_recipe_morphs() {
        let mut panel = StudioPanel::default();
        assert!(panel.load_random_recipe().is_some());
        assert!(panel.morph.is_some());
        assert!(panel.adjust_parameter(1, Motion::Full).is_some());
        assert!(panel.morph.is_none());
        let valid_source = panel.source.clone();
        assert!(panel.push_text("+").is_none());
        let voice = panel
            .adjust_parameter(-2, Motion::Full)
            .expect("last-good voice");
        assert!(panel.error.is_some());
        assert_eq!(panel.parameter, 0.75);
        assert!(panel.current_creation().is_err());
        assert_eq!(panel.backspace(), Some(voice));
        assert_eq!(panel.source, valid_source);
        assert_eq!(panel.current_creation().expect("repaired").a(), 0.75);
        let scaled = panel.cycle_scale().expect("scale");
        assert_eq!(
            scaled,
            panel.current_creation().expect("scaled").to_melody(32)
        );
        assert_eq!(panel.current_creation().expect("scaled").a(), 0.75);
    }

    #[test]
    fn recipe_changes_blend_only_when_the_old_numbers_still_apply() {
        for (xmin, xmax, a, should_blend) in [
            (
                numinous_core::DEFAULT_STUDIO_XMIN,
                numinous_core::DEFAULT_STUDIO_XMAX,
                1.0,
                true,
            ),
            (
                numinous_core::DEFAULT_STUDIO_XMIN,
                numinous_core::DEFAULT_STUDIO_XMAX,
                1.25,
                false,
            ),
            (0.0, 1.0, 1.0, false),
        ] {
            let saved = numinous_core::StudioCreation::new("x^3", xmin, xmax, a).expect("saved");
            let mut panel = StudioPanel::default();
            panel.open_creation(&saved);
            let sound = panel.load_random_recipe().expect("recipe");
            let next = panel.current_creation().expect("next");
            assert_eq!(panel.morph.is_some(), should_blend);
            assert_eq!(next.a(), 1.0);
            assert_eq!(sound, next.to_melody(32));
        }
    }

    #[test]
    fn a_parametric_pair_draws_sings_and_shares_as_one_creation() {
        let mut panel = StudioPanel::new("x(t)=cos(3*t); y(t)=sin(2*t)").expect("pair");
        assert!(panel.error.is_none());
        assert_eq!(
            panel
                .program
                .as_ref()
                .map(numinous_core::StudioProgram::kind),
            Some(numinous_core::StudioKind::Parametric)
        );
        assert_eq!(panel.current_sound().expect("voice").notes.len(), 32);

        let shared = panel.current_creation().expect("shared pair");
        assert_eq!(shared.kind(), numinous_core::StudioKind::Parametric);
        assert_eq!(shared.source(), "cos(3*t)");
        assert_eq!(shared.second_source(), Some("sin(2*t)"));
        assert_eq!(shared.scale(), numinous_core::StudioScale::Continuous);
        assert!(shared.to_num_file().starts_with("NUMINOUS_STUDIO 3\n"));

        let mut raster = Raster::new(240, 180);
        panel.draw(&mut raster, InputMode::KeyboardMouse, 240, 180);
        assert!(raster.lit_count() > 100, "the pair has a visible path");

        assert_eq!(panel.scale_name(), "continuous");
        let continuous = panel.current_sound().expect("continuous voice");
        let pentatonic = (0..4).fold(None, |_, _| panel.cycle_scale());
        assert_eq!(panel.scale_name(), "pentatonic");
        assert_ne!(pentatonic.expect("scaled voice"), continuous);
        assert_eq!(
            panel.current_creation().expect("scaled pair").scale(),
            numinous_core::StudioScale::Pentatonic
        );
    }

    #[test]
    fn a_parametric_reopen_keeps_pair_scale_and_lineage_on_takeover() {
        let saved = numinous_core::StudioCreation::new_parametric(
            "cos(3*t+a)",
            "sin(2*t+a)",
            0.0,
            std::f64::consts::TAU,
            0.5,
        )
        .expect("pair")
        .with_scale(numinous_core::StudioScale::Major)
        .with_title("Orbit")
        .expect("title");
        let mut panel = StudioPanel::default();
        panel.open_creation(&saved);

        assert!(panel.opened_paused());
        assert_eq!(panel.scale_name(), "major");
        assert_eq!(panel.current_creation().expect("untouched"), saved);
        assert_eq!(panel.current_sound(), Some(saved.to_melody(32)));

        assert_eq!(panel.push_text("+0"), Some(saved.to_melody(32)));
        let edited = panel.current_creation().expect("edited pair");
        assert_eq!(edited.source(), "cos(3*t+a)");
        assert_eq!(edited.second_source(), Some("sin(2*t+a)+0"));
        assert_eq!(edited.xmin(), saved.xmin());
        assert_eq!(edited.xmax(), saved.xmax());
        assert_eq!(edited.a(), saved.a());
        assert_eq!(edited.scale(), numinous_core::StudioScale::Major);
        assert_eq!(edited.descends(), Some(saved.to_link().as_str()));
        assert_eq!(edited.title(), None);
        assert_eq!(panel.current_sound(), Some(edited.to_melody(32)));
    }

    #[test]
    fn a_fork_sings_at_once_and_its_shares_record_the_descent() {
        let parent = numinous_core::StudioCreation::new("sin(a*x)", 0.0, 2.0, 0.5)
            .expect("parent")
            .with_title("Parent Wave")
            .expect("title");
        let mut panel = StudioPanel::default();

        let spec = panel.fork_creation(&parent);
        assert!(spec.is_some(), "a chosen fork sings without a preview");
        assert!(!panel.opened_paused());
        assert!(
            panel.opened_active(),
            "the parent window and knob still pin"
        );

        let shared = panel.current_creation().expect("shared");
        assert_eq!(shared.descends(), Some(parent.to_link().as_str()));

        // Edits keep the descent, because edits are the remix.
        assert!(panel.push_text("+0").is_some());
        let edited = panel.current_creation().expect("edited");
        assert_eq!(edited.descends(), Some(parent.to_link().as_str()));

        // A recipe draw is a different creation, not a descent.
        assert!(panel.load_random_recipe().is_some());
        let drawn = panel.current_creation().expect("recipe");
        assert_eq!(drawn.descends(), None);

        // So is opening something else.
        assert!(panel.fork_creation(&parent).is_some());
        let other = numinous_core::StudioCreation::new("x*x", -1.0, 1.0, 0.0).expect("other");
        panel.open_creation(&other);
        assert_eq!(panel.current_creation().expect("opened").descends(), None);
    }

    #[test]
    fn an_untouched_reopen_reshares_its_whole_identity() {
        // The capsule format exists to carry title, author, and lineage;
        // re-sharing an unedited reopen must not silently strip them by
        // rebuilding the creation from its numbers alone.
        let grandparent =
            numinous_core::StudioCreation::new("sin(x)", -1.0, 1.0, 0.0).expect("grandparent");
        let full = numinous_core::StudioCreation::new("sin(a*x)", 0.0, 2.0, 0.5)
            .expect("creation")
            .with_title("Slow Waves")
            .expect("title")
            .with_author("A Curious Mind")
            .expect("author")
            .with_descends(&grandparent.to_link())
            .expect("descends");
        let mut panel = StudioPanel::default();
        panel.open_creation(&full);
        assert_eq!(
            panel.current_creation().expect("reshared"),
            full,
            "identity and lineage survive an untouched re-share"
        );

        assert!(panel.push_text("").is_none());
        assert!(panel.opened_paused());
        assert_eq!(panel.current_creation().expect("no edit"), full);

        // The first edit starts a remix. The parent's identity becomes
        // lineage while its numerical settings remain. The edited share
        // descends from what was opened, not from the
        // grandparent the opened capsule itself descends from.
        assert!(panel.push_text("+0").is_some());
        let taken_over = panel.current_creation().expect("taken over");
        assert_eq!(taken_over.title(), None);
        assert_eq!(
            taken_over.credit(),
            Some("After Slow Waves by A Curious Mind")
        );
        assert_eq!(taken_over.descends(), Some(full.to_link().as_str()));
    }

    #[test]
    fn a_recipe_draw_after_a_reopen_does_not_descend() {
        // The bank's curve replaces the whole creation; a still-pinned
        // reopen drops without becoming a parent.
        let parent = numinous_core::StudioCreation::new("sin(x)", -1.0, 1.0, 0.0).expect("parent");
        let mut panel = StudioPanel::default();
        panel.open_creation(&parent);
        assert!(panel.load_random_recipe().is_some());
        let drawn = panel.current_creation().expect("recipe");
        assert_eq!(drawn.descends(), None);
    }

    #[test]
    fn a_fork_descends_from_its_parent_but_does_not_wear_its_name() {
        let parent = numinous_core::StudioCreation::new("sin(a*x)", 0.0, 2.0, 0.5)
            .expect("parent")
            .with_title("Parent Wave")
            .expect("title");
        let mut panel = StudioPanel::default();
        assert!(panel.fork_creation(&parent).is_some());
        let fork = panel.current_creation().expect("fork");
        assert_eq!(fork.descends(), Some(parent.to_link().as_str()));
        assert_eq!(
            fork.title(),
            None,
            "a fork is a new creation descending from the parent, not the \
             parent wearing its own name"
        );
        assert_eq!(
            fork.credit(),
            Some("After Parent Wave"),
            "a fork offers prose credit the player can edit before sharing"
        );
    }

    #[test]
    fn an_unshareable_lineage_is_named_not_blamed_on_the_formula() {
        let mut panel = StudioPanel::default();
        // No real to_link can exceed the descends cap today, so the panel is
        // handed an oversized parent directly: the refusal path must stay
        // honest even for states nothing currently produces.
        panel.force_fork_of(format!(
            "numinous://studio?expr=x&xmin=-1&xmax=1&a=0{}",
            "&".repeat(5000)
        ));
        assert_eq!(
            panel.current_creation(),
            Err(super::ShareRefusal::LineageTooLarge),
            "a lineage that cannot ride is its own refusal"
        );
    }

    #[test]
    fn a_mid_morph_postcard_matches_the_capsule_not_the_blend() {
        // The bundle's promise is that postcard.png shows what creation.num
        // reopens. A recipe morph is a 600 ms presentation blend the capsule
        // does not record, so the postcard must ignore it.
        let mut morphing = StudioPanel::default();
        assert!(morphing.load_random_recipe().is_some());
        let mid_morph = morphing.postcard_rgba(240, numinous_core::Era::Modern, None, None);

        let mut settled = StudioPanel::default();
        assert!(settled.load_random_recipe().is_some());
        settled.advance_morph(RECIPE_MORPH_SECONDS);
        let after = settled.postcard_rgba(240, numinous_core::Era::Modern, None, None);

        assert_eq!(
            mid_morph, after,
            "the postcard is the settled curve whether or not a morph is \
             mid-flight on screen"
        );
    }

    #[test]
    fn the_postcard_draws_the_shared_window() {
        // Two saved windows, one source: the postcards must differ, or the
        // postcard would be drawing some other window than the one the
        // bundle's creation.num promises to reopen.
        let narrow = numinous_core::StudioCreation::new("sin(x)", 0.0, 1.0, 1.0).expect("narrow");
        let wide = numinous_core::StudioCreation::new("sin(x)", -6.0, 6.0, 1.0).expect("wide");
        let postcard = |creation: &numinous_core::StudioCreation| {
            let mut panel = StudioPanel::default();
            panel.open_creation(creation);
            panel.postcard_rgba(300, numinous_core::Era::Modern, None, None)
        };
        let narrow_rgba = postcard(&narrow);
        assert!(
            narrow_rgba.iter().any(|&byte| byte > 32),
            "a postcard has ink"
        );
        assert_ne!(narrow_rgba, postcard(&wide));
    }

    #[test]
    fn saved_planar_shapes_keep_their_proportions_in_panels_and_postcards() {
        let assert_shape = |rgba: &[u8], width: usize, top: usize, bottom: usize, ratio: usize| {
            let blank = Raster::new(width, rgba.len() / (width * 4)).to_rgba();
            let pixels: Vec<_> = rgba
                .as_chunks::<4>()
                .0
                .iter()
                .map(|chunk| chunk.as_slice())
                .zip(
                    blank
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|chunk| chunk.as_slice()),
                )
                .enumerate()
                .filter_map(|(index, (pixel, empty))| {
                    let y = index / width;
                    (pixel != empty && (top..bottom).contains(&y)).then_some((index % width, y))
                })
                .collect();
            assert!(pixels.len() > 30, "the saved path is visible");
            let dx = pixels.iter().map(|p| p.0).max().expect("ink")
                - pixels.iter().map(|p| p.0).min().expect("ink");
            let dy = pixels.iter().map(|p| p.1).max().expect("ink")
                - pixels.iter().map(|p| p.1).min().expect("ink");
            assert!(
                dx.abs_diff(ratio * dy) <= ratio + 1,
                "ratio {ratio}, width {width}, band {top}..{bottom}: {dx}x{dy}"
            );
        };
        for ratio in [1, 4] {
            let saved = numinous_core::StudioCreation::new_parametric(
                format!("{ratio}*cos(t)"),
                "sin(t)",
                0.0,
                std::f64::consts::TAU,
                0.75,
            )
            .expect("planar creation");
            let capsule = saved.to_num_file();
            let mut panel = StudioPanel::default();
            panel.open_creation(&saved);
            for (width, height) in [(360, 240), (240, 360), (900, 700)] {
                for mode in [InputMode::KeyboardMouse, InputMode::Controller] {
                    let mut raster = Raster::new(width, height);
                    panel.draw(&mut raster, mode, width, height);
                    let scale = studio_scale(width) as usize;
                    // Stay inside the reserved curve band for either footer.
                    // Its full extents must remain visible after composition.
                    assert_shape(
                        &raster.to_rgba(),
                        width,
                        10 + 56 * scale,
                        height - 24 * scale,
                        ratio,
                    );
                }
            }
            for size in [300, 900] {
                for title in [None, Some("A saved orbit")] {
                    let rgba = panel.postcard_rgba(
                        size,
                        numinous_core::Era::Modern,
                        title,
                        Some("A Curious Mind"),
                    );
                    let scale = studio_scale(size).max(2) as usize;
                    assert_shape(&rgba, size, 60 * scale, size - 24 * scale, ratio);
                }
            }
            assert_eq!(
                panel
                    .current_creation()
                    .expect("unchanged creation")
                    .to_num_file(),
                capsule
            );
            assert!(
                panel.opened_paused(),
                "drawing keeps the saved preview paused"
            );
        }
    }

    #[test]
    fn the_postcard_carries_title_and_author_when_the_capsule_has_them() {
        // The postcard is the object built to escape the app; identity must
        // ride the pixels, not only the capsule. Title changes the headline,
        // author signs the corner, and an anonymous card stays exactly the
        // card it always was.
        let panel = StudioPanel::default();
        let plain = panel.postcard_rgba(300, numinous_core::Era::Modern, None, None);
        let titled =
            panel.postcard_rgba(300, numinous_core::Era::Modern, Some("Fading Wave"), None);
        let signed = panel.postcard_rgba(
            300,
            numinous_core::Era::Modern,
            Some("Fading Wave"),
            Some("A Curious Mind"),
        );
        assert_ne!(plain, titled, "a title must change the headline");
        assert_ne!(titled, signed, "an author must sign the card");
        assert_ne!(plain, signed);
    }

    #[test]
    fn editing_stops_at_the_portable_source_limit() {
        let mut panel = StudioPanel::new("x").expect("panel");
        for _ in 1..numinous_core::MAX_STUDIO_EDITOR_CHARS {
            panel.push_space();
        }
        assert_eq!(
            panel.source.chars().count(),
            numinous_core::MAX_STUDIO_EDITOR_CHARS
        );

        panel.push_space();
        assert_eq!(
            panel.source.chars().count(),
            numinous_core::MAX_STUDIO_EDITOR_CHARS
        );
        panel.source = "x".repeat(numinous_core::MAX_STUDIO_EDITOR_CHARS + 1);
        assert!(!panel.push_space());
    }

    #[test]
    fn over_limit_character_events_are_rejected_atomically() {
        let source = format!(
            "{}x",
            " ".repeat(numinous_core::MAX_STUDIO_EDITOR_CHARS - 1)
        );
        let mut panel = StudioPanel::new(&source).expect("panel");

        assert!(panel.push_text("+1").is_none());
        assert_eq!(panel.source, source);
        assert!(panel.expr.is_some());
        assert!(panel.error.is_none());
    }

    #[test]
    fn construction_rejects_over_limit_unicode_source() {
        let source = "π".repeat(MAX_STUDIO_EDITOR_CHARS + 1);
        assert!(StudioPanel::new(&source).is_err());
    }

    #[test]
    fn controller_footer_names_the_keyboard_requirement_and_fits() {
        let copy = input_legend::studio_controls(InputMode::Controller);
        assert_eq!(copy, "UP A+  DOWN A-  L3 A=1  EAST MENU  KEYBOARD TYPES");
        assert!(copy.contains("KEYBOARD TYPES"));

        for (width, height) in [(360, 240), (900, 700)] {
            let scale = studio_scale(width);
            assert!(
                10 + numinous_core::text_width(&copy, scale) <= width as i32,
                "Studio controls clip at {width}x{height}"
            );
            let panel = StudioPanel::default();
            let mut raster = Raster::new(width, height);
            panel.draw(&mut raster, InputMode::Controller, width, height);
            assert!(raster.lit_count() > 100);
        }
    }

    #[test]
    fn compact_parameter_labels_preserve_every_significant_digit() {
        for value in [
            0.0,
            -0.0,
            1.0,
            0.123_456_789_012_345_66,
            1.234_567_890_123_456_7e-100,
            -f64::MIN_POSITIVE,
            f64::from_bits(1),
            -f64::from_bits(1),
            1e12,
            -1e12,
        ] {
            let label = compact_number(value);
            assert_eq!(
                label.parse::<f64>().expect("displayed number").to_bits(),
                value.to_bits(),
                "the label must retain the exact imported value: {label}"
            );
            assert!(label.len() <= 24, "the complete label must fit: {label}");
        }
        assert_eq!(compact_number(1.25), "1.25");
        assert_eq!(compact_number(1e-300), "1e-300");
        assert_eq!(compact_number(1e12), "1e12");
    }

    fn assert_composed_text_line(raster: &Raster, text: &str, y: i32, scale: i32, mark: char) {
        assert!(
            10 + numinous_core::text_width(text, scale) <= raster.width() as i32 - 10,
            "the entire text must fit with both margins: {text}"
        );
        let mut expected = Raster::new(raster.width(), raster.height());
        numinous_core::draw_text(&mut expected, text, 10, y, scale, mark);
        assert!(
            expected.lit_count() > 0,
            "the expected text must be visible"
        );
        let band = y as usize * raster.width() * 4..(y + 7 * scale) as usize * raster.width() * 4;
        assert_eq!(
            &raster.to_rgba()[band.clone()],
            &expected.to_rgba()[band],
            "all text pixels must survive the composed panel: {text}"
        );
    }

    #[test]
    fn exact_parameter_and_preview_action_survive_compact_and_large_panels() {
        for (width, height) in [(360, 240), (900, 700)] {
            let scale = studio_scale(width);
            for mode in [InputMode::KeyboardMouse, InputMode::Controller] {
                for value in [
                    0.123_456_789_012_345_66,
                    1e-300,
                    -f64::MIN_POSITIVE,
                    f64::from_bits(1),
                    1e12,
                    -1e12,
                ] {
                    let saved =
                        numinous_core::StudioCreation::new("sin(a*x)+x/3", -1e12, 1e12, value)
                            .expect("admitted values");
                    let mut panel = StudioPanel::default();
                    panel.open_creation(&saved);
                    let mut raster = Raster::new(width, height);
                    panel.draw(&mut raster, mode, width, height);
                    assert_composed_text_line(
                        &raster,
                        &format!("[A {}]  ENTER: PLAY", compact_number(value)),
                        10 + 34 * scale,
                        scale,
                        '*',
                    );
                    assert_eq!(panel.current_creation().expect("untouched"), saved);

                    assert!(panel.push_text("(").is_none());
                    let mut draft = Raster::new(width, height);
                    panel.draw(&mut draft, mode, width, height);
                    assert_composed_text_line(
                        &draft,
                        &format!("[A {}]  SCALE CONTINUOUS", compact_number(value)),
                        10 + 34 * scale,
                        scale,
                        '*',
                    );
                    let columns = width.saturating_sub(20) / (6 * scale as usize);
                    let [_, (error, mark)] = panel.status_lines(mode, columns);
                    assert!(error.starts_with("DRAFT: "));
                    assert_composed_text_line(&draft, &error, 10 + 44 * scale, scale, mark);
                    assert!(panel.current_creation().is_err());
                }
            }
        }
    }

    #[test]
    fn secondary_text_marks_truncation_and_hostile_footer_widths_stay_bounded() {
        assert_eq!(fit_studio_line("REOPENED X -1 TO 2", 14), "REOPENED X ...");
        assert_eq!(fit_studio_line("DRAFT: unexpected character", 2), "..");
        assert_eq!(fit_studio_line("DRAFT", 0), "");
        for columns in 0..58 {
            let lines = studio_footer_lines(
                InputMode::Controller,
                ControllerCopy::empty(ControllerFace::Generic),
                columns,
            );
            assert!(lines.len() <= 2);
            assert!(lines.iter().all(|line| line.chars().count() <= columns));
            if (1..20).contains(&columns) {
                assert!(lines.last().expect("bounded footer").ends_with('.'));
            }
        }
    }

    #[test]
    fn compact_studio_keeps_the_mathematical_reading_before_navigation() {
        for (source, reading) in [
            ("sin(a*x)+x/3", "SLOPE A*COS(A*X)+1/3"),
            ("sin(2*pi*x)+0.5*sin(6*pi*x)", "PARTIAL"),
        ] {
            let mut panel = StudioPanel::new(source).expect("formula");
            panel.toggle_help();
            for (width, height) in [(360, 240), (900, 700), (1280, 720)] {
                let scale = studio_scale(width);
                let columns = width.saturating_sub(20) / (6 * scale as usize);
                let [_, (context, mark)] = panel.status_lines(InputMode::KeyboardMouse, columns);
                assert!(context.starts_with(reading), "{width} px: {context}");
                let mut raster = Raster::new(width, height);
                panel.draw(&mut raster, InputMode::KeyboardMouse, width, height);
                assert_composed_text_line(&raster, &context, 10 + 44 * scale, scale, mark);
            }
        }
    }

    #[test]
    fn long_formula_rows_keep_the_insertion_point_visible_without_changing_source() {
        let source = "sin(a*x)+x/3+x^2/12+cos(a*x)+x^3/36";
        let mut panel = StudioPanel::new(source).expect("formula");
        panel.toggle_help();
        let (width, height) = (360, 240);
        let scale = studio_scale(width);
        let columns = width.saturating_sub(20) / (6 * (scale + 1) as usize);
        let typed = format!("Y = {}_", source.to_uppercase());
        let shown = fit_editor_line(&typed, columns);
        assert!(shown.starts_with("..."));
        assert!(shown.ends_with("+X^3/36_"));
        assert_eq!(shown.chars().count(), columns);
        let mut raster = Raster::new(width, height);
        panel.draw(&mut raster, InputMode::KeyboardMouse, width, height);
        assert_composed_text_line(&raster, &shown, 10 + 12 * scale, scale + 1, '#');
        assert_eq!(
            panel.current_creation().expect("source intact").source(),
            source
        );
        for columns in 0..=3 {
            assert_eq!(fit_editor_line(&typed, columns), ".".repeat(columns));
        }
    }

    #[test]
    fn keyboard_footer_keeps_share_visible_beside_the_creation() {
        for (width, height) in [(360, 240), (900, 700)] {
            let panel = StudioPanel::default();
            let mut raster = Raster::new(width, height);
            panel.draw(&mut raster, InputMode::KeyboardMouse, width, height);
            let scale = studio_scale(width);
            assert_composed_text_line(
                &raster,
                "TYPE F1 HELP F2 RANDOM F3 AUTO F4 SHARE ESC CLOSE",
                height as i32 - 11 * scale,
                scale,
                '#',
            );
        }
    }

    #[test]
    fn mapped_and_unbound_controls_survive_the_composed_footer() {
        let mut mapped = ControllerCopy::empty(ControllerFace::PlayStation);
        for (action, buttons) in [
            (
                ControllerAction::Up,
                [
                    ControllerButton::North,
                    ControllerButton::Start,
                    ControllerButton::LeftThumb,
                    ControllerButton::RightThumb,
                ],
            ),
            (
                ControllerAction::Down,
                [
                    ControllerButton::West,
                    ControllerButton::RightTrigger,
                    ControllerButton::LeftTrigger2,
                    ControllerButton::RightTrigger2,
                ],
            ),
            (
                ControllerAction::Reset,
                [
                    ControllerButton::East,
                    ControllerButton::LeftTrigger,
                    ControllerButton::DPadLeft,
                    ControllerButton::DPadRight,
                ],
            ),
            (
                ControllerAction::Back,
                [
                    ControllerButton::South,
                    ControllerButton::Select,
                    ControllerButton::DPadUp,
                    ControllerButton::DPadDown,
                ],
            ),
        ] {
            for button in buttons {
                mapped.bind(action, button);
            }
        }
        for copy in [
            ControllerFace::Generic.into(),
            ControllerFace::Xbox.into(),
            ControllerFace::PlayStation.into(),
            ControllerCopy::empty(ControllerFace::Generic),
            mapped,
        ] {
            for (width, height) in [(360, 240), (900, 700)] {
                let scale = studio_scale(width);
                let columns = width.saturating_sub(20) / (6 * scale as usize);
                let lines = studio_footer_lines(InputMode::Controller, copy, columns);
                let complete =
                    input_legend::studio_controls_with_controller(InputMode::Controller, copy);
                assert_eq!(
                    lines.join(" ").split_whitespace().collect::<Vec<_>>(),
                    complete.split_whitespace().collect::<Vec<_>>(),
                    "every effective control must fit at {width}x{height}"
                );
                let panel = StudioPanel::default();
                let mut raster = Raster::new(width, height);
                panel.draw_with_controller(&mut raster, InputMode::Controller, copy, width, height);
                for (index, line) in lines.iter().enumerate() {
                    let rows_below = lines.len() - index - 1;
                    assert_composed_text_line(
                        &raster,
                        line,
                        height as i32 - (11 + 10 * rows_below as i32) * scale,
                        scale,
                        '#',
                    );
                }
            }
        }
    }

    #[test]
    fn returning_home_status_names_the_closure_trial() {
        let mut panel = StudioPanel::default();
        panel.toggle_help();
        let columns = 56;
        panel.open_creation(
            &numinous_core::StudioCreation::from_capsule("full-return").expect("full-return"),
        );
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, columns);
        assert!(
            context.contains("PERIOD 12"),
            "full-return must name its period: {context}"
        );
        assert!(
            context.contains("HALF: PLACE NOT STATE"),
            "full-return half-period is the same trap: {context}"
        );

        panel.open_creation(
            &numinous_core::StudioCreation::from_capsule("same-place").expect("same-place"),
        );
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, columns);
        assert!(context.contains("PERIOD 1"), "{context}");
        assert!(context.contains("HALF: PLACE NOT STATE"), "{context}");

        panel.open_creation(
            &numinous_core::StudioCreation::from_capsule("almost-home").expect("almost-home"),
        );
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, columns);
        assert!(context.contains("NO PERIOD"), "{context}");

        let unseen = numinous_core::StudioCreation::new_parametric(
            "cos(2*pi*t)",
            "sin(2*pi*(8/5)*t)",
            0.0,
            5.0,
            1.0,
        )
        .expect("unseen ratio");
        panel.open_creation(&unseen);
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, columns);
        assert!(context.contains("PERIOD 5"), "{context}");
        assert!(
            !context.contains("HALF: PLACE NOT STATE"),
            "8/5 does not return in position at half-period: {context}"
        );

        let mut raster = Raster::new(900, 700);
        panel.draw(&mut raster, InputMode::KeyboardMouse, 900, 700);
        let scale = studio_scale(900);
        let fitted_columns = 900_usize.saturating_sub(20) / (6 * scale as usize);
        let [_, (drawn, mark)] = panel.status_lines(InputMode::KeyboardMouse, fitted_columns);
        assert_composed_text_line(&raster, &drawn, 10 + 44 * scale, scale, mark);
    }

    #[test]
    fn returning_home_plays_named_frequencies_and_keeps_the_melody() {
        let full = numinous_core::StudioCreation::from_capsule("full-return").expect("full-return");
        let capsule = full.to_num_file();
        let tones = numinous_core::PathClosure::of(&full)
            .oscillator_tones()
            .expect("tones");
        assert_eq!(full.to_num_file(), capsule);
        let mut panel = StudioPanel::default();
        panel.open_creation(&full);
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 56);
        assert!(context.contains("PERIOD 12"), "{context}");
        assert!(context.contains("HALF: PLACE NOT STATE"), "{context}");
        let live = panel.current_sound().expect("tones");
        assert_eq!(live, tones.sound().expect("sound"));
        assert_ne!(live, full.to_melody(32));
        assert!(
            panel.entry_sound().expect("paused").notes.is_empty(),
            "a paused reopen stays silent"
        );
        assert_eq!(panel.confirm_opened().expect("confirmed"), live);
        assert_eq!(
            panel.current_creation().expect("creation").to_melody(32),
            full.to_melody(32)
        );

        panel.open_creation(
            &numinous_core::StudioCreation::from_capsule("almost-home").expect("almost-home"),
        );
        let almost = panel.current_sound().expect("almost-home tones");
        assert_ne!(almost.notes[1].freq, live.notes[1].freq);
        let graph = StudioPanel::new("sin(x)").expect("graph");
        assert_eq!(
            graph.current_sound().expect("melody"),
            graph.current_creation().expect("graph").to_melody(32)
        );
    }

    #[test]
    fn bundled_family_walks_without_wrapping() {
        let mut panel = StudioPanel::default();
        panel.toggle_help();
        panel.open_creation(
            &numinous_core::StudioCreation::from_capsule("full-return").expect("full-return"),
        );
        assert!(panel.adjacent_experiment(-1).is_none());
        let next = panel.adjacent_experiment(1).expect("almost-home");
        assert_eq!(next.id, "almost-home");
        panel.open_creation(&next.creation());
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("Almost home")
        );
        panel.open_creation(&panel.adjacent_experiment(1).expect("same-place").creation());
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("Same place, another direction")
        );
        panel.open_creation(
            &panel
                .adjacent_experiment(1)
                .expect("another-ratio")
                .creation(),
        );
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("Another ratio")
        );
        panel.open_creation(
            &panel
                .adjacent_experiment(1)
                .expect("closing-voices")
                .creation(),
        );
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("Closing voices")
        );
        panel.open_creation(
            &panel
                .adjacent_experiment(1)
                .expect("shorter-window")
                .creation(),
        );
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("A shorter window")
        );
        panel.open_creation(
            &panel
                .adjacent_experiment(1)
                .expect("wandering-voices")
                .creation(),
        );
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("Wandering voices")
        );
        assert!(panel.adjacent_experiment(1).is_none());
        panel.open_creation(&panel.adjacent_experiment(-1).expect("back").creation());
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("A shorter window")
        );
        panel.open_creation(&panel.adjacent_experiment(-1).expect("closing").creation());
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("Closing voices")
        );
        panel.open_creation(&panel.adjacent_experiment(-1).expect("home").creation());
        assert_eq!(
            panel.current_creation().expect("opened").title(),
            Some("Another ratio")
        );
    }

    #[test]
    fn a_graph_status_does_not_wear_a_path_trial() {
        let creation =
            numinous_core::StudioCreation::new("sin(a*x)", -2.0, 2.0, 1.0).expect("graph");
        let mut panel = StudioPanel::default();
        panel.toggle_help();
        panel.open_creation(&creation);
        let [_, (wide, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(wide.starts_with("SLOPE A*COS(A*X)  SCALE CONTINUOUS  REOPENED  X -2 TO 2"));
        assert!(wide.contains("ROLL"), "{wide}");
        assert!(!wide.contains("REFUSED"), "{wide}");
        assert!(
            !wide.contains("PERIOD"),
            "a graph is not a closing path: {wide}"
        );
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 56);
        assert!(context.contains("REOPENED"), "{context}");
        assert!(context.contains("SLOPE"), "{context}");
        assert!(context.contains("A*COS"), "{context}");
        assert!(!context.contains("REFUSED"), "{context}");
        assert!(
            !context.contains("PERIOD"),
            "a graph is not a closing path: {context}"
        );
    }

    #[test]
    fn sin_a_x_draws_its_slope_and_the_postcard_stays_the_source() {
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            // Rows inside the curve band: status ends near row 60, the curve
            // starts at 66, and the footer clear begins past 120.
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band("sin(a*x)"),
            live_band("sin(x)"),
            "at a=1 the second curve is the difference"
        );

        let postcard_band = |source: &str| {
            let panel = StudioPanel::new(source).expect(source);
            let rgba = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
            // Formula text ends near row 54. The curve band is rows 120 to 152.
            rgba[200 * 4 * 128..200 * 4 * 148].to_vec()
        };
        assert_eq!(
            postcard_band("sin(a*x)"),
            postcard_band("sin(x)"),
            "the postcard draws the source, and at a=1 those sources match"
        );

        let panel = StudioPanel::new("sin(a*x)").expect("panel");
        let creation = panel.current_creation().expect("creation");
        let file = creation.to_num_file();
        assert_eq!(creation.source(), "sin(a*x)");
        assert!(!file.contains("cos"));
        let live = panel.current_sound().expect("pair");
        assert_eq!(live, beside_voice(&panel));
        assert_ne!(live, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        assert_ne!(live.midi(), creation.to_midi_melody(32).midi());

        for source in ["floor(x)", "euclid(3,8)"] {
            let panel = StudioPanel::new(source).expect(source);
            let creation = panel.current_creation().expect(source);
            assert_eq!(panel.current_sound(), Some(creation.to_melody(32)));
            let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 80);
            assert!(!context.contains("SLOPE"), "{source}: {context}");
        }
    }

    #[test]
    fn the_opening_sum_draws_its_slope_and_the_postcard_stays_the_source() {
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band("sin(a*x) + x/3"),
            live_band("sin(x)+x/3"),
            "at a=1 the graphs match and the slope is the difference"
        );

        let postcard_band = |source: &str| {
            let panel = StudioPanel::new(source).expect(source);
            let rgba = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
            rgba[200 * 4 * 128..200 * 4 * 148].to_vec()
        };
        assert_eq!(
            postcard_band("sin(a*x) + x/3"),
            postcard_band("sin(x)+x/3"),
            "the postcard draws the source, and at a=1 those sources match"
        );

        let panel = StudioPanel::new("sin(a*x) + x/3").expect("panel");
        let creation = panel.current_creation().expect("creation");
        let file = creation.to_num_file();
        assert_eq!(creation.source(), "sin(a*x) + x/3");
        assert!(!file.contains("cos"));
        let live = panel.current_sound().expect("pair");
        assert_eq!(live, beside_voice(&panel));
        assert_ne!(live, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("SLOPE A*COS(A*X)+1/3"), "{context}");
        assert!(!context.contains("REFUSED"), "{context}");
        assert!(!context.contains("PARTIAL"), "{context}");
    }

    #[test]
    fn cos_a_x_draws_its_slope_and_the_postcard_stays_the_source() {
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band("cos(a*x)"),
            live_band("cos(x)"),
            "at a=1 the graphs match and the slope is the difference"
        );

        let postcard_band = |source: &str| {
            let panel = StudioPanel::new(source).expect(source);
            let rgba = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
            rgba[200 * 4 * 128..200 * 4 * 148].to_vec()
        };
        assert_eq!(
            postcard_band("cos(a*x)"),
            postcard_band("cos(x)"),
            "the postcard draws the source, and at a=1 those sources match"
        );

        let panel = StudioPanel::new("cos(a*x)").expect("panel");
        let creation = panel.current_creation().expect("creation");
        let file = creation.to_num_file();
        assert_eq!(creation.source(), "cos(a*x)");
        assert!(!file.contains("sin"), "{file}");
        let live = panel.current_sound().expect("pair");
        assert_eq!(live, beside_voice(&panel));
        assert_ne!(live, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("SLOPE -A*SIN(A*X)"), "{context}");
        assert!(!context.contains("REFUSED"), "{context}");
        assert!(!context.contains("PARTIAL"), "{context}");
    }

    #[test]
    fn a_two_term_path_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t); y(t)=sin(2*pi*t)+0.5*sin(6*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first term and the full path share a frame the plain circle does not"
        );

        let panel = StudioPanel::new(source).expect("panel");
        let creation = panel.current_creation().expect("creation");
        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        let live = panel.current_sound().expect("tones");
        assert_eq!(live, partial.sound().expect("chord"));
        assert_ne!(live, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        assert_ne!(live.midi(), creation.to_midi_melody(32).midi());
        let file = creation.to_num_file();
        assert!(file.contains("cos(2*pi*t)+0.5*cos(6*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );
    }

    #[test]
    fn a_sum_on_one_coordinate_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t); y(t)=sin(2*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first circle and the wider path share a frame the plain circle does not"
        );

        let panel = StudioPanel::new(source).expect("panel");
        let creation = panel.current_creation().expect("creation");
        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        assert_eq!(partial.x_terms.len(), 2);
        assert_eq!(partial.y_terms.len(), 1);
        let live = panel.current_sound().expect("tones");
        assert_eq!(live, partial.sound().expect("chord"));
        assert_ne!(live, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("cos(2*pi*t)+0.5*cos(6*pi*t)"));
        assert!(file.contains("sin(2*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );
    }

    #[test]
    fn a_third_term_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t); y(t)=sin(2*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first circle and the wider path share a frame the plain circle does not"
        );

        let panel = StudioPanel::new(source).expect("panel");
        let creation = panel.current_creation().expect("creation");
        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        assert_eq!(partial.x_terms.len(), 3);
        assert_eq!(partial.y_terms.len(), 1);
        let live = panel.current_sound().expect("tones");
        assert_eq!(live, partial.sound().expect("chord"));
        assert_eq!(live.notes.len(), 3);
        assert_ne!(live, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*cos(10*pi*t)"));
        assert!(file.contains("sin(2*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );
    }

    #[test]
    fn a_fourth_term_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t); y(t)=sin(2*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first circle and the wider path share a frame the plain circle does not"
        );

        let panel = StudioPanel::new(source).expect("panel");
        let creation = panel.current_creation().expect("creation");
        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        assert_eq!(partial.x_terms.len(), 4);
        assert_eq!(partial.y_terms.len(), 1);
        let live = panel.current_sound().expect("tones");
        assert_eq!(live, partial.sound().expect("chord"));
        assert_eq!(live.notes.len(), 4);
        assert_eq!(live.notes[3].freq, 770.0);
        assert_ne!(live, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*cos(14*pi*t)"));
        assert!(file.contains("sin(2*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5  7"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );
    }

    #[test]
    fn a_fifth_term_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t); y(t)=sin(2*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first circle and the wider path share a frame the plain circle does not"
        );

        let mut panel = StudioPanel::new(source).expect("panel");
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the path's frame"
        );

        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        assert_eq!(partial.x_terms.len(), 5);
        assert_eq!(partial.y_terms.len(), 1);
        let live_sound = panel.current_sound().expect("tones");
        assert_eq!(live_sound, partial.sound().expect("chord"));
        assert_eq!(live_sound.notes.len(), 5);
        assert_eq!(live_sound.notes[4].freq, 990.0);
        assert_ne!(live_sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*cos(18*pi*t)"));
        assert!(file.contains("sin(2*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5  7  9"), "{context}");
        assert!(!context.contains("  11"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );

        let thirteen = StudioPanel::new(
            "x(t)=cos(2*pi*t)+cos(6*pi*t)+cos(10*pi*t)+cos(14*pi*t)+cos(18*pi*t)+cos(22*pi*t)+cos(26*pi*t)+cos(30*pi*t)+cos(34*pi*t)+cos(38*pi*t)+cos(42*pi*t)+cos(46*pi*t)+cos(50*pi*t); y(t)=sin(2*pi*t)",
        )
        .expect("thirteen");
        let [_, (context, _)] = thirteen.status_lines(InputMode::KeyboardMouse, 200);
        assert!(!context.contains("PARTIAL"), "{context}");
        assert_eq!(
            thirteen.current_sound(),
            Some(thirteen.current_creation().expect("creation").to_melody(32))
        );
    }

    #[test]
    fn a_six_oscillator_path_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t); y(t)=sin(2*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first circle and the wider path share a frame the plain circle does not"
        );

        let mut panel = StudioPanel::new(source).expect("panel");
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the path's frame"
        );

        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        assert_eq!(partial.x_terms.len(), 6);
        assert_eq!(partial.y_terms.len(), 1);
        let live_sound = panel.current_sound().expect("tones");
        assert_eq!(live_sound, partial.sound().expect("chord"));
        assert_eq!(live_sound.notes.len(), 6);
        assert_eq!(live_sound.notes[5].freq, 1210.0);
        assert_ne!(live_sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*cos(22*pi*t)"));
        assert!(file.contains("sin(2*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5  7  9  11"), "{context}");
        assert!(!context.contains("  13"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );
    }

    #[test]
    fn a_seven_oscillator_path_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t); y(t)=sin(2*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first circle and the wider path share a frame the plain circle does not"
        );

        let mut panel = StudioPanel::new(source).expect("panel");
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the path's frame"
        );

        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        assert_eq!(partial.x_terms.len(), 7);
        assert_eq!(partial.y_terms.len(), 1);
        let live_sound = panel.current_sound().expect("tones");
        assert_eq!(live_sound, partial.sound().expect("chord"));
        assert_eq!(live_sound.notes.len(), 7);
        assert_eq!(live_sound.notes[6].freq, 1430.0);
        assert_ne!(live_sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*cos(26*pi*t)"));
        assert!(file.contains("sin(2*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5  7  9  11  13"), "{context}");
        assert!(!context.contains("  15"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );
    }

    #[test]
    fn an_eight_oscillator_path_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t); y(t)=sin(2*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first circle and the wider path share a frame the plain circle does not"
        );

        let mut panel = StudioPanel::new(source).expect("panel");
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the path's frame"
        );

        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        assert_eq!(partial.x_terms.len(), 8);
        assert_eq!(partial.y_terms.len(), 1);
        let live_sound = panel.current_sound().expect("tones");
        assert_eq!(live_sound, partial.sound().expect("chord"));
        assert_eq!(live_sound.notes.len(), 8);
        assert_eq!(live_sound.notes[7].freq, 1650.0);
        assert_ne!(live_sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*cos(30*pi*t)"));
        assert!(file.contains("sin(2*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5  7  9  11  13  15"), "{context}");
        assert!(!context.contains("  17"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );
    }

    #[test]
    fn a_nine_oscillator_path_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t); y(t)=sin(2*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first circle and the wider path share a frame the plain circle does not"
        );

        let mut panel = StudioPanel::new(source).expect("panel");
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the path's frame"
        );

        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        assert_eq!(partial.x_terms.len(), 9);
        assert_eq!(partial.y_terms.len(), 1);
        let live_sound = panel.current_sound().expect("tones");
        assert_eq!(live_sound, partial.sound().expect("chord"));
        assert_eq!(live_sound.notes.len(), 9);
        assert_eq!(live_sound.notes[8].freq, 1870.0);
        assert_ne!(live_sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*cos(34*pi*t)"));
        assert!(file.contains("sin(2*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(
            context.contains("  1  3  5  7  9  11  13  15  17"),
            "{context}"
        );
        assert!(!context.contains("  19"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );
    }

    #[test]
    fn a_ten_oscillator_path_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t); y(t)=sin(2*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first circle and the wider path share a frame the plain circle does not"
        );

        let mut panel = StudioPanel::new(source).expect("panel");
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the path's frame"
        );

        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        assert_eq!(partial.x_terms.len(), 10);
        assert_eq!(partial.y_terms.len(), 1);
        let live_sound = panel.current_sound().expect("tones");
        assert_eq!(live_sound, partial.sound().expect("chord"));
        assert_eq!(live_sound.notes.len(), 10);
        assert_eq!(live_sound.notes[9].freq, 2090.0);
        assert_ne!(live_sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*cos(38*pi*t)"));
        assert!(file.contains("sin(2*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(
            context.contains("  1  3  5  7  9  11  13  15  17  19"),
            "{context}"
        );
        assert!(!context.contains("  21"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );
    }

    #[test]
    fn an_eleven_oscillator_path_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t)+0.25*cos(42*pi*t); y(t)=sin(2*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first circle and the wider path share a frame the plain circle does not"
        );

        let mut panel = StudioPanel::new(source).expect("panel");
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the path's frame"
        );

        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        assert_eq!(partial.x_terms.len(), 11);
        assert_eq!(partial.y_terms.len(), 1);
        let live_sound = panel.current_sound().expect("tones");
        assert_eq!(live_sound, partial.sound().expect("chord"));
        assert_eq!(live_sound.notes.len(), 11);
        assert_eq!(live_sound.notes[10].freq, 2310.0);
        assert_ne!(live_sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*cos(42*pi*t)"));
        assert!(file.contains("sin(2*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(
            context.contains("  1  3  5  7  9  11  13  15  17  19  21"),
            "{context}"
        );
        assert!(!context.contains("  23"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );
    }

    #[test]
    fn a_twelve_oscillator_path_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "x(t)=cos(2*pi*t)+0.5*cos(6*pi*t)+0.25*cos(10*pi*t)+0.25*cos(14*pi*t)+0.25*cos(18*pi*t)+0.25*cos(22*pi*t)+0.25*cos(26*pi*t)+0.25*cos(30*pi*t)+0.25*cos(34*pi*t)+0.25*cos(38*pi*t)+0.25*cos(42*pi*t)+0.25*cos(46*pi*t); y(t)=sin(2*pi*t)";
        let circle = "x(t)=cos(2*pi*t); y(t)=sin(2*pi*t)";
        let live_band = |source: &str| {
            let mut panel = StudioPanel::new(source).expect(source);
            panel.toggle_help();
            let mut raster = Raster::new(200, 150);
            panel.draw(&mut raster, InputMode::KeyboardMouse, 200, 150);
            raster.to_rgba()[200 * 4 * 80..200 * 4 * 110].to_vec()
        };
        assert_ne!(
            live_band(source),
            live_band(circle),
            "the first circle and the wider path share a frame the plain circle does not"
        );

        let mut panel = StudioPanel::new(source).expect("panel");
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let program = creation.program().expect("program");
        let _ = numinous_app::studio_render::draw_parametric(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the path's frame"
        );

        let partial = numinous_core::HarmonicPartial::of(&creation).expect("partial");
        assert_eq!(partial.x_terms.len(), 12);
        assert_eq!(partial.y_terms.len(), 1);
        let live_sound = panel.current_sound().expect("tones");
        assert_eq!(live_sound, partial.sound().expect("chord"));
        assert_eq!(live_sound.notes.len(), 12);
        assert_eq!(live_sound.notes[11].freq, 2530.0);
        assert_ne!(live_sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*cos(46*pi*t)"));
        assert!(file.contains("sin(2*pi*t)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(
            context.contains("  1  3  5  7  9  11  13  15  17  19  21  23"),
            "{context}"
        );
        assert!(!context.contains("  25"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_parametric(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |t| program.point(t, creation.a()),
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's path"
        );
    }

    #[test]
    fn a_two_oscillator_graph_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "sin(2*pi*x)+0.5*sin(6*pi*x)";
        let mut panel = StudioPanel::new(source).expect(source);
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the graph's vertical axis"
        );

        let partial = numinous_core::GraphPartial::of(&creation).expect("partial");
        assert_eq!(partial.terms.len(), 2);
        let live = panel.current_sound().expect("tones");
        assert_eq!(live, partial.sound().expect("chord"));
        assert_eq!(live.notes.len(), 2);
        assert_ne!(live, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains(source));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's graph"
        );

        let thirteen = StudioPanel::new(
            "sin(2*pi*x)+sin(6*pi*x)+sin(10*pi*x)+sin(14*pi*x)+sin(18*pi*x)+sin(22*pi*x)+sin(26*pi*x)+sin(30*pi*x)+sin(34*pi*x)+sin(38*pi*x)+sin(42*pi*x)+sin(46*pi*x)+sin(50*pi*x)",
        )
        .expect("thirteen");
        let [_, (context, _)] = thirteen.status_lines(InputMode::KeyboardMouse, 200);
        assert!(!context.contains("PARTIAL"), "{context}");
        assert_eq!(
            thirteen.current_sound(),
            Some(thirteen.current_creation().expect("creation").to_melody(32))
        );
    }

    #[test]
    fn a_three_oscillator_graph_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)";
        let mut panel = StudioPanel::new(source).expect(source);
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the graph's vertical axis"
        );

        let partial = numinous_core::GraphPartial::of(&creation).expect("partial");
        assert_eq!(partial.terms.len(), 3);
        let sound = panel.current_sound().expect("tones");
        assert_eq!(sound, partial.sound().expect("chord"));
        assert_eq!(sound.notes.len(), 3);
        assert_ne!(sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*sin(10*pi*x)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_curve(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's graph"
        );
    }

    #[test]
    fn a_four_oscillator_graph_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)";
        let mut panel = StudioPanel::new(source).expect(source);
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the graph's vertical axis"
        );

        let partial = numinous_core::GraphPartial::of(&creation).expect("partial");
        assert_eq!(partial.terms.len(), 4);
        let sound = panel.current_sound().expect("tones");
        assert_eq!(sound, partial.sound().expect("chord"));
        assert_eq!(sound.notes.len(), 4);
        assert_eq!(sound.notes[3].freq, 770.0);
        assert_ne!(sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*sin(14*pi*x)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5  7"), "{context}");
        assert!(!context.contains("  9"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_curve(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's graph"
        );
    }

    #[test]
    fn a_five_oscillator_graph_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source =
            "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)";
        let mut panel = StudioPanel::new(source).expect(source);
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the graph's vertical axis"
        );

        let partial = numinous_core::GraphPartial::of(&creation).expect("partial");
        assert_eq!(partial.terms.len(), 5);
        let sound = panel.current_sound().expect("tones");
        assert_eq!(sound, partial.sound().expect("chord"));
        assert_eq!(sound.notes.len(), 5);
        assert_eq!(sound.notes[4].freq, 990.0);
        assert_ne!(sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*sin(18*pi*x)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5  7  9"), "{context}");
        assert!(!context.contains("  11"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_curve(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's graph"
        );
    }

    #[test]
    fn a_six_oscillator_graph_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)";
        let mut panel = StudioPanel::new(source).expect(source);
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the graph's vertical axis"
        );

        let partial = numinous_core::GraphPartial::of(&creation).expect("partial");
        assert_eq!(partial.terms.len(), 6);
        let sound = panel.current_sound().expect("tones");
        assert_eq!(sound, partial.sound().expect("chord"));
        assert_eq!(sound.notes.len(), 6);
        assert_eq!(sound.notes[5].freq, 1210.0);
        assert_ne!(sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*sin(22*pi*x)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5  7  9  11"), "{context}");
        assert!(!context.contains("  13"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_curve(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's graph"
        );
    }

    #[test]
    fn a_seven_oscillator_graph_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)";
        let mut panel = StudioPanel::new(source).expect(source);
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the graph's vertical axis"
        );

        let partial = numinous_core::GraphPartial::of(&creation).expect("partial");
        assert_eq!(partial.terms.len(), 7);
        let sound = panel.current_sound().expect("tones");
        assert_eq!(sound, partial.sound().expect("chord"));
        assert_eq!(sound.notes.len(), 7);
        assert_eq!(sound.notes[6].freq, 1430.0);
        assert_ne!(sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains(source));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5  7  9  11  13"), "{context}");
        assert!(!context.contains("  15"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_curve(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's graph"
        );
    }

    #[test]
    fn an_eight_oscillator_graph_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)";
        let mut panel = StudioPanel::new(source).expect(source);
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the graph's vertical axis"
        );

        let partial = numinous_core::GraphPartial::of(&creation).expect("partial");
        assert_eq!(partial.terms.len(), 8);
        let sound = panel.current_sound().expect("tones");
        assert_eq!(sound, partial.sound().expect("chord"));
        assert_eq!(sound.notes.len(), 8);
        assert_eq!(sound.notes[7].freq, 1650.0);
        assert_ne!(sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*sin(30*pi*x)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(context.contains("  1  3  5  7  9  11  13  15"), "{context}");
        assert!(!context.contains("  17"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_curve(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's graph"
        );
    }

    #[test]
    fn a_nine_oscillator_graph_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)";
        let mut panel = StudioPanel::new(source).expect(source);
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the graph's vertical axis"
        );

        let partial = numinous_core::GraphPartial::of(&creation).expect("partial");
        assert_eq!(partial.terms.len(), 9);
        let sound = panel.current_sound().expect("tones");
        assert_eq!(sound, partial.sound().expect("chord"));
        assert_eq!(sound.notes.len(), 9);
        assert_eq!(sound.notes[8].freq, 1870.0);
        assert_ne!(sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*sin(34*pi*x)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(
            context.contains("  1  3  5  7  9  11  13  15  17"),
            "{context}"
        );
        assert!(!context.contains("  19"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_curve(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's graph"
        );
    }

    #[test]
    fn a_ten_oscillator_graph_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)+0.25*sin(38*pi*x)";
        let mut panel = StudioPanel::new(source).expect(source);
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the graph's vertical axis"
        );

        let partial = numinous_core::GraphPartial::of(&creation).expect("partial");
        assert_eq!(partial.terms.len(), 10);
        let sound = panel.current_sound().expect("tones");
        assert_eq!(sound, partial.sound().expect("chord"));
        assert_eq!(sound.notes.len(), 10);
        assert_eq!(sound.notes[9].freq, 2090.0);
        assert_ne!(sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*sin(38*pi*x)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(
            context.contains("  1  3  5  7  9  11  13  15  17  19"),
            "{context}"
        );
        assert!(!context.contains("  21"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_curve(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's graph"
        );
    }

    #[test]
    fn an_eleven_oscillator_graph_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)+0.25*sin(38*pi*x)+0.25*sin(42*pi*x)";
        let mut panel = StudioPanel::new(source).expect(source);
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the graph's vertical axis"
        );

        let partial = numinous_core::GraphPartial::of(&creation).expect("partial");
        assert_eq!(partial.terms.len(), 11);
        let sound = panel.current_sound().expect("tones");
        assert_eq!(sound, partial.sound().expect("chord"));
        assert_eq!(sound.notes.len(), 11);
        assert_eq!(sound.notes[10].freq, 2310.0);
        assert_ne!(sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*sin(42*pi*x)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(
            context.contains("  1  3  5  7  9  11  13  15  17  19  21"),
            "{context}"
        );
        assert!(!context.contains("  23"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_curve(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's graph"
        );
    }

    #[test]
    fn a_twelve_oscillator_graph_draws_its_first_term_and_the_postcard_stays_the_source() {
        let source = "sin(2*pi*x)+0.5*sin(6*pi*x)+0.25*sin(10*pi*x)+0.25*sin(14*pi*x)+0.25*sin(18*pi*x)+0.25*sin(22*pi*x)+0.25*sin(26*pi*x)+0.25*sin(30*pi*x)+0.25*sin(34*pi*x)+0.25*sin(38*pi*x)+0.25*sin(42*pi*x)+0.25*sin(46*pi*x)";
        let mut panel = StudioPanel::new(source).expect(source);
        panel.toggle_help();
        let mut live = Raster::new(200, 150);
        panel.draw(&mut live, InputMode::KeyboardMouse, 200, 150);
        let creation = panel.current_creation().expect("creation");
        let scale = studio_scale(200);
        let columns = 200usize.saturating_sub(20) / (6 * scale as usize);
        let footer = studio_footer_lines(
            InputMode::KeyboardMouse,
            ControllerFace::Generic.into(),
            columns,
        );
        let footer_height = (16 + 10 * footer.len().saturating_sub(1) as i32) * scale;
        let mut source_only = Raster::new(200, 150);
        let expr = creation
            .program()
            .expect("program")
            .voice_expression()
            .clone();
        let _ = numinous_app::studio_render::draw_curve(
            &mut source_only,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 150,
                top: f64::from(10 + 56 * scale),
                bottom_margin: f64::from(footer_height + 8 * scale),
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        assert_ne!(
            live.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            source_only.to_rgba()[200 * 4 * 80..200 * 4 * 110],
            "the first term shares the graph's vertical axis"
        );

        let partial = numinous_core::GraphPartial::of(&creation).expect("partial");
        assert_eq!(partial.terms.len(), 12);
        let sound = panel.current_sound().expect("tones");
        assert_eq!(sound, partial.sound().expect("chord"));
        assert_eq!(sound.notes.len(), 12);
        assert_eq!(sound.notes[11].freq, 2530.0);
        assert_ne!(sound, creation.to_melody(32));
        assert_eq!(creation.to_midi_melody(32), creation.to_melody(32));
        let file = creation.to_num_file();
        assert!(file.contains("0.25*sin(46*pi*x)"));
        assert!(!file.contains("PARTIAL"));
        let [_, (context, _)] = panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(context.contains("PARTIAL"), "{context}");
        assert!(
            context.contains("  1  3  5  7  9  11  13  15  17  19  21  23"),
            "{context}"
        );
        assert!(!context.contains("  25"), "{context}");
        assert!(!context.contains("SLOPE"), "{context}");
        assert!(!context.contains("PERIOD"), "{context}");

        let postcard = panel.postcard_rgba(200, numinous_core::Era::Modern, None, None);
        let mut raster = Raster::new(200, 200);
        let _ = numinous_app::studio_render::draw_curve(
            &mut raster,
            numinous_app::studio_render::CurveLayout {
                width: 200,
                height: 200,
                top: 120.0,
                bottom_margin: 48.0,
            },
            creation.xmin(),
            creation.xmax(),
            |x| {
                let value = numinous_core::eval_named(&expr, x, creation.a(), &[]);
                value.is_finite().then_some(value)
            },
        );
        let mut rgba = raster.to_rgba();
        numinous_core::Era::Modern.apply(&mut rgba, 200, 200);
        assert_eq!(
            postcard[200 * 4 * 128..200 * 4 * 148],
            rgba[200 * 4 * 128..200 * 4 * 148],
            "the postcard draws the player's graph"
        );
    }

    #[test]
    fn studio_panel_reports_and_breaks_certified_gaps_without_false_positives_on_tanh() {
        let mut pole_panel = StudioPanel::default();
        let pole_creation =
            numinous_core::StudioCreation::new("1/(x-a)", -1.0, 1.0, 0.0).expect("pole");
        pole_panel.open_creation(&pole_creation);
        let [_, (pole_status, _)] = pole_panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(
            pole_status.contains("1 POLE"),
            "pole status must name certified pole: {pole_status}"
        );

        let mut hole_panel = StudioPanel::default();
        let hole_creation =
            numinous_core::StudioCreation::new("(x-a)/(x-a)", -1.0, 1.0, 0.0).expect("hole");
        hole_panel.open_creation(&hole_creation);
        let [_, (hole_status, _)] = hole_panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(
            hole_status.contains("1 HOLE"),
            "hole status must distinguish excluded point from pole: {hole_status}"
        );
        assert!(!hole_status.contains("POLE"), "{hole_status}");

        let mut unresolved_panel = StudioPanel::default();
        let unresolved_creation =
            numinous_core::StudioCreation::new("1/(x^2-0.1)", -1.0, 1.0, 0.0).expect("quadratic");
        unresolved_panel.open_creation(&unresolved_creation);
        let [_, (unresolved_status, _)] =
            unresolved_panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(
            unresolved_status.contains("UNRESOLVED GAP"),
            "non-affine denominator near zero must report unresolved: {unresolved_status}"
        );

        let mut steep_panel = StudioPanel::default();
        let steep_creation =
            numinous_core::StudioCreation::new("tanh(100*(x-a))", -1.0, 1.0, 0.0).expect("tanh");
        steep_panel.open_creation(&steep_creation);
        let [_, (steep_status, _)] = steep_panel.status_lines(InputMode::KeyboardMouse, 200);
        assert!(
            !steep_status.contains("POLE")
                && !steep_status.contains("HOLE")
                && !steep_status.contains("UNRESOLVED"),
            "steep continuous tanh must report zero gaps: {steep_status}"
        );

        // Live panel raster for 1/(x-a) must break across the between-sample pole at x=0
        // (even width 200 puts x=0 halfway between columns 99 and 100).
        let blank_rgba = Raster::new(200, 200).to_rgba();
        let mut pole_raster = Raster::new(200, 200);
        pole_panel.draw(&mut pole_raster, InputMode::KeyboardMouse, 200, 200);
        let pole_rgba = pole_raster.to_rgba();
        let mut steep_raster = Raster::new(200, 200);
        steep_panel.draw(&mut steep_raster, InputMode::KeyboardMouse, 200, 200);
        let steep_rgba = steep_raster.to_rgba();
        let lit = |rgba: &[u8], x: usize, y: usize| -> bool {
            let offset = (y * 200 + x) * 4;
            rgba[offset..offset + 3] != blank_rgba[offset..offset + 3]
        };
        let pole_mid_lit: usize = (105..135)
            .filter(|&row| lit(&pole_rgba, 99, row) || lit(&pole_rgba, 100, row))
            .count();
        let steep_mid_lit: usize = (105..135)
            .filter(|&row| lit(&steep_rgba, 99, row) || lit(&steep_rgba, 100, row))
            .count();
        assert_eq!(
            pole_mid_lit, 0,
            "live pole raster must not bridge columns 99..100"
        );
        assert!(
            steep_mid_lit >= 20,
            "live tanh raster must stay vertically connected, lit={steep_mid_lit}"
        );
    }
}

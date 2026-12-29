//! Numinous headless core.
//!
//! This is the windowless engine that all three faces (App, CLI, MCP) build on
//! (see `docs/INTERFACES.md`). It owns the [`Room`] contract, the room
//! [`registry`], and a deterministic ASCII [`Canvas`].
//!
//! In this first increment the core is intentionally std-only and renders rooms
//! as deterministic ASCII, which the CLI shows in the terminal and which agents
//! can read as text. GPU rendering (`wgpu`), real-time audio (`cpal`), and the
//! Studio runtime are layered on top of this contract in later increments; see
//! `docs/ARCHITECTURE.md` and `docs/ROADMAP.md`.

// The core is the library that everything depends on; hold it to the strictest
// documentation bar (see docs/ENGINEERING.md).
#![deny(missing_docs)]

/// The tracked roadmap, for the tests that require a measured limitation to be
/// named where somebody reads it.
///
/// Anchored on the crate root rather than on the position of the file that
/// includes it, so moving a source file cannot quietly break the path. Held in
/// one place rather than in each test for the same reason a shrink-only list is
/// held in one place: two copies of a path are two things that can drift, and a
/// test that fails to find the roadmap would be reporting on nothing.
#[cfg(test)]
pub(crate) const ROADMAP: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/ROADMAP.md"
));

/// The part of the roadmap that lists what the am-track cannot decide for
/// itself, as the locks that read it need it.
///
/// Panics if the section is gone, which is the point: a lock whose section has
/// been renamed away must fail loudly rather than silently check an empty
/// string.
#[cfg(test)]
pub(crate) fn roadmap_decisions() -> &'static str {
    ROADMAP
        .split_once("### Decisions the am-track is waiting on")
        .map(|(_, rest)| rest)
        .and_then(|rest| rest.split_once("\n### "))
        .map(|(section, _)| section)
        .expect("the roadmap has a decisions section for the am-track")
}

/// The current documents and the numbers they state, for the locks that hold
/// prose counts and versions to live data. The faces include the same file by
/// path for the counts only they own.
#[cfg(test)]
pub(crate) mod prose_census;

pub mod aliens;
pub mod ansi;
pub mod articulation;
pub mod cairn;
pub mod canvas;
pub mod challenge;
pub mod chiptune;
pub mod citations;
pub mod codebreaker;
pub mod complex;
pub mod concepts;
pub mod conjecture;
pub mod dichromacy;
pub mod enclosure;
pub mod encounter;
pub mod era;
pub mod field;
pub mod fifteen;
pub mod fmath;
pub mod font;
pub mod fractal;
pub mod gauntlet;
pub mod gesture_score;
pub mod graph_slope;
pub mod hackenbush;
pub mod hackenbush_oracle;
pub mod huffman;
pub mod humor;
pub mod insights;
pub use huffman::{
    AttributionVerdict, DEFAULT_TACTILE_HEIGHT_MM, DEFAULT_TACTILE_WIDTH_MM, HuffmanCommand,
    HuffmanDialDiff, HuffmanStudyReport, MIN_TACTILE_LINK_LENGTH_MM, MIN_TACTILE_MARGIN_MM,
    MIN_TACTILE_NODE_SPACING_MM, StudyValidationError, TACTILE_MACHINE_PROVENANCE, TactileDiagram,
    TactileLayoutError, TactileLink, TactileNode, audit_branch_explanation, compare_records,
    next_merge_pair_matches_record, parse_lightest_pair_from_explorer_text, render_tactile_diagram,
    validate_study_report,
};
pub use insights::{INSIGHTS, insight};
pub mod interval;
pub use interval::{Direction, Interval, WholeRatio};
pub mod chrome;
pub mod interval_math;
pub mod journal;
pub mod journal_okf;
pub mod journey;
pub mod life_sound;
pub mod listen;
pub mod logistic;
pub mod matrix_lab;
pub mod midi;
pub mod motifs;
pub mod motion;
pub mod munch_arcade;
pub mod munchers;
pub mod musicxml;
pub mod nim;
mod numerics;
pub mod oracles;
pub mod palette;
pub mod party;
pub mod path_closure;
pub mod persistence;
pub mod photosensitivity;
pub mod pleccative;
pub mod predict;
pub mod preferences;
pub mod project;
mod projection;
pub mod quiz;
pub mod radio;
pub mod raster;
pub mod readout;
pub mod registry;
pub mod resonance;
pub mod rng;
pub mod room;
pub mod room_collection;
pub mod room_walk;
pub mod rooms;
pub mod route;
pub mod route_creation;
pub mod route_workbench;
pub mod scorecard;
pub mod scores;
pub mod secret;
pub mod session;
pub mod seti;
mod sha256;
pub mod share;
pub mod shared_bit;
pub mod show;
pub mod sim;
pub mod sims;
pub mod slider;
pub mod sound;
pub mod spectrum;
pub mod spring;
pub mod structural_audio;
pub mod studio;
pub mod studio_gaps;
pub mod studio_patch;
pub mod studio_request;
pub mod study;
pub mod surface;
pub mod temporal;
pub mod trophies;

pub use aliens::{AlienMessage, alien_message, to_base};
pub use ansi::{to_ansi, to_mono, to_terminal};
pub use articulation::Articulation;
pub use cairn::{
    Bequest, CairnRead, CairnStone, count as cairn_count, deposit, draw_stone, encode,
    founding_bequests, picture, read_at, submission_line,
};
pub use canvas::{Canvas, RenderDelta, RenderInvariant};
pub use challenge::{
    Challenge, ChallengeGrade, ParameterGoal, ParameterGrade, grade_challenge, grade_parameter,
    pose_challenge, pose_parameter_goal,
};
pub use chiptune::{
    Arrangement, ChipNote, Pattern, StereoSignalMetrics, Voice, compose, game_buzz, game_tick,
    munch_crunch, pitch, quantize_pcm16, stereo_signal_metrics,
};
pub use citations::{for_room as room_citation, for_room_unlocked as room_citation_unlocked};
pub use codebreaker::{
    Feedback, MAX_CODE_DIGITS, MIN_CODE_DIGITS, grade, hint, secret_code, supports_code_length,
};
pub use concepts::{concept, explain_text};
pub use conjecture::{
    CONJECTURE_EPISTEMIC_SCOPE, CONJECTURE_SCHEMA, CONJECTURE_VERSION, LittlewoodEvaluation,
    LonelyRunnerEvaluation, MAX_LITTLEWOOD_LEN, MAX_LONELY_RUNNERS, MAX_LONELY_SPEED,
    MIN_LITTLEWOOD_LEN, MIN_LONELY_RUNNERS, evaluate_littlewood, evaluate_lonely_runner,
};
pub use encounter::{
    CanonicalGesture, ENCOUNTER_RECEIPT_SCHEMA, ENCOUNTER_RECEIPT_SCHEMA_VERSION,
    ENCOUNTER_TOOL_LISTEN_ROOM, ENCOUNTER_TOOL_PLAY_ROOM, ENCOUNTER_TOOL_SING_EXPRESSION,
    EncounterDeltaCounts, EncounterDwellCounts, EncounterReceipt, EncounterTool, ListenRoomAction,
    ListenRoomResult, PLAY_ROOM_DEFAULT_HEIGHT, PLAY_ROOM_DEFAULT_T, PLAY_ROOM_DEFAULT_VARIATION,
    PLAY_ROOM_DEFAULT_WIDTH, PlayRoomAction, PlayRoomResult, SingExpressionAction,
    SingExpressionResult,
};
pub use era::Era;
pub use field::{
    DEFAULT_FIELD_SIZE, FieldError, FieldPlate, FieldReading, MAX_FIELD_HEIGHT, MAX_FIELD_WIDTH,
    draw as draw_field, draw_named as draw_field_named, height_measure as field_height_measure,
    is_real_valued as field_is_real_valued, mark_level as field_mark_level,
    phase_measure as field_phase_measure,
};
pub use font::{draw_text, text_width, wrap_text};
pub use gauntlet::{
    GAUNTLET_BOMB_DIGITS, GAUNTLET_CHOICE_POINTS, GAUNTLET_MAX_WIRES, GAUNTLET_STAGES,
    GauntletAnswers, GauntletBombGrade, GauntletGrade, GauntletMunchGrade, GauntletPuzzle,
    GauntletStageGrade, GauntletWireGrade, gauntlet_choice_grade, gauntlet_next_combo,
    gauntlet_score_key, gauntlet_total, gauntlet_wire_grade,
};
pub use gesture_score::{
    GESTURE_SCORE_SCHEMA, GESTURE_SCORE_VERSION, GestureScore, MAX_SCORE_EVENTS, MAX_SCORE_FRAMES,
    MAX_SCORE_META_CHARS, SCORE_FPS, SalientChange, ScoreEvent, ScoreFrameRender, TimelineCursor,
    TimelinePacing,
};
pub use graph_slope::{GraphDerivative, GraphSlope, central_slope};
pub use humor::{Joke, explain_joke, jokes};
pub use interval_math::{
    INTERVAL_SCOPE_NOTE, INTERVAL_WITNESS_SCHEMA, INTERVAL_WITNESS_VERSION, Interval64,
    IntervalWitness, default_interval_witnesses, henon_divergence_witness,
    logistic_divergence_witness,
};
pub use journal::{
    JOURNAL_SCHEMA_VERSION, JOURNAL_SOURCE_LEGACY_IMPORT, JOURNAL_SOURCE_NUMINOUS_RESULT,
    JOURNAL_SOURCE_PLAYER_PROVIDED, JOURNAL_SOURCE_SELF_AUTHORED, JOURNAL_SUBJECT_RECEIPT_PREFIX,
    Journal, JournalEntry, JournalError, JournalRecord, MAX_JOURNAL_AFFECT_CHARS,
    MAX_JOURNAL_ENTRIES, MAX_JOURNAL_KIND_CHARS, MAX_JOURNAL_SUBJECT_CHARS, MAX_JOURNAL_TEXT_CHARS,
};
pub use journal_okf::{
    MAX_OKF_EXPORT_ENTRIES, OKF_BUNDLE_SCHEMA, OKF_VERSION, OkfBundlePage, OkfFile,
    export_journal_okf,
};
pub use journey::{
    Boon, CUT_LEVELS, ENGINEERED_AHA_ROOM_IDS, Journey, MAX_LEVEL, Rank, UNLOCKS, boon_options,
    constellation, is_engineered_aha_room, level_lore, sky, star_glyph,
};
pub use listen::{LISTEN_LABEL_FADE_SECONDS, ListenDisplayState, ListenPreset};
pub use logistic::{
    BIFURCATION_REFERENCE_STOPS, BIFURCATION_ZOOM_SPANS, BifurcationCommand,
    DEFAULT_LOGISTIC_BURN_IN, DEFAULT_LOGISTIC_MAX_PERIOD, DEFAULT_LOGISTIC_TOL,
    LOGISTIC_STABILITY_MARGIN, LogisticVerdict, MAX_LOGISTIC_BURN_IN, MAX_LOGISTIC_PERIOD,
    classify_logistic_orbit, logistic_derivative, logistic_initial_x0, logistic_step,
    settled_orbit_steps,
};
pub use matrix_lab::{
    Eigenvalue, MATRIX_LAB_SCHEMA, MATRIX_LAB_VERSION, MAX_MATRIX_ENTRY, MatrixAnalysis,
    MatrixPredictionGrade, MatrixSpec, OrientationKind, StabilityKind, Svd2x2,
    analyze as analyze_matrix, grade_prediction as grade_matrix_prediction, matrix_sound,
    render_matrix_ascii,
};
pub use midi::{
    MIDI_PITCH_BEND_RANGE_SEMITONES, MIDI_TEMPO_MICROSECONDS, MIDI_TICKS_PER_QUARTER, midi_file,
};
pub use motifs::{MAX_ROOM_BED_EVENTS, Motif, ROOM_BED_SOURCE_RATE};
pub use motion::{
    APP_FRAMES_PER_SECOND, MAX_TIME_SCALE, MIN_TIME_SCALE, Motion, REDUCED_MOTION_VAR,
    ROOM_CYCLES_PER_SECOND, setting_is_on,
};
pub use munchers::{
    Board, FULL_DECK_ROUND, Munched, board_text, build_board, clean_win as munch_clean_win,
    grade as grade_munch, parse_one_based_bite_tokens as parse_munch_bite_tokens,
    score_key as munch_score_key, validate_one_based_bites as validate_munch_bites,
};
pub use musicxml::{
    MUSICXML_BEATS_PER_MEASURE, MUSICXML_DIVISIONS, MUSICXML_TEMPO_BPM, musicxml_score,
};
pub use nim::{
    apply as nim_apply, finished as nim_finished, new_game as nim_new, order_move as nim_order,
    the_secret as nim_secret,
};
pub use oracles::{OracleResult, format_oracle_receipt, run_all_oracles};
pub use path_closure::{
    AperiodicClosure, ClosureCheckpoint, GraphPartial, HarmonicPartial,
    OSCILLATOR_TONE_REFERENCE_HZ, OscillatorTone, OscillatorTones, PathClosure, PeriodicClosure,
    VoiceClosure, VoiceFact,
};
pub use persistence::{
    LocalCacheInventory, LocalCairnInventory, LocalFileInventory, LocalJourneyInventory,
    LocalScoresInventory, LocalStateEraseError, LocalStateEraseSelection, LocalStateInventory,
    LocalStateLock, LocalStatePaths, ProjectDocumentExport, append_crash_log_file,
    correct_journal_file, correct_project_file, erase_journal_file, erase_local_state,
    erase_project_file, export_project_document_file, import_project_file, inspect_journal_file,
    inspect_local_state, keep_project_file, load_journal_file, load_journey_file,
    load_scoreboard_file, lock_local_state, open_regular_file_nofollow,
    persist_app_preferences_file, persist_journey_delta, read_app_preferences_file,
    read_app_preferences_snapshot, read_journey_file, read_project_document_file,
    record_journal_file, record_score_file, remove_persisted_file, resolve_local_state_paths,
    try_load_journal_file, try_load_project_file,
};
pub use photosensitivity::{
    DARK_CEILING, GENERAL_FLASH_DELTA, MAX_FLASHES_PER_SECOND, count_flashes, flashes_per_second,
    frame_luminance, peak_flashes_per_second, relative_luminance, within_budget,
};
pub use pleccative::{
    ASSOCIAHEDRON_EDGE_COUNT, ASSOCIAHEDRON_NODE_COUNT, AssociahedronChallenge, AssociahedronGraph,
    AssociahedronNode, Eisenstein, GroupingComparison, MAX_PLECCATIVE_CAPSULE_BYTES,
    PLECCATIVE_CAPSULE_HEADER, PleccativeAct, PleccativeError, PleccativeSession,
    RIDICULOUS_THIRD_OPTION_PROMPT, Ray, ThirdOptionGuess, ThreeRayValue, WordKind, add_three_ray,
    mul_three_ray, pleccative_sound, render_pleccative,
};
pub use predict::{
    Band, Prediction, PredictionCurveError, PredictionCurveGrade, PredictionCurveSample,
    PredictionGrade, grade_prediction, grade_prediction_curve, pose_prediction,
    prediction_rate_window,
};
pub use preferences::{
    AppPreferences, AppPreferencesSnapshot, PREFERENCES_SCHEMA_VERSION, PreferencesError,
    PreferencesSource, StudyTextSize, WindowModePreference,
};
pub use project::{
    CreationFact, CreationKind, CreationStatus, EvidenceFact, EvidenceStatus, IncompatibleNext,
    MAX_PROJECT_EVIDENCE, MAX_PROJECT_FILE_BYTES, MAX_PROJECT_REVISIONS, MAX_PROJECT_ROOMS,
    NextPreview, PROJECT_CHAIN_HEADER, PROJECT_CHAIN_HEADER_V2, PROJECT_DOCUMENT_HEADER,
    PROJECT_DOCUMENT_HEADER_V2, PROJECT_RESUME_PREVIEW_SCHEMA, PROJECT_RESUME_PREVIEW_VERSION,
    ProjectArgument, ProjectArgumentValue, ProjectCall, ProjectChain, ProjectDocument,
    ProjectDraft, ProjectError, ProjectEvidence, ProjectNext, ProjectRevision, ProjectStore,
    ReceiptCheck, ResumePreview, RoomFact, RoomStatus,
};
pub use projection::PlanarProjection;
pub use quiz::{
    ICONIC, QuizChoice, QuizRound, build_round, build_round_pool, build_round_sized,
    parse_choice_letter as parse_quiz_choice, valid_choice_letters as quiz_choice_letters,
};
pub use radio::{STATIONS, Station, brief_for, length_for, station};
pub use raster::{MarkRole, Raster};
pub use readout::{DisplayNumber, NumericReadout, ReadoutId};
pub use registry::{
    KNOWN_OVER_FLASH_AREA, KNOWN_OVER_FLASH_BUDGET, KNOWN_OVER_INTERACTION_FLASHES, MAX_ECHOED_ID,
    MAX_ROOM_SUGGESTIONS, REGIONAL_FLASH_SPEEDS, THRESHOLD_ROOM_ID, all_rooms, all_rooms_with,
    allowed_phase_nudge, allowed_phase_step, display_safe, echoable_id, flash_budget_scale,
    flash_limit_line, hidden_room_by_id, must_escape_for_display, nearest_names, nearest_room_ids,
    presented_time_scale, room_by_id, room_by_id_with, visualizer_phase_step, wings,
};
pub use registry::{Wing, counted};
pub use resonance::{Resonance, resonances};
pub use rng::SplitMix64;
pub use room::{
    DEFAULT_ROOM_ACTION, DEFAULT_TOUCH_ROOM_ACTION, Gesture, MAX_ROOM_INPUTS, MAX_ROOM_POKES, Room,
    RoomInput, RoomMeta, RoomMetadata, held_pokes_from_inputs, inputs_from_pokes, latest_gesture,
    pokes_from_inputs, renderable_poke_count, room_action, room_touch_action,
};
pub use room_collection::{FRONT_HALL, RoomCollection, RoomSignposts};
pub use room_walk::{RoomWalk, RoomWalkStep, STRANGE_LOOP_WALK};
pub use rooms::{ROOM_CATALOG, canonical_room_id, catalog_index, room_meta_by_id};
pub use route_creation::{
    MAX_ROUTE_CAPSULE_BYTES, ROUTE_CAPSULE_HEADER, RouteCreation, RouteCreationError,
};
pub use route_workbench::{RouteDiscoveryClues, RouteViewMode};
pub use scorecard::{
    CatalogScorecard, RoomScorecardEntry, SCORECARD_HEIGHT, SCORECARD_WIDTH,
    SHORT_DOORWAY_THRESHOLD, build_catalog_scorecard, catalog_scorecard_json,
};
pub use scores::Scoreboard;
pub use secret::{akousma, behind_the_veil, deep_akousma};
pub use session::{
    DeferredWorkspace, MAX_WORKSPACE_REASON_CHARS, MAX_WORKSPACE_RECENT, MAX_WORKSPACE_RETRIEVED,
    MAX_WORKSPACE_TEXT_CHARS, MAX_WORKSPACE_TITLE_CHARS, SESSION_WORKSPACE_SCHEMA,
    SESSION_WORKSPACE_SCHEMA_VERSION, SESSION_WORKSPACE_SNAPSHOT_SCHEMA,
    SESSION_WORKSPACE_SNAPSHOT_VERSION, SessionWorkspace, WorkspaceClear, WorkspaceDeferredDraft,
    WorkspaceError, WorkspaceField, WorkspaceObservation, WorkspaceObservationDraft,
    WorkspacePlace, WorkspacePlaceDraft, WorkspaceRetrieval, WorkspaceRetrievalDraft,
    WorkspaceSnapshot, WorkspaceSnapshotDraft, WorkspaceUnfinished, WorkspaceUnfinishedDraft,
    WorkspaceUpdate,
};
pub use seti::{SetiChannel, SetiScan, build_scan};
pub use share::{
    ShareBundleMeta, ShareKind, ShareMeta, StudioShareMeta, create_share_bundle_dir, sidecar_path,
    write_share_bundle_readme, write_share_sidecar, write_studio_share_readme,
};
pub use shared_bit::{
    DEFAULT_TOLERANCE as SHARED_BIT_TOLERANCE, MODEL_SCOPE_NOTE as SHARED_BIT_SCOPE_NOTE,
    Point2 as SharedBitPoint, UNIT_A as SHARED_BIT_UNIT_A, UNIT_B as SHARED_BIT_UNIT_B,
    cost_ratio as shared_bit_cost_ratio, equilateral_apex as shared_bit_equilateral_apex,
    extra_cost as shared_bit_extra_cost, interval_voice as shared_bit_interval_voice,
    is_distinct_zero_extra_point as shared_bit_is_distinct_zero_extra_point,
    is_duplicate_point as shared_bit_is_duplicate_point,
    same_cost_as_baseline as shared_bit_same_cost_as_baseline,
    three_point_half_perimeter as shared_bit_half_perimeter,
    two_point_cost as shared_bit_two_point_cost,
};
pub use show::{
    DirectedShowCue, DirectedShowLook, DirectorCue, DirectorProfile, Ease, ExactRatio, LockStep,
    MINDS_SHOW, OCTAVE_LOCK, OVERTURE, OVERTURE_SHOW, Overture, OvertureBeat, OvertureDissolve,
    OvertureKey, OvertureMoment, PhaseWindow, SHOW_SCORES, ShowDirector, ShowHandoff, ShowLookRole,
    ShowMotion, ShowScore, VIBE_MAX_TIME_SCALE, VIBE_TITLE_FADE_SECONDS, VibeDirector,
    VibeSeamAction, VibeSeamClock, VibeTrackProfile, director_profile, vibe_room_eligible,
    vibe_time_scale, vibe_track_profile,
};
pub use sim::{Lever, Sim, SimMeta, default_params, lever_value};
pub use sims::{all_sims, sim_by_id};
pub use slider::{
    DEFAULT_SLIDER_MAX, DEFAULT_SLIDER_MIN, DEFAULT_SLIDER_VALUE, MAX_NAMED_SLIDERS,
    MAX_SLIDER_NAME_CHARS, StudioSlider, bind_sliders, collect_slider_names, is_slider_name,
    retain_sliders, sliders_from_specs,
};
pub use sound::{Note, ParametricSound, SoundSpec, wav_bytes};
pub use spectrum::{
    BAND_COUNT, BAND_NAMES, ONSET_HIT, SpectrumBarLayout, SpectrumLevers, arrangement_spectrum,
    band_energies, bass_mid_treble, draw_spectrum_bars, levers_from_bands, low_band_onset,
    max_visualizer_phase_nudge, max_visualizer_time_scale, normalize_bands, spectral_fingerprint,
    spectrum_hand_point, spectrum_phase_nudge, spectrum_should_poke, spectrum_time_scale,
};
pub use spring::Spring;
pub use structural_audio::{
    AcousticFingerprint, J1_PRIME_ZEROS, hot_spots_eigenmode_sound, littlewood_ultraflat_sound,
    spectral_metrics,
};
pub use studio::{
    Expr, MAX_CREDIT_CHARS, MAX_EUCLID_STEPS, MAX_MELODY_NOTES, MAX_META_TEXT_CHARS,
    MAX_PROGRAM_EXPRS, MAX_SHARE_INPUT_BYTES, MAX_STUDIO_EDITOR_CHARS, MAX_STUDIO_SOURCE_CHARS,
    NumFileError, PARAMETRIC_SONG_UNCHANGED_NOTE, PATTERN_HIT, PATTERN_REST, PIANO_ROLL_COLUMNS,
    PROGRAM_MARKS, STUDIO_EXPERIMENTS, STUDIO_RECIPES, StudioCreation, StudioExperiment,
    StudioKind, StudioPlot, StudioProgram, StudioScale, adjacent_construction_creation,
    adjacent_studio_experiment, eval, eval_field, eval_field_named, eval_named,
    first_studio_construction, graph_and_slope_melody, is_returning_home_transfer,
    normalized_graph_y, parse, parse_field, pattern_grid_text, pattern_row, piano_roll_text,
    plot_text, returning_home_transfer, studio_auto_recipe, studio_construction_family,
    studio_experiment, studio_experiment_matching, studio_experiment_meta, studio_experiments_in,
    studio_recipe, studio_recipe_count, to_melody, to_melody_with_scale,
    to_melody_with_scale_named, uses_field_vocabulary,
};
pub use studio_gaps::{
    GapAnalysis, IntervalDiscontinuity, MAX_GAP_AFFINE_NODES, MAX_GAP_AST_NODES, MAX_GAP_QUOTIENTS,
    analyze_creation_gaps, analyze_graph_gaps, merge_overlay_gaps,
};
pub use studio_patch::{
    MAX_PATCH_FRAMES, STUDIO_PATCH_SCHEMA, STUDIO_PATCH_VERSION, StudioPatch, StudioPatchResult,
    evaluate_patch,
};
pub use studio_request::{
    DEFAULT_FIELD_MAX, DEFAULT_FIELD_MIN, DEFAULT_MELODY_NOTES, DEFAULT_PLOT_HEIGHT,
    DEFAULT_PLOT_WIDTH, DEFAULT_STUDIO_PARAMETER, DEFAULT_STUDIO_XMAX, DEFAULT_STUDIO_XMIN,
    FieldRequest, PlotDiscovery, PlotRequest, PlotResult, PlotSource, SingRequest,
    StudioRequestError,
};
pub use study::{
    AUTHORED_MATHEMATICS_ROOMS, MAX_STUDY_BLOCK_ID_BYTES, MAX_STUDY_LOCALE_BYTES, RoomStudy,
    StudyBlock, StudyDepth, StudyDepthError, StudyFallback, StudyInline, StudyLocale,
    StudyLocaleError, StudyLocaleResolution, StudyPart, StudyRequest, StudyRequestError,
    StudyResponse, StudySelection, StudySource, StudyTranslationStatus, room_study,
    room_study_for_locale, rooms_with_authored_depth,
};
pub use surface::Surface;
pub use temporal::{DwellWindow, MAX_DWELL_LOOKS, MIN_DWELL_LOOKS, TemporalPair};
pub use trophies::{Trophy, trophies};

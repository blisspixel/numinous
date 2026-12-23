//! Human-owned local viewing of an explicitly consented MCP public session.
//!
//! The listener accepts one authenticated loopback guest, retains a bounded
//! in-memory public timeline, and reconstructs native room frames without
//! exposing control of the guest or representing private activity.

use numinous_broadcast::{
    ConsentMachine, ControlMarker, EventEnvelope, FrameError, HandshakeResponse,
    PLAY_ROOM_DEFAULT_HEIGHT, PLAY_ROOM_DEFAULT_WIDTH, PLAY_ROOM_MAX_HEIGHT,
    PLAY_ROOM_MAX_TEMPORAL_CELLS, PLAY_ROOM_MAX_WIDTH, PairingGate, PairingOffer, PairingVerdict,
    PublicReceiver, PublicTool, PublicToolEvent, ReceiveOutcome, configure_handshake_stream,
    configure_public_stream, numinous_compatibility, read_handshake_request_stream,
    read_public_message, write_handshake_proof_stream, write_handshake_response_stream,
};
use numinous_core::{Expr, Raster, Room, RoomInput, Surface};
use serde_json::{Map, Value};

use crate::input_legend::{Control, ControllerAction, ControllerCopy, ControllerFace};
#[cfg(test)]
use std::cell::Cell;
use std::collections::VecDeque;
use std::error::Error;
use std::fmt;
use std::io::{self, BufReader};
use std::net::{Ipv4Addr, Shutdown, SocketAddrV4, TcpListener, TcpStream};
use std::num::NonZeroU16;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

const MAX_RETAINED_EVENTS: usize = 256;
const MAX_RETAINED_BYTES: usize = 16 * 1_024 * 1_024;
const ACCEPT_POLL: Duration = Duration::from_millis(10);

/// The control-label family shown by the local session viewer.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ViewerInputMode {
    /// Keyboard and mouse labels.
    #[default]
    KeyboardMouse,
    /// Game-controller labels.
    Controller,
    /// Game-controller labels derived from the player's effective mapping.
    MappedController(ControllerCopy),
}

impl ViewerInputMode {
    fn controller_copy(self) -> Option<ControllerCopy> {
        match self {
            Self::KeyboardMouse => None,
            Self::Controller => Some(ControllerFace::Generic.into()),
            Self::MappedController(copy) => Some(copy),
        }
    }
}

/// The current local viewer connection state.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViewerStatus {
    /// No listener or retained stream exists.
    Closed,
    /// A one-use local pairing offer is waiting for a guest.
    AwaitingGuest,
    /// The authenticated guest is broadcasting public actions.
    Live,
    /// The guest paused public event emission.
    GuestPaused,
    /// The guest ended the public broadcast normally.
    GuestStopped,
    /// The one-use pairing offer expired before acceptance.
    PairingExpired,
    /// The listener exhausted bounded invalid handshake attempts.
    PairingRejected,
    /// The authenticated transport ended without a valid stop marker.
    Disconnected,
    /// The authenticated public stream failed strict protocol validation.
    ProtocolRejected,
}

impl ViewerStatus {
    const fn label(self) -> &'static str {
        match self {
            Self::Closed => "CLOSED",
            Self::AwaitingGuest => "WAITING FOR A CONSENTING MCP PLAYER",
            Self::Live => "LIVE",
            Self::GuestPaused => "THE MCP PLAYER PAUSED THE BROADCAST",
            Self::GuestStopped => "THE MCP PLAYER ENDED THE BROADCAST",
            Self::PairingExpired => "THE PAIRING CODE EXPIRED",
            Self::PairingRejected => "PAIRING CLOSED AFTER FAILED HANDSHAKES",
            Self::Disconnected => "THE MCP PLAYER DISCONNECTED",
            Self::ProtocolRejected => "THE PUBLIC STREAM FAILED VALIDATION",
        }
    }
}

#[derive(Debug)]
struct StoredFrame {
    sequence: u64,
    encoded: Box<[u8]>,
}

#[derive(Debug)]
struct SharedState {
    status: ViewerStatus,
    pairing_code: Option<String>,
    frames: VecDeque<StoredFrame>,
    retained_bytes: usize,
    retention_dropped: u64,
}

impl SharedState {
    fn closed() -> Self {
        Self {
            status: ViewerStatus::Closed,
            pairing_code: None,
            frames: VecDeque::new(),
            retained_bytes: 0,
            retention_dropped: 0,
        }
    }

    fn awaiting(pairing_code: String) -> Self {
        Self {
            status: ViewerStatus::AwaitingGuest,
            pairing_code: Some(pairing_code),
            frames: VecDeque::new(),
            retained_bytes: 0,
            retention_dropped: 0,
        }
    }

    fn retain(&mut self, envelope: &EventEnvelope<PublicToolEvent>) -> Result<(), ()> {
        let encoded = serde_json::to_vec(envelope).map_err(|_| ())?;
        self.retain_encoded(envelope.public_sequence, encoded.into_boxed_slice())
    }

    fn retain_encoded(&mut self, sequence: u64, encoded: Box<[u8]>) -> Result<(), ()> {
        self.retain_with_limits(sequence, encoded, MAX_RETAINED_EVENTS, MAX_RETAINED_BYTES)
    }

    fn retain_with_limits(
        &mut self,
        sequence: u64,
        encoded: Box<[u8]>,
        maximum_events: usize,
        maximum_bytes: usize,
    ) -> Result<(), ()> {
        if maximum_events == 0 || encoded.len() > maximum_bytes {
            return Err(());
        }
        while self.frames.len() >= maximum_events
            || self.retained_bytes.saturating_add(encoded.len()) > maximum_bytes
        {
            let Some(displaced) = self.frames.pop_front() else {
                return Err(());
            };
            self.retained_bytes = self.retained_bytes.saturating_sub(displaced.encoded.len());
            self.retention_dropped = self.retention_dropped.saturating_add(1);
        }
        self.retained_bytes = self.retained_bytes.saturating_add(encoded.len());
        self.frames.push_back(StoredFrame { sequence, encoded });
        Ok(())
    }

    fn clear(&mut self) {
        self.status = ViewerStatus::Closed;
        self.pairing_code = None;
        self.frames.clear();
        self.retained_bytes = 0;
        self.retention_dropped = 0;
    }
}

#[derive(Debug)]
struct WorkerControl {
    cancelled: AtomicBool,
    active_stream: Mutex<Option<TcpStream>>,
}

impl WorkerControl {
    fn new() -> Self {
        Self {
            cancelled: AtomicBool::new(false),
            active_stream: Mutex::new(None),
        }
    }

    fn install(&self, stream: &TcpStream) -> io::Result<()> {
        let mut active_stream = lock(&self.active_stream);
        if self.cancelled.load(Ordering::Acquire) {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "session viewer is closing",
            ));
        }
        *active_stream = Some(stream.try_clone()?);
        Ok(())
    }

    fn clear_stream(&self) {
        *lock(&self.active_stream) = None;
    }

    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
        if let Some(stream) = lock(&self.active_stream).take() {
            let _ = stream.shutdown(Shutdown::Both);
        }
    }

    fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

#[derive(Clone, Debug)]
struct ViewerSnapshot {
    status: ViewerStatus,
    pairing_code: Option<String>,
    event: Option<EventEnvelope<PublicToolEvent>>,
    selected_index: Option<usize>,
    event_count: usize,
    retention_dropped: u64,
    display_paused: bool,
}

struct RoomReplay {
    room: Box<dyn Room>,
    phase: f64,
    inputs: Vec<RoomInput>,
}

impl RoomReplay {
    fn render(&self, width: usize, height: usize) -> Raster {
        let mut raster = Raster::with_accent(width, height, self.room.meta().accent);
        if self.inputs.is_empty() {
            self.room.render(&mut raster, self.phase);
        } else {
            self.room
                .render_input(&mut raster, self.phase, &self.inputs);
        }
        raster
    }

    fn status(&self) -> Option<String> {
        if self.inputs.is_empty() {
            self.room.status(self.phase)
        } else {
            self.room.status_input(self.phase, &self.inputs)
        }
    }
}

struct StudioReplay {
    source: String,
    expression: Expr,
    xmin: f64,
    xmax: f64,
    parameter: f64,
    ymin: f64,
    ymax: f64,
}

impl StudioReplay {
    fn render(&self, width: usize, height: usize) -> Raster {
        let mut raster = Raster::with_accent(width, height, [198, 132, 255]);
        let _ = crate::studio_render::draw_curve(
            &mut raster,
            crate::studio_render::CurveLayout {
                width,
                height,
                top: 35.0,
                bottom_margin: 18.0,
            },
            self.xmin,
            self.xmax,
            |x| Some(numinous_core::eval(&self.expression, x, self.parameter)),
        );
        raster
    }

    fn detail(&self) -> String {
        format!(
            "PLOT EXPRESSION / Y = {} / X [{:.3}, {:.3}] / A {:.3} / Y [{:.3}, {:.3}]",
            single_line(&self.source.to_uppercase(), 80),
            self.xmin,
            self.xmax,
            self.parameter,
            self.ymin,
            self.ymax
        )
    }
}

struct NimGameReplay {
    seed: u64,
    replay: numinous_core::nim::NimReplay,
}

impl NimGameReplay {
    fn render(&self, width: usize, height: usize) -> Raster {
        crate::nim_render::draw_nim_board(&self.replay.heaps, None, width, height)
            .unwrap_or_else(|| Raster::with_accent(width, height, [230, 200, 120]))
    }

    fn detail(&self) -> String {
        let state = match self.replay.winner {
            Some(numinous_core::nim::NimWinner::Player) => "PLAYER WON",
            Some(numinous_core::nim::NimWinner::Order) => "ORDER WON",
            None => "IN PROGRESS",
        };
        let heaps = self
            .replay
            .heaps
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        format!("NIM / SEED {} / {state} / HEAPS {heaps}", self.seed)
    }
}

struct MunchGameReplay {
    seed: u64,
    round: u64,
    play: crate::play::MunchPlay,
}

impl MunchGameReplay {
    fn render(&self, width: usize, height: usize) -> Raster {
        crate::game_draw::draw_munch(
            &self.play,
            0,
            crate::input_legend::InputMode::KeyboardMouse,
            crate::input_legend::ControllerFace::Generic,
            width,
            height,
        )
    }

    fn detail(&self) -> String {
        format!("MUNCH / SEED {} / ROUND {}", self.seed, self.round)
    }
}

struct ArcadeGameReplay {
    seed: u64,
    play: crate::play::ArcadePlay,
}

impl ArcadeGameReplay {
    fn render(&self, width: usize, height: usize) -> Raster {
        crate::game_draw::draw_arcade(
            &self.play,
            crate::input_legend::InputMode::KeyboardMouse,
            crate::input_legend::ControllerFace::Generic,
            width,
            height,
        )
    }

    fn detail(&self) -> String {
        format!(
            "ARCADE / SEED {} / LEVEL {}",
            self.seed, self.play.run.level
        )
    }
}

struct QuizGameReplay {
    seed: u64,
    plays: u32,
    play: crate::play::QuizPlay,
    rooms: Vec<Box<dyn numinous_core::Room>>,
}

impl QuizGameReplay {
    fn render(&self, width: usize, height: usize) -> Raster {
        crate::game_draw::draw_quiz(
            &self.rooms,
            &self.play,
            crate::input_legend::InputMode::KeyboardMouse,
            crate::input_legend::ControllerFace::Generic,
            width,
            height,
        )
    }

    fn detail(&self) -> String {
        format!("QUIZ / SEED {} / PLAYS {}", self.seed, self.plays)
    }
}

struct GauntletGameReplay {
    seed: u64,
    play: crate::play::GauntletPlay,
    rooms: Vec<Box<dyn numinous_core::Room>>,
}

impl GauntletGameReplay {
    fn render(&self, width: usize, height: usize) -> Raster {
        crate::game_draw::draw_gauntlet(
            &self.rooms,
            &self.play,
            0,
            crate::input_legend::InputMode::KeyboardMouse,
            crate::input_legend::ControllerFace::Generic,
            width,
            height,
        )
    }

    fn detail(&self) -> String {
        format!("GAUNTLET / SEED {}", self.seed)
    }
}

enum NativeReplayKind {
    Room(RoomReplay),
    Studio(StudioReplay),
    Nim(NimGameReplay),
    Munch(MunchGameReplay),
    Arcade(ArcadeGameReplay),
    Quiz(QuizGameReplay),
    Gauntlet(Box<GauntletGameReplay>),
}

struct NativeReplay {
    kind: NativeReplayKind,
    #[cfg(test)]
    render_count: Cell<usize>,
}

impl NativeReplay {
    fn room(replay: RoomReplay) -> Self {
        Self {
            kind: NativeReplayKind::Room(replay),
            #[cfg(test)]
            render_count: Cell::new(0),
        }
    }

    fn studio(replay: StudioReplay) -> Self {
        Self {
            kind: NativeReplayKind::Studio(replay),
            #[cfg(test)]
            render_count: Cell::new(0),
        }
    }

    fn nim(replay: NimGameReplay) -> Self {
        Self {
            kind: NativeReplayKind::Nim(replay),
            #[cfg(test)]
            render_count: Cell::new(0),
        }
    }

    fn munch(replay: MunchGameReplay) -> Self {
        Self {
            kind: NativeReplayKind::Munch(replay),
            #[cfg(test)]
            render_count: Cell::new(0),
        }
    }

    fn arcade(replay: ArcadeGameReplay) -> Self {
        Self {
            kind: NativeReplayKind::Arcade(replay),
            #[cfg(test)]
            render_count: Cell::new(0),
        }
    }

    fn quiz(replay: QuizGameReplay) -> Self {
        Self {
            kind: NativeReplayKind::Quiz(replay),
            #[cfg(test)]
            render_count: Cell::new(0),
        }
    }

    fn gauntlet(replay: GauntletGameReplay) -> Self {
        Self {
            kind: NativeReplayKind::Gauntlet(Box::new(replay)),
            #[cfg(test)]
            render_count: Cell::new(0),
        }
    }

    fn render(&self, width: usize, height: usize) -> Raster {
        #[cfg(test)]
        self.render_count.set(self.render_count.get() + 1);
        match &self.kind {
            NativeReplayKind::Room(replay) => replay.render(width, height),
            NativeReplayKind::Studio(replay) => replay.render(width, height),
            NativeReplayKind::Nim(replay) => replay.render(width, height),
            NativeReplayKind::Munch(replay) => replay.render(width, height),
            NativeReplayKind::Arcade(replay) => replay.render(width, height),
            NativeReplayKind::Quiz(replay) => replay.render(width, height),
            NativeReplayKind::Gauntlet(replay) => replay.render(width, height),
        }
    }

    fn detail(&self) -> String {
        match &self.kind {
            NativeReplayKind::Room(replay) => {
                let meta = replay.room.meta();
                let mut detail = format!("PLAY ROOM / {} / T {:.3}", meta.title, replay.phase);
                if let Some(status) = replay.status() {
                    detail.push_str(" / ");
                    detail.push_str(&single_line(&status, 160));
                }
                detail
            }
            NativeReplayKind::Studio(replay) => replay.detail(),
            NativeReplayKind::Nim(replay) => replay.detail(),
            NativeReplayKind::Munch(replay) => replay.detail(),
            NativeReplayKind::Arcade(replay) => replay.detail(),
            NativeReplayKind::Quiz(replay) => replay.detail(),
            NativeReplayKind::Gauntlet(replay) => replay.detail(),
        }
    }

    fn sound(&self) -> Option<numinous_core::SoundSpec> {
        match &self.kind {
            NativeReplayKind::Room(replay) => Some(
                replay
                    .room
                    .sound_input(replay.phase, replay.inputs.as_slice()),
            ),
            NativeReplayKind::Studio(replay) => Some(numinous_core::to_melody(
                &replay.expression,
                replay.xmin,
                replay.xmax,
                numinous_core::DEFAULT_MELODY_NOTES,
                replay.parameter,
            )),
            // Nim stays silent: the board is pure combinatorial text and pixels.
            NativeReplayKind::Nim(_) => None,
            NativeReplayKind::Munch(replay) => Some(munch_public_sound(replay)),
            NativeReplayKind::Arcade(replay) => Some(arcade_public_sound(replay)),
            NativeReplayKind::Quiz(replay) => Some(quiz_public_sound(replay)),
            NativeReplayKind::Gauntlet(replay) => Some(gauntlet_public_sound(replay)),
        }
    }
}

/// Quiet waiting board, or a short graded consequence phrase.
fn munch_public_sound(replay: &MunchGameReplay) -> numinous_core::SoundSpec {
    match &replay.play.graded {
        None => {
            let root = 196.0 + (replay.seed % 5) as f32 * 16.0;
            numinous_core::SoundSpec::tone(root, 2.0, 0.04)
        }
        Some(outcome) => {
            if outcome.left_behind == 0 && outcome.bad_bites == 0 && outcome.hits > 0 {
                numinous_core::SoundSpec::arpeggio(&[392.0, 494.0, 587.0, 784.0], 1.2, 0.08)
            } else if outcome.score > 0 {
                numinous_core::SoundSpec::arpeggio(&[330.0, 392.0, 494.0], 1.0, 0.07)
            } else {
                numinous_core::SoundSpec::arpeggio(&[196.0, 185.0, 165.0], 1.0, 0.06)
            }
        }
    }
}

/// Arcade opening and mid-run state: a short level-rooted phrase.
fn arcade_public_sound(replay: &ArcadeGameReplay) -> numinous_core::SoundSpec {
    let level = replay.play.run.level.max(1) as f32;
    let root = 220.0 * (1.0 + (level - 1.0) * 0.06);
    if replay.play.over {
        numinous_core::SoundSpec::arpeggio(&[root, root * 0.75, root * 0.5], 1.1, 0.07)
    } else {
        numinous_core::SoundSpec::arpeggio(&[root, root * 1.25, root * 1.5], 1.0, 0.06)
    }
}

/// Quiz pose is soft; graded answers speak a clear major or minor chord.
fn quiz_public_sound(replay: &QuizGameReplay) -> numinous_core::SoundSpec {
    match replay.play.flash {
        Some((true, _)) => numinous_core::SoundSpec::chord(&[392.0, 494.0, 587.0], 1.2, 0.07),
        Some((false, _)) => numinous_core::SoundSpec::chord(&[233.0, 277.0, 349.0], 1.2, 0.06),
        None => {
            let root = 262.0 + (replay.seed % 4) as f32 * 12.0;
            numinous_core::SoundSpec::tone(root, 2.0, 0.04)
        }
    }
}

/// Gauntlet open stage hum, or a complete-run phrase from combo total.
fn gauntlet_public_sound(replay: &GauntletGameReplay) -> numinous_core::SoundSpec {
    if replay.play.stage >= 4 {
        let total = numinous_core::gauntlet_total(&replay.play.scores, &replay.play.cleared);
        if total >= 50 {
            numinous_core::SoundSpec::arpeggio(&[330.0, 415.0, 494.0, 660.0], 1.4, 0.08)
        } else {
            numinous_core::SoundSpec::arpeggio(&[247.0, 294.0, 370.0], 1.2, 0.07)
        }
    } else {
        let root = 175.0 + (replay.seed % 6) as f32 * 10.0;
        numinous_core::SoundSpec::tone(root, 2.0, 0.04)
    }
}

/// Human-owned, read-only local MCP session viewer.
pub struct SessionViewer {
    shared: Arc<Mutex<SharedState>>,
    control: Arc<WorkerControl>,
    worker: Option<JoinHandle<()>>,
    follow_live: bool,
    selected_sequence: Option<u64>,
    result_scroll: usize,
    result_column: usize,
    cached_event: Option<(u64, EventEnvelope<PublicToolEvent>)>,
    cached_replay: Option<(u64, Option<NativeReplay>)>,
    cached_replay_frame: Option<(u64, usize, usize, Raster)>,
}

impl Default for SessionViewer {
    fn default() -> Self {
        Self {
            shared: Arc::new(Mutex::new(SharedState::closed())),
            control: Arc::new(WorkerControl::new()),
            worker: None,
            follow_live: true,
            selected_sequence: None,
            result_scroll: 0,
            result_column: 0,
            cached_event: None,
            cached_replay: None,
            cached_replay_frame: None,
        }
    }
}

/// A snapshot of the audio state for a given event, used for native playback reconstruction.
pub struct AudioSelection {
    public_sequence: u64,
    spec: numinous_core::SoundSpec,
}

impl AudioSelection {
    /// Returns the public sequence number of the event that produced this audio.
    pub fn public_sequence(&self) -> u64 {
        self.public_sequence
    }

    /// Renders the sound specification into a PCM float vector at the given sample rate.
    pub fn render(&self, sample_rate: u32) -> Option<Vec<f32>> {
        Some(self.spec.render(sample_rate))
    }
}

impl SessionViewer {
    /// Retrieve the current cached event's audio, if available.
    pub fn audio_selection(&mut self) -> Option<AudioSelection> {
        let envelope = self.snapshot().event?;
        let spec = self
            .cached_replay
            .as_ref()
            .and_then(|(_, r)| r.as_ref().and_then(|r| r.sound()))?;
        Some(AudioSelection {
            public_sequence: envelope.public_sequence,
            spec,
        })
    }
    /// Opens a fresh loopback-only pairing offer and clears prior events.
    pub fn open(&mut self) -> Result<(), ViewerOpenError> {
        self.close();
        let listener = TcpListener::bind(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let port = NonZeroU16::new(listener.local_addr()?.port())
            .ok_or(ViewerOpenError(ViewerOpenErrorKind::InvalidLocalEndpoint))?;
        let compatibility = numinous_compatibility()
            .map_err(|_| ViewerOpenError(ViewerOpenErrorKind::Compatibility))?;
        let offer = PairingOffer::generate(port, SystemTime::now())?;
        let pairing_code = offer.display_code();
        let gate = offer.into_gate(compatibility.clone());
        let deadline = Instant::now()
            .checked_add(numinous_broadcast::PAIRING_TTL)
            .ok_or(ViewerOpenError(ViewerOpenErrorKind::Clock))?;
        let shared = Arc::new(Mutex::new(SharedState::awaiting(pairing_code)));
        let control = Arc::new(WorkerControl::new());
        let worker_shared = Arc::clone(&shared);
        let worker_control = Arc::clone(&control);
        let worker = thread::Builder::new()
            .name("numinous-session-viewer".to_string())
            .spawn(move || {
                listener_worker(
                    listener,
                    gate,
                    compatibility,
                    deadline,
                    &worker_shared,
                    &worker_control,
                );
            })?;
        self.shared = shared;
        self.control = control;
        self.worker = Some(worker);
        self.follow_live = true;
        self.selected_sequence = None;
        self.result_scroll = 0;
        self.result_column = 0;
        self.cached_event = None;
        self.cached_replay = None;
        self.cached_replay_frame = None;
        Ok(())
    }

    /// Closes the listener, joins its worker, and clears all retained events.
    pub fn close(&mut self) {
        self.control.cancel();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        lock(&self.shared).clear();
        self.follow_live = true;
        self.selected_sequence = None;
        self.result_scroll = 0;
        self.result_column = 0;
        self.cached_event = None;
        self.cached_replay = None;
        self.cached_replay_frame = None;
    }

    /// Reports whether this viewer owns an active listener worker.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.worker.is_some()
    }

    /// Returns the current connection state without exposing a capability.
    #[must_use]
    pub fn status(&self) -> ViewerStatus {
        lock(&self.shared).status
    }

    /// Copies the transient one-use pairing code for a consenting local player.
    ///
    /// Callers must present this value only to the local human and must never
    /// log, persist, or transmit it anywhere except the selected MCP process.
    #[must_use]
    pub fn pairing_code(&self) -> Option<String> {
        lock(&self.shared).pairing_code.clone()
    }

    /// Copies the currently retained, already validated public event stream.
    ///
    /// The copy is bounded by the same event and serialized-byte limits as the
    /// viewer ring. Invalid retained bytes are omitted, which can occur only if
    /// in-process memory has been corrupted after receive validation.
    #[must_use]
    pub fn retained_events(&self) -> Vec<EventEnvelope<PublicToolEvent>> {
        lock(&self.shared)
            .frames
            .iter()
            .filter_map(|frame| serde_json::from_slice(&frame.encoded).ok())
            .collect()
    }

    /// Toggles local display following without sending control to the guest.
    pub fn toggle_display_pause(&mut self) {
        if self.follow_live {
            self.follow_live = false;
            self.selected_sequence = lock(&self.shared).frames.back().map(|frame| frame.sequence);
        } else {
            self.follow_live = true;
            self.selected_sequence = None;
        }
        self.result_scroll = 0;
        self.result_column = 0;
        self.cached_event = None;
    }

    /// Moves the local selection through retained public events.
    pub fn scrub(&mut self, delta: isize) {
        let shared = lock(&self.shared);
        if shared.frames.is_empty() {
            return;
        }
        let current = self.selected_sequence.and_then(|sequence| {
            shared
                .frames
                .iter()
                .position(|frame| frame.sequence == sequence)
        });
        let base = current.unwrap_or(shared.frames.len() - 1);
        let next = base
            .saturating_add_signed(delta)
            .min(shared.frames.len() - 1);
        self.selected_sequence = Some(shared.frames[next].sequence);
        self.follow_live = false;
        self.result_scroll = 0;
        self.result_column = 0;
        self.cached_event = None;
        self.cached_replay = None;
        self.cached_replay_frame = None;
    }

    /// Scrolls the local text result by a signed line delta.
    pub fn scroll_result(&mut self, delta: isize) {
        self.result_scroll = self.result_scroll.saturating_add_signed(delta);
    }

    /// Pans the local text result by a signed column delta.
    pub fn pan_result(&mut self, delta: isize) {
        self.result_column = self.result_column.saturating_add_signed(delta);
    }

    /// Draws the selected public action as native replay or bounded text.
    #[must_use]
    pub fn draw(&mut self, width: usize, height: usize, input_mode: ViewerInputMode) -> Raster {
        let snapshot = self.snapshot();
        if let Some(event) = snapshot.event.as_ref() {
            if self.cached_replay.as_ref().map(|cached| cached.0) != Some(event.public_sequence) {
                self.cached_replay_frame = None;
                self.cached_replay =
                    Some((event.public_sequence, parse_native_replay(&event.event)));
            }
            if self
                .cached_replay
                .as_ref()
                .and_then(|cached| cached.1.as_ref())
                .is_some()
            {
                let frame_key = (event.public_sequence, width, height);
                if self
                    .cached_replay_frame
                    .as_ref()
                    .map(|cached| (cached.0, cached.1, cached.2))
                    != Some(frame_key)
                {
                    let rendered = self
                        .cached_replay
                        .as_ref()
                        .and_then(|cached| cached.1.as_ref())
                        .map(|replay| replay.render(width, height));
                    self.cached_replay_frame =
                        rendered.map(|frame| (event.public_sequence, width, height, frame));
                }
                if let (Some(cached_frame), Some(replay)) = (
                    self.cached_replay_frame.as_ref(),
                    self.cached_replay
                        .as_ref()
                        .and_then(|cached| cached.1.as_ref()),
                ) {
                    let mut raster = cached_frame.3.clone();
                    draw_native_replay_chrome(
                        &mut raster,
                        &snapshot,
                        replay,
                        input_mode,
                        width,
                        height,
                    );
                    return raster;
                }
            }
        } else {
            self.cached_replay = None;
            self.cached_replay_frame = None;
        }
        let mut raster = Raster::with_accent(width, height, [120, 220, 190]);
        raster.clear_rows(0, height as i32);
        raster.line(0, 0, width.saturating_sub(1) as i32, 0, '-');
        raster.line(
            0,
            height.saturating_sub(1) as i32,
            width.saturating_sub(1) as i32,
            height.saturating_sub(1) as i32,
            '-',
        );
        let (lines, scale, line_step) = layout_lines(
            &snapshot,
            input_mode,
            width,
            height,
            self.result_scroll,
            self.result_column,
        );
        let line_height = line_step * scale;
        let top = ((height as i32 - lines.len() as i32 * line_height) / 2).max(4);
        let block_width = lines
            .iter()
            .map(|line| line.chars().count() as i32 * 6 * scale)
            .max()
            .unwrap_or(0);
        let left = ((width as i32 - block_width) / 2).max(10);
        for (index, line) in lines.iter().enumerate() {
            numinous_core::draw_text(
                &mut raster,
                line,
                left,
                top + index as i32 * line_height,
                scale,
                '#',
            );
        }
        raster
    }

    fn snapshot(&mut self) -> ViewerSnapshot {
        let shared = lock(&self.shared);
        let selected_index = if self.follow_live {
            shared.frames.len().checked_sub(1)
        } else {
            self.selected_sequence.and_then(|sequence| {
                shared
                    .frames
                    .iter()
                    .position(|frame| frame.sequence == sequence)
            })
        };
        let selected_index = selected_index.or_else(|| {
            if self.follow_live || self.selected_sequence.is_some() {
                (!shared.frames.is_empty()).then_some(0)
            } else {
                None
            }
        });
        let selected = selected_index.map(|index| {
            let frame = &shared.frames[index];
            (frame.sequence, frame.encoded.to_vec())
        });
        let metadata = (
            shared.status,
            shared.pairing_code.clone(),
            shared.frames.len(),
            shared.retention_dropped,
        );
        drop(shared);

        let event = selected.and_then(|(sequence, encoded)| {
            if self.cached_event.as_ref().map(|cached| cached.0) != Some(sequence) {
                let decoded = serde_json::from_slice(&encoded).ok()?;
                self.cached_event = Some((sequence, decoded));
            }
            self.cached_event.as_ref().map(|cached| cached.1.clone())
        });
        if !self.follow_live {
            self.selected_sequence = event.as_ref().map(|envelope| envelope.public_sequence);
        }
        ViewerSnapshot {
            status: metadata.0,
            pairing_code: metadata.1,
            event,
            selected_index,
            event_count: metadata.2,
            retention_dropped: metadata.3,
            display_paused: !self.follow_live,
        }
    }
}

fn parse_room_replay(arguments: &Map<String, Value>) -> Option<RoomReplay> {
    if arguments.keys().any(|key| {
        !matches!(
            key.as_str(),
            "id" | "t" | "from_t" | "width" | "height" | "variation" | "pokes" | "gesture"
        )
    }) {
        return None;
    }
    if !valid_optional_dimension(arguments.get("width"), PLAY_ROOM_MAX_WIDTH)
        || !valid_optional_dimension(arguments.get("height"), PLAY_ROOM_MAX_HEIGHT)
    {
        return None;
    }
    if let Some(from_t) = arguments.get("from_t") {
        optional_unit(Some(from_t), 0.0, false)?;
        arguments.get("t")?;
        let width = arguments
            .get("width")
            .and_then(Value::as_u64)
            .unwrap_or(PLAY_ROOM_DEFAULT_WIDTH);
        let height = arguments
            .get("height")
            .and_then(Value::as_u64)
            .unwrap_or(PLAY_ROOM_DEFAULT_HEIGHT);
        if width.checked_mul(height)? > PLAY_ROOM_MAX_TEMPORAL_CELLS {
            return None;
        }
    }
    let id = arguments.get("id")?.as_str()?;
    let phase = optional_unit(arguments.get("t"), 0.0, false)?;
    let variation = match arguments.get("variation") {
        Some(value) => value.as_u64()?,
        None => 0,
    };
    let pokes = parse_room_pokes(arguments.get("pokes"))?;
    let gesture = parse_room_gesture(arguments.get("gesture"))?;
    if !pokes.is_empty() && !gesture.is_empty() {
        return None;
    }
    let inputs = if gesture.is_empty() {
        numinous_core::inputs_from_pokes(&pokes, phase)
    } else {
        gesture
    };
    let room = numinous_core::room_by_id_with(id, variation)?;
    Some(RoomReplay {
        room,
        phase,
        inputs,
    })
}

fn parse_native_replay(event: &PublicToolEvent) -> Option<NativeReplay> {
    match event.tool {
        PublicTool::PlayRoom => parse_room_replay(&event.arguments).map(NativeReplay::room),
        PublicTool::PlotExpression => {
            parse_studio_replay(&event.arguments, &event.result).map(NativeReplay::studio)
        }
        PublicTool::Nim => parse_nim_replay(&event.arguments, &event.result).map(NativeReplay::nim),
        PublicTool::Munch => {
            parse_munch_replay(&event.arguments, &event.result).map(NativeReplay::munch)
        }
        PublicTool::MunchArcade => {
            parse_arcade_replay(&event.arguments, &event.result).map(NativeReplay::arcade)
        }
        PublicTool::Quiz => {
            parse_quiz_replay(&event.arguments, &event.result).map(NativeReplay::quiz)
        }
        PublicTool::Gauntlet => {
            parse_gauntlet_replay(&event.arguments, &event.result).map(NativeReplay::gauntlet)
        }
        _ => None,
    }
}

/// Shared envelope for a successful public tool result used by game replay.
fn successful_structured_result(result: &Map<String, Value>) -> Option<&Map<String, Value>> {
    if result.get("isError").and_then(Value::as_bool) != Some(false) {
        return None;
    }
    let blocks = result.get("content")?.as_array()?;
    if blocks.len() != 1 {
        return None;
    }
    let block = blocks.first()?.as_object()?;
    if block.get("type").and_then(Value::as_str) != Some("text") {
        return None;
    }
    if !block.get("text").map(Value::is_string).unwrap_or(false) {
        return None;
    }
    if result.len() != 3 {
        return None;
    }
    result.get("structuredContent")?.as_object()
}

fn replay_seed(arguments: &Map<String, Value>) -> Option<u64> {
    match arguments.get("seed") {
        Some(seed) => seed.as_u64(),
        None => Some(1),
    }
}

fn only_known_keys(arguments: &Map<String, Value>, allowed: &[&str]) -> bool {
    arguments.keys().all(|key| allowed.contains(&key.as_str()))
}

fn parse_nim_replay(
    arguments: &Map<String, Value>,
    result: &Map<String, Value>,
) -> Option<NimGameReplay> {
    if arguments
        .keys()
        .any(|key| !matches!(key.as_str(), "seed" | "moves"))
    {
        return None;
    }
    let seed = match arguments.get("seed") {
        Some(seed) => seed.as_u64()?,
        None => 1,
    };
    let turns = match arguments.get("moves") {
        Some(moves) => {
            let moves = moves.as_array()?;
            if moves.len() > numinous_core::nim::MAX_REPLAY_TURNS {
                return None;
            }
            moves
                .iter()
                .map(|value| {
                    let pair = value.as_array()?;
                    if pair.len() != 2 {
                        return None;
                    }
                    let heap = pair.first()?.as_u64()?.checked_sub(1)?;
                    let heap = usize::try_from(heap).ok()?;
                    if heap >= 3 {
                        return None;
                    }
                    let take = u32::try_from(pair.get(1)?.as_u64()?).ok()?;
                    (take > 0).then_some(numinous_core::nim::NimTurn { heap, take })
                })
                .collect::<Option<Vec<_>>>()?
        }
        None => Vec::new(),
    };
    let replay = numinous_core::nim::replay(seed, &turns).ok()?;
    if Value::Object(result.clone()) != canonical_nim_result(seed, &replay) {
        return None;
    }
    Some(NimGameReplay { seed, replay })
}

fn canonical_nim_result(seed: u64, replay: &numinous_core::nim::NimReplay) -> Value {
    match replay.winner {
        Some(numinous_core::nim::NimWinner::Player) => {
            let secret = numinous_core::nim_secret();
            let mut text = format!(
                "You took the last stone. The Order concedes, and keeps its word:\n\n{secret}"
            );
            let mut structured = serde_json::json!({
                "game": "nim", "seed": seed, "won": true, "secret": secret
            });
            if replay.ignored_moves > 0 {
                text.push_str(&format!(
                    "\nMoves skipped after the game ended: {}.",
                    replay.ignored_moves
                ));
                structured["ignoredMoves"] = replay.ignored_moves.into();
            }
            serde_json::json!({
                "content": [{
                    "type": "text",
                    "text": text
                }],
                "structuredContent": structured,
                "isError": false
            })
        }
        Some(numinous_core::nim::NimWinner::Order) => {
            let mut text = "The Order takes the last stone. Again. (It is not luck.)".to_string();
            let mut structured = serde_json::json!({"game": "nim", "seed": seed, "won": false});
            if replay.ignored_moves > 0 {
                text.push_str(&format!(
                    "\nMoves skipped after the game ended: {}.",
                    replay.ignored_moves
                ));
                structured["ignoredMoves"] = replay.ignored_moves.into();
            }
            serde_json::json!({
                "content": [{
                    "type": "text",
                    "text": text
                }],
                "structuredContent": structured,
                "isError": false
            })
        }
        None => {
            let narration = replay
                .order
                .iter()
                .map(|turn| format!("The Order takes {} from heap {}.", turn.take, turn.heap + 1))
                .collect::<Vec<_>>();
            let board = replay
                .heaps
                .iter()
                .enumerate()
                .map(|(index, heap)| format!("  {}) {}", index + 1, "O ".repeat(*heap as usize)))
                .collect::<Vec<_>>();
            serde_json::json!({
                "content": [{
                    "type": "text",
                    "text": format!(
                        "NIM seed {seed}. Last stone wins.\n{}\n{}\nMove by calling again with your full move list.",
                        narration.join("\n"),
                        board.join("\n")
                    )
                }],
                "structuredContent": {
                    "game": "nim", "seed": seed, "heaps": replay.heaps, "order": narration
                },
                "isError": false
            })
        }
    }
}

fn parse_munch_replay(
    arguments: &Map<String, Value>,
    result: &Map<String, Value>,
) -> Option<MunchGameReplay> {
    if !only_known_keys(arguments, &["seed", "round", "bites"]) {
        return None;
    }
    let structured = successful_structured_result(result)?;
    let seed = replay_seed(arguments)?;
    let round = match arguments.get("round") {
        Some(round) => round.as_u64()?,
        None => numinous_core::FULL_DECK_ROUND,
    };
    let board = numinous_core::build_board(seed, round);
    let (bites, graded) = match arguments.get("bites") {
        Some(raw) => {
            let list = raw.as_array()?;
            let mut cells = std::collections::BTreeSet::new();
            let mut order = Vec::with_capacity(list.len());
            for value in list {
                let one_based = value.as_u64()?;
                if one_based < 1 {
                    return None;
                }
                let cell = usize::try_from(one_based.checked_sub(1)?).ok()?;
                cells.insert(cell);
                order.push(cell);
            }
            let outcome = numinous_core::grade_munch(&board, &order);
            (cells, Some(outcome))
        }
        None => (std::collections::BTreeSet::new(), None),
    };
    if Value::Object(structured.clone())
        != canonical_munch_structured(seed, round, &board, graded.as_ref())
    {
        return None;
    }
    let play = crate::play::MunchPlay {
        board,
        seed,
        round,
        cursor: 30,
        bites,
        graded,
        bite_flash: None,
    };
    Some(MunchGameReplay { seed, round, play })
}

fn canonical_munch_structured(
    seed: u64,
    round: u64,
    board: &numinous_core::Board,
    graded: Option<&numinous_core::Munched>,
) -> Value {
    match graded {
        Some(outcome) => serde_json::json!({
            "game": "munch",
            "seed": seed,
            "round": round,
            "hits": outcome.hits,
            "badBites": outcome.bad_bites,
            "leftBehind": outcome.left_behind,
            "wronglyEaten": outcome.wrongly_eaten,
            "missed": outcome.missed,
            "perfect": outcome.left_behind == 0 && outcome.bad_bites == 0 && outcome.hits > 0,
            "score": outcome.score
        }),
        None => serde_json::json!({
            "game": "munch",
            "seed": seed,
            "round": round,
            "rule": board.rule.describe(),
            "board": numinous_core::board_text(board)
        }),
    }
}

fn parse_arcade_action(value: &Value) -> Option<numinous_core::munch_arcade::Action> {
    use numinous_core::munch_arcade::Action;
    Some(match value.as_str()?.to_ascii_lowercase().as_str() {
        "up" | "w" => Action::Up,
        "down" | "s" => Action::Down,
        "left" | "a" => Action::Left,
        "right" | "d" => Action::Right,
        "eat" | "e" => Action::Eat,
        _ => return None,
    })
}

fn parse_arcade_replay(
    arguments: &Map<String, Value>,
    result: &Map<String, Value>,
) -> Option<ArcadeGameReplay> {
    if !only_known_keys(arguments, &["seed", "actions"]) {
        return None;
    }
    let structured = successful_structured_result(result)?;
    let seed = replay_seed(arguments)?;
    let mut run = numinous_core::munch_arcade::Arcade::new(seed);
    let mut cleared = false;
    if let Some(raw) = arguments.get("actions") {
        let actions = raw.as_array()?;
        if actions.len() > numinous_core::munch_arcade::MAX_REPLAY_ACTIONS {
            return None;
        }
        for value in actions {
            let action = parse_arcade_action(value)?;
            if matches!(run.turn(action), numinous_core::munch_arcade::Turn::Cleared) {
                cleared = true;
            }
        }
    }
    if Value::Object(structured.clone()) != canonical_arcade_structured(seed, &run, cleared) {
        return None;
    }
    let over = run.lives == 0;
    let play = crate::play::ArcadePlay {
        run,
        seed,
        flash: None,
        over,
    };
    Some(ArcadeGameReplay { seed, play })
}

fn canonical_arcade_structured(
    seed: u64,
    run: &numinous_core::munch_arcade::Arcade,
    cleared: bool,
) -> Value {
    let board = numinous_core::munch_arcade::board_text(run);
    serde_json::json!({
        "game": "arcade",
        "seed": seed,
        "level": run.level,
        "lives": run.lives,
        "score": run.score,
        "muncher": run.muncher,
        "vexations": run.vexations.iter().map(|vex| serde_json::json!({
            "cell": vex.cell,
            "mind": format!("{:?}", vex.mind)
        })).collect::<Vec<_>>(),
        "rule": run.board.rule.describe(),
        "board": board,
        "cleared": cleared,
        "over": run.lives == 0
    })
}

fn parse_quiz_replay(
    arguments: &Map<String, Value>,
    result: &Map<String, Value>,
) -> Option<QuizGameReplay> {
    if !only_known_keys(arguments, &["seed", "round", "choices", "guess"]) {
        return None;
    }
    let structured = successful_structured_result(result)?;
    let seed = replay_seed(arguments)?;
    let round_idx = match arguments.get("round") {
        Some(round) => round.as_u64()?,
        None => 0,
    };
    let choice_count = match arguments.get("choices") {
        Some(choices) => {
            let count = choices.as_u64()?;
            let count = usize::try_from(count).ok()?;
            // Public quiz projection is state-independent at journey level 0:
            // only 2 through 4 choices are legal without private progress.
            if !(2..=4).contains(&count) {
                return None;
            }
            count
        }
        None => 4,
    };
    let quiz = numinous_core::build_round_sized(seed, round_idx, 54, 22, choice_count);
    let flash = match arguments.get("guess") {
        Some(guess) => {
            let text = guess.as_str()?;
            let letter = text.trim().chars().next().map(|c| c.to_ascii_uppercase())?;
            let correct = letter == quiz.answer;
            Some((correct, 60_u64))
        }
        None => None,
    };
    if Value::Object(structured.clone())
        != canonical_quiz_structured(seed, round_idx, choice_count, &quiz, flash.map(|(c, _)| c))
    {
        return None;
    }
    let play = crate::play::QuizPlay { round: quiz, flash };
    Some(QuizGameReplay {
        seed,
        plays: u32::try_from(round_idx).ok()?,
        play,
        rooms: numinous_core::all_rooms(),
    })
}

fn canonical_quiz_structured(
    seed: u64,
    round: u64,
    choice_count: usize,
    quiz: &numinous_core::QuizRound,
    graded_correct: Option<bool>,
) -> Value {
    match graded_correct {
        Some(correct) => serde_json::json!({
            "game": "quiz",
            "seed": seed,
            "round": round,
            "choiceCount": choice_count,
            "correct": correct,
            "answer": quiz.answer.to_string(),
            "answerTitle": quiz.answer_title,
            "why": quiz.answer_reveal
        }),
        None => {
            let choice_json: Vec<Value> = quiz
                .choices
                .iter()
                .map(|choice| {
                    serde_json::json!({
                        "letter": choice.letter.to_string(),
                        "title": choice.title
                    })
                })
                .collect();
            serde_json::json!({
                "game": "quiz",
                "seed": seed,
                "round": round,
                "choiceCount": choice_count,
                "art": quiz.art,
                "choices": choice_json
            })
        }
    }
}

fn parse_gauntlet_answers(answers: &Value) -> Option<numinous_core::GauntletAnswers> {
    let answers = answers.as_object()?;
    if !only_known_keys(answers, &["bites", "shape", "sky", "wires"]) {
        return None;
    }
    let bites = match answers.get("bites") {
        Some(raw) => {
            let list = raw.as_array()?;
            let mut cells = Vec::with_capacity(list.len());
            for value in list {
                let one_based = value.as_u64()?;
                if one_based < 1 {
                    return None;
                }
                cells.push(usize::try_from(one_based.checked_sub(1)?).ok()?);
            }
            cells
        }
        None => Vec::new(),
    };
    let shape = match answers.get("shape") {
        Some(value) => {
            let text = value.as_str()?;
            text.trim().chars().next()
        }
        None => None,
    };
    let sky = match answers.get("sky") {
        Some(value) => {
            let text = value.as_str()?;
            text.trim().chars().next()
        }
        None => None,
    };
    let wires = match answers.get("wires") {
        Some(raw) => {
            let list = raw.as_array()?;
            let mut out = Vec::with_capacity(list.len());
            for value in list {
                out.push(
                    value
                        .as_str()?
                        .chars()
                        .filter(char::is_ascii_digit)
                        .map(|digit| digit as u8 - b'0')
                        .collect(),
                );
            }
            out
        }
        None => Vec::new(),
    };
    Some(numinous_core::GauntletAnswers {
        bites,
        shape,
        sky,
        wires,
    })
}

fn parse_gauntlet_replay(
    arguments: &Map<String, Value>,
    result: &Map<String, Value>,
) -> Option<GauntletGameReplay> {
    if !only_known_keys(arguments, &["seed", "answers"]) {
        return None;
    }
    let structured = successful_structured_result(result)?;
    let seed = replay_seed(arguments)?;
    let puzzle = numinous_core::GauntletPuzzle::new(seed);

    let (stage, scores, cleared) = match arguments.get("answers") {
        Some(answers) => {
            let grade = puzzle.grade(&parse_gauntlet_answers(answers)?);
            let scores = grade.stage_scores();
            let cleared = grade.cleared();
            let expected = serde_json::json!({
                "game": "gauntlet",
                "seed": seed,
                "total": grade.total(),
                "clean": grade.clean_count(),
                "stageScores": scores,
                "reveals": grade.reveal_lines(&puzzle)
            });
            if Value::Object(structured.clone()) != expected {
                return None;
            }
            (
                numinous_core::GAUNTLET_STAGES,
                scores.to_vec(),
                cleared.to_vec(),
            )
        }
        None => {
            let choices: Vec<String> = puzzle
                .shape
                .choices
                .iter()
                .map(|choice| format!("{}) {}", choice.letter, choice.title))
                .collect();
            let sky_rows: Vec<Value> = puzzle
                .sky
                .channels
                .iter()
                .map(|channel| {
                    serde_json::json!({
                        "letter": channel.letter.to_string(),
                        "frequency": channel.frequency,
                        "trace": channel.trace
                    })
                })
                .collect();
            let expected = serde_json::json!({
                "game": "gauntlet",
                "seed": seed,
                "stages": numinous_core::GAUNTLET_STAGES,
                "munch": {
                    "rule": puzzle.munch.rule.describe(),
                    "board": numinous_core::board_text(&puzzle.munch)
                },
                "shape": { "art": puzzle.shape.art, "choices": choices },
                "sky": sky_rows,
                "bomb": { "clue": puzzle.bomb_hint() }
            });
            if Value::Object(structured.clone()) != expected {
                return None;
            }
            (0_usize, Vec::new(), Vec::new())
        }
    };

    let play = crate::play::GauntletPlay {
        seed,
        stage,
        munch: crate::play::MunchPlay {
            board: puzzle.munch.clone(),
            seed,
            round: 0,
            cursor: 30,
            bites: std::collections::BTreeSet::new(),
            graded: None,
            bite_flash: None,
        },
        quiz: crate::play::QuizPlay {
            round: puzzle.shape.clone(),
            flash: None,
        },
        scan: puzzle.sky.clone(),
        secret: puzzle.bomb_code().to_vec(),
        wire: String::new(),
        wire_lines: Vec::new(),
        scores,
        cleared,
        message: String::new(),
    };
    Some(GauntletGameReplay {
        seed,
        play,
        rooms: numinous_core::all_rooms(),
    })
}

fn parse_studio_replay(
    arguments: &Map<String, Value>,
    result: &Map<String, Value>,
) -> Option<StudioReplay> {
    if arguments.keys().any(|key| {
        !matches!(
            key.as_str(),
            "expr" | "xmin" | "xmax" | "a" | "recipe" | "seed" | "auto_step" | "list_recipes"
        )
    }) {
        return None;
    }
    // Listing the bank is not a curve replay.
    if arguments.get("list_recipes").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    if result.get("isError").and_then(Value::as_bool) != Some(false) {
        return None;
    }
    let blocks = result.get("content")?.as_array()?;
    if blocks.len() != 1 {
        return None;
    }
    let block = blocks.first()?.as_object()?;
    if block.len() != 2 || block.get("type").and_then(Value::as_str) != Some("text") {
        return None;
    }
    let result_text = block.get("text")?.as_str()?;

    let has_expr = arguments.get("expr").and_then(Value::as_str).is_some();
    let has_recipe = arguments.get("recipe").is_some();
    let has_seed = arguments.get("seed").is_some();
    let mode_count = usize::from(has_expr) + usize::from(has_recipe) + usize::from(has_seed);
    if mode_count != 1 {
        return None;
    }
    if arguments.get("auto_step").is_some() && !has_seed {
        return None;
    }

    let (source, discovery) = if has_expr {
        (
            arguments.get("expr")?.as_str()?.to_string(),
            "manual".to_string(),
        )
    } else if has_recipe {
        let index = arguments.get("recipe")?.as_u64()?;
        (
            numinous_core::studio_recipe(index).to_string(),
            "recipe".to_string(),
        )
    } else {
        let seed = arguments.get("seed")?.as_u64()?;
        let step = match arguments.get("auto_step") {
            None => 0,
            Some(value) => value.as_u64()?,
        };
        let discovery = if arguments.get("auto_step").is_some() {
            "auto"
        } else {
            "random"
        };
        (
            numinous_core::studio_auto_recipe(seed, step).to_string(),
            discovery.to_string(),
        )
    };
    if source.chars().count() > numinous_core::MAX_STUDIO_SOURCE_CHARS {
        return None;
    }
    let expression = numinous_core::parse(&source).ok()?;
    let xmin = optional_finite(arguments.get("xmin"), -std::f64::consts::TAU)?;
    let xmax = optional_finite(arguments.get("xmax"), std::f64::consts::TAU)?;
    let parameter = optional_finite(arguments.get("a"), 1.0)?;
    let span = xmax - xmin;
    if xmax <= xmin || !span.is_finite() {
        return None;
    }
    let (plot, expected_ymin, expected_ymax) =
        numinous_core::plot_text(&source, xmin, xmax, parameter, 72, 26).ok()?;
    let expected_result = format!(
        "y = {source}    x in [{xmin:.3}, {xmax:.3}]    y in [{expected_ymin:.3}, {expected_ymax:.3}]\nDiscovery: {discovery}\n\n{plot}"
    );
    let expected_next_args = serde_json::json!({
        "a": parameter,
        "expr": source,
        "xmax": xmax,
        "xmin": xmin,
    });
    let expected_with_next = serde_json::to_string(&expected_next_args)
        .ok()
        .map(|encoded| format!("{expected_result}\n\nNext: save_creation {encoded}"));
    if result_text != expected_result && expected_with_next.as_deref() != Some(result_text) {
        return None;
    }
    // Prefer structured discovery when present; require exact agreement with the curve.
    if let Some(structured) = result.get("structuredContent").and_then(Value::as_object) {
        if result.len() != 3 {
            return None;
        }
        if structured.get("valid").and_then(Value::as_bool) != Some(true) {
            return None;
        }
        if structured.get("expression").and_then(Value::as_str) != Some(source.as_str()) {
            return None;
        }
        if structured.get("discovery").and_then(Value::as_str) != Some(discovery.as_str()) {
            return None;
        }
        if structured.get("plot").and_then(Value::as_str) != Some(plot.as_str()) {
            return None;
        }
    } else if result.len() != 2 {
        return None;
    }
    let (ymin, ymax) = crate::studio_render::curve_range(72, xmin, xmax, |x| {
        Some(numinous_core::eval(&expression, x, parameter))
    })?;
    if (ymin, ymax) != (expected_ymin, expected_ymax) {
        return None;
    }
    Some(StudioReplay {
        source,
        expression,
        xmin,
        xmax,
        parameter,
        ymin,
        ymax,
    })
}

fn optional_finite(value: Option<&Value>, default: f64) -> Option<f64> {
    let value = match value {
        Some(value) => value.as_f64()?,
        None => default,
    };
    value.is_finite().then_some(value)
}

fn valid_optional_dimension(value: Option<&Value>, maximum: u64) -> bool {
    value.is_none_or(|value| {
        value
            .as_u64()
            .is_some_and(|size| (1..=maximum).contains(&size))
    })
}

fn optional_unit(value: Option<&Value>, default: f64, inclusive_one: bool) -> Option<f64> {
    let value = match value {
        Some(value) => value.as_f64()?,
        None => default,
    };
    let in_range = if inclusive_one {
        (0.0..=1.0).contains(&value)
    } else {
        (0.0..1.0).contains(&value)
    };
    (value.is_finite() && in_range).then_some(value)
}

fn parse_room_pokes(value: Option<&Value>) -> Option<Vec<(f64, f64)>> {
    let Some(value) = value else {
        return Some(Vec::new());
    };
    let points = value.as_array()?;
    if points.len() > numinous_core::MAX_ROOM_POKES {
        return None;
    }
    points
        .iter()
        .map(|point| {
            let pair = point.as_array()?;
            if pair.len() != 2 {
                return None;
            }
            let x = optional_unit(pair.first(), 0.0, true)?;
            let y = optional_unit(pair.get(1), 0.0, true)?;
            Some((x, y))
        })
        .collect()
}

fn parse_room_gesture(value: Option<&Value>) -> Option<Vec<RoomInput>> {
    let Some(value) = value else {
        return Some(Vec::new());
    };
    let events = value.as_array()?;
    if events.len() > numinous_core::MAX_ROOM_INPUTS {
        return None;
    }
    events
        .iter()
        .map(|event| {
            let fields = event.as_object()?;
            let kind = fields.get("kind")?.as_str()?;
            if kind == "cancel" {
                return (fields.len() == 1).then_some(RoomInput::PointerCancel);
            }
            if kind == "key" {
                if fields.len() != 2
                    || fields
                        .keys()
                        .any(|key| !matches!(key.as_str(), "kind" | "ch"))
                {
                    return None;
                }
                let text = fields.get("ch")?.as_str()?;
                let mut chars = text.chars();
                let ch = chars.next()?;
                if chars.next().is_some() || !(ch.is_ascii_graphic() || ch == ' ') {
                    return None;
                }
                return Some(RoomInput::Key { ch });
            }
            if !matches!(kind, "down" | "move" | "up")
                || fields.len() != 4
                || fields
                    .keys()
                    .any(|key| !matches!(key.as_str(), "kind" | "x" | "y" | "t"))
            {
                return None;
            }
            let x = optional_unit(fields.get("x"), 0.0, true)?;
            let y = optional_unit(fields.get("y"), 0.0, true)?;
            let t = optional_unit(fields.get("t"), 0.0, true)?;
            match kind {
                "down" => Some(RoomInput::PointerDown { x, y, t }),
                "move" => Some(RoomInput::PointerMove { x, y, t }),
                "up" => Some(RoomInput::PointerUp { x, y, t }),
                _ => None,
            }
        })
        .collect()
}

fn draw_native_replay_chrome(
    raster: &mut Raster,
    snapshot: &ViewerSnapshot,
    replay: &NativeReplay,
    input_mode: ViewerInputMode,
    width: usize,
    height: usize,
) {
    let top_height = height.min(31);
    let footer_top = height.saturating_sub(13);
    raster.dim_rows(0, top_height as i32, 12);
    raster.dim_rows(footer_top as i32, height as i32, 12);
    let event_number = snapshot.selected_index.map_or(0, |index| index + 1);
    let sequence = snapshot
        .event
        .as_ref()
        .map_or(0, |event| event.public_sequence);
    let display_state = if snapshot.display_paused {
        "DISPLAY PAUSED / "
    } else {
        ""
    };
    let heading = format!(
        "WATCH AGENT / {}{} / EVENT {} OF {} / PUBLIC SEQUENCE {}",
        display_state,
        snapshot.status.label(),
        event_number,
        snapshot.event_count,
        sequence
    );
    let detail = replay.detail();
    numinous_core::draw_text(raster, &heading, 6, 3, 1, '#');
    numinous_core::draw_text(raster, &detail, 6, 12, 1, '#');
    numinous_core::draw_text(
        raster,
        "PRIVATE ACTIVITY IS NEVER REPRESENTED",
        6,
        21,
        1,
        '#',
    );
    let controls = match input_mode.controller_copy() {
        None => "LEFT/RIGHT EVENT   SPACE PAUSE   ESC CLOSE   TEXT EVENTS USE UP/DOWN AND A/D"
            .to_string(),
        Some(copy) => format!(
            "{} EVENT   {} PAUSE DISPLAY   {} CLOSE   TEXT USE {} AND {}/{}",
            copy.direction_summary(),
            copy.token(Control::Pause),
            copy.token(Control::Back),
            copy.direction_summary(),
            copy.action_token(ControllerAction::PreviousRoom),
            copy.action_token(ControllerAction::NextRoom)
        ),
    };
    numinous_core::draw_text(
        raster,
        &controls,
        6,
        footer_top.saturating_add(3) as i32,
        1,
        '#',
    );
    if width > 0 && height > 0 {
        raster.line(0, 0, width.saturating_sub(1) as i32, 0, '-');
        raster.line(
            0,
            height.saturating_sub(1) as i32,
            width.saturating_sub(1) as i32,
            height.saturating_sub(1) as i32,
            '-',
        );
    }
}

fn single_line(text: &str, maximum_chars: usize) -> String {
    text.chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .take(maximum_chars)
        .collect()
}

impl Drop for SessionViewer {
    fn drop(&mut self) {
        self.close();
    }
}

/// A sanitized failure to create the local session viewer listener.
#[derive(Debug)]
pub struct ViewerOpenError(ViewerOpenErrorKind);

#[derive(Debug)]
enum ViewerOpenErrorKind {
    Io(io::ErrorKind),
    Pairing(numinous_broadcast::PairingError),
    InvalidLocalEndpoint,
    Compatibility,
    Clock,
}

impl From<io::Error> for ViewerOpenError {
    fn from(error: io::Error) -> Self {
        Self(ViewerOpenErrorKind::Io(error.kind()))
    }
}

impl From<numinous_broadcast::PairingError> for ViewerOpenError {
    fn from(error: numinous_broadcast::PairingError) -> Self {
        Self(ViewerOpenErrorKind::Pairing(error))
    }
}

impl fmt::Display for ViewerOpenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            ViewerOpenErrorKind::Io(kind) => {
                write!(formatter, "local viewer I/O failed: {kind:?}")
            }
            ViewerOpenErrorKind::Pairing(error) => {
                write!(formatter, "local viewer pairing failed: {error}")
            }
            ViewerOpenErrorKind::InvalidLocalEndpoint => {
                formatter.write_str("invalid local viewer endpoint")
            }
            ViewerOpenErrorKind::Compatibility => {
                formatter.write_str("viewer compatibility is unavailable")
            }
            ViewerOpenErrorKind::Clock => {
                formatter.write_str("viewer pairing deadline is unavailable")
            }
        }
    }
}

impl Error for ViewerOpenError {}

fn listener_worker(
    listener: TcpListener,
    mut gate: PairingGate,
    compatibility: numinous_broadcast::Compatibility,
    deadline: Instant,
    shared: &Arc<Mutex<SharedState>>,
    control: &Arc<WorkerControl>,
) {
    loop {
        if control.is_cancelled() {
            return;
        }
        if Instant::now() >= deadline {
            set_terminal_status(shared, ViewerStatus::PairingExpired);
            return;
        }
        match listener.accept() {
            Ok((stream, peer)) => {
                if !peer.ip().is_loopback()
                    || stream.set_nonblocking(false).is_err()
                    || control.install(&stream).is_err()
                {
                    control.clear_stream();
                    continue;
                }
                match handshake(stream, &mut gate, &compatibility, shared, control) {
                    HandshakeOutcome::Accepted(stream, session_id, epoch) => {
                        receive_stream(stream, session_id, epoch, compatibility, shared, control);
                        control.clear_stream();
                        return;
                    }
                    HandshakeOutcome::Expired => {
                        set_terminal_status(shared, ViewerStatus::PairingExpired);
                        control.clear_stream();
                        return;
                    }
                    HandshakeOutcome::Rejected => {
                        control.clear_stream();
                        if gate.is_revoked() {
                            gate.revoke();
                            set_terminal_status(shared, ViewerStatus::PairingRejected);
                            return;
                        }
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(ACCEPT_POLL);
            }
            Err(_) => {
                set_terminal_status(shared, ViewerStatus::Disconnected);
                return;
            }
        }
    }
}

enum HandshakeOutcome {
    Accepted(TcpStream, numinous_broadcast::SessionId, u64),
    Rejected,
    Expired,
}

fn handshake(
    stream: TcpStream,
    gate: &mut PairingGate,
    compatibility: &numinous_broadcast::Compatibility,
    shared: &Arc<Mutex<SharedState>>,
    control: &Arc<WorkerControl>,
) -> HandshakeOutcome {
    if configure_handshake_stream(&stream).is_err() {
        return HandshakeOutcome::Rejected;
    }
    let proof = numinous_broadcast::read_handshake_hello_stream(&stream)
        .ok()
        .and_then(|hello| gate.host_proof(&hello).ok());
    let Some(proof) = proof else {
        return HandshakeOutcome::Rejected;
    };
    if write_handshake_proof_stream(&stream, &proof).is_err() {
        return HandshakeOutcome::Rejected;
    }
    let request = match read_handshake_request_stream(&stream) {
        Ok(request) => request,
        Err(_) => {
            let _ = write_handshake_response_stream(&stream, &HandshakeResponse::Rejected);
            return HandshakeOutcome::Rejected;
        }
    };
    match gate.verify(&request, SystemTime::now()) {
        PairingVerdict::Accepted { session_id } => {
            let consent = ConsentMachine::new(session_id, compatibility.clone());
            if consent.begin_awaiting().is_err() {
                return HandshakeOutcome::Rejected;
            }
            let epoch = match consent.allow() {
                Ok(epoch) => epoch,
                Err(_) => return HandshakeOutcome::Rejected,
            };
            let response = HandshakeResponse::Accepted {
                session_id,
                consent_epoch: epoch,
                compatibility: compatibility.clone(),
            };
            if write_handshake_response_stream(&stream, &response).is_err()
                || configure_public_stream(&stream).is_err()
                || control.is_cancelled()
            {
                return HandshakeOutcome::Rejected;
            }
            let mut state = lock(shared);
            state.status = ViewerStatus::Live;
            state.pairing_code = None;
            HandshakeOutcome::Accepted(stream, session_id, epoch)
        }
        PairingVerdict::Rejected { .. } => {
            let _ = write_handshake_response_stream(&stream, &HandshakeResponse::Rejected);
            HandshakeOutcome::Rejected
        }
        PairingVerdict::Expired => {
            let _ = write_handshake_response_stream(&stream, &HandshakeResponse::Rejected);
            HandshakeOutcome::Expired
        }
        PairingVerdict::Revoked => {
            let _ = write_handshake_response_stream(&stream, &HandshakeResponse::Rejected);
            HandshakeOutcome::Rejected
        }
    }
}

fn receive_stream(
    stream: TcpStream,
    session_id: numinous_broadcast::SessionId,
    epoch: u64,
    compatibility: numinous_broadcast::Compatibility,
    shared: &Arc<Mutex<SharedState>>,
    control: &Arc<WorkerControl>,
) {
    let mut receiver = PublicReceiver::new(session_id, compatibility, epoch);
    let mut reader = BufReader::new(stream);
    loop {
        let message = match read_public_message::<_, PublicToolEvent>(&mut reader) {
            Ok(message) => message,
            Err(_) if control.is_cancelled() => return,
            Err(error) => {
                lock(shared).status = status_for_frame_error(&error);
                return;
            }
        };
        match receiver.receive(message) {
            Ok(ReceiveOutcome::Event(envelope)) => {
                if lock(shared).retain(&envelope).is_err() {
                    lock(shared).status = ViewerStatus::ProtocolRejected;
                    return;
                }
            }
            Ok(ReceiveOutcome::Control(ControlMarker::Paused)) => {
                lock(shared).status = ViewerStatus::GuestPaused;
            }
            Ok(ReceiveOutcome::Control(ControlMarker::Resumed)) => {
                lock(shared).status = ViewerStatus::Live;
            }
            Ok(ReceiveOutcome::Control(ControlMarker::Stopped)) => {
                lock(shared).status = ViewerStatus::GuestStopped;
                return;
            }
            Err(_) => {
                lock(shared).status = ViewerStatus::ProtocolRejected;
                return;
            }
        }
    }
}

fn status_for_frame_error(error: &FrameError) -> ViewerStatus {
    match error {
        FrameError::Io(_) | FrameError::Truncated => ViewerStatus::Disconnected,
        FrameError::Empty
        | FrameError::TooLarge { .. }
        | FrameError::TooDeep { .. }
        | FrameError::InvalidJson => ViewerStatus::ProtocolRejected,
    }
}

fn layout_lines(
    snapshot: &ViewerSnapshot,
    input_mode: ViewerInputMode,
    width: usize,
    height: usize,
    scroll: usize,
    column: usize,
) -> (Vec<String>, i32, i32) {
    for scale in (1..=2).rev() {
        let columns = ((width as i32 - 20) / (6 * scale)).max(12) as usize;
        let rows = (height.saturating_sub(12) as i32 / (9 * scale)).max(4) as usize;
        let lines = semantic_lines(snapshot, input_mode, columns, rows, scroll, column);
        if lines.len() <= rows {
            return (lines, scale, 9);
        }
    }
    let columns = ((width as i32 - 20) / 6).max(12) as usize;
    let rows = (height.saturating_sub(12) / 9).max(4);
    let mut lines = semantic_lines(snapshot, input_mode, columns, rows, scroll, column);
    lines.truncate(rows);
    (lines, 1, 9)
}

fn semantic_lines(
    snapshot: &ViewerSnapshot,
    input_mode: ViewerInputMode,
    columns: usize,
    rows: usize,
    scroll: usize,
    column: usize,
) -> Vec<String> {
    let mut fixed = vec![
        "WATCH AGENT".to_string(),
        snapshot.status.label().to_string(),
        "PRIVATE ACTIVITY IS NEVER REPRESENTED".to_string(),
    ];
    let mut body = Vec::new();
    if let Some(code) = &snapshot.pairing_code {
        fixed.push(String::new());
        fixed.push("SHARE THIS ONE-USE CODE ONLY WITH THE MCP PLAYER YOU CHOOSE".to_string());
        body.push(code.clone());
        body.push(String::new());
        body.push("THE PLAYER MUST CALL BROADCAST_SESSION START".to_string());
    } else if let Some(event) = &snapshot.event {
        fixed.push(format!(
            "EVENT {} OF {}   PUBLIC SEQUENCE {}{}",
            snapshot.selected_index.map_or(0, |index| index + 1),
            snapshot.event_count,
            event.public_sequence,
            if snapshot.display_paused {
                "   DISPLAY PAUSED"
            } else {
                ""
            }
        ));
        fixed.push(format!(
            "ACTION {}",
            event
                .event
                .tool
                .name()
                .replace('_', " ")
                .to_ascii_uppercase()
        ));
        if let Some(skipped) = event.skipped {
            fixed.push(format!(
                "PRODUCER GAP {} THROUGH {}",
                skipped.first, skipped.last
            ));
        }
        if snapshot.retention_dropped > 0 {
            fixed.push(format!(
                "LOCAL RING RETIRED {} OLDER EVENTS",
                snapshot.retention_dropped
            ));
        }
        body.push(format!(
            "INPUT {}",
            compact_json_object(&event.event.arguments)
        ));
        body.push(String::new());
        body.push("PUBLIC RESULT TEXT".to_string());
        body.extend(public_result_lines(&event.event.result));
    } else {
        body.push(String::new());
        body.push(match snapshot.status {
            ViewerStatus::Live | ViewerStatus::GuestPaused => {
                "CONNECTED. WAITING FOR THE FIRST PUBLIC ACTION".to_string()
            }
            _ => "NO PUBLIC ACTIONS RETAINED".to_string(),
        });
    }

    let controls = match input_mode.controller_copy() {
        None => "LEFT/RIGHT EVENT   UP/DOWN RESULT   A/D PAN   SPACE PAUSE   ESC CLOSE".to_string(),
        Some(copy) => format!(
            "{} EVENT/RESULT   {}/{} PAN   {} PAUSE DISPLAY   {} CLOSE",
            copy.direction_summary(),
            copy.action_token(ControllerAction::PreviousRoom),
            copy.action_token(ControllerAction::NextRoom),
            copy.token(Control::Pause),
            copy.token(Control::Back)
        ),
    };
    let footer = vec![String::new(), controls];
    let body_width = body
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    let body_column = column.min(body_width.saturating_sub(columns));
    if body_width > columns {
        fixed.push(format!(
            "RESULT COLUMNS {} THROUGH {} OF {}",
            body_column + 1,
            (body_column + columns).min(body_width),
            body_width
        ));
    }
    let mut wrapped_fixed = wrap_fixed_lines(&fixed, columns);
    let visible_body = viewport_lines(&body, columns, body_column);
    let wrapped_footer = wrap_fixed_lines(&footer, columns);
    let reserved = wrapped_fixed.len().saturating_add(wrapped_footer.len());
    let body_room = rows.saturating_sub(reserved);
    let max_start = visible_body.len().saturating_sub(body_room);
    let start = scroll.min(max_start);
    let end = start.saturating_add(body_room).min(visible_body.len());
    wrapped_fixed.extend_from_slice(&visible_body[start..end]);
    wrapped_fixed.extend(wrapped_footer);
    wrapped_fixed
}

fn wrap_fixed_lines(lines: &[String], columns: usize) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| {
            if line.is_empty() {
                vec![String::new()]
            } else {
                numinous_core::wrap_text(line, columns)
            }
        })
        .collect()
}

fn viewport_lines(lines: &[String], columns: usize, column: usize) -> Vec<String> {
    lines
        .iter()
        .map(|line| line.chars().skip(column).take(columns.max(1)).collect())
        .collect()
}

fn compact_json_object(object: &Map<String, Value>) -> String {
    serde_json::to_string(object).unwrap_or_else(|_| "{}".to_string())
}

fn public_result_lines(result: &Map<String, Value>) -> Vec<String> {
    let text: Vec<String> = result
        .get("content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|block| block.get("text").and_then(Value::as_str))
        .flat_map(|text| text.lines().map(str::to_string))
        .collect();
    if text.is_empty() {
        vec![compact_json_object(result)]
    } else {
        text
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn set_terminal_status(shared: &Mutex<SharedState>, status: ViewerStatus) {
    let mut state = lock(shared);
    state.status = status;
    state.pairing_code = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    use numinous_broadcast::{
        PairingCode, PairingError, PublicTool, SequenceRange, WireMessage, read_handshake_proof,
        read_handshake_response, write_handshake_request, write_public_message,
    };
    use std::io::Write;

    fn fixture(sequence: u64, text: &str) -> EventEnvelope<PublicToolEvent> {
        let compatibility = numinous_compatibility().expect("compatibility");
        let event = PublicToolEvent::new(
            PublicTool::PlayRoom,
            &serde_json::json!({"room": "times-tables", "phase": 0.0}),
            &serde_json::json!({"content": [{"type": "text", "text": text}]}),
        )
        .expect("public event");
        EventEnvelope {
            session_id: numinous_broadcast::SessionId::generate().expect("session"),
            consent_epoch: 2,
            public_sequence: sequence,
            skipped: None,
            compatibility,
            event,
        }
    }

    fn replay_fixture(sequence: u64, arguments: Value) -> EventEnvelope<PublicToolEvent> {
        let event = PublicToolEvent::new(
            PublicTool::PlayRoom,
            &arguments,
            &serde_json::json!({"content": [{"type": "text", "text": "PUBLIC RESULT"}]}),
        )
        .expect("public replay event");
        EventEnvelope {
            session_id: numinous_broadcast::SessionId::generate().expect("session"),
            consent_epoch: 2,
            public_sequence: sequence,
            skipped: None,
            compatibility: numinous_compatibility().expect("compatibility"),
            event,
        }
    }

    fn studio_fixture(
        sequence: u64,
        arguments: Value,
        result: Value,
    ) -> EventEnvelope<PublicToolEvent> {
        let event = PublicToolEvent::new(PublicTool::PlotExpression, &arguments, &result)
            .expect("public Studio event");
        EventEnvelope {
            session_id: numinous_broadcast::SessionId::generate().expect("session"),
            consent_epoch: 2,
            public_sequence: sequence,
            skipped: None,
            compatibility: numinous_compatibility().expect("compatibility"),
            event,
        }
    }

    fn nim_fixture(
        sequence: u64,
        arguments: Value,
        result: Value,
    ) -> EventEnvelope<PublicToolEvent> {
        let event =
            PublicToolEvent::new(PublicTool::Nim, &arguments, &result).expect("public Nim event");
        EventEnvelope {
            session_id: numinous_broadcast::SessionId::generate().expect("session"),
            consent_epoch: 2,
            public_sequence: sequence,
            skipped: None,
            compatibility: numinous_compatibility().expect("compatibility"),
            event,
        }
    }

    fn studio_result(source: &str, xmin: f64, xmax: f64, parameter: f64) -> Value {
        let (plot, ymin, ymax) = numinous_core::plot_text(source, xmin, xmax, parameter, 72, 26)
            .expect("valid Studio fixture");
        serde_json::json!({
            "content": [{
                "type": "text",
                "text": format!(
                    "y = {source}    x in [{xmin:.3}, {xmax:.3}]    y in [{ymin:.3}, {ymax:.3}]\nDiscovery: manual\n\n{plot}"
                )
            }],
            "structuredContent": {
                "expression": source,
                "discovery": "manual",
                "recipeIndex": null,
                "recipeCount": numinous_core::studio_recipe_count(),
                "a": parameter,
                "xmin": xmin,
                "xmax": xmax,
                "ymin": ymin,
                "ymax": ymax,
                "valid": true,
                "plot": plot
            },
            "isError": false
        })
    }

    fn cached_render_count(viewer: &SessionViewer) -> usize {
        viewer
            .cached_replay
            .as_ref()
            .and_then(|cached| cached.1.as_ref())
            .map_or(0, |replay| replay.render_count.get())
    }

    fn wait_until(mut condition: impl FnMut() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(2);
        while !condition() {
            assert!(Instant::now() < deadline, "condition timed out");
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn nim_history_for(
        seed: u64,
        winner: numinous_core::nim::NimWinner,
    ) -> Vec<numinous_core::nim::NimTurn> {
        fn search(
            seed: u64,
            turns: Vec<numinous_core::nim::NimTurn>,
            winner: numinous_core::nim::NimWinner,
        ) -> Option<Vec<numinous_core::nim::NimTurn>> {
            let replay = numinous_core::nim::replay(seed, &turns).ok()?;
            if replay.winner == Some(winner) {
                return Some(turns);
            }
            if replay.winner.is_some() {
                return None;
            }
            for (heap, count) in replay.heaps.iter().copied().enumerate() {
                for take in 1..=count {
                    let mut next = turns.clone();
                    next.push(numinous_core::nim::NimTurn { heap, take });
                    if let Some(found) = search(seed, next, winner) {
                        return Some(found);
                    }
                }
            }
            None
        }

        search(seed, Vec::new(), winner).expect("requested Nim outcome is reachable")
    }

    fn connected_pair() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind loopback");
        let endpoint = listener.local_addr().expect("loopback address");
        let connector = thread::spawn(move || TcpStream::connect(endpoint).expect("connect"));
        let (host, _) = listener.accept().expect("accept loopback");
        let guest = connector.join().expect("connector thread");
        (host, guest)
    }

    #[test]
    fn retained_timeline_enforces_event_and_serialized_byte_caps() {
        let mut shared = SharedState::awaiting("code".to_string());
        for sequence in 0..300 {
            shared
                .retain(&fixture(sequence, &format!("frame {sequence}")))
                .expect("retain bounded frame");
        }
        assert_eq!(shared.frames.len(), MAX_RETAINED_EVENTS);
        assert_eq!(shared.frames.front().map(|frame| frame.sequence), Some(44));
        assert_eq!(shared.retention_dropped, 44);
        assert!(shared.retained_bytes <= MAX_RETAINED_BYTES);
        assert_eq!(
            shared.retained_bytes,
            shared
                .frames
                .iter()
                .map(|frame| frame.encoded.len())
                .sum::<usize>()
        );
    }

    #[test]
    fn retained_timeline_retires_oldest_frames_under_byte_pressure() {
        let mut shared = SharedState::awaiting("code".to_string());
        shared
            .retain_with_limits(0, vec![1; 6].into_boxed_slice(), 8, 10)
            .expect("retain first frame");
        shared
            .retain_with_limits(1, vec![2; 6].into_boxed_slice(), 8, 10)
            .expect("retain second frame");

        assert_eq!(shared.frames.len(), 1);
        assert_eq!(shared.frames.front().map(|frame| frame.sequence), Some(1));
        assert_eq!(shared.retained_bytes, 6);
        assert_eq!(shared.retention_dropped, 1);
        assert!(
            shared
                .retain_with_limits(2, vec![3; 11].into_boxed_slice(), 8, 10)
                .is_err()
        );
    }

    #[test]
    fn cancellation_and_stream_install_leave_no_active_stream() {
        for _ in 0..64 {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind loopback");
            let endpoint = listener.local_addr().expect("loopback address");
            let connector = thread::spawn(move || TcpStream::connect(endpoint).expect("connect"));
            let (stream, _) = listener.accept().expect("accept loopback");
            let peer = connector.join().expect("connector thread");
            let control = Arc::new(WorkerControl::new());
            let barrier = Arc::new(std::sync::Barrier::new(3));

            let install_control = Arc::clone(&control);
            let install_barrier = Arc::clone(&barrier);
            let installer = thread::spawn(move || {
                install_barrier.wait();
                install_control.install(&stream)
            });
            let cancel_control = Arc::clone(&control);
            let cancel_barrier = Arc::clone(&barrier);
            let canceller = thread::spawn(move || {
                cancel_barrier.wait();
                cancel_control.cancel();
            });

            barrier.wait();
            let _ = installer.join().expect("installer thread");
            canceller.join().expect("canceller thread");
            assert!(control.is_cancelled());
            assert!(lock(&control.active_stream).is_none());
            drop(peer);
        }
    }

    #[test]
    fn malformed_frames_are_rejected_but_transport_failures_disconnect() {
        for error in [
            FrameError::Empty,
            FrameError::TooLarge { maximum: 1 },
            FrameError::TooDeep { maximum: 1 },
            FrameError::InvalidJson,
        ] {
            assert_eq!(
                status_for_frame_error(&error),
                ViewerStatus::ProtocolRejected
            );
        }
        assert_eq!(
            status_for_frame_error(&FrameError::Truncated),
            ViewerStatus::Disconnected
        );
        assert_eq!(
            status_for_frame_error(&FrameError::Io(io::Error::new(
                io::ErrorKind::ConnectionReset,
                "peer reset",
            ))),
            ViewerStatus::Disconnected
        );
    }

    #[test]
    fn result_viewport_preserves_rows_indentation_and_horizontal_geometry() {
        let lines = vec![
            "    COLUMN A   COLUMN B   COLUMN C".to_string(),
            "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ".to_string(),
        ];

        assert_eq!(
            viewport_lines(&lines, 12, 0),
            vec!["    COLUMN A".to_string(), "0123456789AB".to_string()]
        );
        assert_eq!(
            viewport_lines(&lines, 12, 5),
            vec!["OLUMN A   CO".to_string(), "56789ABCDEFG".to_string()]
        );
        assert_eq!(viewport_lines(&lines, 12, 5).len(), lines.len());
    }

    #[test]
    fn labels_and_open_errors_explain_every_stable_state_without_secrets() {
        for status in [
            ViewerStatus::Closed,
            ViewerStatus::AwaitingGuest,
            ViewerStatus::Live,
            ViewerStatus::GuestPaused,
            ViewerStatus::GuestStopped,
            ViewerStatus::PairingExpired,
            ViewerStatus::PairingRejected,
            ViewerStatus::Disconnected,
            ViewerStatus::ProtocolRejected,
        ] {
            assert!(!status.label().is_empty());
        }

        let io_error = ViewerOpenError::from(io::Error::new(
            io::ErrorKind::AddrInUse,
            "private operating-system detail",
        ));
        assert_eq!(io_error.to_string(), "local viewer I/O failed: AddrInUse");
        assert!(Error::source(&io_error).is_none());

        let pairing_error = ViewerOpenError::from(PairingError::InvalidCode);
        assert_eq!(
            pairing_error.to_string(),
            "local viewer pairing failed: invalid pairing code"
        );
        assert!(Error::source(&pairing_error).is_none());

        for (error, expected) in [
            (
                ViewerOpenError(ViewerOpenErrorKind::InvalidLocalEndpoint),
                "invalid local viewer endpoint",
            ),
            (
                ViewerOpenError(ViewerOpenErrorKind::Compatibility),
                "viewer compatibility is unavailable",
            ),
            (
                ViewerOpenError(ViewerOpenErrorKind::Clock),
                "viewer pairing deadline is unavailable",
            ),
        ] {
            assert_eq!(error.to_string(), expected);
            assert!(Error::source(&error).is_none());
        }
    }

    #[test]
    fn drawing_covers_pairing_live_retained_and_compact_viewer_states() {
        let mut viewer = SessionViewer::default();
        let closed = viewer.draw(900, 700, ViewerInputMode::KeyboardMouse);
        assert_eq!((closed.width(), closed.height()), (900, 700));
        assert!(closed.lit_count() > 0);

        {
            let mut shared = lock(&viewer.shared);
            shared.status = ViewerStatus::AwaitingGuest;
            shared.pairing_code = Some("PAIRING-CODE-WITH-A-LONG-LOCAL-CAPABILITY".to_string());
        }
        let pairing = viewer.draw(180, 90, ViewerInputMode::Controller);
        assert_eq!((pairing.width(), pairing.height()), (180, 90));
        assert!(pairing.lit_count() > 0);

        let mut event = fixture(
            7,
            &format!(
                "    FIXED COLUMN A      FIXED COLUMN B      FIXED COLUMN C\n{}",
                "0123456789".repeat(12)
            ),
        );
        event.skipped = Some(SequenceRange { first: 0, last: 6 });
        {
            let mut shared = lock(&viewer.shared);
            shared.status = ViewerStatus::GuestPaused;
            shared.pairing_code = None;
            shared.retention_dropped = 3;
            shared.retain(&event).expect("retain display event");
        }
        viewer.follow_live = false;
        viewer.selected_sequence = Some(999);
        viewer.scroll_result(4);
        viewer.pan_result(20);
        assert_eq!((viewer.result_scroll, viewer.result_column), (4, 20));
        let retained = viewer.draw(240, 140, ViewerInputMode::Controller);
        assert_eq!((retained.width(), retained.height()), (240, 140));
        assert!(retained.lit_count() > 0);
        let cached = viewer.draw(240, 140, ViewerInputMode::KeyboardMouse);
        assert!(cached.lit_count() > 0);

        let live_waiting = ViewerSnapshot {
            status: ViewerStatus::Live,
            pairing_code: None,
            event: None,
            selected_index: None,
            event_count: 0,
            retention_dropped: 0,
            display_paused: false,
        };
        let (large, scale, _) = layout_lines(
            &live_waiting,
            ViewerInputMode::KeyboardMouse,
            900,
            700,
            0,
            0,
        );
        assert_eq!(scale, 2);
        assert!(
            large
                .iter()
                .any(|line| line.contains("WAITING FOR THE FIRST"))
        );
        let (compact, scale, _) =
            layout_lines(&live_waiting, ViewerInputMode::Controller, 80, 30, 0, 0);
        assert_eq!(scale, 1);
        assert!(!compact.is_empty());
        assert_eq!(public_result_lines(&Map::new()), ["{}".to_string()]);
    }

    #[test]
    fn native_times_tables_replay_matches_the_core_room_frame() {
        let arguments = serde_json::json!({
            "id": "times-tables",
            "t": 0.81,
            "width": 40,
            "height": 20,
            "variation": 42,
            "pokes": [[0.375, 0.5]]
        });
        let replay = parse_room_replay(arguments.as_object().expect("arguments"))
            .expect("valid native replay");
        let actual = replay.render(320, 180);

        let room = numinous_core::room_by_id_with("times-tables", 42).expect("times tables");
        let inputs = numinous_core::inputs_from_pokes(&[(0.375, 0.5)], 0.81);
        let mut expected = Raster::with_accent(320, 180, room.meta().accent);
        room.render_input(&mut expected, 0.81, &inputs);

        assert_eq!(actual.to_rgba(), expected.to_rgba());
        assert_eq!(
            replay.status().as_deref(),
            Some("K 5.00  CLOSED  4 LOBES  FOUND")
        );
    }

    #[test]
    fn native_room_replay_revalidates_every_bounded_input() {
        let too_many_pokes: Vec<_> = (0..=numinous_core::MAX_ROOM_POKES)
            .map(|_| serde_json::json!([0.5, 0.5]))
            .collect();
        for invalid in [
            serde_json::json!({"t": 0.25}),
            serde_json::json!({"id": "times-tables", "t": 1.0}),
            serde_json::json!({"id": "times-tables", "from_t": 0.2}),
            serde_json::json!({"id": "times-tables", "from_t": 1.0, "t": 0.5}),
            serde_json::json!({
                "id": "times-tables", "from_t": 0.2, "t": 0.5,
                "width": 73, "height": 32
            }),
            serde_json::json!({"id": "times-tables", "width": 0}),
            serde_json::json!({"id": "times-tables", "height": 257}),
            serde_json::json!({"id": "not-a-room"}),
            serde_json::json!({"id": "times-tables", "private": "not declared"}),
            serde_json::json!({
                "id": "times-tables", "from_t": 0.2, "t": 0.5,
                "place_wager": "mandelbrot", "aha_summon": true
            }),
            serde_json::json!({"id": "times-tables", "pokes": too_many_pokes}),
            serde_json::json!({
                "id": "times-tables",
                "pokes": [[0.5, 0.5]],
                "gesture": [{"kind": "cancel"}]
            }),
            serde_json::json!({
                "id": "times-tables",
                "gesture": [{"kind": "move", "x": 0.5, "y": 0.5, "t": 0.2, "extra": 1}]
            }),
        ] {
            assert!(
                parse_room_replay(invalid.as_object().expect("arguments")).is_none(),
                "accepted malformed replay: {invalid}"
            );
        }

        let gesture = serde_json::json!({
            "id": "times-tables",
            "t": 0.5,
            "gesture": [
                {"kind": "down", "x": 0.25, "y": 0.5, "t": 0.4},
                {"kind": "move", "x": 0.375, "y": 0.5, "t": 0.5},
                {"kind": "up", "x": 0.375, "y": 0.5, "t": 0.5},
                {"kind": "cancel"}
            ]
        });
        assert!(parse_room_replay(gesture.as_object().expect("arguments")).is_some());

        let temporal = serde_json::json!({
            "id": "times-tables", "from_t": 0.2, "t": 0.5,
            "width": 72, "height": 32
        });
        let replay = parse_room_replay(temporal.as_object().expect("arguments"))
            .expect("bounded temporal action replays its destination natively");
        assert_eq!(replay.phase, 0.5);
    }

    #[test]
    fn native_studio_replay_requires_an_exact_successful_finite_plot() {
        let source = "sin(3*x) + x/2";
        let success = studio_result(source, -2.0, 3.0, 0.5);
        let valid = PublicToolEvent::new(
            PublicTool::PlotExpression,
            &serde_json::json!({
                "expr": source, "xmin": -2.0, "xmax": 3.0, "a": 0.5
            }),
            &success,
        )
        .expect("valid public event");
        let replay = parse_native_replay(&valid).expect("valid native Studio replay");
        assert!(matches!(replay.kind, NativeReplayKind::Studio(_)));
        let frame = replay.render(320, 180);
        assert!(frame.lit_count() > 100);
        assert!(replay.detail().contains("SIN(3*X) + X/2"));

        let too_long = "x".repeat(numinous_core::MAX_STUDIO_SOURCE_CHARS + 1);
        for arguments in [
            serde_json::json!({}),
            serde_json::json!({"expr": 7}),
            serde_json::json!({"expr": "x", "private": true}),
            serde_json::json!({"expr": "x", "a": "2"}),
            serde_json::json!({"expr": "x", "xmin": null}),
            serde_json::json!({"expr": "sin("}),
            serde_json::json!({"expr": "x", "xmin": 1.0, "xmax": 1.0}),
            serde_json::json!({"expr": "x", "xmin": -1.0e308, "xmax": 1.0e308}),
            serde_json::json!({"expr": "sqrt(-1)"}),
            serde_json::json!({"expr": too_long}),
        ] {
            let event = PublicToolEvent::new(PublicTool::PlotExpression, &arguments, &success)
                .expect("public event envelope");
            assert!(
                parse_native_replay(&event).is_none(),
                "accepted malformed Studio replay: {arguments}"
            );
        }

        for result in [
            serde_json::json!({}),
            serde_json::json!({"content": [{"text": "missing type"}]}),
            serde_json::json!({"content": [{"type": "image", "text": "wrong type"}]}),
            serde_json::json!({"isError": true, "content": [{"text": "bad"}]}),
            serde_json::json!({"isError": "false", "content": [{"text": "bad"}]}),
            serde_json::json!({
                "isError": false,
                "content": [{"type": "text", "text": "forged result"}]
            }),
        ] {
            let event = PublicToolEvent::new(
                PublicTool::PlotExpression,
                &serde_json::json!({"expr": "x"}),
                &result,
            )
            .expect("public event envelope");
            assert!(parse_native_replay(&event).is_none());
        }
    }

    #[test]
    fn studio_native_body_uses_the_shared_cache_and_invalid_actions_fall_back() {
        let mut viewer = SessionViewer::default();
        let source = "sin(a*x) + x/3";
        let success = studio_result(source, -std::f64::consts::TAU, std::f64::consts::TAU, 2.0);
        {
            let mut shared = lock(&viewer.shared);
            shared.status = ViewerStatus::Live;
            shared
                .retain(&studio_fixture(
                    0,
                    serde_json::json!({"expr": source, "a": 2.0}),
                    success.clone(),
                ))
                .expect("retain valid Studio event");
        }
        let first = viewer.draw(320, 180, ViewerInputMode::KeyboardMouse);
        assert!(first.lit_count() > 100);
        assert_eq!(cached_render_count(&viewer), 1);
        let repeated = viewer.draw(320, 180, ViewerInputMode::Controller);
        assert_eq!(cached_render_count(&viewer), 1);
        assert_ne!(
            first.to_rgba(),
            repeated.to_rgba(),
            "dynamic chrome updates"
        );
        let resized = viewer.draw(400, 200, ViewerInputMode::KeyboardMouse);
        assert_eq!((resized.width(), resized.height()), (400, 200));
        assert_eq!(cached_render_count(&viewer), 2);

        lock(&viewer.shared)
            .retain(&studio_fixture(
                1,
                serde_json::json!({"expr": "sqrt(-1)"}),
                success,
            ))
            .expect("retain invalid Studio event");
        let fallback = viewer.draw(320, 180, ViewerInputMode::KeyboardMouse);
        assert!(fallback.lit_count() > 0);
        assert!(matches!(viewer.cached_replay, Some((1, None))));
    }

    #[test]
    fn native_nim_replay_requires_exact_rules_arguments_and_result() {
        let seed = 23;
        let replay = numinous_core::nim::replay(seed, &[]).expect("opening Nim replay");
        let result = canonical_nim_result(seed, &replay);
        let event =
            PublicToolEvent::new(PublicTool::Nim, &serde_json::json!({"seed": seed}), &result)
                .expect("valid public Nim event");
        let native = parse_native_replay(&event).expect("valid native Nim replay");
        assert!(matches!(native.kind, NativeReplayKind::Nim(_)));
        assert_eq!(
            native.render(360, 220).to_rgba(),
            crate::nim_render::draw_nim_board(&replay.heaps, None, 360, 220)
                .expect("shared Nim board")
                .to_rgba()
        );
        assert!(native.detail().contains("NIM / SEED 23 / IN PROGRESS"));

        let too_many_moves =
            vec![serde_json::json!([1, 1]); numinous_core::nim::MAX_REPLAY_TURNS + 1];
        for arguments in [
            serde_json::json!({"seed": "23"}),
            serde_json::json!({"seed": seed, "private": true}),
            serde_json::json!({"seed": seed, "moves": "none"}),
            serde_json::json!({"seed": seed, "moves": [[1]]}),
            serde_json::json!({"seed": seed, "moves": [[0, 1]]}),
            serde_json::json!({"seed": seed, "moves": [[4, 1]]}),
            serde_json::json!({"seed": seed, "moves": [[1, 0]]}),
            serde_json::json!({"seed": seed, "moves": [[1, 8]]}),
            serde_json::json!({"seed": seed, "moves": too_many_moves}),
        ] {
            let event = PublicToolEvent::new(PublicTool::Nim, &arguments, &result)
                .expect("public event envelope");
            assert!(
                parse_native_replay(&event).is_none(),
                "accepted malformed Nim replay: {arguments}"
            );
        }

        for forged in [
            serde_json::json!({}),
            serde_json::json!({
                "content": [{"type": "text", "text": "forged"}],
                "structuredContent": {
                    "game": "nim", "seed": seed, "heaps": replay.heaps, "order": []
                },
                "isError": false
            }),
            serde_json::json!({
                "content": result["content"],
                "structuredContent": {
                    "game": "nim", "seed": seed, "heaps": [7, 7, 7], "order": []
                },
                "isError": false
            }),
        ] {
            let event =
                PublicToolEvent::new(PublicTool::Nim, &serde_json::json!({"seed": seed}), &forged)
                    .expect("public event envelope");
            assert!(parse_native_replay(&event).is_none());
        }
    }

    #[test]
    fn native_nim_replay_attests_both_terminal_result_shapes() {
        let seed = 23;
        for winner in [
            numinous_core::nim::NimWinner::Player,
            numinous_core::nim::NimWinner::Order,
        ] {
            let turns = nim_history_for(seed, winner);
            let replay = numinous_core::nim::replay(seed, &turns).expect("terminal replay");
            assert_eq!(replay.winner, Some(winner));
            let moves = turns
                .iter()
                .map(|turn| serde_json::json!([turn.heap + 1, turn.take]))
                .collect::<Vec<_>>();
            let arguments = serde_json::json!({"seed": seed, "moves": moves});
            let result = canonical_nim_result(seed, &replay);
            let event = PublicToolEvent::new(PublicTool::Nim, &arguments, &result)
                .expect("terminal public event");
            let native = parse_native_replay(&event).expect("attested terminal replay");
            let expected_detail = match winner {
                numinous_core::nim::NimWinner::Player => "PLAYER WON",
                numinous_core::nim::NimWinner::Order => "ORDER WON",
            };
            assert!(native.detail().contains(expected_detail));

            let mut forged = result;
            forged["content"][0]["text"] = serde_json::json!("forged");
            let event = PublicToolEvent::new(PublicTool::Nim, &arguments, &forged)
                .expect("forged terminal event");
            assert!(parse_native_replay(&event).is_none());
        }
    }

    fn munch_success(structured: Value) -> Value {
        serde_json::json!({
            "content": [{"type": "text", "text": "PUBLIC MUNCH"}],
            "structuredContent": structured,
            "isError": false
        })
    }

    #[test]
    fn public_game_sounds_are_deterministic_and_nonempty_when_present() {
        let seed = 7_u64;
        let board = numinous_core::build_board(seed, numinous_core::FULL_DECK_ROUND);
        let open = munch_success(canonical_munch_structured(
            seed,
            numinous_core::FULL_DECK_ROUND,
            &board,
            None,
        ));
        let open_event =
            PublicToolEvent::new(PublicTool::Munch, &serde_json::json!({"seed": seed}), &open)
                .expect("open munch");
        let open_native = parse_native_replay(&open_event).expect("open munch replay");
        let open_sound = open_native.sound().expect("open munch has a quiet bed");
        assert!(open_sound.duration > 0.0);
        assert!(!open_sound.render(8_000).is_empty());

        let cells = vec![0_usize, 1, 2];
        let outcome = numinous_core::grade_munch(&board, &cells);
        let graded = munch_success(canonical_munch_structured(
            seed,
            numinous_core::FULL_DECK_ROUND,
            &board,
            Some(&outcome),
        ));
        let graded_event = PublicToolEvent::new(
            PublicTool::Munch,
            &serde_json::json!({"seed": seed, "bites": [1, 2, 3]}),
            &graded,
        )
        .expect("graded munch");
        let graded_native = parse_native_replay(&graded_event).expect("graded munch");
        let graded_sound = graded_native.sound().expect("graded munch has a phrase");
        assert_ne!(
            open_sound.render(8_000),
            graded_sound.render(8_000),
            "graded consequence must change the phrase"
        );

        let quiz = numinous_core::build_round_sized(seed, 0, 54, 22, 4);
        let quiz_open = munch_success(canonical_quiz_structured(seed, 0, 4, &quiz, None));
        let quiz_event = PublicToolEvent::new(
            PublicTool::Quiz,
            &serde_json::json!({"seed": seed}),
            &quiz_open,
        )
        .expect("quiz open");
        assert!(
            parse_native_replay(&quiz_event)
                .expect("quiz")
                .sound()
                .is_some()
        );

        let nim = numinous_core::nim::replay(23, &[]).expect("nim open");
        let nim_result = canonical_nim_result(23, &nim);
        let nim_event = PublicToolEvent::new(
            PublicTool::Nim,
            &serde_json::json!({"seed": 23}),
            &nim_result,
        )
        .expect("nim");
        assert!(
            parse_native_replay(&nim_event)
                .expect("nim replay")
                .sound()
                .is_none(),
            "Nim remains silent by design"
        );
    }

    #[test]
    fn native_munch_replay_defaults_to_full_deck_and_rejects_forged_state() {
        let seed = 7_u64;
        let round = numinous_core::FULL_DECK_ROUND;
        let board = numinous_core::build_board(seed, round);
        let open = munch_success(canonical_munch_structured(seed, round, &board, None));
        let event =
            PublicToolEvent::new(PublicTool::Munch, &serde_json::json!({"seed": seed}), &open)
                .expect("open munch event");
        let native = parse_native_replay(&event).expect("open munch replay");
        assert!(matches!(native.kind, NativeReplayKind::Munch(_)));
        assert!(native.detail().contains("MUNCH / SEED 7 / ROUND 4"));
        let open_frame = native.render(360, 220);
        assert!(open_frame.lit_count() > 100);

        let wrong_default = munch_success(canonical_munch_structured(
            seed,
            0,
            &numinous_core::build_board(seed, 0),
            None,
        ));
        let wrong_event = PublicToolEvent::new(
            PublicTool::Munch,
            &serde_json::json!({"seed": seed}),
            &wrong_default,
        )
        .expect("wrong default event");
        assert!(parse_native_replay(&wrong_event).is_none());

        let bites = vec![1_u64, 2, 3];
        let cells: Vec<usize> = bites.iter().map(|n| (*n as usize) - 1).collect();
        let outcome = numinous_core::grade_munch(&board, &cells);
        let graded = munch_success(canonical_munch_structured(
            seed,
            round,
            &board,
            Some(&outcome),
        ));
        let graded_event = PublicToolEvent::new(
            PublicTool::Munch,
            &serde_json::json!({"seed": seed, "bites": bites}),
            &graded,
        )
        .expect("graded munch event");
        let graded_native = parse_native_replay(&graded_event).expect("graded munch");
        assert!(graded_native.render(360, 220).lit_count() > 50);

        for bad in [
            serde_json::json!({"seed": seed, "private": true}),
            serde_json::json!({"seed": "7"}),
            serde_json::json!({"seed": seed, "bites": [0]}),
            serde_json::json!({"seed": seed, "bites": ["1"]}),
        ] {
            let event =
                PublicToolEvent::new(PublicTool::Munch, &bad, &open).expect("public envelope");
            assert!(
                parse_native_replay(&event).is_none(),
                "accepted malformed munch args: {bad}"
            );
        }

        let forged = munch_success(serde_json::json!({
            "game": "munch",
            "seed": seed,
            "round": round,
            "rule": "forged",
            "board": "nope"
        }));
        let forged_event = PublicToolEvent::new(
            PublicTool::Munch,
            &serde_json::json!({"seed": seed}),
            &forged,
        )
        .expect("forged envelope");
        assert!(parse_native_replay(&forged_event).is_none());
    }

    #[test]
    fn native_arcade_quiz_gauntlet_replays_require_exact_public_state() {
        let seed = 11_u64;
        let opening = numinous_core::munch_arcade::Arcade::new(seed);
        let arcade_result = munch_success(canonical_arcade_structured(seed, &opening, false));
        let arcade_event = PublicToolEvent::new(
            PublicTool::MunchArcade,
            &serde_json::json!({"seed": seed}),
            &arcade_result,
        )
        .expect("arcade open");
        let arcade = parse_native_replay(&arcade_event).expect("arcade replay");
        assert!(matches!(arcade.kind, NativeReplayKind::Arcade(_)));
        assert!(arcade.render(360, 220).lit_count() > 100);

        let bad_action = PublicToolEvent::new(
            PublicTool::MunchArcade,
            &serde_json::json!({"seed": seed, "actions": ["fly"]}),
            &arcade_result,
        )
        .expect("bad action envelope");
        assert!(parse_native_replay(&bad_action).is_none());

        let quiz = numinous_core::build_round_sized(seed, 0, 54, 22, 4);
        let quiz_result = munch_success(canonical_quiz_structured(seed, 0, 4, &quiz, None));
        let quiz_event = PublicToolEvent::new(
            PublicTool::Quiz,
            &serde_json::json!({"seed": seed}),
            &quiz_result,
        )
        .expect("quiz open");
        let quiz_native = parse_native_replay(&quiz_event).expect("quiz replay");
        assert!(matches!(quiz_native.kind, NativeReplayKind::Quiz(_)));
        assert!(quiz_native.render(360, 220).lit_count() > 50);

        let high_choices = PublicToolEvent::new(
            PublicTool::Quiz,
            &serde_json::json!({"seed": seed, "choices": 5}),
            &quiz_result,
        )
        .expect("high choice envelope");
        assert!(
            parse_native_replay(&high_choices).is_none(),
            "public quiz must not accept journey-gated choice counts"
        );

        let puzzle = numinous_core::GauntletPuzzle::new(seed);
        let choices: Vec<String> = puzzle
            .shape
            .choices
            .iter()
            .map(|choice| format!("{}) {}", choice.letter, choice.title))
            .collect();
        let sky_rows: Vec<Value> = puzzle
            .sky
            .channels
            .iter()
            .map(|channel| {
                serde_json::json!({
                    "letter": channel.letter.to_string(),
                    "frequency": channel.frequency,
                    "trace": channel.trace
                })
            })
            .collect();
        let gauntlet_open = munch_success(serde_json::json!({
            "game": "gauntlet",
            "seed": seed,
            "stages": numinous_core::GAUNTLET_STAGES,
            "munch": {
                "rule": puzzle.munch.rule.describe(),
                "board": numinous_core::board_text(&puzzle.munch)
            },
            "shape": { "art": puzzle.shape.art, "choices": choices },
            "sky": sky_rows,
            "bomb": { "clue": puzzle.bomb_hint() }
        }));
        let gauntlet_event = PublicToolEvent::new(
            PublicTool::Gauntlet,
            &serde_json::json!({"seed": seed}),
            &gauntlet_open,
        )
        .expect("gauntlet open");
        let gauntlet = parse_native_replay(&gauntlet_event).expect("gauntlet replay");
        assert!(matches!(gauntlet.kind, NativeReplayKind::Gauntlet(_)));
        assert!(gauntlet.render(360, 220).lit_count() > 50);
        assert!(gauntlet.detail().contains("GAUNTLET / SEED 11"));
    }

    #[test]
    fn public_game_native_bodies_use_the_shared_cache_and_invalid_actions_fall_back() {
        let mut viewer = SessionViewer::default();
        let seed = 7_u64;
        let board = numinous_core::build_board(seed, numinous_core::FULL_DECK_ROUND);
        let open = munch_success(canonical_munch_structured(
            seed,
            numinous_core::FULL_DECK_ROUND,
            &board,
            None,
        ));
        {
            let mut shared = lock(&viewer.shared);
            shared.status = ViewerStatus::Live;
            shared
                .retain(&EventEnvelope {
                    session_id: numinous_broadcast::SessionId::generate().expect("session"),
                    consent_epoch: 2,
                    public_sequence: 0,
                    skipped: None,
                    compatibility: numinous_compatibility().expect("compatibility"),
                    event: PublicToolEvent::new(
                        PublicTool::Munch,
                        &serde_json::json!({"seed": seed}),
                        &open,
                    )
                    .expect("munch event"),
                })
                .expect("retain munch");
        }
        let first = viewer.draw(360, 220, ViewerInputMode::KeyboardMouse);
        assert!(first.lit_count() > 100);
        assert_eq!(cached_render_count(&viewer), 1);
        let _ = viewer.draw(360, 220, ViewerInputMode::Controller);
        assert_eq!(cached_render_count(&viewer), 1);

        lock(&viewer.shared)
            .retain(&EventEnvelope {
                session_id: numinous_broadcast::SessionId::generate().expect("session"),
                consent_epoch: 2,
                public_sequence: 1,
                skipped: None,
                compatibility: numinous_compatibility().expect("compatibility"),
                event: PublicToolEvent::new(
                    PublicTool::Munch,
                    &serde_json::json!({"seed": seed, "private": true}),
                    &open,
                )
                .expect("invalid munch"),
            })
            .expect("retain invalid");
        let fallback = viewer.draw(360, 220, ViewerInputMode::KeyboardMouse);
        assert!(fallback.lit_count() > 0);
        assert!(matches!(viewer.cached_replay, Some((1, None))));
    }

    #[test]
    fn nim_native_body_uses_the_shared_cache_and_invalid_actions_fall_back() {
        let mut viewer = SessionViewer::default();
        let seed = 23;
        let replay = numinous_core::nim::replay(seed, &[]).expect("opening Nim replay");
        let result = canonical_nim_result(seed, &replay);
        {
            let mut shared = lock(&viewer.shared);
            shared.status = ViewerStatus::Live;
            shared
                .retain(&nim_fixture(
                    0,
                    serde_json::json!({"seed": seed}),
                    result.clone(),
                ))
                .expect("retain valid Nim event");
        }
        let first = viewer.draw(360, 220, ViewerInputMode::KeyboardMouse);
        assert!(first.lit_count() > 100);
        assert_eq!(cached_render_count(&viewer), 1);
        let repeated = viewer.draw(360, 220, ViewerInputMode::Controller);
        assert_eq!(cached_render_count(&viewer), 1);
        assert_ne!(first.to_rgba(), repeated.to_rgba());

        lock(&viewer.shared)
            .retain(&nim_fixture(
                1,
                serde_json::json!({"seed": seed, "moves": [[1, 8]]}),
                result,
            ))
            .expect("retain invalid Nim event");
        let fallback = viewer.draw(360, 220, ViewerInputMode::KeyboardMouse);
        assert!(fallback.lit_count() > 0);
        assert!(matches!(viewer.cached_replay, Some((1, None))));
    }

    #[test]
    fn draw_uses_native_replay_and_falls_back_to_text_on_invalid_actions() {
        let mut viewer = SessionViewer::default();
        let envelope = replay_fixture(
            0,
            serde_json::json!({"id": "times-tables", "t": 0.81, "pokes": [[0.375, 0.5]]}),
        );
        {
            let mut shared = lock(&viewer.shared);
            shared.status = ViewerStatus::Live;
            shared.retain(&envelope).expect("retain native event");
        }
        let frame = viewer.draw(320, 180, ViewerInputMode::KeyboardMouse);
        assert!(frame.lit_count() > 1_000);
        assert!(matches!(viewer.cached_replay, Some((0, Some(_)))));

        let envelope = replay_fixture(1, serde_json::json!({"id": "times-tables", "t": 2.0}));
        lock(&viewer.shared)
            .retain(&envelope)
            .expect("retain invalid event");
        let fallback = viewer.draw(320, 180, ViewerInputMode::KeyboardMouse);
        assert!(fallback.lit_count() > 0);
        assert!(matches!(viewer.cached_replay, Some((1, None))));
    }

    #[test]
    fn native_body_cache_tracks_sequence_dimensions_and_dynamic_chrome() {
        let mut viewer = SessionViewer::default();
        {
            let mut shared = lock(&viewer.shared);
            shared.status = ViewerStatus::Live;
            shared
                .retain(&replay_fixture(
                    0,
                    serde_json::json!({"id": "times-tables", "t": 0.2}),
                ))
                .expect("retain first replay");
            shared
                .retain(&replay_fixture(
                    1,
                    serde_json::json!({
                        "id": "times-tables", "t": 0.81, "pokes": [[0.375, 0.5]]
                    }),
                ))
                .expect("retain second replay");
        }

        let live = viewer.draw(320, 180, ViewerInputMode::KeyboardMouse);
        assert_eq!(cached_render_count(&viewer), 1);
        let repeated = viewer.draw(320, 180, ViewerInputMode::Controller);
        assert_eq!(cached_render_count(&viewer), 1);
        assert_ne!(live.to_rgba(), repeated.to_rgba(), "control chrome updates");

        viewer.toggle_display_pause();
        let paused = viewer.draw(320, 180, ViewerInputMode::KeyboardMouse);
        assert_eq!(cached_render_count(&viewer), 1);
        assert_ne!(live.to_rgba(), paused.to_rgba(), "pause chrome updates");

        let resized = viewer.draw(400, 200, ViewerInputMode::KeyboardMouse);
        assert_eq!((resized.width(), resized.height()), (400, 200));
        assert_eq!(cached_render_count(&viewer), 2);

        let empty = viewer.draw(0, 0, ViewerInputMode::Controller);
        assert_eq!((empty.width(), empty.height()), (0, 0));
        assert_eq!(cached_render_count(&viewer), 3);

        viewer.scrub(-1);
        let earlier = viewer.draw(320, 180, ViewerInputMode::KeyboardMouse);
        assert_eq!((earlier.width(), earlier.height()), (320, 180));
        assert_eq!(
            viewer.cached_replay.as_ref().map(|cached| cached.0),
            Some(0)
        );
        assert_eq!(cached_render_count(&viewer), 1);
    }

    #[test]
    fn eight_authenticated_handshake_rejections_close_the_pairing_offer() {
        let mut viewer = SessionViewer::default();
        viewer.open().expect("open viewer");
        let code = lock(&viewer.shared)
            .pairing_code
            .clone()
            .expect("pairing code");
        let pairing = PairingCode::parse(&code, SystemTime::now()).expect("parse code");
        let compatibility = numinous_compatibility().expect("compatibility");

        for _ in 0..numinous_broadcast::MAX_HANDSHAKE_ATTEMPTS {
            let mut stream = TcpStream::connect(pairing.endpoint()).expect("connect");
            configure_handshake_stream(&stream).expect("handshake deadlines");
            let reader_stream = stream.try_clone().expect("reader clone");
            let mut reader = BufReader::new(reader_stream);
            let hello = numinous_broadcast::HandshakeHello::generate().expect("challenge");
            numinous_broadcast::write_handshake_hello(&mut stream, &hello).expect("hello");
            let proof = read_handshake_proof(&mut reader).expect("host proof");
            assert!(pairing.verifies_host_proof(&hello, &proof));
            let mut request = pairing
                .handshake_request(&hello, &proof, compatibility.clone())
                .expect("request");
            let replacement = if request.proof.starts_with('0') {
                "1"
            } else {
                "0"
            };
            request.proof.replace_range(0..1, replacement);
            write_handshake_request(&mut stream, &request).expect("invalid request");
            assert_eq!(
                read_handshake_response(&mut reader).expect("rejection"),
                HandshakeResponse::Rejected
            );
        }

        wait_until(|| viewer.status() == ViewerStatus::PairingRejected);
        assert!(lock(&viewer.shared).pairing_code.is_none());
        viewer.close();
    }

    #[test]
    fn expired_listener_and_control_transitions_have_terminal_statuses() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind loopback");
        listener.set_nonblocking(true).expect("nonblocking");
        let port =
            NonZeroU16::new(listener.local_addr().expect("address").port()).expect("nonzero port");
        let compatibility = numinous_compatibility().expect("compatibility");
        let gate = PairingOffer::generate(port, SystemTime::now())
            .expect("pairing offer")
            .into_gate(compatibility.clone());
        let expired = Arc::new(Mutex::new(SharedState::awaiting("code".to_string())));
        let control = Arc::new(WorkerControl::new());
        listener_worker(
            listener,
            gate,
            compatibility.clone(),
            Instant::now(),
            &expired,
            &control,
        );
        assert_eq!(lock(&expired).status, ViewerStatus::PairingExpired);
        assert!(lock(&expired).pairing_code.is_none());

        let (host, mut guest) = connected_pair();
        let session_id = numinous_broadcast::SessionId::generate().expect("session");
        let shared = Arc::new(Mutex::new(SharedState::awaiting("code".to_string())));
        lock(&shared).status = ViewerStatus::Live;
        let receiver_shared = Arc::clone(&shared);
        let receiver_control = Arc::new(WorkerControl::new());
        let worker_control = Arc::clone(&receiver_control);
        let worker = thread::spawn(move || {
            receive_stream(
                host,
                session_id,
                2,
                compatibility,
                &receiver_shared,
                &worker_control,
            );
        });
        for (epoch, marker) in [
            (3, ControlMarker::Paused),
            (4, ControlMarker::Resumed),
            (5, ControlMarker::Stopped),
        ] {
            write_public_message::<_, PublicToolEvent>(
                &mut guest,
                &WireMessage::Control {
                    session_id,
                    consent_epoch: epoch,
                    marker,
                },
            )
            .expect("control marker");
        }
        worker.join().expect("receiver thread");
        assert_eq!(lock(&shared).status, ViewerStatus::GuestStopped);
    }

    #[test]
    fn malformed_and_wrong_session_streams_fail_closed() {
        let compatibility = numinous_compatibility().expect("compatibility");
        let session_id = numinous_broadcast::SessionId::generate().expect("session");

        let (host, mut guest) = connected_pair();
        guest.write_all(b"{}\n").expect("malformed frame");
        drop(guest);
        let malformed = Arc::new(Mutex::new(SharedState::awaiting("code".to_string())));
        lock(&malformed).status = ViewerStatus::Live;
        receive_stream(
            host,
            session_id,
            2,
            compatibility.clone(),
            &malformed,
            &Arc::new(WorkerControl::new()),
        );
        assert_eq!(lock(&malformed).status, ViewerStatus::ProtocolRejected);

        let (host, mut guest) = connected_pair();
        let wrong_session = numinous_broadcast::SessionId::generate().expect("wrong session");
        write_public_message::<_, PublicToolEvent>(
            &mut guest,
            &WireMessage::Control {
                session_id: wrong_session,
                consent_epoch: 3,
                marker: ControlMarker::Paused,
            },
        )
        .expect("wrong-session control");
        drop(guest);
        let rejected = Arc::new(Mutex::new(SharedState::awaiting("code".to_string())));
        lock(&rejected).status = ViewerStatus::Live;
        receive_stream(
            host,
            session_id,
            2,
            compatibility,
            &rejected,
            &Arc::new(WorkerControl::new()),
        );
        assert_eq!(lock(&rejected).status, ViewerStatus::ProtocolRejected);

        let (host, guest) = connected_pair();
        drop(guest);
        let cancelled = Arc::new(Mutex::new(SharedState::awaiting("code".to_string())));
        lock(&cancelled).status = ViewerStatus::Live;
        let control = Arc::new(WorkerControl::new());
        control.cancel();
        receive_stream(
            host,
            session_id,
            2,
            numinous_compatibility().expect("compatibility"),
            &cancelled,
            &control,
        );
        assert_eq!(lock(&cancelled).status, ViewerStatus::Live);
    }

    #[test]
    fn local_pause_and_scrub_never_change_network_or_event_content() {
        let mut viewer = SessionViewer::default();
        {
            let mut shared = lock(&viewer.shared);
            shared.status = ViewerStatus::Live;
            for sequence in 0..3 {
                shared
                    .retain(&fixture(sequence, &format!("frame {sequence}")))
                    .expect("retain");
            }
        }
        viewer.worker = Some(thread::spawn(|| {}));
        assert_eq!(
            viewer.snapshot().event.map(|event| event.public_sequence),
            Some(2)
        );
        viewer.toggle_display_pause();
        viewer.scrub(-1);
        assert_eq!(
            viewer.snapshot().event.map(|event| event.public_sequence),
            Some(1)
        );
        viewer.scrub(-20);
        assert_eq!(
            viewer.snapshot().event.map(|event| event.public_sequence),
            Some(0)
        );
        viewer.toggle_display_pause();
        assert_eq!(
            viewer.snapshot().event.map(|event| event.public_sequence),
            Some(2)
        );
        viewer.close();
        assert_eq!(viewer.status(), ViewerStatus::Closed);
        assert!(lock(&viewer.shared).frames.is_empty());
    }

    #[test]
    fn loopback_pairing_receives_one_public_event_and_clears_on_close() {
        let mut viewer = SessionViewer::default();
        viewer.open().expect("open viewer");
        let code = viewer.pairing_code().expect("pairing code");
        let pairing = PairingCode::parse(&code, SystemTime::now()).expect("parse code");
        for _ in 0..numinous_broadcast::MAX_HANDSHAKE_ATTEMPTS * 2 {
            let stream = TcpStream::connect(pairing.endpoint()).expect("abandoned connection");
            stream
                .shutdown(Shutdown::Both)
                .expect("disconnect without a request");
            let mut malformed =
                TcpStream::connect(pairing.endpoint()).expect("malformed connection");
            configure_handshake_stream(&malformed).expect("bounded malformed connection");
            let hello = numinous_broadcast::HandshakeHello::generate().expect("challenge");
            numinous_broadcast::write_handshake_hello(&mut malformed, &hello).expect("hello");
            numinous_broadcast::read_handshake_proof_stream(&malformed).expect("host proof");
            malformed
                .write_all(b"not a request\n")
                .expect("malformed request");
            assert_eq!(
                numinous_broadcast::read_handshake_response_stream(&malformed).expect("rejection"),
                HandshakeResponse::Rejected
            );
        }
        let guest = thread::spawn(move || {
            let pairing = PairingCode::parse(&code, SystemTime::now()).expect("parse code");
            let compatibility = numinous_compatibility().expect("compatibility");
            let mut stream = TcpStream::connect(pairing.endpoint()).expect("connect");
            configure_handshake_stream(&stream).expect("handshake deadlines");
            let reader_stream = stream.try_clone().expect("reader clone");
            let mut reader = BufReader::new(reader_stream);
            let hello = numinous_broadcast::HandshakeHello::generate().expect("challenge");
            numinous_broadcast::write_handshake_hello(&mut stream, &hello).expect("hello");
            let proof = read_handshake_proof(&mut reader).expect("host proof");
            assert!(pairing.verifies_host_proof(&hello, &proof));
            write_handshake_request(
                &mut stream,
                &pairing
                    .handshake_request(&hello, &proof, compatibility.clone())
                    .expect("request"),
            )
            .expect("handshake request");
            let response = read_handshake_response(&mut reader).expect("handshake response");
            let (session_id, epoch) = match response {
                HandshakeResponse::Accepted {
                    session_id,
                    consent_epoch,
                    compatibility: accepted,
                } => {
                    assert_eq!(accepted, compatibility);
                    (session_id, consent_epoch)
                }
                HandshakeResponse::Rejected => panic!("valid pairing rejected"),
            };
            configure_public_stream(&stream).expect("public stream");
            let mut event = fixture(0, "TIMES TABLES K=5 FOUR LOBES");
            event.session_id = session_id;
            event.consent_epoch = epoch;
            write_public_message(&mut stream, &WireMessage::Event(event)).expect("public event");
            write_public_message::<_, PublicToolEvent>(
                &mut stream,
                &WireMessage::Control {
                    session_id,
                    consent_epoch: epoch + 1,
                    marker: ControlMarker::Stopped,
                },
            )
            .expect("stop marker");
        });
        wait_until(|| {
            let shared = lock(&viewer.shared);
            shared.status == ViewerStatus::GuestStopped && shared.frames.len() == 1
        });
        guest.join().expect("guest thread");
        let snapshot = viewer.snapshot();
        assert_eq!(snapshot.status, ViewerStatus::GuestStopped);
        assert_eq!(
            snapshot.event.map(|event| event.event.tool),
            Some(PublicTool::PlayRoom)
        );
        assert_eq!(viewer.retained_events().len(), 1);
        assert!(lock(&viewer.shared).pairing_code.is_none());
        viewer.close();
        let shared = lock(&viewer.shared);
        assert_eq!(shared.status, ViewerStatus::Closed);
        assert!(shared.frames.is_empty());
        assert_eq!(shared.retained_bytes, 0);
    }

    #[test]
    fn viewer_copy_names_consent_privacy_action_and_read_only_controls() {
        let snapshot = ViewerSnapshot {
            status: ViewerStatus::Live,
            pairing_code: None,
            event: Some(fixture(7, "FOUR LOBES FOUND")),
            selected_index: Some(0),
            event_count: 1,
            retention_dropped: 0,
            display_paused: false,
        };
        let copy =
            semantic_lines(&snapshot, ViewerInputMode::KeyboardMouse, 80, 40, 0, 0).join("\n");
        assert!(copy.contains("PRIVATE ACTIVITY IS NEVER REPRESENTED"));
        assert!(copy.contains("ACTION PLAY ROOM"));
        assert!(copy.contains("PUBLIC RESULT TEXT"));
        assert!(copy.contains("FOUR LOBES FOUND"));
        assert!(copy.contains("SPACE PAUSE"));
        for forbidden in ["CALL TOOL", "SEND", "SUBMIT", "CONTROL MCP"] {
            assert!(!copy.contains(forbidden), "viewer offered {forbidden}");
        }

        let mut controller = ControllerCopy::empty(ControllerFace::Xbox);
        for (action, button) in [
            (
                ControllerAction::Up,
                crate::input_legend::ControllerButton::North,
            ),
            (
                ControllerAction::Right,
                crate::input_legend::ControllerButton::East,
            ),
            (
                ControllerAction::Down,
                crate::input_legend::ControllerButton::South,
            ),
            (
                ControllerAction::Left,
                crate::input_legend::ControllerButton::West,
            ),
            (
                ControllerAction::PreviousRoom,
                crate::input_legend::ControllerButton::LeftTrigger2,
            ),
            (
                ControllerAction::NextRoom,
                crate::input_legend::ControllerButton::RightTrigger2,
            ),
            (
                ControllerAction::Pause,
                crate::input_legend::ControllerButton::South,
            ),
            (
                ControllerAction::Back,
                crate::input_legend::ControllerButton::North,
            ),
        ] {
            controller.bind(action, button);
        }
        let mapped = semantic_lines(
            &snapshot,
            ViewerInputMode::MappedController(controller),
            100,
            40,
            0,
            0,
        )
        .join("\n");
        assert!(mapped.contains("U:Y R:B D:A L:X EVENT/RESULT"), "{mapped}");
        assert!(mapped.contains("LT/RT PAN"), "{mapped}");
        assert!(mapped.contains("A PAUSE DISPLAY"), "{mapped}");
        assert!(mapped.contains("Y CLOSE"), "{mapped}");
    }
}

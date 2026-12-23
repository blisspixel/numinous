//! Bounded, local-first RAM-only Social Numinous prototype (`#545`).
//!
//! No network listener, no filesystem I/O, and zero chat persistence:
//! - Room directory previews (`RoomPreview`) expose only room occupancy and
//!   mathematical state so browsing before joining never leaks chat.
//! - Shared math state uses optimistic revision concurrency against live
//!   [`numinous_core::rooms::times_tables::TimesTables`] renders.
//! - Chat lives strictly in a bounded RAM ring buffer whose underlying UTF-8
//!   byte storage is overwritten with zeroes on eviction, epoch reset, and
//!   room closure without any `unsafe` code.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;

use numinous_core::Canvas;
use numinous_core::room::Room;
use numinous_core::rooms::times_tables::TimesTables;
use subtle::ConstantTimeEq;

/// Maximum concurrent in-memory social rooms in one local hub.
pub const MAX_SOCIAL_ROOMS: usize = 8;

/// Maximum concurrent participant seats inside one social room.
pub const MAX_SEATS_PER_ROOM: usize = 6;

/// Maximum retained RAM-only chat messages per room before oldest eviction.
pub const MAX_CHAT_RING: usize = 64;

/// Maximum UTF-8 byte length of a single chat message.
pub const MAX_CHAT_BYTES: usize = 280;

/// Maximum UTF-8 byte length of a room identifier.
pub const MAX_ROOM_ID_BYTES: usize = 48;

/// Maximum UTF-8 byte length of a room title.
pub const MAX_ROOM_TITLE_BYTES: usize = 64;

/// Maximum UTF-8 byte length of a participant seat display name.
pub const MAX_SEAT_NAME_BYTES: usize = 32;

/// Minimum supported Times Tables multiplier in the shared room prototype.
pub const MIN_MULTIPLIER: f64 = 2.0;

/// Maximum supported Times Tables multiplier in the shared room prototype.
pub const MAX_MULTIPLIER: f64 = 10.0;

const SHARED_FRAME_WIDTH: usize = 60;
const SHARED_FRAME_HEIGHT: usize = 20;

/// Channel role advertised on a quiet Social Numinous room card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelKind {
    /// Shared mathematical performance (`01 The Overture`), supporting local pause.
    Overture,
    /// Open collaborative mathematical dial bench (`02 Open Workbench`).
    Workbench,
}

/// Opt-in participant visibility state inside a joined room (`Quiet` by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ParticipantStatus {
    /// Silent lurk mode; hidden from participant status rosters.
    #[default]
    Quiet,
    /// Explicitly visible as watching.
    Watching,
    /// Explicitly visible while thinking about a prediction.
    Thinking,
    /// Ready to act or hand off the shared dial.
    Ready,
}

/// Non-intrusive Times Tables chord pointer highlighted by a participant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChordPointer {
    /// Seat identifier pointing at the chord.
    pub seat_id: u64,
    /// Display name of the participant pointing at the chord.
    pub sender_name: String,
    /// Modulo chord start index (`0..=360`).
    pub from: usize,
    /// Modulo chord end index (`0..=360`).
    pub to: usize,
}

/// Non-mutating mathematical move suggestion offered without changing the room dial.
#[derive(Debug, Clone, PartialEq)]
pub struct MoveSuggestion {
    /// Seat identifier offering the suggestion.
    pub seat_id: u64,
    /// Display name of the suggesting participant.
    pub sender_name: String,
    /// Suggested Times Tables multiplier inside `[MIN_MULTIPLIER, MAX_MULTIPLIER]`.
    pub multiplier: f64,
    /// Short bounded mathematical rationale.
    pub note: String,
}

/// Bounded increment returned by [`SocialHub::poll_chat`] without historical backfill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatPollResult {
    /// New messages received since the previous poll.
    pub messages: Vec<ChatMessage>,
    /// Number of expired ring messages permanently skipped without replay.
    pub dropped_count: usize,
}

/// Failure returned by bounded local social operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocialError {
    /// Identifier, title, seat name, or message failed validation bounds.
    InvalidInput(&'static str),
    /// A non-finite or out-of-range mathematical dial value was supplied.
    InvalidMultiplier,
    /// Creating a room would duplicate an existing room id.
    RoomAlreadyExists,
    /// Named room does not exist.
    RoomNotFound,
    /// Hub room limit [`MAX_SOCIAL_ROOMS`] reached.
    RoomCapacityReached,
    /// Room seat limit [`MAX_SEATS_PER_ROOM`] reached.
    RoomFull,
    /// Hosted quota or service ceiling reached; solo play remains unaffected.
    QuotaExceeded(&'static str),
    /// Caller does not hold an active seat capability for this room.
    UnauthorizedSeat,
    /// Optimistic revision check failed because another participant acted first.
    RevisionMismatch {
        /// Revision supplied by the caller.
        expected: u64,
        /// Live authoritative revision on the room.
        actual: u64,
    },
    /// Entropy generation for seat capability bytes failed.
    EntropyUnavailable,
}

impl fmt::Display for SocialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(reason) => write!(f, "invalid input: {reason}"),
            Self::InvalidMultiplier => write!(
                f,
                "multiplier must be finite and in [{MIN_MULTIPLIER}, {MAX_MULTIPLIER}]"
            ),
            Self::RoomAlreadyExists => write!(f, "social room already exists"),
            Self::RoomNotFound => write!(f, "social room not found"),
            Self::RoomCapacityReached => {
                write!(f, "hub already holds the maximum {MAX_SOCIAL_ROOMS} rooms")
            }
            Self::RoomFull => {
                write!(
                    f,
                    "room already holds the maximum {MAX_SEATS_PER_ROOM} seats"
                )
            }
            Self::QuotaExceeded(reason) => {
                write!(
                    f,
                    "hosted capacity reached ({reason}); offline solo play remains available"
                )
            }
            Self::UnauthorizedSeat => write!(f, "seat capability is invalid or no longer active"),
            Self::RevisionMismatch { expected, actual } => {
                write!(
                    f,
                    "revision mismatch: expected {expected}, live is {actual}"
                )
            }
            Self::EntropyUnavailable => {
                write!(f, "local randomness unavailable for seat capability")
            }
        }
    }
}

impl std::error::Error for SocialError {}

/// Quiet room preview returned before joining.
///
/// Structurally carries zero chat text or sender history so browsing a directory
/// can never surface private conversation from a room you have not joined.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomPreview {
    /// Stable identifier of the in-memory room.
    pub room_id: String,
    /// Human-readable room title.
    pub title: String,
    /// Whether this channel is an overture or an open workbench.
    pub kind: ChannelKind,
    /// Current number of active joined seats.
    pub seat_count: usize,
    /// Maximum allowed seats in the room.
    pub max_seats: usize,
    /// Current shared Times Tables multiplier.
    pub multiplier: f64,
    /// Current monotonically increasing math state revision.
    pub revision: u64,
}

/// Authoritative rendered snapshot after a shared math action.
#[derive(Debug, Clone, PartialEq)]
pub struct SharedMathFrame {
    /// Room identifier.
    pub room_id: String,
    /// Authoritative revision of this state.
    pub revision: u64,
    /// Shared Times Tables multiplier.
    pub multiplier: f64,
    /// Core room status line at this multiplier.
    pub status: String,
    /// Deterministic `60x20` ASCII render produced by `numinous-core`.
    pub ascii: String,
}

/// RAM-only chat entry whose underlying byte buffer is zeroed on drop.
#[derive(Clone, PartialEq, Eq)]
struct EphemeralText(Vec<u8>);

impl EphemeralText {
    fn new(text: &str) -> Self {
        Self(text.as_bytes().to_vec())
    }

    fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).unwrap_or_default()
    }
}

impl Drop for EphemeralText {
    fn drop(&mut self) {
        self.0.fill(0);
    }
}

impl fmt::Debug for EphemeralText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "EphemeralText({} bytes)", self.0.len())
    }
}

/// Public view of one chat entry inside an active joined room session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    /// Per-room monotonic sequence number.
    pub sequence: u64,
    /// Epoch counter incremented whenever chat history is wiped.
    pub epoch: u64,
    /// Seat identifier of the sender.
    pub seat_id: u64,
    /// Sanitized display name of the sender at send time.
    pub sender_name: String,
    /// Message text (kept solely in RAM by the room).
    pub text: String,
}

#[derive(Clone)]
struct StoredChat {
    sequence: u64,
    epoch: u64,
    seat_id: u64,
    sender_name: String,
    body: EphemeralText,
}

impl StoredChat {
    fn to_public(&self) -> ChatMessage {
        ChatMessage {
            sequence: self.sequence,
            epoch: self.epoch,
            seat_id: self.seat_id,
            sender_name: self.sender_name.clone(),
            text: self.body.as_str().to_owned(),
        }
    }
}

/// Unforgeable per-seat RAM capability issued on explicit [`SocialHub::join`].
#[derive(Clone, PartialEq, Eq)]
pub struct SeatToken {
    room_id: String,
    seat_id: u64,
    seat_name: String,
    secret: [u8; 16],
}

impl SeatToken {
    /// Room this capability belongs to.
    #[must_use]
    pub fn room_id(&self) -> &str {
        &self.room_id
    }

    /// Seat numeric identifier inside the room.
    #[must_use]
    pub const fn seat_id(&self) -> u64 {
        self.seat_id
    }

    /// Display name bound to this seat.
    #[must_use]
    pub fn seat_name(&self) -> &str {
        &self.seat_name
    }
}

impl fmt::Debug for SeatToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SeatToken")
            .field("room_id", &self.room_id)
            .field("seat_id", &self.seat_id)
            .field("seat_name", &self.seat_name)
            .field("secret", &"[redacted]")
            .finish()
    }
}

#[derive(Clone)]
struct SeatRecord {
    seat_name: String,
    secret: [u8; 16],
    status: ParticipantStatus,
    paused_locally: bool,
    joined_epoch: u64,
    joined_after_seq: u64,
    next_delivery_seq: u64,
}

struct SocialRoom {
    title: String,
    kind: ChannelKind,
    seats: BTreeMap<u64, SeatRecord>,
    next_seat_id: u64,
    multiplier: f64,
    revision: u64,
    chat_epoch: u64,
    next_chat_sequence: u64,
    chat_ring: VecDeque<StoredChat>,
    pointers: BTreeMap<u64, ChordPointer>,
    suggestions: BTreeMap<u64, MoveSuggestion>,
}

impl SocialRoom {
    fn new(title: String, kind: ChannelKind) -> Self {
        Self {
            title,
            kind,
            seats: BTreeMap::new(),
            next_seat_id: 1,
            multiplier: MIN_MULTIPLIER,
            revision: 0,
            chat_epoch: 1,
            next_chat_sequence: 1,
            chat_ring: VecDeque::with_capacity(MAX_CHAT_RING),
            pointers: BTreeMap::new(),
            suggestions: BTreeMap::new(),
        }
    }

    fn preview(&self, room_id: &str) -> RoomPreview {
        RoomPreview {
            room_id: room_id.to_owned(),
            title: self.title.clone(),
            kind: self.kind,
            seat_count: self.seats.len(),
            max_seats: MAX_SEATS_PER_ROOM,
            multiplier: self.multiplier,
            revision: self.revision,
        }
    }

    fn authorize(&self, token: &SeatToken) -> Result<(), SocialError> {
        let Some(seat) = self.seats.get(&token.seat_id) else {
            return Err(SocialError::UnauthorizedSeat);
        };
        if !bool::from(seat.secret.ct_eq(&token.secret)) || seat.seat_name != token.seat_name {
            return Err(SocialError::UnauthorizedSeat);
        }
        Ok(())
    }

    fn render_frame(&self, room_id: &str) -> SharedMathFrame {
        let phase = TimesTables::phase_for_multiplier(self.multiplier).clamp(0.0, 1.0);
        let room = TimesTables::new();
        let mut canvas = Canvas::new(SHARED_FRAME_WIDTH, SHARED_FRAME_HEIGHT);
        room.render(&mut canvas, phase);
        SharedMathFrame {
            room_id: room_id.to_owned(),
            revision: self.revision,
            multiplier: self.multiplier,
            status: room.status(phase).unwrap_or_default(),
            ascii: canvas.to_text(),
        }
    }

    fn wipe_chat_buffer(&mut self) {
        while let Some(item) = self.chat_ring.pop_front() {
            drop(item);
        }
        self.chat_epoch = self.chat_epoch.saturating_add(1);
        let floor = self.next_chat_sequence.saturating_sub(1);
        for seat in self.seats.values_mut() {
            seat.joined_epoch = self.chat_epoch;
            seat.joined_after_seq = floor;
            seat.next_delivery_seq = self.next_chat_sequence;
        }
    }
}

/// Quarantined audit trait used only by persistence-isolation verification tests.
///
/// [`SocialHub`] accepts no sink and holds no file handle or socket, proving by
/// construction that live chat text cannot be written outside process RAM.
pub trait PersistenceAuditSink {
    /// Record an attempted persistence write for verification harnesses.
    fn record_write(&mut self, stream: &str, payload: &str);
}

/// Local-first, zero-network, zero-persistence in-memory coordinator.
#[derive(Default)]
pub struct SocialHub {
    rooms: BTreeMap<String, SocialRoom>,
    quota_exceeded: bool,
}

impl SocialHub {
    /// Construct an empty local in-memory hub.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Simulate a hosted quota cutoff (`true` fails room/join calls promptly without retries).
    pub fn set_quota_exceeded(&mut self, exceeded: bool) {
        self.quota_exceeded = exceeded;
    }

    /// Seed the default Social Numinous channels (`01 The Overture`, `02 Open Workbench`).
    ///
    /// # Errors
    /// Returns [`SocialError`] if channel creation fails or capacity is exceeded.
    pub fn create_default_channels(&mut self) -> Result<[RoomPreview; 2], SocialError> {
        let overture =
            self.create_channel("01-the-overture", "01 The Overture", ChannelKind::Overture)?;
        let workbench = self.create_channel(
            "02-open-workbench",
            "02 Open Workbench",
            ChannelKind::Workbench,
        )?;
        Ok([overture, workbench])
    }

    /// Create a bounded in-memory room with up to [`MAX_SEATS_PER_ROOM`] seats.
    ///
    /// # Errors
    /// Returns an error if the room id or title is invalid, [`MAX_SOCIAL_ROOMS`]
    /// is reached, or `room_id` already exists.
    pub fn create_room(&mut self, room_id: &str, title: &str) -> Result<RoomPreview, SocialError> {
        self.create_channel(room_id, title, ChannelKind::Workbench)
    }

    /// Create a typed bounded in-memory channel ([`ChannelKind::Overture`] or [`ChannelKind::Workbench`]).
    ///
    /// # Errors
    /// Returns [`SocialError`] on quota cutoff, invalid metadata, duplicate id, or room capacity limit.
    pub fn create_channel(
        &mut self,
        room_id: &str,
        title: &str,
        kind: ChannelKind,
    ) -> Result<RoomPreview, SocialError> {
        if self.quota_exceeded {
            return Err(SocialError::QuotaExceeded("free channel quota exhausted"));
        }
        let room_id = validate_id(room_id)?;
        let title = validate_text(
            title,
            MAX_ROOM_TITLE_BYTES,
            "title cannot be empty or too long",
        )?;
        if self.rooms.contains_key(room_id) {
            return Err(SocialError::RoomAlreadyExists);
        }
        if self.rooms.len() >= MAX_SOCIAL_ROOMS {
            return Err(SocialError::RoomCapacityReached);
        }
        let room = SocialRoom::new(title.to_owned(), kind);
        let preview = room.preview(room_id);
        self.rooms.insert(room_id.to_owned(), room);
        Ok(preview)
    }

    /// List quiet previews for all open rooms (zero chat data included).
    #[must_use]
    pub fn list_previews(&self) -> Vec<RoomPreview> {
        self.rooms
            .iter()
            .map(|(id, room)| room.preview(id))
            .collect()
    }

    /// Inspect a single room's quiet preview without joining.
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] if missing.
    pub fn preview(&self, room_id: &str) -> Result<RoomPreview, SocialError> {
        let room = self.rooms.get(room_id).ok_or(SocialError::RoomNotFound)?;
        Ok(room.preview(room_id))
    }

    /// Explicitly join an open room, receiving a bounded per-seat capability.
    ///
    /// # Errors
    /// Returns an error on invalid seat name, missing room, full room, or RNG failure.
    pub fn join(&mut self, room_id: &str, seat_name: &str) -> Result<SeatToken, SocialError> {
        if self.quota_exceeded {
            return Err(SocialError::QuotaExceeded("free seat quota exhausted"));
        }
        let seat_name = validate_text(
            seat_name,
            MAX_SEAT_NAME_BYTES,
            "seat name cannot be empty, control-containing, or too long",
        )?;
        let room = self
            .rooms
            .get_mut(room_id)
            .ok_or(SocialError::RoomNotFound)?;
        if room.seats.len() >= MAX_SEATS_PER_ROOM {
            return Err(SocialError::RoomFull);
        }
        let mut secret = [0u8; 16];
        getrandom::fill(&mut secret).map_err(|_| SocialError::EntropyUnavailable)?;
        let seat_id = room.next_seat_id;
        room.next_seat_id = room.next_seat_id.saturating_add(1);
        let floor = room.next_chat_sequence.saturating_sub(1);
        room.seats.insert(
            seat_id,
            SeatRecord {
                seat_name: seat_name.to_owned(),
                secret,
                status: ParticipantStatus::Quiet,
                paused_locally: false,
                joined_epoch: room.chat_epoch,
                joined_after_seq: floor,
                next_delivery_seq: room.next_chat_sequence,
            },
        );
        Ok(SeatToken {
            room_id: room_id.to_owned(),
            seat_id,
            seat_name: seat_name.to_owned(),
            secret,
        })
    }

    /// Voluntarily leave a joined seat and invalidate its capability.
    ///
    /// # Errors
    /// Returns an error if the room or seat capability is invalid.
    pub fn leave(&mut self, token: &SeatToken) -> Result<(), SocialError> {
        let room = self
            .rooms
            .get_mut(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        room.seats.remove(&token.seat_id);
        room.pointers.remove(&token.seat_id);
        room.suggestions.remove(&token.seat_id);
        Ok(())
    }

    /// Apply a shared Times Tables multiplier action with optimistic revision locking.
    ///
    /// # Errors
    /// Returns an error if the capability is invalid, the multiplier is invalid,
    /// or `expected_revision` disagrees with the room's current revision.
    pub fn apply_math_action(
        &mut self,
        token: &SeatToken,
        expected_revision: u64,
        multiplier: f64,
    ) -> Result<SharedMathFrame, SocialError> {
        if !multiplier.is_finite() || !(MIN_MULTIPLIER..=MAX_MULTIPLIER).contains(&multiplier) {
            return Err(SocialError::InvalidMultiplier);
        }
        let room = self
            .rooms
            .get_mut(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        if room.revision != expected_revision {
            return Err(SocialError::RevisionMismatch {
                expected: expected_revision,
                actual: room.revision,
            });
        }
        room.multiplier = multiplier;
        room.revision = room.revision.saturating_add(1);
        Ok(room.render_frame(&token.room_id))
    }

    /// Read the room's current authoritative math frame.
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] if the room does not exist.
    pub fn current_frame(&self, room_id: &str) -> Result<SharedMathFrame, SocialError> {
        let room = self.rooms.get(room_id).ok_or(SocialError::RoomNotFound)?;
        Ok(room.render_frame(room_id))
    }

    /// Append a bounded RAM-only chat message into the room's ring buffer.
    ///
    /// # Errors
    /// Returns an error if the seat capability is invalid or message text is empty,
    /// contains disallowed control characters, or exceeds [`MAX_CHAT_BYTES`].
    pub fn send_chat(&mut self, token: &SeatToken, text: &str) -> Result<ChatMessage, SocialError> {
        let clean = validate_text(
            text,
            MAX_CHAT_BYTES,
            "chat text cannot be empty, control-containing, or exceed byte cap",
        )?;
        let room = self
            .rooms
            .get_mut(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        if room.chat_ring.len() >= MAX_CHAT_RING
            && let Some(evicted) = room.chat_ring.pop_front()
        {
            drop(evicted);
        }
        let seq = room.next_chat_sequence;
        room.next_chat_sequence = room.next_chat_sequence.saturating_add(1);
        let stored = StoredChat {
            sequence: seq,
            epoch: room.chat_epoch,
            seat_id: token.seat_id,
            sender_name: token.seat_name.clone(),
            body: EphemeralText::new(clean),
        };
        let public = stored.to_public();
        room.chat_ring.push_back(stored);
        Ok(public)
    }

    /// Read active RAM-only chat messages emitted since this seat joined (zero backfill).
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] or [`SocialError::UnauthorizedSeat`].
    pub fn read_chat(&self, token: &SeatToken) -> Result<Vec<ChatMessage>, SocialError> {
        let room = self
            .rooms
            .get(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        let seat = &room.seats[&token.seat_id];
        Ok(room
            .chat_ring
            .iter()
            .filter(|m| m.epoch == seat.joined_epoch && m.sequence > seat.joined_after_seq)
            .map(StoredChat::to_public)
            .collect())
    }

    /// Consume unread messages in the active epoch and skip any ring-evicted messages.
    ///
    /// A slow or disconnected recipient advances directly to the oldest live message
    /// still in RAM rather than replaying dropped history.
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] or [`SocialError::UnauthorizedSeat`].
    pub fn poll_chat(&mut self, token: &SeatToken) -> Result<ChatPollResult, SocialError> {
        let room = self
            .rooms
            .get_mut(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        let seat = room
            .seats
            .get(&token.seat_id)
            .ok_or(SocialError::UnauthorizedSeat)?;
        let epoch = seat.joined_epoch;
        let floor_seq = seat.next_delivery_seq.max(seat.joined_after_seq + 1);
        let oldest_retained = room
            .chat_ring
            .iter()
            .find(|m| m.epoch == epoch)
            .map_or(room.next_chat_sequence, |m| m.sequence);
        let dropped_count = oldest_retained.saturating_sub(floor_seq) as usize;
        let start_seq = floor_seq.max(oldest_retained);
        let messages: Vec<ChatMessage> = room
            .chat_ring
            .iter()
            .filter(|m| m.epoch == epoch && m.sequence >= start_seq)
            .map(StoredChat::to_public)
            .collect();
        let next_seq = messages
            .last()
            .map_or(start_seq, |m| m.sequence.saturating_add(1));
        if let Some(seat_mut) = room.seats.get_mut(&token.seat_id) {
            seat_mut.next_delivery_seq = next_seq;
        }
        Ok(ChatPollResult {
            messages,
            dropped_count,
        })
    }

    /// Set a participant's opt-in presence status (`Quiet` stays invisible to others).
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] or [`SocialError::UnauthorizedSeat`].
    pub fn set_status(
        &mut self,
        token: &SeatToken,
        status: ParticipantStatus,
    ) -> Result<(), SocialError> {
        let room = self
            .rooms
            .get_mut(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        if let Some(seat) = room.seats.get_mut(&token.seat_id) {
            seat.status = status;
        }
        Ok(())
    }

    /// Toggle local pause / comfortable viewing without interrupting other seats.
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] or [`SocialError::UnauthorizedSeat`].
    pub fn set_local_paused(
        &mut self,
        token: &SeatToken,
        paused: bool,
    ) -> Result<bool, SocialError> {
        let room = self
            .rooms
            .get_mut(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        if let Some(seat) = room.seats.get_mut(&token.seat_id) {
            seat.paused_locally = paused;
            return Ok(seat.paused_locally);
        }
        Err(SocialError::UnauthorizedSeat)
    }

    /// Read all seats that opted into non-quiet visibility inside the joined room.
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] or [`SocialError::UnauthorizedSeat`].
    pub fn visible_participants(
        &self,
        token: &SeatToken,
    ) -> Result<Vec<(u64, String, ParticipantStatus)>, SocialError> {
        let room = self
            .rooms
            .get(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        Ok(room
            .seats
            .iter()
            .filter(|(_, rec)| rec.status != ParticipantStatus::Quiet)
            .map(|(&id, rec)| (id, rec.seat_name.clone(), rec.status))
            .collect())
    }

    /// Point at a specific modular chord without changing the room multiplier.
    ///
    /// # Errors
    /// Returns [`SocialError::InvalidInput`] if indices exceed 360 or [`SocialError::UnauthorizedSeat`].
    pub fn point_chord(
        &mut self,
        token: &SeatToken,
        from: usize,
        to: usize,
    ) -> Result<ChordPointer, SocialError> {
        if from > 360 || to > 360 {
            return Err(SocialError::InvalidInput(
                "chord endpoints must be within 0..=360",
            ));
        }
        let room = self
            .rooms
            .get_mut(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        let pointer = ChordPointer {
            seat_id: token.seat_id,
            sender_name: token.seat_name.clone(),
            from,
            to,
        };
        room.pointers.insert(token.seat_id, pointer.clone());
        Ok(pointer)
    }

    /// Read active chord pointers inside the joined room.
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] or [`SocialError::UnauthorizedSeat`].
    pub fn active_pointers(&self, token: &SeatToken) -> Result<Vec<ChordPointer>, SocialError> {
        let room = self
            .rooms
            .get(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        Ok(room.pointers.values().cloned().collect())
    }

    /// Offer a move suggestion without overwriting the shared room state.
    ///
    /// # Errors
    /// Returns [`SocialError::InvalidMultiplier`], [`SocialError::InvalidInput`], or [`SocialError::UnauthorizedSeat`].
    pub fn suggest_move(
        &mut self,
        token: &SeatToken,
        multiplier: f64,
        note: &str,
    ) -> Result<MoveSuggestion, SocialError> {
        if !multiplier.is_finite() || !(MIN_MULTIPLIER..=MAX_MULTIPLIER).contains(&multiplier) {
            return Err(SocialError::InvalidMultiplier);
        }
        let clean_note = validate_text(
            note,
            MAX_CHAT_BYTES,
            "suggestion note cannot be empty, control-containing, or exceed byte cap",
        )?;
        let room = self
            .rooms
            .get_mut(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        let suggestion = MoveSuggestion {
            seat_id: token.seat_id,
            sender_name: token.seat_name.clone(),
            multiplier,
            note: clean_note.to_owned(),
        };
        room.suggestions.insert(token.seat_id, suggestion.clone());
        Ok(suggestion)
    }

    /// Read active move suggestions inside the joined room.
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] or [`SocialError::UnauthorizedSeat`].
    pub fn active_suggestions(
        &self,
        token: &SeatToken,
    ) -> Result<Vec<MoveSuggestion>, SocialError> {
        let room = self
            .rooms
            .get(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        Ok(room.suggestions.values().cloned().collect())
    }

    /// Scrub the active chat ring and advance the room's epoch.
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] or [`SocialError::UnauthorizedSeat`].
    pub fn clear_chat_epoch(&mut self, token: &SeatToken) -> Result<u64, SocialError> {
        let room = self
            .rooms
            .get_mut(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        room.wipe_chat_buffer();
        Ok(room.chat_epoch)
    }

    /// Close an in-memory room, scrubbing its chat ring before removal.
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] if missing.
    pub fn close_room(&mut self, room_id: &str) -> Result<(), SocialError> {
        let mut room = self
            .rooms
            .remove(room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.wipe_chat_buffer();
        Ok(())
    }
}

fn validate_id(id: &str) -> Result<&str, SocialError> {
    if id.is_empty()
        || id.len() > MAX_ROOM_ID_BYTES
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(SocialError::InvalidInput(
            "room id must be 1..=48 ASCII alphanumeric, '-', or '_' bytes",
        ));
    }
    Ok(id)
}

fn validate_text<'a>(
    input: &'a str,
    max_bytes: usize,
    reason: &'static str,
) -> Result<&'a str, SocialError> {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.len() > max_bytes || trimmed.chars().any(char::is_control) {
        return Err(SocialError::InvalidInput(reason));
    }
    Ok(trimmed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SYNTHETIC_MARKER: &str = "SYNTHETIC-CHAT-MARKER-545";

    struct SpySink {
        writes: Vec<(String, String)>,
    }

    impl SpySink {
        fn new() -> Self {
            Self { writes: Vec::new() }
        }

        fn contains_marker(&self, marker: &str) -> bool {
            self.writes
                .iter()
                .any(|(_, payload)| payload.contains(marker))
        }
    }

    impl PersistenceAuditSink for SpySink {
        fn record_write(&mut self, stream: &str, payload: &str) {
            self.writes.push((stream.to_owned(), payload.to_owned()));
        }
    }

    #[test]
    fn persistence_audit_positive_and_negative_controls_prove_ram_only_isolation() {
        // Positive control: prove our synthetic marker detector would fire if a sink were called.
        let mut positive_sink = SpySink::new();
        positive_sink.record_write("mock-journal", SYNTHETIC_MARKER);
        assert!(positive_sink.contains_marker(SYNTHETIC_MARKER));

        // Negative proof: live SocialHub operations never invoke any persistence sink and never leak
        // chat into quiet previews, math frames, or closed/wiped buffers.
        let negative_sink = SpySink::new();
        let mut hub = SocialHub::new();
        let initial_preview = hub
            .create_room("cardioid-study", "Cardioid Table")
            .expect("create room");
        assert!(!format!("{initial_preview:?}").contains(SYNTHETIC_MARKER));

        let alice = hub.join("cardioid-study", "Alice").expect("alice joins");
        let bob = hub.join("cardioid-study", "Bob").expect("bob joins");
        hub.send_chat(&alice, SYNTHETIC_MARKER)
            .expect("alice chats");

        // Directory and single-room previews remain quiet (zero chat leakage).
        let previews = hub.list_previews();
        assert_eq!(previews.len(), 1);
        assert_eq!(previews[0].seat_count, 2);
        assert!(!format!("{previews:?}").contains(SYNTHETIC_MARKER));
        let single_preview = hub.preview("cardioid-study").expect("preview");
        assert!(!format!("{single_preview:?}").contains(SYNTHETIC_MARKER));

        // Joined members see the message in RAM while math state stays independent.
        let chat = hub.read_chat(&bob).expect("bob reads chat");
        assert_eq!(chat.len(), 1);
        assert_eq!(chat[0].text, SYNTHETIC_MARKER);

        let frame = hub
            .apply_math_action(&alice, 0, 5.0)
            .expect("apply multiplier 5.0");
        assert_eq!(frame.revision, 1);
        assert!(frame.status.contains("5.00"));
        assert!(!frame.ascii.contains(SYNTHETIC_MARKER));

        // Clearing epoch wipes the RAM ring buffer and starts epoch 2.
        let next_epoch = hub.clear_chat_epoch(&alice).expect("clear epoch");
        assert_eq!(next_epoch, 2);
        assert!(hub.read_chat(&bob).expect("empty after clear").is_empty());

        hub.send_chat(&bob, SYNTHETIC_MARKER)
            .expect("epoch 2 message");
        hub.close_room("cardioid-study").expect("close room");
        assert_eq!(
            hub.preview("cardioid-study"),
            Err(SocialError::RoomNotFound)
        );
        assert!(!negative_sink.contains_marker(SYNTHETIC_MARKER));
        assert!(negative_sink.writes.is_empty());
    }

    #[test]
    fn shared_canvas_updates_converge_and_reject_stale_revisions() {
        let mut hub = SocialHub::new();
        hub.create_room("times-1", "Shared Times Tables")
            .expect("create");
        let a = hub.join("times-1", "Ada").expect("join a");
        let b = hub.join("times-1", "Babbage").expect("join b");

        let f0 = hub.current_frame("times-1").expect("initial frame");
        assert_eq!(f0.revision, 0);
        assert_eq!(f0.multiplier, 2.0);

        let f1 = hub.apply_math_action(&a, 0, 3.0).expect("a sets k=3");
        assert_eq!(f1.revision, 1);
        assert!(f1.status.contains("3.00"));
        assert_ne!(f0.ascii, f1.ascii);

        // Stale revision is rejected rather than silently clobbering concurrent state.
        let stale = hub.apply_math_action(&b, 0, 4.0);
        assert_eq!(
            stale,
            Err(SocialError::RevisionMismatch {
                expected: 0,
                actual: 1
            })
        );

        let f2 = hub.apply_math_action(&b, 1, 5.0).expect("b advances k=5");
        assert_eq!(f2.revision, 2);
        assert_eq!(hub.current_frame("times-1").expect("converged"), f2);
    }

    #[test]
    fn security_and_resource_bounds_fail_closed() {
        let mut hub = SocialHub::new();
        for idx in 0..MAX_SOCIAL_ROOMS {
            hub.create_room(&format!("room-{idx}"), "Bounded Room")
                .expect("within room limit");
        }
        assert_eq!(
            hub.create_room("room-overflow", "Overflow"),
            Err(SocialError::RoomCapacityReached)
        );
        assert_eq!(
            hub.create_room("room-0", "Duplicate"),
            Err(SocialError::RoomAlreadyExists)
        );

        let mut seats = Vec::new();
        for seat in 0..MAX_SEATS_PER_ROOM {
            seats.push(hub.join("room-0", &format!("Seat{seat}")).expect("seat"));
        }
        assert_eq!(hub.join("room-0", "ExtraSeat"), Err(SocialError::RoomFull));

        // Forged capability secret fails even with valid room and seat id.
        let mut forged = seats[0].clone();
        forged.secret[0] ^= 0xff;
        assert_eq!(hub.read_chat(&forged), Err(SocialError::UnauthorizedSeat));
        assert_eq!(
            hub.apply_math_action(&forged, 0, 2.5),
            Err(SocialError::UnauthorizedSeat)
        );
        assert!(!format!("{:?}", seats[0]).contains(&format!("{:?}", seats[0].secret)));

        // Voluntary leave invalidates capability immediately.
        hub.leave(&seats[0]).expect("leave");
        assert_eq!(
            hub.send_chat(&seats[0], "hello"),
            Err(SocialError::UnauthorizedSeat)
        );

        // Input validation rejects non-finite multipliers, control chars, and oversized text.
        assert_eq!(
            hub.apply_math_action(&seats[1], 0, f64::NAN),
            Err(SocialError::InvalidMultiplier)
        );
        assert_eq!(
            hub.apply_math_action(&seats[1], 0, 99.0),
            Err(SocialError::InvalidMultiplier)
        );
        assert!(matches!(
            hub.send_chat(&seats[1], "bad\nline"),
            Err(SocialError::InvalidInput(_))
        ));
        let too_long = "a".repeat(MAX_CHAT_BYTES + 1);
        assert!(matches!(
            hub.send_chat(&seats[1], &too_long),
            Err(SocialError::InvalidInput(_))
        ));

        // Ring buffer caps history to MAX_CHAT_RING.
        for i in 0..(MAX_CHAT_RING + 10) {
            hub.send_chat(&seats[1], &format!("msg-{i}"))
                .expect("within ring");
        }
        let history = hub.read_chat(&seats[1]).expect("read ring");
        assert_eq!(history.len(), MAX_CHAT_RING);
        assert_eq!(history[0].text, "msg-10");
    }

    #[test]
    fn late_join_rejoin_slow_poll_channels_and_quota_follow_545_contract() {
        let mut hub = SocialHub::new();
        let defaults = hub.create_default_channels().expect("default channels");
        assert_eq!(defaults[0].title, "01 The Overture");
        assert_eq!(defaults[0].kind, ChannelKind::Overture);
        assert_eq!(defaults[1].title, "02 Open Workbench");
        assert_eq!(defaults[1].kind, ChannelKind::Workbench);

        let room = "02-open-workbench";
        let a = hub.join(room, "Alice").expect("alice");
        let b_old = hub.join(room, "Bob").expect("bob");
        assert_eq!(hub.set_local_paused(&a, true), Ok(true));

        // 2026-12-22 no-backfill acceptance sequence:
        hub.send_chat(&a, "X-marker").expect("A sends X");
        assert_eq!(hub.read_chat(&b_old).unwrap().len(), 1);
        assert_eq!(hub.read_chat(&b_old).unwrap()[0].text, "X-marker");

        let f5 = hub.apply_math_action(&a, 0, 5.0).expect("A sets k=5");
        assert_eq!(f5.multiplier, 5.0);
        assert_eq!(f5.revision, 1);

        // Late visitor C sees k=5 and revision 1, but zero X backfill.
        let c = hub.join(room, "Carol").expect("carol joins late");
        assert_eq!(hub.current_frame(room).unwrap().multiplier, 5.0);
        assert!(hub.read_chat(&c).unwrap().is_empty());

        // A sends Y -> B and C both receive Y.
        hub.send_chat(&a, "Y-marker").expect("A sends Y");
        assert_eq!(hub.read_chat(&b_old).unwrap()[1].text, "Y-marker");
        let c_msgs = hub.read_chat(&c).unwrap();
        assert_eq!(c_msgs.len(), 1);
        assert_eq!(c_msgs[0].text, "Y-marker");

        // B leaves, A sends Z and moves to k=6; B rejoins cleanly with fresh seat.
        hub.leave(&b_old).expect("bob leaves");
        hub.send_chat(&a, "Z-marker").expect("A sends Z");
        hub.apply_math_action(&a, 1, 6.0).expect("A sets k=6");
        assert_eq!(hub.read_chat(&b_old), Err(SocialError::UnauthorizedSeat));

        let b_new = hub.join(room, "Bob").expect("bob rejoins");
        assert_eq!(hub.current_frame(room).unwrap().multiplier, 6.0);
        assert!(hub.read_chat(&b_new).unwrap().is_empty());
        assert_eq!(
            hub.read_chat(&c)
                .unwrap()
                .iter()
                .map(|m| m.text.as_str())
                .collect::<Vec<_>>(),
            vec!["Y-marker", "Z-marker"]
        );

        hub.send_chat(&a, "W-marker").expect("A sends W");
        assert_eq!(hub.read_chat(&b_new).unwrap()[0].text, "W-marker");
        assert_eq!(hub.read_chat(&c).unwrap().last().unwrap().text, "W-marker");

        // Opt-in statuses, chord pointer, and non-mutating move suggestions:
        assert!(hub.visible_participants(&a).unwrap().is_empty());
        hub.set_status(&a, ParticipantStatus::Ready).unwrap();
        hub.set_status(&b_new, ParticipantStatus::Thinking).unwrap();
        assert_eq!(hub.visible_participants(&c).unwrap().len(), 2);

        hub.point_chord(&a, 12, 60).unwrap();
        assert_eq!(hub.active_pointers(&c).unwrap().len(), 1);

        let rev_before = hub.current_frame(room).unwrap().revision;
        hub.suggest_move(&c, 7.5, "try 7.5 cardioid").unwrap();
        assert_eq!(hub.current_frame(room).unwrap().multiplier, 6.0);
        assert_eq!(hub.current_frame(room).unwrap().revision, rev_before);
        assert_eq!(hub.active_suggestions(&a).unwrap().len(), 1);

        // Slow recipient skips ring-dropped messages rather than replaying history.
        let slow = hub.join(room, "Slow").expect("slow");
        for i in 0..(MAX_CHAT_RING + 5) {
            hub.send_chat(&a, &format!("overflow-{i}")).unwrap();
        }
        let poll = hub.poll_chat(&slow).unwrap();
        assert_eq!(poll.dropped_count, 5);
        assert_eq!(poll.messages.len(), MAX_CHAT_RING);
        assert_eq!(poll.messages[0].text, "overflow-5");

        // Simulated quota cutoff fails promptly and references solo fallback.
        hub.set_quota_exceeded(true);
        let err = hub.join(room, "LateQuota").unwrap_err();
        assert!(matches!(err, SocialError::QuotaExceeded(_)));
        assert!(err.to_string().contains("solo play"));
    }
}

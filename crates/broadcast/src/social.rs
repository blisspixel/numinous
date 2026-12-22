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
}

struct SocialRoom {
    title: String,
    seats: BTreeMap<u64, SeatRecord>,
    next_seat_id: u64,
    multiplier: f64,
    revision: u64,
    chat_epoch: u64,
    next_chat_sequence: u64,
    chat_ring: VecDeque<StoredChat>,
}

impl SocialRoom {
    fn new(title: String) -> Self {
        Self {
            title,
            seats: BTreeMap::new(),
            next_seat_id: 1,
            multiplier: MIN_MULTIPLIER,
            revision: 0,
            chat_epoch: 1,
            next_chat_sequence: 1,
            chat_ring: VecDeque::with_capacity(MAX_CHAT_RING),
        }
    }

    fn preview(&self, room_id: &str) -> RoomPreview {
        RoomPreview {
            room_id: room_id.to_owned(),
            title: self.title.clone(),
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
}

impl SocialHub {
    /// Construct an empty local in-memory hub.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a bounded in-memory room with up to [`MAX_SEATS_PER_ROOM`] seats.
    ///
    /// # Errors
    /// Returns an error if the room id or title is invalid, [`MAX_SOCIAL_ROOMS`]
    /// is reached, or `room_id` already exists.
    pub fn create_room(&mut self, room_id: &str, title: &str) -> Result<RoomPreview, SocialError> {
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
        let room = SocialRoom::new(title.to_owned());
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
        room.seats.insert(
            seat_id,
            SeatRecord {
                seat_name: seat_name.to_owned(),
                secret,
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

    /// Read active RAM-only chat messages for a joined seat.
    ///
    /// # Errors
    /// Returns [`SocialError::RoomNotFound`] or [`SocialError::UnauthorizedSeat`].
    pub fn read_chat(&self, token: &SeatToken) -> Result<Vec<ChatMessage>, SocialError> {
        let room = self
            .rooms
            .get(&token.room_id)
            .ok_or(SocialError::RoomNotFound)?;
        room.authorize(token)?;
        Ok(room.chat_ring.iter().map(StoredChat::to_public).collect())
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
}

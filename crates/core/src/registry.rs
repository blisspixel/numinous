//! The room registry: the catalog every face enumerates.
//!
//! The registry is the only thing a face needs to know about; it never depends
//! on a room's internals (see the dependency rule in `docs/ARCHITECTURE.md`).

use crate::room::Room;
use crate::rooms;

mod interaction_baseline;
pub use interaction_baseline::KNOWN_OVER_INTERACTION_FLASHES;
#[cfg(test)]
mod interaction_report;
mod regional_baseline;
#[cfg(test)]
mod regional_report;
pub use regional_baseline::{KNOWN_OVER_FLASH_AREA, REGIONAL_FLASH_SPEEDS};

/// The one room the threshold offers as an astonishing first touch.
///
/// Face-neutral because it is a choice about the catalog rather than about any
/// presentation of it: if the flagship ever changes, every door should move
/// together. Each face still words its own invitation, because a protocol
/// sentence and a menu label are not the same writing.
pub const THRESHOLD_ROOM_ID: &str = "times-tables";

/// One wing of the catalog: its name, how many rooms it holds, and where they are.
///
/// The catalog is ordered for arrival and not by wing, so a wing's rooms are
/// scattered through it rather than contiguous. That is why this carries the
/// indices: stepping one room at a time never walks a wing, and any face that
/// wants to offer a wing as a place to wander has to know which rooms are in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wing {
    /// The wing's name, exactly as its rooms report it.
    pub name: &'static str,
    /// Catalog indices of this wing's rooms, ascending.
    pub rooms: Vec<usize>,
}

impl Wing {
    /// How many rooms the wing holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rooms.len()
    }

    /// Whether the wing holds no rooms. A catalog wing never does; this exists
    /// because a length without an emptiness check is a lint away from a bug.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rooms.is_empty()
    }

    /// The room a wing opens with, which is its first in catalog order.
    #[must_use]
    pub fn doorway(&self) -> usize {
        self.rooms.first().copied().unwrap_or(0)
    }
}

/// Every wing of the catalog, in the order the catalog first mentions each.
///
/// One reading, shared by every face, because a wing list built twice is two
/// lists that can disagree about what the catalog contains.
#[must_use]
pub fn wings() -> Vec<Wing> {
    let mut wings: Vec<Wing> = Vec::new();
    for (index, metadata) in crate::rooms::ROOM_CATALOG.iter().enumerate() {
        match wings.iter_mut().find(|wing| wing.name == metadata.wing) {
            Some(wing) => wing.rooms.push(index),
            None => wings.push(Wing {
                name: metadata.wing,
                rooms: vec![index],
            }),
        }
    }
    wings
}

/// All built-in rooms, in catalog order. Default variation 0 pins tests and postcards.
#[must_use]
pub fn all_rooms() -> Vec<Box<dyn Room>> {
    all_rooms_with(0)
}

/// All rooms with a per-visit variation seed (default 0 keeps exact behavior for
/// tests, postcards, and determinism). Rooms that support it read the seed for
/// replayable novelty. See ARCADE.md and DIGITAL_MINDS.md.
#[must_use]
pub fn all_rooms_with(variation: u64) -> Vec<Box<dyn Room>> {
    rooms::construct_all(variation)
}

/// Find a built-in room by its stable id, if it exists.
#[must_use]
pub fn room_by_id(id: &str) -> Option<Box<dyn Room>> {
    room_by_id_with(id, 0)
}

/// Find a built-in room by stable id with a replayable variation seed.
#[must_use]
pub fn room_by_id_with(id: &str, variation: u64) -> Option<Box<dyn Room>> {
    rooms::construct_by_id(id, variation)
}

/// Rooms measured over the general flash budget in the whole-frame tour sweep,
/// each with the slowest sampled App time scale at which it goes over.
///
/// The sweep measures every room at the App's frame rate and at every speed
/// on its doubling ladder up to [`crate::MAX_TIME_SCALE`]. A room listed here at `8.0`
/// stays inside the budget at normal speed and every doubling below eight.
///
/// This list is a record of a real defect, not a permission slip. It exists
/// so the budget can be enforced on the other rooms today instead of waiting
/// for these to be redesigned, and tests fail if the list grows, if an entry
/// goes over at a slower speed than recorded, or if an entry stops violating
/// and is not removed. It is public so the accessibility report can name these
/// rooms to the player from the same list the tests enforce: a count that
/// lives in prose drifts, a count that lives here cannot.
///
/// The three rooms that used to fail at 8x were redrawn on 2026-11-08.
/// `cellular-automata` climbs once per cycle from its dimmest notable rule
/// to its brightest. `julia` walks `c` out along the real axis. `lambda-map`
/// walks one way along a horizontal segment. Each still changes, and the
/// sweep measures all three through 8x with the visualizer included: every
/// cellular rotation, every pair of Lambda's dealt shifts, and Julia at the
/// catalog seed and at its largest dealt offset. The list is empty until a room is
/// measured over the budget again.
///
/// An entry names the room, Era, and slowest speed that goes over. [`flash_budget_scale`] is
/// then the doubling below that speed. An unlisted room keeps the full speed ladder.
/// [`KNOWN_OVER_FLASH_AREA`] records the separate regional screen.
pub const KNOWN_OVER_FLASH_BUDGET: [(&str, crate::Era, f64); 0] = [];

/// The fastest App time scale the photosensitivity sweep has certified.
///
/// An entry in [`KNOWN_OVER_FLASH_BUDGET`] is the slowest speed that goes
/// over the budget for one Era. The room-wide ceiling is the doubling below
/// its earliest failing speed across Eras. Rooms absent from the list are
/// certified through [`crate::MAX_TIME_SCALE`].
#[must_use]
pub fn flash_budget_scale(room_id: &str) -> f64 {
    KNOWN_OVER_FLASH_BUDGET
        .iter()
        .filter(|&&(id, _, _)| id == room_id)
        .map(|&(_, _, failing)| (failing / 2.0).max(crate::MIN_TIME_SCALE))
        .min_by(f64::total_cmp)
        .unwrap_or(crate::MAX_TIME_SCALE)
}

/// The scale the room actually runs, holding the player's wish and the
/// visualizer's pump inside [`flash_budget_scale`].
///
/// The saved wish is not rewritten. A non-finite wish or pump is treated as
/// ordinary speed, then the product is capped.
#[must_use]
pub fn presented_time_scale(wished: f64, visualizer: f64, room_id: &str) -> f64 {
    let ceiling = flash_budget_scale(room_id);
    let wished = if wished.is_finite() && wished > 0.0 {
        wished
    } else {
        1.0
    };
    let visualizer = if visualizer.is_finite() && visualizer > 0.0 {
        visualizer
    } else {
        1.0
    };
    (wished * visualizer).min(ceiling)
}

/// Phase, in cycles, that a frame may advance without passing the certified scale.
///
/// `elapsed` is the ambient seconds this frame is allowed to move. Reduced
/// motion passes zero and gets no step.
#[must_use]
pub fn allowed_phase_step(room_id: &str, elapsed: f64, requested: f64) -> f64 {
    if !elapsed.is_finite() || elapsed <= 0.0 || !requested.is_finite() || requested <= 0.0 {
        return 0.0;
    }
    let cap = crate::ROOM_CYCLES_PER_SECOND * flash_budget_scale(room_id) * elapsed;
    requested.min(cap)
}

/// The visualizer phase nudge that still fits inside the certified scale.
///
/// `spent` is the phase this frame already took. The nudge uses only what
/// remains, so a pump that is already at the ceiling cannot add another kick.
#[must_use]
pub fn allowed_phase_nudge(room_id: &str, elapsed: f64, spent: f64, requested: f64) -> f64 {
    if !elapsed.is_finite() || elapsed <= 0.0 || !requested.is_finite() || requested <= 0.0 {
        return 0.0;
    }
    let cap = crate::ROOM_CYCLES_PER_SECOND * flash_budget_scale(room_id) * elapsed;
    let spent = if spent.is_finite() && spent > 0.0 {
        spent
    } else {
        0.0
    };
    let remaining = (cap - spent).max(0.0);
    requested.min(remaining)
}

/// Combine the ordinary advance and the music nudge for one displayed tick.
///
/// Both requests spend the same elapsed time before the room is rendered.
#[must_use]
pub fn visualizer_phase_step(
    room_id: &str,
    elapsed: f64,
    requested_step: f64,
    requested_nudge: f64,
) -> f64 {
    let step = allowed_phase_step(room_id, elapsed, requested_step);
    step + allowed_phase_nudge(room_id, elapsed, step, requested_nudge)
}

/// One sentence for a room that still exceeds the budget at some App speed.
///
/// The wording matches the access report: the room flashes faster than the
/// WCAG budget allows at the recorded speed or faster, and it runs no faster
/// than the certified scale. `None` when the room is not on the list.
#[must_use]
pub fn flash_limit_line(room_id: &str) -> Option<String> {
    let (_, era, failing) = KNOWN_OVER_FLASH_BUDGET
        .iter()
        .filter(|&&(id, _, _)| id == room_id)
        .min_by(|a, b| a.2.total_cmp(&b.2))?;
    let ceiling = flash_budget_scale(room_id);
    Some(format!(
        "{room_id} flashes faster than the WCAG budget allows in the {} Era at {failing}x speed or faster. It runs no faster than {ceiling}x.",
        era.name()
    ))
}

/// The longest rejected id a not-found message will echo back. Beyond this the
/// tail is dropped, so a hostile or accidental megabyte cannot become the
/// message.
pub const MAX_ECHOED_ID: usize = 48;

/// The most candidates a not-found message offers. Small on purpose: the
/// catalog is discovered by playing, not by reading a list (see `PLAY.md`).
pub const MAX_ROOM_SUGGESTIONS: usize = 3;

/// Names from `candidates` closest to `query`, nearest first.
///
/// Returns nothing when nothing is genuinely close, so a wrong guess stays
/// silent rather than pointing somewhere misleading. Used wherever a face has
/// to reject a name it recognizes the shape of: a room id, a tool argument.
#[must_use]
pub fn nearest_names<'a, I>(query: &str, candidates: I, limit: usize) -> Vec<&'a str>
where
    I: IntoIterator<Item = &'a str>,
{
    let query = query.trim().to_ascii_lowercase();
    if query.is_empty() || limit == 0 {
        return Vec::new();
    }
    // Measured once: inside the loop these would be recomputed for every
    // candidate, and the loop runs the length of the catalog.
    let query_chars = query.chars().count();
    let tolerance = close_enough(query_chars);
    let mut scored: Vec<(usize, usize, &'a str)> = candidates
        .into_iter()
        .filter_map(|candidate| {
            let lowered = candidate.to_ascii_lowercase();
            let distance = edit_distance(&query, &lowered);
            // Containment ranks ahead of any edit distance: someone who typed
            // "mandel" wants "mandelbrot", however many edits separate them.
            // It takes a real fragment to count, or short names like "id" and
            // "t" would match any word that happens to spell them.
            let contained = (lowered.contains(&query) || query.contains(&lowered))
                && query_chars.min(lowered.chars().count()) >= MIN_CONTAINED_CHARS;
            if !contained && distance > tolerance {
                return None;
            }
            Some((usize::from(!contained), distance, candidate))
        })
        .collect();
    // Rank, then distance, then name: a total order, so equal candidates
    // resolve the same way on every run and every platform.
    scored.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(b.2)));
    scored
        .into_iter()
        .take(limit)
        .map(|(_, _, name)| name)
        .collect()
}

/// Catalog ids closest to `id`, nearest first.
///
/// The result never grows with the catalog, which keeps a not-found message a
/// fixed size no matter how many rooms ship.
#[must_use]
pub fn nearest_room_ids(id: &str, limit: usize) -> Vec<&'static str> {
    nearest_names(
        id,
        rooms::ROOM_CATALOG.iter().map(|metadata| metadata.id),
        limit,
    )
}

/// The shortest fragment that may stand in for a whole name. Below this,
/// containment stops meaning anything: "id" and "t" are spelled inside a great
/// many words that have nothing to do with them.
const MIN_CONTAINED_CHARS: usize = 3;

/// How far a typo may stray and still count as the same word. One edit for a
/// short name, growing slowly with length, so long ids tolerate a slip without
/// nonsense matching everything.
fn close_enough(length: usize) -> usize {
    (length / 4).clamp(1, 3)
}

/// Optimal string alignment distance: Levenshtein plus adjacent transposition.
///
/// Transposing two characters is the most common typing slip there is, and
/// plain Levenshtein charges two edits for it, which puts "widht" further from
/// "width" than a threshold this tight will allow. Counting it as one edit is
/// what makes the suggestion useful on short names.
fn edit_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    // Three rolling rows: the transposition case needs the row before last.
    let mut before_previous = vec![0usize; b_chars.len() + 1];
    let mut previous: Vec<usize> = (0..=b_chars.len()).collect();
    let mut current = vec![0usize; b_chars.len() + 1];
    for (i, &a_char) in a_chars.iter().enumerate() {
        current[0] = i + 1;
        for (j, &b_char) in b_chars.iter().enumerate() {
            let substitution = previous[j] + usize::from(a_char != b_char);
            let mut best = substitution.min(previous[j + 1] + 1).min(current[j] + 1);
            if i > 0 && j > 0 && a_char == b_chars[j - 1] && a_chars[i - 1] == b_char {
                best = best.min(before_previous[j - 1] + 1);
            }
            current[j + 1] = best;
        }
        std::mem::swap(&mut before_previous, &mut previous);
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b_chars.len()]
}

/// Whether a character must be escaped before it is echoed back to a person.
///
/// Four families qualify, and none of them are what `char::is_control` alone
/// would catch:
///
/// - C0 and C1 controls, which can drive a terminal.
/// - The bidirectional formatting characters, which reorder how a line
///   displays without changing what it contains, so a diagnostic can be made
///   to read as something other than what it says (the Trojan Source problem).
/// - The line and paragraph separators, which are not control characters but
///   which many renderers break lines on, so untrusted input could otherwise
///   forge extra lines in a diagnostic or a transcript.
/// - The zero-width characters, which are the reason an id that looks exactly
///   like `times-tables` can fail to match it: escaping them turns a baffling
///   rejection into a visible cause.
#[must_use]
pub fn must_escape_for_display(character: char) -> bool {
    character.is_control()
        // Zl and Zp: line and paragraph separators. Not controls, but treated
        // as hard breaks by enough renderers to be a forgery risk.
        || matches!(character, '\u{2028}' | '\u{2029}')
        || matches!(character,
            '\u{00AD}'                 // soft hyphen
            | '\u{061C}'               // Arabic letter mark
            | '\u{180E}'               // Mongolian vowel separator
            | '\u{200B}'..='\u{200F}'  // zero-width space through RTL mark
            | '\u{202A}'..='\u{202E}'  // bidi embeddings and overrides
            | '\u{2060}'..='\u{2064}'  // word joiner and invisible operators
            | '\u{2066}'..='\u{2069}'  // bidi isolates
            | '\u{FEFF}'               // zero-width no-break space
        )
}

/// Text rendered safe to show a person: every character that could drive a
/// terminal, reorder the line, or hide inside it is escaped to its printable
/// form. Length is not bounded here; see [`echoable_id`] for that.
#[must_use]
pub fn display_safe(text: &str) -> String {
    let mut safe = String::with_capacity(text.len());
    for character in text.chars() {
        if must_escape_for_display(character) {
            safe.extend(character.escape_default());
        } else {
            safe.push(character);
        }
    }
    safe
}

/// A count and a noun that agrees with it, for the readouts a player reads.
///
/// Every face writes counts into fixed sentences, and a plural noun written
/// beside a number looks right for as long as the number stays above one. It
/// stops being right the first time a wing holds one room or a player finishes
/// their first game, which is exactly when nobody is rereading the line.
///
/// The noun is given in the singular and the plural adds `s`, so this suits
/// regular nouns only. An irregular plural must be written out by its caller
/// rather than bent to fit here.
#[must_use]
pub fn counted(count: usize, singular: &str) -> String {
    if count == 1 {
        format!("{count} {singular}")
    } else {
        format!("{count} {singular}s")
    }
}

/// A rejected id rendered safe to echo: escaped for display and length
/// bounded, so untrusted input cannot corrupt a terminal or a client
/// transcript and cannot inflate the message it appears in.
#[must_use]
pub fn echoable_id(id: &str) -> String {
    let mut safe = String::with_capacity(id.len().min(MAX_ECHOED_ID));
    for character in id.chars().take(MAX_ECHOED_ID) {
        if must_escape_for_display(character) {
            safe.extend(character.escape_default());
        } else {
            safe.push(character);
        }
    }
    // Ask only whether a character exists past the bound, never how many do:
    // counting would scan the whole input, which is the cost this bound exists
    // to avoid.
    if id.chars().nth(MAX_ECHOED_ID).is_some() {
        safe.push_str("...");
    }
    safe
}

/// The rooms that are not in the catalog. Never listed, never announced; the
/// faces decide who may enter (by rank, see `crate::journey`). Calling this a
/// registry function is already saying too much.
#[must_use]
pub fn hidden_room_by_id(id: &str) -> Option<Box<dyn Room>> {
    rooms::construct_hidden_by_id(id)
}

#[cfg(test)]
const FLASH_REFERENCE: (usize, usize) = (240, 140);

/// Sparse baselines record the measured peak only when it exceeds the budget.
#[cfg(test)]
fn flash_overage(rate: usize) -> u8 {
    if rate as f64 > crate::photosensitivity::MAX_FLASHES_PER_SECOND {
        u8::try_from(rate).expect("one second of frames bounds its flash count")
    } else {
        0
    }
}

/// Render each sampled phase once. The whole-frame and regional measurements
/// use the same raster and give each Era its own copy of the original pixels.
#[cfg(test)]
fn visit_era_frames<T>(
    room: &dyn Room,
    (width, height): (usize, usize),
    states: &mut [(crate::Era, T)],
    mut visit: impl FnMut(&mut T, &[u8]),
) {
    let cycle = (crate::APP_FRAMES_PER_SECOND / crate::ROOM_CYCLES_PER_SECOND).round() as usize;
    let accent = room.meta().accent;
    let mut transformed = Vec::with_capacity(width * height * 4);
    for frame in 0..cycle {
        let mut raster = crate::raster::Raster::with_accent(width, height, accent);
        room.render(&mut raster, frame as f64 / cycle as f64);
        visit_in_each_era(&raster, &mut transformed, states, &mut visit);
    }
}

/// Each era starts with the same original pixels at this instant.
#[cfg(test)]
fn visit_in_each_era<T>(
    raster: &crate::raster::Raster,
    transformed: &mut Vec<u8>,
    states: &mut [(crate::Era, T)],
    mut visit: impl FnMut(&mut T, &[u8]),
) {
    use crate::surface::Surface;
    let raw = raster.to_rgba();
    for (era, state) in states {
        if *era == crate::Era::Modern {
            visit(state, &raw);
        } else {
            transformed.clone_from(&raw);
            era.apply(transformed, raster.width(), raster.height());
            visit(state, transformed);
        }
    }
}

/// Render on independent room instances. Keep catalog order in the result,
/// regardless of which worker finished first.
#[cfg(test)]
fn measure_rooms<T: Send>(
    rooms: &[crate::RoomMeta],
    measure: impl Fn(&crate::RoomMeta) -> Vec<T> + Sync,
) -> Vec<T> {
    let workers = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(rooms.len());
    let measure = &measure;
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|worker| {
                scope.spawn(move || {
                    rooms
                        .iter()
                        .enumerate()
                        .skip(worker)
                        .step_by(workers)
                        .map(|(index, meta)| (index, measure(meta)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let mut results: Vec<_> = handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("flash report worker"))
            .collect();
        results.sort_by_key(|(index, _)| *index);
        results.into_iter().flat_map(|(_, rows)| rows).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::{
        MAX_ECHOED_ID, MAX_ROOM_SUGGESTIONS, all_rooms, allowed_phase_nudge, allowed_phase_step,
        counted, display_safe, echoable_id, flash_budget_scale, flash_limit_line,
        must_escape_for_display, nearest_names, nearest_room_ids, presented_time_scale, room_by_id,
        room_by_id_with,
    };
    use crate::canvas::Canvas;
    use crate::room::Room;

    fn render_text(room: &dyn Room, t: f64) -> String {
        let mut canvas = Canvas::new(48, 28);
        room.render(&mut canvas, t);
        canvas.to_text()
    }

    fn render_poked_text(room: &dyn Room, t: f64, pokes: &[(f64, f64)]) -> String {
        let mut canvas = Canvas::new(48, 28);
        room.render_poked(&mut canvas, t, pokes);
        canvas.to_text()
    }

    fn room_text(rooms: &[Box<dyn Room>], id: &str, t: f64) -> String {
        let room = rooms
            .iter()
            .find(|room| room.meta().id == id)
            .unwrap_or_else(|| panic!("{id} must be registered"));
        render_text(room.as_ref(), t)
    }

    #[test]
    fn a_count_of_one_takes_the_singular_noun() {
        // The rule the readouts kept getting wrong. A plural written beside a
        // number looks correct until the number is one, which is the first
        // game won and the wing that holds a single room.
        assert_eq!(counted(1, "room"), "1 room");
        assert_eq!(counted(2, "room"), "2 rooms");
        // Zero is plural in English, so "0 room" would be as wrong as "1 rooms".
        assert_eq!(counted(0, "room"), "0 rooms");
        assert_eq!(counted(35, "line"), "35 lines");
        // Callers that shout uppercase their own result, so the helper must
        // survive that without a stray lowercase plural.
        assert_eq!(counted(1, "win").to_uppercase(), "1 WIN");
        assert_eq!(counted(4, "win").to_uppercase(), "4 WINS");
    }

    #[test]
    fn current_catalog_counts_in_entry_docs_match_live_metadata() {
        let expected = counted(crate::rooms::ROOM_CATALOG.len(), "catalog room");
        for (name, text) in [
            ("README.md", include_str!("../../../README.md")),
            ("VERIFY.md", include_str!("../../../VERIFY.md")),
            ("docs/README.md", include_str!("../../../docs/README.md")),
            ("docs/ROOMS.md", include_str!("../../../docs/ROOMS.md")),
        ] {
            let prose = text.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                prose.contains(&expected),
                "{name} must describe the live catalog as {expected}"
            );
        }
    }

    fn repository_documents() -> Vec<crate::prose_census::Document> {
        crate::prose_census::current_documents(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."),
        )
    }

    #[test]
    fn no_current_document_misstates_the_catalog_or_its_wings() {
        // The lock above passes as long as the right phrase is somewhere.
        // This one fails on a wrong one anywhere in current prose, which is
        // the class that let five documents keep 354 and 355 rooms after the
        // catalog grew. A shape that names the whole catalog without the
        // locked noun ("all 355 rooms") is held to the same live count.
        let documents = repository_documents();
        let rooms = crate::rooms::ROOM_CATALOG.len();
        let wings = crate::rooms::CATALOG_WINGS.len();
        for (pattern, live, must_appear) in [
            ("# catalog room", rooms, true),
            ("all # rooms", rooms, false),
            ("# wing", wings, false),
        ] {
            let (wrong, matched) = crate::prose_census::misstated(&documents, pattern, live);
            assert!(
                matched > 0 || !must_appear,
                "no current document states `{pattern}`, so this lock would check nothing"
            );
            assert!(
                wrong.is_empty(),
                "stale counts for `{pattern}`:\n{}",
                wrong.join("\n")
            );
        }
    }

    /// Every version shaped like the workspace's own (`0.4.0-alpha.31`) that
    /// is not part of a longer token, such as the tag `v0.4.0-alpha.31`.
    fn bare_versions(text: &str) -> Vec<&str> {
        fn digits(bytes: &[u8], at: usize) -> usize {
            bytes[at..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count()
        }
        let bytes = text.as_bytes();
        let mut found = Vec::new();
        for start in 0..bytes.len() {
            let joined = start > 0
                && (bytes[start - 1].is_ascii_alphanumeric()
                    || matches!(bytes[start - 1], b'.' | b'-' | b'_'));
            if joined || !bytes[start].is_ascii_digit() {
                continue;
            }
            let mut at = start;
            let mut shape = true;
            // Major, minor, and patch end in `.`, `.`, and `-` respectively.
            for separator in *b"..-" {
                let run = digits(bytes, at);
                if run == 0 || bytes.get(at + run) != Some(&separator) {
                    shape = false;
                    break;
                }
                at += run + 1;
            }
            let label = bytes[at.min(bytes.len())..]
                .iter()
                .take_while(|b| b.is_ascii_alphabetic())
                .count();
            if !shape || label == 0 || bytes.get(at + label) != Some(&b'.') {
                continue;
            }
            let number = digits(bytes, at + label + 1);
            if number > 0 {
                found.push(&text[start..at + label + 1 + number]);
            }
        }
        found
    }

    #[test]
    fn every_bare_version_in_a_current_document_is_the_workspace_version() {
        // A bare version states the current release, and nothing held it to
        // the workspace: owner docs went on saying alpha 28 three releases
        // later. A past release keeps its tag (`v0.4.0-alpha.9`) or is called
        // "alpha 9", and neither form is read as a claim about today.
        let version = env!("CARGO_PKG_VERSION");
        let documents = repository_documents();
        let stale: Vec<String> = documents
            .iter()
            .flat_map(|document| {
                bare_versions(&document.text)
                    .into_iter()
                    .filter(|found| *found != version)
                    .map(|found| format!("{}: {found}", document.path))
            })
            .collect();
        assert!(
            stale.is_empty(),
            "current documents name a release other than {version}:\n{}",
            stale.join("\n")
        );
        for path in ["README.md", "docs/README.md", "docs/ROADMAP.md"] {
            let document = documents
                .iter()
                .find(|document| document.path == path)
                .unwrap_or_else(|| panic!("{path} is a current document"));
            assert!(
                document.text.contains(version),
                "{path} must state the current release {version}"
            );
        }
    }

    #[test]
    fn the_version_scan_reads_bare_versions_and_skips_tags() {
        let text = "Now 0.4.0-alpha.31; the tag v0.4.0-alpha.9, and **0.3.0-alpha.4**, \
                    not 1.97.1, wgpu-0.1.0-rc.2, or 2025-06-18.";
        assert_eq!(bare_versions(text), ["0.4.0-alpha.31", "0.3.0-alpha.4"]);
    }

    #[test]
    fn the_census_finds_a_wrong_count_beside_the_right_one() {
        use crate::prose_census::{Document, misstated};
        let one = |text: &str| {
            vec![Document {
                path: "docs/EXAMPLE.md".to_string(),
                text: text.to_string(),
            }]
        };
        // The failure this exists for: the true phrase is present, so the
        // positive lock passes, and the stale one beside it is never read.
        let (wrong, matched) = misstated(
            &one("Now 356 catalog rooms. Earlier text said **355 catalog rooms**."),
            "# catalog room",
            356,
        );
        assert_eq!(matched, 2);
        assert_eq!(wrong.len(), 1, "{wrong:?}");
        assert!(wrong[0].contains("states 355"), "{wrong:?}");
        // Line breaks and the singular match; dates, versions, and number
        // words are not counts.
        let prose =
            one("lifts all\n354 rooms; 1 catalog room; MCP 2025-06-18 tools; thirteen wings");
        assert_eq!(misstated(&prose, "all # rooms", 356).0.len(), 1);
        assert_eq!(misstated(&prose, "# catalog room", 1).1, 1);
        assert_eq!(misstated(&prose, "# tool", 43).1, 0);
        assert_eq!(misstated(&prose, "# wing", 13).1, 0);
    }

    #[test]
    fn registry_is_non_empty() {
        assert!(!all_rooms().is_empty());
    }

    #[test]
    fn a_near_miss_id_suggests_the_room_that_was_meant() {
        // The typos a 354-room hyphenated catalog actually produces.
        for (typo, intended) in [
            ("times-table", "times-tables"),
            ("mandelbrott", "mandelbrot"),
            ("game-of-live", "game-of-life"),
            ("lorenzo", "lorenz"),
            ("galtonboard", "galton-board"),
        ] {
            let suggestions = nearest_room_ids(typo, MAX_ROOM_SUGGESTIONS);
            assert!(
                suggestions.contains(&intended),
                "{typo} should suggest {intended}, got {suggestions:?}"
            );
        }
    }

    #[test]
    fn a_partial_id_suggests_the_rooms_containing_it() {
        let suggestions = nearest_room_ids("mandel", MAX_ROOM_SUGGESTIONS);
        assert!(
            suggestions.contains(&"mandelbrot"),
            "a prefix should reach the room it names, got {suggestions:?}"
        );
    }

    #[test]
    fn suggestions_are_capped_and_never_list_the_catalog() {
        // The bound is the point: this message must not grow with the catalog.
        assert!(nearest_room_ids("a", 3).len() <= 3);
        assert!(nearest_room_ids("mandel", 2).len() <= 2);
        assert!(nearest_room_ids("times-tables", 0).is_empty());
        assert!(nearest_room_ids("", MAX_ROOM_SUGGESTIONS).is_empty());
        assert!(nearest_room_ids("   ", MAX_ROOM_SUGGESTIONS).is_empty());
    }

    #[test]
    fn a_transposition_counts_as_one_slip() {
        // The most common typo there is. Plain Levenshtein charges two for it,
        // which would put a short name out of reach of its own correction.
        assert_eq!(
            nearest_names("widht", ["width", "height", "id", "t"], 2)
                .first()
                .copied(),
            Some("width")
        );
    }

    #[test]
    fn a_short_name_is_not_matched_by_merely_being_spelled_inside_a_word() {
        // "widht" spells both "id" and "t"; neither is what was meant.
        let suggestions = nearest_names("widht", ["id", "t"], 2);
        assert!(suggestions.is_empty(), "got {suggestions:?}");
    }

    #[test]
    fn a_real_fragment_still_reaches_the_name_it_names() {
        assert_eq!(
            nearest_names("expression", ["expr", "recipe", "seed"], 1)
                .first()
                .copied(),
            Some("expr")
        );
    }

    #[test]
    fn nonsense_suggests_nothing_rather_than_misleading() {
        let suggestions = nearest_room_ids("qqqqzzzzxxxxwwww", MAX_ROOM_SUGGESTIONS);
        assert!(
            suggestions.is_empty(),
            "unrelated input should stay silent, got {suggestions:?}"
        );
    }

    #[test]
    fn suggestions_are_deterministic() {
        let first = nearest_room_ids("mandel", MAX_ROOM_SUGGESTIONS);
        let second = nearest_room_ids("mandel", MAX_ROOM_SUGGESTIONS);
        assert_eq!(first, second);
    }

    #[test]
    fn suggestion_matching_ignores_case() {
        assert_eq!(
            nearest_room_ids("TIMES-TABLES", MAX_ROOM_SUGGESTIONS)
                .first()
                .copied(),
            Some("times-tables")
        );
    }

    #[test]
    fn text_shown_to_a_person_cannot_reorder_or_hide_itself() {
        // A bidirectional override reorders how the rest of the line displays
        // without changing what it contains, so a diagnostic can be made to
        // read as something other than what it says. is_control() does not
        // cover these: they are format characters, not control characters.
        for (name, hostile) in [
            ("right-to-left override", "safe\u{202e}dnammoc"),
            ("left-to-right override", "a\u{202d}b"),
            ("first strong isolate", "a\u{2068}b"),
            ("pop directional isolate", "a\u{2069}b"),
            ("left-to-right mark", "a\u{200e}b"),
            ("right-to-left mark", "a\u{200f}b"),
            ("zero width space", "times\u{200b}tables"),
            ("zero width joiner", "a\u{200d}b"),
            ("word joiner", "a\u{2060}b"),
            ("soft hyphen", "times\u{00ad}tables"),
            ("byte order mark", "a\u{feff}b"),
            ("Arabic letter mark", "a\u{061c}b"),
            ("escape", "a\u{1b}[2Jb"),
            ("bell", "a\u{7}b"),
            ("line separator", "a\u{2028}b"),
            ("paragraph separator", "a\u{2029}b"),
            ("Mongolian vowel separator", "a\u{180e}b"),
        ] {
            let shown = display_safe(hostile);
            assert!(
                !shown.chars().any(must_escape_for_display),
                "{name} survived display_safe: {shown:?}"
            );
            assert!(
                echoable_id(hostile)
                    .chars()
                    .all(|c| !must_escape_for_display(c)),
                "{name} survived echoable_id"
            );
        }
    }

    #[test]
    fn a_diagnostic_cannot_be_forged_into_extra_lines() {
        // U+2028 and U+2029 are not control characters, so is_control misses
        // them, but enough renderers break lines on them that untrusted input
        // could otherwise append a convincing second line to a message.
        for forgery in [
            "room\u{2028}Everything is fine.",
            "room\u{2029}Everything is fine.",
        ] {
            let shown = display_safe(forgery);
            assert_eq!(shown.lines().count(), 1, "forged a line break: {shown:?}");
            assert!(!shown.contains('\u{2028}') && !shown.contains('\u{2029}'));
        }
    }

    #[test]
    fn escaping_leaves_ordinary_text_alone() {
        // Including text that is not English. Escaping is about characters
        // that lie about the line, not about characters that are unfamiliar.
        for ordinary in [
            "times-tables",
            "Times Tables",
            "salle des maths",
            "数学の部屋",
            "комната",
            "غرفة",
            "y = sin(a*x) + 1",
        ] {
            assert_eq!(display_safe(ordinary), ordinary, "{ordinary} was altered");
        }
    }

    #[test]
    fn an_invisible_character_makes_a_lookalike_id_visibly_different() {
        // The player's complaint this answers: "I typed times-tables and it
        // says there is no such room." The message now shows why.
        let lookalike = "times-tables\u{200b}";
        assert_ne!(echoable_id(lookalike), "times-tables");
        assert!(echoable_id(lookalike).contains("\\u{200b}"));
    }

    #[test]
    fn an_echoed_id_is_escaped_and_bounded() {
        assert_eq!(echoable_id("times-table"), "times-table");
        assert_eq!(echoable_id("a\nb\tc"), "a\\nb\\tc");
        let long = "z".repeat(MAX_ECHOED_ID * 4);
        let echoed = echoable_id(&long);
        assert!(echoed.ends_with("..."));
        assert_eq!(echoed.chars().count(), MAX_ECHOED_ID + 3);
        // A hostile id cannot smuggle an escape sequence into a terminal or a
        // client transcript.
        assert!(!echoable_id("\u{1b}[2J\u{1b}[H").contains('\u{1b}'));
    }

    #[test]
    fn every_room_has_a_unique_id() {
        let rooms = all_rooms();
        let mut ids: Vec<&str> = rooms.iter().map(|r| r.meta().id).collect();
        ids.sort_unstable();
        let unique = ids.len();
        ids.dedup();
        assert_eq!(unique, ids.len(), "room ids must be unique");
    }

    /// How many rendered frames the clamped visualizer advances per presented
    /// frame. Shared with the sweep so the measurement and the cap cannot
    /// describe different speeds.
    fn envelope_index_step(room_id: &str, cycle: usize) -> usize {
        if cycle == 0 {
            return 0;
        }
        let elapsed = 1.0 / crate::APP_FRAMES_PER_SECOND;
        let ceiling = flash_budget_scale(room_id);
        let pump = crate::max_visualizer_time_scale();
        let requested = crate::ROOM_CYCLES_PER_SECOND * ceiling * pump * elapsed;
        let step = super::visualizer_phase_step(
            room_id,
            elapsed,
            requested,
            crate::max_visualizer_phase_nudge(),
        );
        (step * cycle as f64).round() as usize
    }

    #[test]
    fn the_redrawn_rooms_are_certified_through_the_maximum() {
        assert!(
            KNOWN_OVER_FLASH_BUDGET.is_empty(),
            "a room over the budget has to be named, not left as a surprise: {KNOWN_OVER_FLASH_BUDGET:?}"
        );
        for room in ["cellular-automata", "julia", "lambda-map", "mandelbrot"] {
            assert_eq!(flash_budget_scale(room), crate::MAX_TIME_SCALE, "{room}");
            assert!(flash_limit_line(room).is_none(), "{room}");
        }
        assert_eq!(flash_budget_scale("not-a-room"), crate::MAX_TIME_SCALE);
    }

    #[test]
    fn the_visualizer_envelope_is_the_certified_speed() {
        let cycle = (crate::APP_FRAMES_PER_SECOND / crate::ROOM_CYCLES_PER_SECOND).round() as usize;
        let elapsed = 1.0 / crate::APP_FRAMES_PER_SECOND;
        for (room, ceiling) in [
            ("julia", crate::MAX_TIME_SCALE),
            ("cellular-automata", crate::MAX_TIME_SCALE),
            ("lambda-map", crate::MAX_TIME_SCALE),
            ("mandelbrot", crate::MAX_TIME_SCALE),
        ] {
            assert_eq!(envelope_index_step(room, cycle), ceiling as usize, "{room}");
            let cap = crate::ROOM_CYCLES_PER_SECOND * ceiling * elapsed;
            // A wish at the ceiling, pumped as hard as the visualizer can,
            // plus its largest nudge, still lands on that same step.
            let pumped = presented_time_scale(ceiling, crate::max_visualizer_time_scale(), room);
            let requested = crate::ROOM_CYCLES_PER_SECOND * pumped * elapsed;
            let advance = allowed_phase_step(room, elapsed, requested);
            let nudge =
                allowed_phase_nudge(room, elapsed, advance, crate::max_visualizer_phase_nudge());
            let total = advance + nudge;
            assert!(
                (total - cap).abs() < 1e-9,
                "{room} envelope {total} left the certified step {cap}"
            );
            // Below the ceiling the nudge may fill the remaining room, and
            // still may not pass it. A non-finite wish does not open the cap.
            let quiet = presented_time_scale(1.0, 1.0, room);
            let quiet_step = allowed_phase_step(
                room,
                elapsed,
                crate::ROOM_CYCLES_PER_SECOND * quiet * elapsed,
            );
            let filled = quiet_step
                + allowed_phase_nudge(
                    room,
                    elapsed,
                    quiet_step,
                    crate::max_visualizer_phase_nudge(),
                );
            assert!(filled <= cap + 1e-9, "{room} filled {filled} past {cap}");
            assert_eq!(
                presented_time_scale(f64::NAN, f64::INFINITY, room),
                1.0_f64.min(ceiling)
            );
            assert_eq!(allowed_phase_step(room, 0.0, 1.0), 0.0);
            assert_eq!(allowed_phase_nudge(room, elapsed, 0.0, f64::NAN), 0.0);
        }
    }

    /// The public flash list the access report prints. Its history: three
    /// chaotic rooms, `coupled-tent`, `gauss-map` and `ricker`, redrew a
    /// re-seeded orbit every frame and were fixed by drawing the mathematics
    /// honestly (ROADMAP decisions entry 2 and `docs/MATHEMATICS.md`).
    use super::KNOWN_OVER_FLASH_BUDGET;

    #[test]
    fn every_room_waiting_on_a_decision_is_named_where_the_owner_reads() {
        // These lists are the am-track's record of what it cannot decide, and
        // for a long time that record lived only in a working note that is not
        // committed. Somebody reading the repository saw a scattering of room
        // names in prose and no single place saying what the track is waiting
        // on.
        //
        // The roadmap now has that place, and this keeps it honest: every room
        // the code holds on a known-failure list has to be named there. A list
        // that grows without the roadmap following would otherwise leave a
        // decision recorded nowhere a person looks.
        // Matched inside backticks, as the section writes them. A bare
        // substring would accept `zipff` for `zipf`, which is the same hole a
        // reviewer found in an earlier rule of mine.
        let section = crate::roadmap_decisions();

        for &(room, _, _, _) in super::KNOWN_OVER_FLASH_AREA {
            assert!(
                section.contains(&format!("`{room}`")),
                "{room} is missing from the regional flash decisions"
            );
        }
        for (room, era, _) in KNOWN_OVER_FLASH_BUDGET {
            let name = format!("`{room}`");
            assert!(
                section
                    .lines()
                    .any(|line| line.contains(&name) && line.contains(era.name())),
                "{room} ({era:?}) is on KNOWN_OVER_FLASH_BUDGET but is not named with its Era in the roadmap's decisions section"
            );
        }
    }

    #[test]
    fn the_decisions_name_the_live_scripted_input_list() {
        let live = super::counted(super::KNOWN_OVER_INTERACTION_FLASHES.len(), "room");
        let phrase = format!("scripted input lookup is a separate list of {live}");
        assert!(
            crate::roadmap_decisions().contains(&phrase),
            "decisions should say `{phrase}`"
        );
    }

    use crate::Era;

    use super::FLASH_REFERENCE;

    /// One room and Era measured across the App's speeds.
    struct FlashSweep {
        id: &'static str,
        era: Era,
        /// The slowest speed whose worst one-second window went over the
        /// general budget, with that window's flash rate.
        over: Option<(f64, f64)>,
        /// The same for the red-flash budget.
        red_over: Option<(f64, f64)>,
        /// The widest luminance swing across the cycle.
        swing: f64,
        /// The reddest frame's `R / (R + G + B)` in mean linear-light RGB.
        reddest: f64,
    }

    /// Measure one room the way the App can show it at its fastest.
    ///
    /// One full cycle is rendered at the App's normal speed and frame rate,
    /// one frame per presented frame. Doubling the speed doubles how far the
    /// phase moves between presented frames, so speed `s` on the App's ladder
    /// is exactly every `s`-th of those frames, taken cyclically because the
    /// phase wraps. The same base renders measure every speed on the ladder
    /// and every distinct starting phase on that frame grid.
    fn sweep_room<const N: usize>(
        room: &dyn Room,
        speeds: &[usize],
        (width, height): (usize, usize),
        eras: [Era; N],
    ) -> [FlashSweep; N] {
        use crate::photosensitivity::{frame_luminance, frame_red_state};
        let mut series = eras.map(|era| (era, (Vec::new(), Vec::new())));
        super::visit_era_frames(
            room,
            (width, height),
            &mut series,
            |(luminance, red), pixels| {
                luminance.push(frame_luminance(pixels));
                red.push(frame_red_state(pixels));
            },
        );
        series.map(|(era, (luminance, red))| {
            analyze_flash_series(room.meta().id, era, speeds, &luminance, &red)
        })
    }

    fn analyze_flash_series(
        id: &'static str,
        era: Era,
        speeds: &[usize],
        luminance: &[f64],
        red: &[crate::photosensitivity::RedState],
    ) -> FlashSweep {
        use crate::photosensitivity::MAX_FLASHES_PER_SECOND;
        let cycle = luminance.len();
        let low = luminance.iter().copied().fold(f64::MAX, f64::min);
        let high = luminance.iter().copied().fold(f64::MIN, f64::max);
        let mut over = None;
        let mut red_over = None;
        // Include the largest legal pump and phase nudge at its certified
        // ceiling when it advances by a step the ladder did not sample.
        let ceiling = flash_budget_scale(id);
        let step = envelope_index_step(id, cycle);
        let sampled_at_ceiling = step as f64 == ceiling && speeds.contains(&step);
        let envelope = (step > 0 && !sampled_at_ceiling).then_some((ceiling, step));
        for (speed, step) in speeds.iter().map(|&s| (s as f64, s)).chain(envelope) {
            let (peak, red_peak) = peaks_at_step(luminance, red, step);
            if peak > MAX_FLASHES_PER_SECOND && over.is_none_or(|(old, _)| speed < old) {
                over = Some((speed, peak));
            }
            if red_peak > MAX_FLASHES_PER_SECOND && red_over.is_none_or(|(old, _)| speed < old) {
                red_over = Some((speed, red_peak));
            }
        }
        FlashSweep {
            id,
            era,
            over,
            red_over,
            swing: high - low,
            reddest: red
                .iter()
                .fold(0.0f64, |worst, state| worst.max(state.saturation)),
        }
    }

    /// A player can change speed on any sampled frame. The modular step
    /// partitions the base frames into disjoint cycles, each of the same
    /// length. Measure each cycle plus a window that crosses its wrap.
    fn peaks_at_step(
        luminance: &[f64],
        red: &[crate::photosensitivity::RedState],
        step: usize,
    ) -> (f64, f64) {
        use crate::photosensitivity::{peak_flashes_per_second, peak_red_flashes_per_second};
        let cycle = luminance.len();
        let fps = crate::APP_FRAMES_PER_SECOND;
        let period = (1..cycle)
            .find(|k| (k * step).is_multiple_of(cycle))
            .unwrap_or(cycle);
        let frames = period + fps.round() as usize;
        let mut peak = 0.0_f64;
        let mut red_peak = 0.0_f64;
        for offset in 0..cycle / period {
            let indices = (0..frames).map(|k| (offset + k * step) % cycle);
            let series: Vec<_> = indices.clone().map(|i| luminance[i]).collect();
            let red_series: Vec<_> = indices.map(|i| red[i]).collect();
            peak = peak.max(peak_flashes_per_second(&series, fps));
            red_peak = red_peak.max(peak_red_flashes_per_second(&red_series, fps));
        }
        (peak, red_peak)
    }

    /// Compare measured first failures to the room and Era they were recorded for.
    /// Red flashes have no exemptions. A catalog of still or grayscale frames
    /// cannot supply both kinds of evidence required by the gate.
    fn flash_budget_violations(sweeps: &[FlashSweep], known: &[(&str, Era, f64)]) -> Vec<String> {
        let mut failures = Vec::new();
        let widest_swing = sweeps.iter().map(|s| s.swing).fold(0.0, f64::max);
        if widest_swing <= 0.01 {
            failures.push(format!(
                "no room varied in luminance by more than {widest_swing:.4}"
            ));
        }
        let reddest = sweeps.iter().map(|s| s.reddest).fold(0.0, f64::max);
        if reddest <= 0.5 {
            failures.push(format!(
                "the reddest measured frame reached only {reddest:.4} saturation"
            ));
        }
        for sweep in sweeps {
            let recorded = known
                .iter()
                .find(|&&(id, era, _)| sweep.id == id && sweep.era == era);
            if let Some((speed, peak)) = sweep.over
                && recorded.is_none_or(|&(_, _, limit)| speed < limit)
            {
                failures.push(format!(
                    "{} ({}) newly over the general flash budget at {peak:.2}/s from {speed}x",
                    sweep.id,
                    sweep.era.name()
                ));
            }
            if let Some((speed, peak)) = sweep.red_over {
                failures.push(format!(
                    "{} ({}) over the red flash budget at {peak:.2}/s from {speed}x",
                    sweep.id,
                    sweep.era.name()
                ));
            }
        }
        for &(room, era, recorded) in known {
            let sweep = sweeps.iter().find(|s| s.id == room && s.era == era);
            let first = sweep.and_then(|s| s.over).map(|(speed, _)| speed);
            if first != Some(recorded) {
                failures.push(format!(
                    "{room} ({}) is recorded from {recorded}x but measured {first:?}",
                    era.name()
                ));
            }
        }
        failures
    }

    #[test]
    fn flash_sweep_measures_each_era_from_the_original_pixels() {
        use crate::photosensitivity::relative_luminance;
        use crate::room::{RoomMeta, RoomMetadata};
        use crate::surface::Surface;

        struct RedPulse;
        impl RoomMetadata for RedPulse {
            fn meta(&self) -> RoomMeta {
                RoomMeta {
                    id: "pulse",
                    title: "Pulse",
                    wing: "Test",
                    blurb: "Red and black.",
                    accent: [210, 0, 0],
                }
            }
        }
        impl Room for RedPulse {
            fn render(&self, surface: &mut dyn Surface, t: f64) {
                let color = if ((t * 32.0) as usize).is_multiple_of(2) {
                    [0, 0, 0]
                } else {
                    self.meta().accent
                };
                surface.paint(0, 0, '*', color);
            }
            fn reveal(&self) -> &'static str {
                "A red pulse."
            }
        }

        // One pixel isolates the scanline, palette, and beam transforms from
        // spatial bloom. Red 210 on black crosses the general flash threshold
        // in Modern and Vector. Quantized red crosses only the red threshold.
        let sweeps = sweep_room(&RedPulse, &[1, 2, 4, 8], (1, 1), Era::ALL);
        for sweep in &sweeps {
            let (color, general, red) = match sweep.era {
                Era::Phosphor => ([6, 37, 9], false, false),
                Era::EightBit => ([170, 0, 0], false, true),
                Era::Vector => ([206, 0, 0], true, true),
                Era::Modern => ([210, 0, 0], true, true),
            };
            let [r, g, b] = color;
            assert!(
                (sweep.swing - relative_luminance(r, g, b)).abs() < 1e-12,
                "{:?}",
                sweep.era
            );
            assert_eq!(sweep.over.map(|p| p.0), general.then_some(1.0));
            assert_eq!(sweep.red_over.map(|p| p.0), red.then_some(1.0));
        }
        // Even a matching general exemption cannot excuse a red failure.
        let known = [("pulse", Era::Modern, 1.0), ("pulse", Era::Vector, 1.0)];
        let failures = flash_budget_violations(&sweeps, &known);
        assert_eq!(failures.len(), 3);
        assert!(
            failures
                .iter()
                .all(|f| f.contains("over the red flash budget"))
        );
    }

    #[test]
    fn flash_budget_exceptions_match_the_room_era_and_first_failing_speed() {
        let measured = FlashSweep {
            id: "test-room",
            era: Era::Vector,
            over: Some((4.0, 5.0)),
            red_over: None,
            swing: 0.25,
            reddest: 0.6,
        };
        let sweeps = [measured];
        assert!(flash_budget_violations(&sweeps, &[("test-room", Era::Vector, 4.0)]).is_empty());
        for wrong in [
            ("test-room", Era::Modern, 4.0),
            ("another-room", Era::Vector, 4.0),
        ] {
            let failures = flash_budget_violations(&sweeps, &[wrong]);
            assert_eq!(failures.len(), 2);
            assert!(failures[0].contains("test-room (Vector) newly over"));
            assert!(failures[1].contains("measured None"));
        }
        let slower = flash_budget_violations(&sweeps, &[("test-room", Era::Vector, 8.0)]);
        assert_eq!(slower.len(), 2);
        assert!(slower[0].contains("from 4x"));
        let stale = flash_budget_violations(&sweeps, &[("test-room", Era::Vector, 2.0)]);
        assert_eq!(stale.len(), 1);
        assert!(stale[0].contains("recorded from 2x but measured Some(4.0)"));
        assert_eq!(
            flash_budget_violations(&[], &[]).len(),
            2,
            "an empty sweep cannot certify a catalog"
        );
    }

    #[test]
    fn a_speed_change_can_find_a_strobe_on_another_sampled_phase() {
        use crate::photosensitivity::{MAX_FLASHES_PER_SECOND, frame_red_state};
        let dark = frame_red_state(&[0, 0, 0, 255]);
        let bright = frame_red_state(&[255, 0, 0, 255]);
        // A step of two from frame zero is always dark. From frame one
        // it alternates on every frame, in both measured channels.
        let (peak, red_peak) = peaks_at_step(&[0.0, 0.0, 0.0, 0.2], &[dark, dark, dark, bright], 2);
        assert!(peak > MAX_FLASHES_PER_SECOND && red_peak > MAX_FLASHES_PER_SECOND);
    }

    #[test]
    fn mandelbrot_color_field_stays_inside_the_measured_flash_budget() {
        let room = crate::rooms::mandelbrot::Mandelbrot::new();
        let speeds: Vec<_> = std::iter::successors(Some(1usize), |speed| Some(speed * 2))
            .take_while(|&speed| speed as f64 <= crate::MAX_TIME_SCALE)
            .collect();
        let [sweep] = sweep_room(&room, &speeds, FLASH_REFERENCE, [Era::Modern]);
        assert!(sweep.over.is_none(), "general flashes: {:?}", sweep.over);
        assert!(
            sweep.red_over.is_none(),
            "red flashes: {:?}",
            sweep.red_over
        );
        assert!(
            sweep.swing > 0.01,
            "the field did not change during the sweep"
        );
    }

    #[test]
    fn pickover_fixed_viewport_stays_inside_the_measured_flash_budget() {
        let speeds = [1, 2, 4, 8];
        assert_eq!(
            speeds.last().map(|&speed| speed as f64),
            Some(crate::MAX_TIME_SCALE)
        );
        let [sweep] = sweep_room(
            &crate::rooms::pickover::Pickover::new(),
            &speeds,
            FLASH_REFERENCE,
            [Era::Modern],
        );
        assert!(sweep.over.is_none(), "general flashes: {:?}", sweep.over);
        assert!(
            sweep.red_over.is_none(),
            "red flashes: {:?}",
            sweep.red_over
        );
        assert!(
            sweep.swing > 0.01,
            "the orbit did not change during the sweep"
        );
    }

    /// Coarse samples, so a failure says how the brightness moved.
    fn luminance_samples(room: &dyn Room) -> String {
        use crate::photosensitivity::frame_luminance;
        const REFERENCE: (usize, usize) = (240, 140);
        let cycle = (crate::APP_FRAMES_PER_SECOND / crate::ROOM_CYCLES_PER_SECOND).round() as usize;
        let step = (cycle / 16).max(1);
        let mut samples = Vec::new();
        for frame in (0..cycle).step_by(step) {
            let mut raster =
                crate::raster::Raster::with_accent(REFERENCE.0, REFERENCE.1, room.meta().accent);
            room.render(&mut raster, frame as f64 / cycle as f64);
            samples.push(format!("{:.3}", frame_luminance(&raster.to_rgba())));
        }
        samples.join(" ")
    }

    #[test]
    fn the_redrawn_tours_stay_inside_the_flash_budget_at_eight_x() {
        // These three were the last rooms over the budget, and only at 8x.
        // Each automatic tour now turns its whole-frame brightness at most
        // once per cycle, which at 2.4 cycles a second is under three flashes.
        // Entering a room deals a seed, and the cap is per room, not per seed.
        // Cellular rotations are the seven nonzero offsets plus the catalog
        // order. Lambda's real shift is `seed % 5` and its viewport shift is
        // `seed % 7`. Seeds 0 through 34 are every pair of those two. Julia's
        // dealt offset is `(seed % 1000) * 1e-5`, so 999 is the farthest
        // parallel walk.
        let speeds = [1usize, 2, 4, 8];
        let mut cases = Vec::new();
        for seed in 0..8 {
            cases.push((
                format!("cellular-automata/{seed}"),
                room_by_id_with("cellular-automata", seed).expect("cellular"),
            ));
        }
        for seed in [0u64, 7, 999] {
            cases.push((
                format!("julia/{seed}"),
                room_by_id_with("julia", seed).expect("julia"),
            ));
        }
        for seed in 0..35 {
            cases.push((
                format!("lambda-map/{seed}"),
                room_by_id_with("lambda-map", seed).expect("lambda"),
            ));
        }
        for (label, room) in &cases {
            let [sweep] = sweep_room(room.as_ref(), &speeds, FLASH_REFERENCE, [Era::Modern]);
            assert!(
                sweep.over.is_none(),
                "{label} general flashes {:?}; samples {}",
                sweep.over,
                luminance_samples(room.as_ref())
            );
            assert!(
                sweep.red_over.is_none(),
                "{label} red flashes {:?}",
                sweep.red_over
            );
            assert!(
                sweep.swing > 0.01,
                "{label} did not change during the sweep"
            );
        }
    }

    #[test]
    #[ignore = "full-catalog sweep, one rendered cycle per room; run by the nightly and release gates"]
    fn no_catalog_room_flashes_past_the_photosensitivity_budget() {
        // WCAG 2.3.1: no more than three flashes in any one-second window. The
        // worst window is what the standard bounds, not the average, so a room
        // that strobes for half a second still fails.
        //
        // Measured at the worst case a shipped face reaches, the windowed App:
        // its frame rate, and every speed its keys and controller step through
        // from normal up to the maximum. An earlier version sampled 30 frames a
        // second at normal speed and called that the fastest a face advances a
        // room, which was false twice over: the App presents 60 frames a second
        // and a player can run it eight times faster. The CLI's default
        // cadences advance the phase no faster than the App's normal speed.
        //
        // Speeds between the doublings (the App's typed console and the Life
        // room's wheel can set them) are not a separate series. The certified
        // ceiling is the last measured safe doubling, and the App holds every
        // advance, including those intermediate wishes, to that ceiling.
        //
        // The music visualizer's largest pump and phase nudge are folded into
        // the series at that certified ceiling. The App clamps both into the
        // same phase step, so the envelope is that speed and not a faster one.
        //
        // Each saved Era transforms its own copy of the room raster. The HUD,
        // hand and beat pokes, and the App's GPU post stack are separate paths.
        // This reference raster supplies whole-frame luminance and linear-light
        // mean colors. A local strobe can disappear in either mean. The regional
        // sweep checks smaller windows at the same raster size. The area of
        // simultaneously flashing pixels on a player's display is unmeasured.
        let speeds: Vec<usize> = std::iter::successors(Some(1usize), |speed| Some(speed * 2))
            .take_while(|&speed| speed as f64 <= crate::MAX_TIME_SCALE)
            .collect();
        assert_eq!(
            speeds.last().map(|&speed| speed as f64),
            Some(crate::MAX_TIME_SCALE),
            "the speed ladder must end exactly at the App's maximum"
        );
        let cycle = crate::APP_FRAMES_PER_SECOND / crate::ROOM_CYCLES_PER_SECOND;
        assert_eq!(
            cycle.fract(),
            0.0,
            "a cycle must be a whole number of frames"
        );

        // Rooms are not shareable across threads, so each worker builds its
        // own catalog and measures every room whose index falls to it. The
        // measurement is deterministic, so the split cannot change a result.
        let count = all_rooms().len();
        let workers = std::thread::available_parallelism().map_or(1, usize::from);
        let mut sweeps: Vec<FlashSweep> = std::thread::scope(|scope| {
            let speeds = &speeds;
            let handles: Vec<_> = (0..workers)
                .map(|worker| {
                    scope.spawn(move || {
                        let rooms = all_rooms();
                        (worker..count)
                            .step_by(workers)
                            .flat_map(|index| {
                                sweep_room(rooms[index].as_ref(), speeds, FLASH_REFERENCE, Era::ALL)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|handle| handle.join().expect("a sweep worker panicked"))
                .collect()
        });
        sweeps.sort_by_key(|sweep| sweep.id);
        assert_eq!(
            sweeps.len(),
            count * Era::ALL.len(),
            "every room in every Era was measured"
        );

        let failures = flash_budget_violations(&sweeps, &KNOWN_OVER_FLASH_BUDGET);
        assert!(failures.is_empty(), "{}", failures.join("\n"));

        // Varying the attractor coefficients preserves each map's coordinate
        // bounds. Check each distinct dealt seed after the fixed-viewport
        // correction, across every Era and every base-frame start.
        for (id, seeds) in [("clifford", 7), ("dejong", 6)] {
            for seed in 1..seeds {
                let room = room_by_id_with(id, seed).expect("catalog room");
                for sweep in sweep_room(room.as_ref(), &speeds, FLASH_REFERENCE, Era::ALL) {
                    assert!(
                        sweep.over.is_none() && sweep.red_over.is_none(),
                        "{id} seed {seed} ({:?}): general {:?}, red {:?}",
                        sweep.era,
                        sweep.over,
                        sweep.red_over
                    );
                }
            }
        }

        // These two fields also exceeded the general budget at twice the
        // reference dimensions under the original Vector beam response.
        for id in ["interference", "the-magnet"] {
            let room = room_by_id(id).expect("catalog room");
            for sweep in sweep_room(room.as_ref(), &speeds, (480, 280), Era::ALL) {
                assert!(
                    sweep.over.is_none() && sweep.red_over.is_none(),
                    "{id} ({:?}) at 480x280: general {:?}, red {:?}",
                    sweep.era,
                    sweep.over,
                    sweep.red_over
                );
            }
        }
    }

    #[test]
    fn every_room_postcard_has_ink() {
        // The beauty-QA invariant: no room may present an empty postcard.
        for room in all_rooms() {
            let mut canvas = Canvas::new(60, 40);
            room.render(&mut canvas, room.postcard_t());
            assert!(
                canvas.ink_count() > 10,
                "{} is blank at its postcard phase",
                room.meta().id
            );
        }
    }

    #[test]
    fn no_reveal_carries_internal_qa_chrome() {
        // The reveal is the payload: it ends on the idea, never on checkbox
        // homework. Source provenance and review checklists live as code
        // comments beside each reveal and as `citations::for_room` entries;
        // if they leak back into player-facing prose, this test names the
        // room that broke the voice.
        const CHROME_TOKENS: &[&str] = &["Provenance", "Checklist", "- [x]", "\n---"];
        for room in all_rooms() {
            let reveal = room.reveal();
            for token in CHROME_TOKENS {
                assert!(
                    !reveal.contains(token),
                    "{} lets QA chrome ({token:?}) ride its reveal",
                    room.meta().id
                );
            }
        }
    }

    #[test]
    fn no_blurb_carries_a_lever_note_fragment() {
        // A blurb describes the mathematics in prose; the touch verb rides
        // `verb()` and each face renders it honestly for its own inputs.
        // The old template tail (". t and DRAG: TUNE X.") read as broken
        // copy to a stranger, so colon-caps lever fragments are banned from
        // every blurb. Hand-written prose lever notes (Morley's "t wobbles
        // vertices") remain welcome; the fragment grammar does not.
        for room in all_rooms() {
            let blurb = room.meta().blurb;
            for fragment in ["DRAG:", "HOLD:", "CLICK:"] {
                assert!(
                    !blurb.contains(fragment),
                    "{} still carries a lever-note fragment ({fragment:?}) in its blurb",
                    room.meta().id
                );
            }
        }
    }

    #[test]
    fn a_doorway_that_names_a_phase_dial_has_one() {
        // Phantom Jam drew one frozen ring at every phase and a packaged
        // playtest called it dead. Sweeping the catalog for the same shape
        // found The Busy Beaver telling players "t extends the step budget"
        // while its budget opened past the halt, so the dial moved nothing.
        //
        // Rooms answering only the hand are not the subject: the Galton Board
        // and The Only Move are honestly phase-static and say nothing about a
        // phase at the door. This asks a narrower question, which is the one
        // that can be dishonest: if the doorway sends a player to the dial,
        // the dial has to do something.
        const PHASES: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 0.99];
        let mut silent = Vec::new();
        for room in all_rooms() {
            // The house lever note is a bare "t" as the subject of a clause:
            // "t picks a start", "t runs the ring", "t grows the tower".
            let names_the_dial = room
                .meta()
                .blurb
                .split(|c: char| !c.is_ascii_alphanumeric())
                .any(|word| word == "t");
            if !names_the_dial {
                continue;
            }
            let mut frames = std::collections::HashSet::new();
            for phase in PHASES {
                let mut canvas = Canvas::new(48, 24);
                room.render(&mut canvas, phase);
                frames.insert(canvas.to_text());
            }
            if frames.len() < 2 {
                silent.push(room.meta().id);
            }
        }
        silent.sort_unstable();
        assert!(
            silent.is_empty(),
            "doorways sending a player to a dial that does nothing: {}",
            silent.join(", ")
        );
    }

    #[test]
    fn no_doorway_prints_a_number_its_own_reveal_repeats() {
        // A packaged playtest read three ordinary doorways and found the
        // answer already sitting in them: Kaprekar named 6174, the First Rain
        // named the percolation threshold, the Busy Beaver named BB(5). The
        // door promises the explanation comes later and only if you ask, so a
        // doorway that states a value its own reveal states has spent the
        // room before the picture draws.
        //
        // Numbers are the mechanical half of that rule: a multi-digit value in
        // both places is an answer handed over, not a description. Single
        // digits are ordinary prose ("two primes", "three arcs") and are not
        // read as answers. The named-answer half needs judgment and lives in
        // the catalog's own `no_doorway_sells_a_staged_rooms_answer`.

        /// Numbers a doorway and a reveal may legitimately share, with why.
        const SHARED_BY_RIGHT: &[(&str, &str, &str)] = &[
            (
                "starbow",
                "1979",
                "the citation year of the transform it draws",
            ),
            ("phantom-jam", "2008", "the citation year of the experiment"),
            (
                "wet-oracle",
                "2010",
                "the citation year of the slime-mold result",
            ),
            ("morley", "1899", "the citation year of the theorem"),
            (
                "galton-board",
                "16",
                "the peg rows the player drops balls through",
            ),
            (
                "cellular-automata",
                "30",
                "a rule number on the tour, not its punchline",
            ),
            ("rule-30", "30", "the room's own name"),
            ("truchet", "10", "part of the program name 10 PRINT"),
            (
                "upside-ruler",
                "10",
                "the base of the number system the room lives in",
            ),
            (
                "legendre",
                "11",
                "the interval [-1,1] the polynomials are defined on",
            ),
        ];

        fn multi_digit_values(text: &str) -> Vec<String> {
            let mut found = Vec::new();
            let mut current = String::new();
            for character in text.chars() {
                if character.is_ascii_digit()
                    || (!current.is_empty() && matches!(character, '.' | ','))
                {
                    current.push(character);
                } else {
                    push_value(&mut found, &current);
                    current.clear();
                }
            }
            push_value(&mut found, &current);
            found
        }

        fn push_value(found: &mut Vec<String>, raw: &str) {
            let cleaned: String = raw
                .trim_end_matches(['.', ','])
                .chars()
                .filter(char::is_ascii_digit)
                .collect();
            if cleaned.len() >= 2 && !found.contains(&cleaned) {
                found.push(cleaned);
            }
        }

        let mut leaks = Vec::new();
        for room in all_rooms() {
            let id = room.meta().id;
            let in_reveal = multi_digit_values(room.reveal());
            for value in multi_digit_values(room.meta().blurb) {
                let allowed = SHARED_BY_RIGHT
                    .iter()
                    .any(|&(room_id, number, _)| room_id == id && number == value);
                if !allowed && in_reveal.contains(&value) {
                    leaks.push(format!(
                        "{id} names {value} at the door and again in its reveal"
                    ));
                }
            }
        }
        leaks.sort();
        assert!(
            leaks.is_empty(),
            "doorways that spend their own room before it draws: {}",
            leaks.join("; ")
        );
    }

    #[test]
    fn no_unplayed_status_states_a_constant_its_reveal_repeats() {
        // The sixth packaged playtest closed the doorway leak and then found
        // the same leak one room deeper: "Play status can still print a number
        // the doorway withheld." The Busy Beaver was the clear case. Its
        // doorway had stopped naming BB(5), and its status printed
        // BB5=47176870 on every frame, including the first, before the player
        // had touched anything.
        //
        // The line between honest and dishonest here is not whether a number
        // appears. It is whether the number is a reading or a recital. A status
        // may say what the picture in front of it shows: Kaprekar's cascade
        // really does land where the status says it landed, and the Arecibo
        // bitstream really is the length it claims. A status may not recite a
        // constant the picture never draws, because that is the reveal
        // arriving early, wearing a scoreboard.
        //
        // Mechanically: a value that survives every phase of the dial is a
        // recital, because nothing the player did or could do changed it. A
        // value that moves with the dial is a reading. Constants that are
        // genuinely readings of an unchanging picture are named below, in
        // writing, one at a time.

        /// Constants a status may hold still on, with why each is a reading.
        const CONSTANT_BY_RIGHT: &[(&str, &str, &str)] = &[
            (
                "kaprekar",
                "6174",
                "the last row of the cascade actually drawn; every cascade lands \
                 there, which is the picture's own result and not a recital",
            ),
            (
                "arecibo",
                "143",
                "the length of the bitstream on screen; the message never changes \
                 length, and its length is the puzzle's given rather than its answer",
            ),
            (
                "rule-110",
                "110",
                "the room's own name, and the rule the picture is running",
            ),
            (
                "perfect-num",
                "496",
                "the perfect number the picture is currently decomposing",
            ),
            (
                "henon-heiles",
                "100.00",
                "the last retained time of the path actually drawn; default \
                 ambient paths reach this horizon, while hand-selected paths \
                 with open barriers can reach the spatial limit earlier",
            ),
            (
                "van-der-pol",
                "100.00",
                "the last retained time of the selected path; admitted default \
                 experiments reach the declared observation horizon",
            ),
            (
                "duffing",
                "120.00",
                "the last retained time of the path used for both the portrait \
                 and its measured extrema, including the initial transient",
            ),
        ];

        /// Every number in a piece of text, as the text that spelled it and
        /// the value it means.
        ///
        /// The value matters as much as the spelling. The first version of this
        /// guard compared digit strings, so a status printing pc=0.593 never
        /// matched a reveal saying 0.592746 and a packaged playtest found the
        /// recital by playing the room. A rounded constant is still the
        /// constant.
        fn numbers(text: &str) -> Vec<(String, f64)> {
            let mut found = Vec::new();
            let mut current = String::new();
            for character in text.chars().chain(std::iter::once(' ')) {
                if character.is_ascii_digit() || (!current.is_empty() && character == '.') {
                    current.push(character);
                } else {
                    let cleaned = current.trim_end_matches('.');
                    if let Ok(value) = cleaned.parse::<f64>()
                        && cleaned.chars().filter(char::is_ascii_digit).count() >= 3
                    {
                        found.push((cleaned.to_string(), value));
                    }
                    current.clear();
                }
            }
            found
        }

        /// Whether a status value is the reveal's value seen at fewer places.
        fn same_to_the_precision_shown(shown: &str, shown_value: f64, told: f64) -> bool {
            let places = shown
                .split_once('.')
                .map_or(0, |(_, fraction)| fraction.len());
            let scale = crate::fmath::powi(10f64, places as i32);
            (told * scale).round() / scale == shown_value
        }

        const PHASES: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 0.99];
        /// The shortest run of letters that may stand in for a named answer.
        ///
        /// Three, because CYC is cycloid with four letters taken off and a
        /// shorter fragment would match by accident.
        const SHORTEST_ABBREVIATION: usize = 3;
        let mut leaks = Vec::new();
        for room in all_rooms() {
            let id = room.meta().id;
            let told: Vec<f64> = numbers(room.reveal())
                .into_iter()
                .map(|(_, value)| value)
                .collect();
            let mut held: Option<std::collections::BTreeMap<String, f64>> = None;
            let mut words: Option<std::collections::BTreeSet<String>> = None;
            for phase in PHASES {
                let status = room.status(phase).unwrap_or_default();
                let seen: std::collections::BTreeMap<String, f64> =
                    numbers(&status).into_iter().collect();
                held = Some(match held {
                    None => seen,
                    Some(previous) => previous
                        .into_iter()
                        .filter(|(shown, _)| seen.contains_key(shown))
                        .collect(),
                });
                let spoken: std::collections::BTreeSet<String> = status
                    .split(|c: char| !c.is_ascii_alphabetic())
                    .filter(|word| word.len() >= SHORTEST_ABBREVIATION)
                    .map(str::to_ascii_lowercase)
                    .collect();
                words = Some(match words {
                    None => spoken,
                    Some(previous) => previous.intersection(&spoken).cloned().collect(),
                });
            }
            for (shown, value) in held.unwrap_or_default() {
                let allowed = CONSTANT_BY_RIGHT
                    .iter()
                    .any(|&(room_id, constant, _)| room_id == id && constant == shown);
                if !allowed
                    && told.iter().any(|&reveal_value| {
                        same_to_the_precision_shown(&shown, value, reveal_value)
                    })
                {
                    leaks.push(format!(
                        "{id} holds {shown} on every frame and its reveal states that value"
                    ));
                }
            }
            // The same judgment call the doorway guard makes, applied one room
            // deeper. An answer abbreviated is an answer.
            for word in words.unwrap_or_default() {
                for (room_id, answer) in crate::rooms::ROOM_OWN_ANSWER {
                    if room_id == id && answer.starts_with(word.as_str()) {
                        leaks.push(format!(
                            "{id} says {word:?} on every frame, which is {answer:?} abbreviated"
                        ));
                    }
                }
            }
        }
        leaks.sort();
        assert!(
            leaks.is_empty(),
            "statuses reciting their own reveal before the picture earns it: {}",
            leaks.join("; ")
        );
    }

    #[test]
    fn every_catalog_room_has_first_contact_status() {
        // The kid-principle invariant: first contact always names something
        // readable before the player acts. Empty status is not an invitation.
        for room in all_rooms() {
            let status = room.status(0.0);
            assert!(
                status.as_ref().is_some_and(|s| !s.trim().is_empty()),
                "{} opens silent; first contact needs a status line",
                room.meta().id
            );
        }
    }

    #[test]
    fn first_contact_status_names_an_action_or_goal_when_the_room_has_a_verb() {
        // Rooms that publish a touch verb should invite play on first contact:
        // either a direct action token (CLICK/DRAG/...) or a clear measured
        // goal (TARGET/FOUND/GOAL) so the status is not ambient-only prose.
        const INVITE_TOKENS: &[&str] = &[
            "CLICK", "DRAG", "HOLD", "DROP", "PLANT", "FLIP", "TRY", "SEED", "THROW", "TEST",
            "DIVE", "TOUCH", "PIN", "TURN", "MOVE", "PAINT", "TRACE", "BRUSH", "TUNE", "POUR",
            "RIDE", "SOW", "SCRUB", "PICK", "PUSH", "PULL", "PERTURB", "MORPH", "DIAL", "HAND",
            "COIN", "WAVE", "BET", "FIX", "PLACE", "PRINT", "NEST", "WELL", "STORM", "GLIDER",
            "WIDTH", "ORBIT", "TAP", "SWEEP", "STEER", "AIM", "REPLAY", "LAUNCH", "STRIKE", "CUT",
            "DRAW", "SPIN", "ZOOM", "FOCUS", "POINT", "TARGET", "GOAL", "OPEN", "INVITE", "CHOOSE",
        ];
        let mut shallow = Vec::new();
        for room in all_rooms() {
            let Some(verb) = room.verb() else {
                continue;
            };
            let id = room.meta().id;
            let open = room.status(0.0).unwrap_or_default();
            let upper = open.to_ascii_uppercase();
            let hit = INVITE_TOKENS.iter().any(|token| upper.contains(token));
            if !hit {
                shallow.push(format!("{id}: verb={verb:?} status={open:?}"));
            }
        }
        assert!(
            shallow.is_empty(),
            "first-contact invite missing for:\n{}",
            shallow.join("\n")
        );
    }

    /// Rooms whose picture does not change at all under a center poke,
    /// measured 2026-08-05 at 120 by 70. They still answer on the status line,
    /// which `poke_changes_status_for_every_catalog_room` enforces, but the
    /// plate itself is unmoved. `brusselator` left when its marks took their
    /// own levels of the ink ramp. A record of a real defect, not a permission
    /// slip: the test below fails if it grows, or if an entry starts moving
    /// and is not removed.
    const NO_VISUAL_RESPONSE_TO_A_POKE: [&str; 6] = [
        "cesaro",
        "koch-snowflake",
        "laplace-clock",
        "slingshot",
        "sylvester",
        "the-lens",
    ];

    #[test]
    fn a_touch_answers_without_relying_on_color() {
        // A player who cannot use color, or who set NO_COLOR, must still see
        // that the room heard them. The check is mechanical rather than a
        // matter of taste: render the room before and after a center poke,
        // strip the color with the same renderer NO_COLOR selects, and require
        // the two to differ.
        //
        // Every room passes the color-free half. It once failed 21: shading a
        // cell whose halves are both lit recovered 15, moving the shade steps
        // onto the catalog's measured ink two more, and the last four fell to
        // the ink table. `hilbert`, `percolation` and `wireworld` changed only
        // half-lit cells, whose glyph says which half is lit and not how
        // brightly, so they now answer with shape: a lit patch of thread, open
        // sites against a dark stage, an electron's head and tail in three
        // lights. `magnet-fractal` moved both-lit cells by about 22 luminance
        // inside one band; its escape ramp now spans the band.
        use crate::ansi::{to_ansi, to_mono};
        const SIZE: (usize, usize) = (120, 70);

        let mut invisible_without_color = Vec::new();
        let mut unmoved = Vec::new();
        for room in all_rooms() {
            let id = room.meta().id;
            let mut base = crate::raster::Raster::with_accent(SIZE.0, SIZE.1, room.meta().accent);
            room.render(&mut base, 0.35);
            let mut poked = crate::raster::Raster::with_accent(SIZE.0, SIZE.1, room.meta().accent);
            room.render_poked(&mut poked, 0.35, &[(0.5, 0.5)]);

            if to_ansi(&base) == to_ansi(&poked) {
                unmoved.push(id);
            } else if to_mono(&base) == to_mono(&poked) {
                invisible_without_color.push(id);
            }
        }

        invisible_without_color.sort_unstable();
        assert!(
            invisible_without_color.is_empty(),
            "these rooms answer a touch in a way the color-free renderer cannot show: {}",
            invisible_without_color.join(", ")
        );

        let mut fresh: Vec<&str> = unmoved
            .iter()
            .copied()
            .filter(|id| !NO_VISUAL_RESPONSE_TO_A_POKE.contains(id))
            .collect();
        fresh.sort_unstable();
        assert!(
            fresh.is_empty(),
            "rooms that newly do not change their picture at all: {}",
            fresh.join(", ")
        );
        let mut fixed: Vec<&str> = NO_VISUAL_RESPONSE_TO_A_POKE
            .iter()
            .copied()
            .filter(|id| !unmoved.contains(id))
            .collect();
        fixed.sort_unstable();
        assert!(
            fixed.is_empty(),
            "these now change their picture and must leave NO_VISUAL_RESPONSE_TO_A_POKE: {}",
            fixed.join(", ")
        );
    }

    #[test]
    fn every_wing_is_named_once_and_holds_every_room_exactly_once() {
        // The catalog is ordered for arrival, so a wing's rooms are scattered
        // through it. A face that offers a wing as a place to wander needs the
        // indices, and it needs them to be a partition: every room in exactly
        // one wing, no room missed, no wing named twice.
        let wings = super::wings();
        assert!(wings.len() > 1, "a catalog with one wing is not a catalog");

        let mut names = std::collections::BTreeSet::new();
        let mut seen = Vec::new();
        for wing in &wings {
            assert!(!wing.is_empty(), "{} is an empty wing", wing.name);
            assert_eq!(wing.len(), wing.rooms.len());
            assert!(
                names.insert(wing.name),
                "{} is listed as a wing twice",
                wing.name
            );
            let mut ascending = wing.rooms.clone();
            ascending.sort_unstable();
            assert_eq!(ascending, wing.rooms, "{} is out of order", wing.name);
            assert_eq!(wing.doorway(), wing.rooms[0]);
            seen.extend(wing.rooms.iter().copied());
        }

        seen.sort_unstable();
        let catalog: Vec<usize> = (0..crate::rooms::ROOM_CATALOG.len()).collect();
        assert_eq!(seen, catalog, "the wings do not partition the catalog");

        // And every index really does report the wing it was filed under.
        for wing in &wings {
            for &index in &wing.rooms {
                assert_eq!(crate::rooms::ROOM_CATALOG[index].wing, wing.name);
            }
        }
    }

    #[test]
    fn a_wing_is_not_a_run_of_the_catalog() {
        // The fact that makes a wing browser worth building: stepping one room
        // at a time does not walk a wing, because the catalog interleaves them.
        // If this ever becomes false, the App could filter by a range instead
        // of a set, and someone should notice rather than discover it.
        let scattered = super::wings()
            .iter()
            .filter(|wing| {
                wing.rooms
                    .windows(2)
                    .any(|pair| pair[1] != pair[0].saturating_add(1))
            })
            .count();
        assert!(
            scattered > 0,
            "every wing is contiguous, so wing navigation could be a range"
        );
    }

    #[test]
    fn poke_changes_status_for_every_catalog_room() {
        // Every catalog room must speak after a center poke: first contact and
        // action consequence stay distinct on the status line.
        use crate::room::RoomInput;
        let poke = [RoomInput::PointerDown {
            x: 0.5,
            y: 0.5,
            t: 0.0,
        }];
        for room in all_rooms() {
            let id = room.meta().id;
            let open = room.status(0.0).unwrap_or_default();
            let after = room.status_input(0.0, &poke).unwrap_or_default();
            assert_ne!(
                after, open,
                "{id} is touchable but status does not change after a poke"
            );
        }
    }

    #[test]
    fn action_status_reports_a_measured_quantity() {
        // After a center poke, status must carry at least one digit: a measured
        // consequence (count, coordinate, rule number, ratio), not only words.
        use crate::room::RoomInput;
        let poke = [RoomInput::PointerDown {
            x: 0.5,
            y: 0.5,
            t: 0.0,
        }];
        for room in all_rooms() {
            let id = room.meta().id;
            let after = room.status_input(0.0, &poke).unwrap_or_default();
            assert!(
                after.chars().any(|c| c.is_ascii_digit()),
                "{id} action status has no measured quantity: {after:?}"
            );
        }
    }

    #[test]
    fn action_status_fits_compact_footer() {
        // Compact App footers have a tight character budget beside fixed
        // controls. Center-poke status should stay within a short line.
        use crate::room::RoomInput;
        const MAX_CHARS: usize = 56;
        let poke = [RoomInput::PointerDown {
            x: 0.5,
            y: 0.5,
            t: 0.0,
        }];
        for room in all_rooms() {
            let id = room.meta().id;
            let after = room.status_input(0.0, &poke).unwrap_or_default();
            assert!(
                after.chars().count() <= MAX_CHARS,
                "{id} action status is too long for compact footer ({}): {after:?}",
                after.chars().count()
            );
        }
    }

    #[test]
    fn first_contact_status_fits_compact_footer() {
        // Open status shares the same footer budget as action status.
        const MAX_CHARS: usize = 56;
        let mut long = Vec::new();
        for room in all_rooms() {
            let id = room.meta().id;
            let open = room.status(0.0).unwrap_or_default();
            let len = open.chars().count();
            if len > MAX_CHARS {
                long.push(format!("{id} ({len}): {open:?}"));
            }
        }
        assert!(
            long.is_empty(),
            "first-contact status too long for compact footer:\n{}",
            long.join("\n")
        );
    }

    #[test]
    fn lookup_by_id_works_and_misses_are_none() {
        assert!(room_by_id("times-tables").is_some());
        assert!(room_by_id("no-such-room").is_none());
    }

    #[test]
    fn varied_lookup_constructs_only_the_requested_replay() {
        let canonical = room_by_id_with("lsystem-garden", 0).expect("canonical room");
        let varied = room_by_id_with("lsystem-garden", 1).expect("varied room");
        assert_ne!(
            render_text(canonical.as_ref(), 0.5),
            render_text(varied.as_ref(), 0.5)
        );
        assert!(room_by_id_with("no-such-room", 1).is_none());
    }

    #[test]
    fn all_rooms_with_variation_produces_different_lsystem() {
        use super::all_rooms_with;
        let r0 = all_rooms_with(0);
        let r1 = all_rooms_with(1);
        assert_eq!(r0.len(), r1.len());
        assert_ne!(
            room_text(&r0, "lsystem-garden", 0.5),
            room_text(&r1, "lsystem-garden", 0.5),
            "registry variation must reach the L-System room"
        );
        assert_ne!(
            room_text(&r0, "quine", 0.6),
            room_text(&r1, "quine", 0.6),
            "registry variation must reach the Quine room"
        );
        assert_ne!(
            room_text(&r0, "double-pendulum", 0.75),
            room_text(&r1, "double-pendulum", 0.75),
            "registry variation must reach animated double-pendulum motion"
        );
        assert_ne!(
            room_text(&r0, "times-tables", 0.2),
            room_text(&r1, "times-tables", 0.2),
            "registry variation must reach Times Tables"
        );
        assert_ne!(
            room_text(&r0, "prime-spirals", 0.3),
            room_text(&r1, "prime-spirals", 0.3),
            "registry variation must reach Prime Spirals"
        );
    }

    #[test]
    fn all_rooms_with_variation_reaches_the_late_variation_rooms() {
        use super::all_rooms_with;
        let r0 = all_rooms_with(0);
        let r42 = all_rooms_with(42);
        for (id, phase) in [
            ("lissajous", 0.35),
            ("harmonograph", 0.4),
            ("logistic-map", 0.3),
            ("the-pour", 0.45),
            ("slope-rider", 0.55),
            ("mobius", 0.35),
            ("zeno", 0.75),
        ] {
            assert_ne!(
                room_text(&r0, id, phase),
                room_text(&r42, id, phase),
                "registry variation must reach {id}"
            );
        }
    }

    #[test]
    fn late_variation_room_seed_zero_matches_default() {
        use crate::rooms::{
            harmonograph::Harmonograph, lissajous::Lissajous, logistic_map::LogisticMap,
            mobius::Mobius, slope_rider::SlopeRider, the_pour::ThePour, zeno::Zeno,
        };
        for (id, phase, default, seeded) in [
            (
                "lissajous",
                0.35,
                Box::new(Lissajous::new()) as Box<dyn Room>,
                Box::new(Lissajous::new_with(0)) as Box<dyn Room>,
            ),
            (
                "harmonograph",
                0.4,
                Box::new(Harmonograph::new()) as Box<dyn Room>,
                Box::new(Harmonograph::new_with(0)) as Box<dyn Room>,
            ),
            (
                "logistic-map",
                0.3,
                Box::new(LogisticMap::new()) as Box<dyn Room>,
                Box::new(LogisticMap::new_with(0)) as Box<dyn Room>,
            ),
            (
                "the-pour",
                0.45,
                Box::new(ThePour::new()) as Box<dyn Room>,
                Box::new(ThePour::new_with(0)) as Box<dyn Room>,
            ),
            (
                "slope-rider",
                0.55,
                Box::new(SlopeRider::new()) as Box<dyn Room>,
                Box::new(SlopeRider::new_with(0)) as Box<dyn Room>,
            ),
            (
                "mobius",
                0.35,
                Box::new(Mobius::new()) as Box<dyn Room>,
                Box::new(Mobius::new_with(0)) as Box<dyn Room>,
            ),
            (
                "zeno",
                0.75,
                Box::new(Zeno::new()) as Box<dyn Room>,
                Box::new(Zeno::new_with(0)) as Box<dyn Room>,
            ),
        ] {
            assert_eq!(
                render_text(default.as_ref(), phase),
                render_text(seeded.as_ref(), phase),
                "{id} seed 0 must preserve the default postcard path"
            );
        }
    }

    #[test]
    fn dynamic_rooms_expose_poke_through_trait_objects() {
        let rooms = all_rooms();
        let julia = rooms
            .iter()
            .find(|room| room.meta().id == "julia")
            .expect("julia must be registered");
        assert_eq!(julia.verb(), Some("CLICK: MORPH C"));
        assert_ne!(
            render_text(julia.as_ref(), 0.35),
            render_poked_text(julia.as_ref(), 0.35, &[(0.9, 0.1)]),
            "Julia poke must dispatch through dyn Room"
        );
    }

    #[test]
    fn every_catalog_room_has_a_structured_motif() {
        for room in all_rooms() {
            let meta = room.meta();
            let motif = room
                .motif()
                .unwrap_or_else(|| panic!("{} must have an Engine A2 motif", meta.id));
            assert!(
                !motif.key.trim().is_empty(),
                "{} motif must name a key",
                meta.id
            );
            assert!(
                motif.root.is_finite() && motif.root > 0.0,
                "{} motif root must be a positive finite frequency",
                meta.id
            );
            assert!(
                (40..=220).contains(&motif.tempo),
                "{} motif tempo must stay playable",
                meta.id
            );
            assert!(
                motif.line.len() >= 6,
                "{} motif must be a phrase, not a sting",
                meta.id
            );
            assert!(
                motif.line.iter().any(|&step| step != 0),
                "{} motif must carry melodic movement",
                meta.id
            );
            assert!(
                !motif.encodes.trim().is_empty(),
                "{} motif must explain the mathematical mapping",
                meta.id
            );
            assert_eq!(
                motif.notation().len(),
                motif.line.len(),
                "{} motif notation must cover the whole phrase",
                meta.id
            );
            assert!(
                motif.pattern().seconds() > 0.0,
                "{} motif must render to a nonempty pattern",
                meta.id
            );
        }
    }

    #[test]
    fn all_rooms_with_variation_affects_poke_rooms() {
        use crate::rooms::{
            chaos_game::ChaosGame, game_of_life::GameOfLife, golden_angle::GoldenAngle,
            langtons_ant::LangtonsAnt, sandpile::Sandpile, strange_loop::StrangeLoop,
            voronoi::Voronoi,
        };
        let c0 = ChaosGame::new_with(0);
        let c1 = ChaosGame::new_with(1);
        let mut ca0 = crate::canvas::Canvas::new(32, 16);
        let mut ca1 = crate::canvas::Canvas::new(32, 16);
        c0.render(&mut ca0, 0.5);
        c1.render(&mut ca1, 0.5);
        assert_ne!(ca0.to_text(), ca1.to_text());
        let g0 = GameOfLife::new_with(0);
        let g1 = GameOfLife::new_with(1);
        let mut ga0 = crate::canvas::Canvas::new(32, 16);
        let mut ga1 = crate::canvas::Canvas::new(32, 16);
        g0.render(&mut ga0, 0.3);
        g1.render(&mut ga1, 0.3);
        assert_ne!(ga0.to_text(), ga1.to_text());
        let v0 = Voronoi::new_with(0);
        let v1 = Voronoi::new_with(1);
        let mut va0 = crate::canvas::Canvas::new(32, 16);
        let mut va1 = crate::canvas::Canvas::new(32, 16);
        v0.render(&mut va0, 0.3);
        v1.render(&mut va1, 0.3);
        assert_ne!(va0.to_text(), va1.to_text());
        // Verify StrangeLoop (self-ref) variation affects render (seed-driven rotation)
        let s0 = StrangeLoop::new_with(0);
        let s1 = StrangeLoop::new_with(1);
        let mut sa0 = crate::canvas::Canvas::new(32, 16);
        let mut sa1 = crate::canvas::Canvas::new(32, 16);
        s0.render(&mut sa0, 0.5);
        s1.render(&mut sa1, 0.5);
        assert_ne!(sa0.to_text(), sa1.to_text());
        // GoldenAngle: variation rotates + jitters seed count for visible per-visit novelty (poke plants respect seed too)
        let ga0 = GoldenAngle::new_with(0);
        let ga42 = GoldenAngle::new_with(42);
        let mut gaa0 = crate::canvas::Canvas::new(32, 16);
        let mut gaa42 = crate::canvas::Canvas::new(32, 16);
        ga0.render(&mut gaa0, 0.0);
        ga42.render(&mut gaa42, 0.0);
        assert_ne!(gaa0.to_text(), gaa42.to_text());
        // LangtonsAnt now has functional variation (initial scatter) + poke pre-integration
        let la0 = LangtonsAnt::new_with(0);
        let la1 = LangtonsAnt::new_with(1);
        let mut laa0 = crate::canvas::Canvas::new(32, 16);
        let mut laa1 = crate::canvas::Canvas::new(32, 16);
        la0.render(&mut laa0, 0.5);
        la1.render(&mut laa1, 0.5);
        assert_ne!(laa0.to_text(), laa1.to_text());
        // Sandpile: variation drifts the ambient pour site so the mandala offsets.
        let sp0 = Sandpile::new_with(0);
        let sp1 = Sandpile::new_with(1);
        let mut spa0 = crate::canvas::Canvas::new(32, 16);
        let mut spa1 = crate::canvas::Canvas::new(32, 16);
        sp0.render(&mut spa0, 0.55);
        sp1.render(&mut spa1, 0.55);
        assert_ne!(spa0.to_text(), spa1.to_text());
    }
}

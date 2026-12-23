//! Full-catalog machine scorecard for keep-or-cut and perceptual regression checks.
//!
//! Renders every catalog room at its postcard phase through [`Raster`], measures
//! poke responsiveness, collects structural depth signals (Front Hall, authored
//! mathematics, citations, concept, verb, motif, deep cuts, doorway length,
//! regional flash warning), and records each room's fixed-grid luminance
//! [`Raster::appearance_signature`].
//!
//! This module records objective engineering signal for the agent-and-machine
//! track (`0.8 Closed Beta` keep-or-cut preparation and catalog-wide perceptual
//! luminance comparison). It does not replace human taste or owner keep-or-cut
//! decisions.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::raster::Raster;
use crate::registry::{KNOWN_OVER_FLASH_AREA, all_rooms};
use crate::room_collection::RoomSignposts;

/// Width in pixels for each scorecard frame.
pub const SCORECARD_WIDTH: usize = 80;
/// Height in pixels for each scorecard frame.
pub const SCORECARD_HEIGHT: usize = 48;
/// Short-doorway threshold tracked in `docs/ROADMAP.md`.
pub const SHORT_DOORWAY_THRESHOLD: usize = 70;

/// Machine scorecard row for one catalog room.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomScorecardEntry {
    /// Canonical room identifier.
    pub id: &'static str,
    /// Home wing name.
    pub wing: &'static str,
    /// Whether the room is in the curated Front Hall collection.
    pub front_hall: bool,
    /// Whether the room has authored mathematics study prose.
    pub authored_mathematics: bool,
    /// Whether the room carries a non-empty citation.
    pub has_citation: bool,
    /// Whether the room carries a concept explainer.
    pub has_concept: bool,
    /// Whether the room declares a dedicated touch verb.
    pub has_verb: bool,
    /// Whether the room declares a musical motif.
    pub has_motif: bool,
    /// Number of deep cuts authored for the room.
    pub deep_cuts_count: usize,
    /// Character count of the doorway blurb.
    pub blurb_chars: usize,
    /// Whether the room produces non-empty status text at its postcard phase.
    pub status_nonempty: bool,
    /// Number of pixels brighter than the stage background at `postcard_t()`.
    pub lit_pixels: usize,
    /// Number of pixels that change when poked at `(0.5, 0.5)`.
    pub poke_changed_pixels: usize,
    /// Whether the room currently appears in `KNOWN_OVER_FLASH_AREA`.
    pub regional_flash_warning: bool,
    /// Fixed-grid luminance signature of the room's postcard frame.
    pub appearance_signature: String,
}

/// Aggregated machine scorecard across the full catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogScorecard {
    /// Total number of catalog rooms measured.
    pub catalog_count: usize,
    /// Total number of distinct wings.
    pub wing_count: usize,
    /// Rooms in the curated Front Hall.
    pub front_hall_count: usize,
    /// Rooms with authored mathematics depth.
    pub authored_mathematics_count: usize,
    /// Rooms with non-empty citations.
    pub cited_count: usize,
    /// Rooms with doorway blurbs shorter than [`SHORT_DOORWAY_THRESHOLD`] chars.
    pub short_doorway_count: usize,
    /// Rooms whose rendered frame changes on a canonical center poke.
    pub poke_responsive_count: usize,
    /// Rooms with at least one entry in `KNOWN_OVER_FLASH_AREA`.
    pub regional_flash_warning_count: usize,
    /// Per-room rows in canonical catalog order.
    pub rooms: Vec<RoomScorecardEntry>,
}

/// Measure every catalog room and return its full machine scorecard.
#[must_use]
pub fn build_catalog_scorecard() -> CatalogScorecard {
    let catalog = all_rooms();
    let mut wings = BTreeSet::new();
    let mut rooms = Vec::with_capacity(catalog.len());

    let mut front_hall_count = 0usize;
    let mut authored_mathematics_count = 0usize;
    let mut cited_count = 0usize;
    let mut short_doorway_count = 0usize;
    let mut poke_responsive_count = 0usize;
    let mut regional_flash_warning_count = 0usize;

    for room in &catalog {
        let meta = room.meta();
        wings.insert(meta.wing);
        let signposts = RoomSignposts::for_room(meta.id);
        let t = room.postcard_t();

        let mut base = Raster::with_accent(SCORECARD_WIDTH, SCORECARD_HEIGHT, meta.accent);
        room.render(&mut base, t);
        let lit_pixels = base.lit_count();
        let appearance_signature = base.appearance_signature();

        let mut poked = Raster::with_accent(SCORECARD_WIDTH, SCORECARD_HEIGHT, meta.accent);
        room.render_poked(&mut poked, t, &[(0.5, 0.5)]);
        let poke_changed_pixels = count_changed_pixels(&base.to_rgba(), &poked.to_rgba());

        let has_citation = !room.citation().trim().is_empty();
        let blurb_chars = meta.blurb.chars().count();
        let regional_flash_warning = KNOWN_OVER_FLASH_AREA
            .iter()
            .any(|&(room_id, _, _, _)| room_id == meta.id);

        if signposts.front_hall {
            front_hall_count += 1;
        }
        if signposts.authored_mathematics {
            authored_mathematics_count += 1;
        }
        if has_citation {
            cited_count += 1;
        }
        if blurb_chars < SHORT_DOORWAY_THRESHOLD {
            short_doorway_count += 1;
        }
        if poke_changed_pixels > 0 {
            poke_responsive_count += 1;
        }
        if regional_flash_warning {
            regional_flash_warning_count += 1;
        }

        rooms.push(RoomScorecardEntry {
            id: meta.id,
            wing: meta.wing,
            front_hall: signposts.front_hall,
            authored_mathematics: signposts.authored_mathematics,
            has_citation,
            has_concept: room.concept().is_some(),
            has_verb: room.verb().is_some(),
            has_motif: room.motif().is_some(),
            deep_cuts_count: room.deep_cuts().len(),
            blurb_chars,
            status_nonempty: room.status(t).is_some_and(|s| !s.trim().is_empty()),
            lit_pixels,
            poke_changed_pixels,
            regional_flash_warning,
            appearance_signature,
        });
    }

    CatalogScorecard {
        catalog_count: rooms.len(),
        wing_count: wings.len(),
        front_hall_count,
        authored_mathematics_count,
        cited_count,
        short_doorway_count,
        poke_responsive_count,
        regional_flash_warning_count,
        rooms,
    }
}

/// Format a [`CatalogScorecard`] as deterministic, line-diffable JSON.
#[must_use]
pub fn catalog_scorecard_json(card: &CatalogScorecard) -> String {
    let mut out = String::with_capacity(512 + card.rooms.len() * 260);
    out.push_str("{\n");
    out.push_str("  \"schema\": \"numinous.catalog-scorecard.v1\",\n");
    out.push_str(
        "  \"evidence_class\": \"agent-machine-catalog (not human awe or taste judgment)\",\n",
    );
    let _ = writeln!(out, "  \"frame_width\": {SCORECARD_WIDTH},");
    let _ = writeln!(out, "  \"frame_height\": {SCORECARD_HEIGHT},");
    let _ = writeln!(out, "  \"catalog_count\": {},", card.catalog_count);
    let _ = writeln!(out, "  \"wing_count\": {},", card.wing_count);
    let _ = writeln!(out, "  \"front_hall_count\": {},", card.front_hall_count);
    let _ = writeln!(
        out,
        "  \"authored_mathematics_count\": {},",
        card.authored_mathematics_count
    );
    let _ = writeln!(out, "  \"cited_count\": {},", card.cited_count);
    let _ = writeln!(
        out,
        "  \"short_doorway_count\": {},",
        card.short_doorway_count
    );
    let _ = writeln!(
        out,
        "  \"poke_responsive_count\": {},",
        card.poke_responsive_count
    );
    let _ = writeln!(
        out,
        "  \"regional_flash_warning_count\": {},",
        card.regional_flash_warning_count
    );
    out.push_str("  \"rooms\": [\n");
    for (index, row) in card.rooms.iter().enumerate() {
        let comma = if index + 1 < card.rooms.len() {
            ","
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "    {{\"id\": \"{}\", \"wing\": \"{}\", \"front_hall\": {}, \"authored_mathematics\": {}, \
             \"has_citation\": {}, \"has_concept\": {}, \"has_verb\": {}, \"has_motif\": {}, \
             \"deep_cuts_count\": {}, \"blurb_chars\": {}, \"status_nonempty\": {}, \
             \"lit_pixels\": {}, \"poke_changed_pixels\": {}, \"regional_flash_warning\": {}, \
             \"appearance_signature\": \"{}\"}}{comma}",
            escape_json(row.id),
            escape_json(row.wing),
            row.front_hall,
            row.authored_mathematics,
            row.has_citation,
            row.has_concept,
            row.has_verb,
            row.has_motif,
            row.deep_cuts_count,
            row.blurb_chars,
            row.status_nonempty,
            row.lit_pixels,
            row.poke_changed_pixels,
            row.regional_flash_warning,
            escape_json(&row.appearance_signature),
        );
    }
    out.push_str("  ]\n");
    out.push_str("}\n");
    out
}

fn count_changed_pixels(left: &[u8], right: &[u8]) -> usize {
    left.as_chunks::<4>()
        .0
        .iter()
        .zip(right.as_chunks::<4>().0.iter())
        .filter(|(a, b)| a[0] != b[0] || a[1] != b[1] || a[2] != b[2])
        .count()
}

fn escape_json(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{build_catalog_scorecard, catalog_scorecard_json};
    use crate::raster::APPEARANCE_BLOCKS;

    fn parse_signature(hex: &str) -> Option<[u8; APPEARANCE_BLOCKS]> {
        if hex.len() != APPEARANCE_BLOCKS * 2 {
            return None;
        }
        let mut out = [0u8; APPEARANCE_BLOCKS];
        for (slot, pair) in out.iter_mut().zip(hex.as_bytes().as_chunks::<2>().0) {
            let text = std::str::from_utf8(pair).ok()?;
            *slot = u8::from_str_radix(text, 16).ok()?;
        }
        Some(out)
    }

    #[test]
    fn scorecard_covers_every_catalog_room_with_nonempty_signatures() {
        let card = build_catalog_scorecard();
        assert_eq!(card.catalog_count, crate::ROOM_CATALOG.len());
        assert_eq!(card.wing_count, crate::rooms::CATALOG_WINGS.len());
        assert!(card.front_hall_count >= 25);
        for row in &card.rooms {
            assert!(
                row.lit_pixels > 0,
                "{} rendered an empty postcard frame",
                row.id
            );
            assert!(
                parse_signature(&row.appearance_signature).is_some(),
                "{} missed its luminance signature",
                row.id
            );
        }
    }

    #[test]
    fn catalog_scorecard_matches_the_committed_evidence() {
        let card = build_catalog_scorecard();
        let generated = catalog_scorecard_json(&card);
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/evidence/catalog-scorecard.json");
        if std::env::var_os("NUMINOUS_UPDATE_EVIDENCE").is_some() {
            std::fs::write(&path, &generated).expect("catalog scorecard evidence is writable");
            return;
        }
        let committed = std::fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "{path:?} is missing ({error}). Regenerate with \
                 NUMINOUS_UPDATE_EVIDENCE=1 cargo test -p numinous-core --lib \
                 catalog_scorecard_matches_the_committed_evidence"
            )
        });
        assert_eq!(
            committed.lines().count(),
            generated.lines().count(),
            "committed catalog scorecard line count differs from live measurement"
        );
        for (number, (want, got)) in committed.lines().zip(generated.lines()).enumerate() {
            let want = want.trim_end();
            let got = got.trim_end();
            assert_eq!(
                want,
                got,
                "committed catalog scorecard differs at line {}. \
                 Regenerate with NUMINOUS_UPDATE_EVIDENCE=1 if intended",
                number + 1
            );
        }
    }
}

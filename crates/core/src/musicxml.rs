//! MusicXML 4.0 score projection of a [`SoundSpec`].
//!
//! Each note maps to its nearest 12-TET pitch step, octave, and MusicXML
//! `<alter>` value in semitones (exact integer sharps for 12-TET notes, or
//! two-decimal fractional semitones when a continuous curve lands between
//! equal-tempered keys). Pitches are clamped to MIDI keys 12 to 127 (C0 to G9)
//! so every emitted `<octave>` stays within the W3C MusicXML 4.0 `0..=9` range.
//!
//! This projection is monophonic on a 4/4 staff at 120 BPM with 480 divisions
//! per quarter note (960 divisions per second, matching the MIDI tick grid).
//! When several notes start on the same division, the last valid note in
//! source order wins, and each note ends before the next begins. Notes that
//! cross a measure boundary are split cleanly with `<tie>` and `<tied>`
//! elements, and gaps or trailing silence are filled with `<rest/>` so every
//! measure sums to exactly 1,920 divisions. Native sine waveforms,
//! overlapping envelopes, and continuous pitch glides are omitted.

use std::fmt::Write as _;

use crate::sound::{Note, SoundSpec};

/// MusicXML `<divisions>` per quarter note (matches `MIDI_TICKS_PER_QUARTER`).
pub const MUSICXML_DIVISIONS: u32 = 480;
/// Score tempo in beats per minute (quarter notes per minute).
pub const MUSICXML_TEMPO_BPM: u32 = 120;
/// Beats per measure in the 4/4 score grid.
pub const MUSICXML_BEATS_PER_MEASURE: u32 = 4;

const DIVISIONS_PER_SECOND: f64 = MUSICXML_DIVISIONS as f64 * MUSICXML_TEMPO_BPM as f64 / 60.0;
const MEASURE_DIVISIONS: u32 = MUSICXML_DIVISIONS * MUSICXML_BEATS_PER_MEASURE;
const MAX_MEASURES: u32 = 4_096;
const MAX_TICK: u32 = MAX_MEASURES * MEASURE_DIVISIONS;
const MAX_ENCODED_NOTES: usize = 16_384;

/// Encode `spec` as a standalone MusicXML 4.0 `<score-partwise>` document,
/// stopping early and returning `None` if output would exceed `max_bytes`.
#[must_use]
pub fn musicxml_score_bounded(
    spec: &SoundSpec,
    title: Option<&str>,
    max_bytes: usize,
) -> Option<String> {
    encode_musicxml(spec, title, Some(max_bytes))
}

/// Encode `spec` as a standalone MusicXML 4.0 `<score-partwise>` document.
///
/// The projection is monophonic, quantizes time to 960 divisions per second on
/// a 4/4 120 BPM staff, preserves microtonal deviations through fractional
/// `<alter>` values, and caps length to bounded measure and note counts.
#[must_use]
pub fn musicxml_score(spec: &SoundSpec, title: Option<&str>) -> String {
    encode_musicxml(spec, title, None).expect("unbounded MusicXML encode always succeeds")
}

fn encode_musicxml(
    spec: &SoundSpec,
    title: Option<&str>,
    max_bytes: Option<usize>,
) -> Option<String> {
    let end_tick = seconds_to_divisions(f64::from(spec.duration));
    let notes = sounding_notes(&spec.notes, end_tick);
    let total_measures = end_tick.div_ceil(MEASURE_DIVISIONS).clamp(1, MAX_MEASURES);
    let total_ticks = total_measures * MEASURE_DIVISIONS;
    let spans = build_spans(&notes, total_ticks);

    let initial_cap = (1024 + spans.len().saturating_mul(140))
        .min(max_bytes.unwrap_or(usize::MAX).min(1_048_576));
    let mut out = String::with_capacity(initial_cap);
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str(
        "<!DOCTYPE score-partwise PUBLIC \"-//Recordare//DTD MusicXML 4.0 Partwise//EN\" \
         \"http://www.musicxml.org/dtds/partwise.dtd\">\n",
    );
    out.push_str("<score-partwise version=\"4.0\">\n");
    if let Some(work_title) = title.and_then(clean_title) {
        out.push_str("  <work>\n");
        let _ = writeln!(
            out,
            "    <work-title>{}</work-title>",
            escape_xml(&work_title)
        );
        out.push_str("  </work>\n");
    }
    out.push_str("  <identification>\n");
    out.push_str("    <encoding>\n");
    out.push_str("      <software>Numinous</software>\n");
    out.push_str("    </encoding>\n");
    out.push_str("  </identification>\n");
    out.push_str("  <part-list>\n");
    out.push_str("    <score-part id=\"P1\">\n");
    out.push_str("      <part-name>Melody</part-name>\n");
    out.push_str("    </score-part>\n");
    out.push_str("  </part-list>\n");
    out.push_str("  <part id=\"P1\">\n");

    let mut span_idx = 0usize;
    let mut span_offset = 0u32;

    for measure_num in 1..=total_measures {
        if max_bytes.is_some_and(|limit| out.len() > limit) {
            return None;
        }
        let _ = writeln!(out, "    <measure number=\"{measure_num}\">");
        if measure_num == 1 {
            write_opening_attributes(&mut out);
        }
        let mut remaining_in_measure = MEASURE_DIVISIONS;
        while remaining_in_measure > 0 && span_idx < spans.len() {
            let span = spans[span_idx];
            let span_left = span.duration - span_offset;
            let chunk = span_left.min(remaining_in_measure);
            let tie_stop = span_offset > 0;
            let tie_start = chunk < span_left;
            write_span_chunk(&mut out, span.kind, chunk, tie_stop, tie_start);
            if max_bytes.is_some_and(|limit| out.len() > limit) {
                return None;
            }
            remaining_in_measure -= chunk;
            span_offset += chunk;
            if span_offset == span.duration {
                span_idx += 1;
                span_offset = 0;
            }
        }
        out.push_str("    </measure>\n");
    }

    out.push_str("  </part>\n");
    out.push_str("</score-partwise>\n");
    if max_bytes.is_some_and(|limit| out.len() > limit) {
        return None;
    }
    Some(out)
}

impl SoundSpec {
    /// Encode this sound as a MusicXML 4.0 `<score-partwise>` document.
    ///
    /// See [`musicxml_score`] for the projection's timing, pitch, and notation
    /// boundaries.
    #[must_use]
    pub fn musicxml(&self, title: Option<&str>) -> String {
        musicxml_score(self, title)
    }

    /// Encode this sound as a MusicXML 4.0 document, returning `None` early
    /// when output would exceed `max_bytes`.
    #[must_use]
    pub fn musicxml_bounded(&self, title: Option<&str>, max_bytes: usize) -> Option<String> {
        musicxml_score_bounded(self, title, max_bytes)
    }
}

#[derive(Clone, Copy)]
struct ScoreNote {
    start: u32,
    end: u32,
    pitch: ScorePitch,
}

#[derive(Clone, Copy)]
struct ScorePitch {
    step: char,
    alter_hundredths: i32,
    octave: i32,
}

#[derive(Clone, Copy)]
struct Span {
    duration: u32,
    kind: SpanKind,
}

#[derive(Clone, Copy)]
enum SpanKind {
    Rest,
    Pitch(ScorePitch),
}

fn sounding_notes(notes: &[Note], end_tick: u32) -> Vec<ScoreNote> {
    let mut sounding = notes
        .iter()
        .take(MAX_ENCODED_NOTES.saturating_mul(2))
        .filter_map(|note| {
            if !note.start.is_finite()
                || !note.dur.is_finite()
                || note.dur <= 0.0
                || !note.amp.is_finite()
                || note.amp <= 0.0
            {
                return None;
            }
            let pitch = pitch_from_hz(note.freq)?;
            let start_seconds = f64::from(note.start.max(0.0));
            let start = seconds_to_divisions(start_seconds);
            if start >= end_tick {
                return None;
            }
            let end = seconds_to_divisions(start_seconds + f64::from(note.dur))
                .max(start + 1)
                .min(end_tick);
            Some(ScoreNote { start, end, pitch })
        })
        .collect::<Vec<_>>();
    sounding.sort_by_key(|note| note.start);
    sounding.dedup_by(|later, earlier| {
        if later.start == earlier.start {
            *earlier = *later;
            true
        } else {
            false
        }
    });
    sounding.truncate(MAX_ENCODED_NOTES);
    sounding
}

fn build_spans(notes: &[ScoreNote], total_ticks: u32) -> Vec<Span> {
    let mut spans = Vec::with_capacity(notes.len() * 2 + 1);
    let mut cursor = 0u32;
    for (index, note) in notes.iter().enumerate() {
        let start = note.start.min(total_ticks);
        if start > cursor {
            spans.push(Span {
                duration: start - cursor,
                kind: SpanKind::Rest,
            });
            cursor = start;
        }
        let next_start = notes
            .get(index + 1)
            .map_or(total_ticks, |next| next.start.min(total_ticks));
        let end = note.end.min(next_start).min(total_ticks);
        if end > cursor {
            spans.push(Span {
                duration: end - cursor,
                kind: SpanKind::Pitch(note.pitch),
            });
            cursor = end;
        }
    }
    if cursor < total_ticks {
        spans.push(Span {
            duration: total_ticks - cursor,
            kind: SpanKind::Rest,
        });
    }
    spans
}

fn pitch_from_hz(freq: f32) -> Option<ScorePitch> {
    if !freq.is_finite() || freq <= 0.0 {
        return None;
    }
    // Clamp to MIDI keys 12..=127 (C0..=G9) so MusicXML <octave> stays in 0..=9.
    let semitones = (69.0 + 12.0 * crate::fmath::log2(f64::from(freq) / 440.0)).clamp(12.0, 127.0);
    let nearest = semitones.round().clamp(12.0, 127.0);
    let key = nearest as u8;
    let residual = semitones - nearest;
    let (step, base_alter) = match key % 12 {
        0 => ('C', 0),
        1 => ('C', 1),
        2 => ('D', 0),
        3 => ('D', 1),
        4 => ('E', 0),
        5 => ('F', 0),
        6 => ('F', 1),
        7 => ('G', 0),
        8 => ('G', 1),
        9 => ('A', 0),
        10 => ('A', 1),
        _ => ('B', 0),
    };
    let octave = i32::from(key / 12) - 1;
    let alter_hundredths = ((f64::from(base_alter) + residual) * 100.0).round() as i32;
    Some(ScorePitch {
        step,
        alter_hundredths,
        octave,
    })
}

fn seconds_to_divisions(seconds: f64) -> u32 {
    if !seconds.is_finite() || seconds <= 0.0 {
        0
    } else {
        (seconds * DIVISIONS_PER_SECOND)
            .round()
            .min(f64::from(MAX_TICK)) as u32
    }
}

fn write_opening_attributes(out: &mut String) {
    out.push_str("      <attributes>\n");
    let _ = writeln!(out, "        <divisions>{MUSICXML_DIVISIONS}</divisions>");
    out.push_str("        <key>\n");
    out.push_str("          <fifths>0</fifths>\n");
    out.push_str("        </key>\n");
    out.push_str("        <time>\n");
    let _ = writeln!(out, "          <beats>{MUSICXML_BEATS_PER_MEASURE}</beats>");
    out.push_str("          <beat-type>4</beat-type>\n");
    out.push_str("        </time>\n");
    out.push_str("        <clef>\n");
    out.push_str("          <sign>G</sign>\n");
    out.push_str("          <line>2</line>\n");
    out.push_str("        </clef>\n");
    out.push_str("      </attributes>\n");
    out.push_str("      <direction placement=\"above\">\n");
    out.push_str("        <direction-type>\n");
    out.push_str("          <metronome>\n");
    out.push_str("            <beat-unit>quarter</beat-unit>\n");
    let _ = writeln!(
        out,
        "            <per-minute>{MUSICXML_TEMPO_BPM}</per-minute>"
    );
    out.push_str("          </metronome>\n");
    out.push_str("        </direction-type>\n");
    let _ = writeln!(out, "        <sound tempo=\"{MUSICXML_TEMPO_BPM}\"/>");
    out.push_str("      </direction>\n");
}

fn write_span_chunk(
    out: &mut String,
    kind: SpanKind,
    duration: u32,
    tie_stop: bool,
    tie_start: bool,
) {
    out.push_str("      <note>\n");
    match kind {
        SpanKind::Rest => {
            out.push_str("        <rest/>\n");
        }
        SpanKind::Pitch(pitch) => {
            out.push_str("        <pitch>\n");
            let _ = writeln!(out, "          <step>{}</step>", pitch.step);
            if pitch.alter_hundredths != 0 {
                let alter = format_alter(pitch.alter_hundredths);
                let _ = writeln!(out, "          <alter>{alter}</alter>");
            }
            let _ = writeln!(out, "          <octave>{}</octave>", pitch.octave);
            out.push_str("        </pitch>\n");
        }
    }
    let _ = writeln!(out, "        <duration>{duration}</duration>");
    if matches!(kind, SpanKind::Pitch(_)) {
        if tie_stop {
            out.push_str("        <tie type=\"stop\"/>\n");
        }
        if tie_start {
            out.push_str("        <tie type=\"start\"/>\n");
        }
    }
    if let Some((note_type, dotted)) = exact_note_type(duration) {
        let _ = writeln!(out, "        <type>{note_type}</type>");
        if dotted {
            out.push_str("        <dot/>\n");
        }
    }
    if matches!(kind, SpanKind::Pitch(_)) && (tie_stop || tie_start) {
        out.push_str("        <notations>\n");
        if tie_stop {
            out.push_str("          <tied type=\"stop\"/>\n");
        }
        if tie_start {
            out.push_str("          <tied type=\"start\"/>\n");
        }
        out.push_str("        </notations>\n");
    }
    out.push_str("      </note>\n");
}

fn exact_note_type(duration: u32) -> Option<(&'static str, bool)> {
    match duration {
        1920 => Some(("whole", false)),
        1440 => Some(("half", true)),
        960 => Some(("half", false)),
        720 => Some(("quarter", true)),
        480 => Some(("quarter", false)),
        360 => Some(("eighth", true)),
        240 => Some(("eighth", false)),
        180 => Some(("16th", true)),
        120 => Some(("16th", false)),
        60 => Some(("32nd", false)),
        _ => None,
    }
}

fn format_alter(hundredths: i32) -> String {
    if hundredths % 100 == 0 {
        format!("{}", hundredths / 100)
    } else {
        let sign = if hundredths < 0 { "-" } else { "" };
        let abs = hundredths.unsigned_abs();
        format!("{sign}{}.{:02}", abs / 100, abs % 100)
    }
}

fn clean_title(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .chars()
        .filter(|ch| !ch.is_control() && !matches!(ch, '\u{FFFE}' | '\u{FFFF}'))
        .skip_while(|ch| ch.is_whitespace())
        .take(120)
        .collect();
    let trimmed = cleaned.trim_end();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn escape_xml(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{
        MEASURE_DIVISIONS, MUSICXML_DIVISIONS, MUSICXML_TEMPO_BPM, musicxml_score, pitch_from_hz,
    };
    use crate::sound::{Note, SoundSpec};

    #[test]
    fn empty_or_nonpositive_spec_produces_one_valid_rest_measure() {
        let spec = SoundSpec {
            duration: 0.0,
            notes: vec![],
        };
        let xml = spec.musicxml(None);
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"));
        assert!(xml.contains("<score-partwise version=\"4.0\">"));
        assert!(xml.contains(&format!("<divisions>{MUSICXML_DIVISIONS}</divisions>")));
        assert!(xml.contains(&format!("<sound tempo=\"{MUSICXML_TEMPO_BPM}\"/>")));
        assert!(xml.contains("<measure number=\"1\">"));
        assert!(xml.contains("<rest/>"));
        assert!(xml.contains(&format!("<duration>{MEASURE_DIVISIONS}</duration>")));
        assert!(xml.contains("<type>whole</type>"));
        assert!(xml.ends_with("</score-partwise>\n"));
    }

    #[test]
    fn standard_pitches_map_to_expected_step_alter_and_octave() {
        let a4 = pitch_from_hz(440.0).expect("A4");
        assert_eq!((a4.step, a4.alter_hundredths, a4.octave), ('A', 0, 4));
        let c4 = pitch_from_hz(261.625_55).expect("C4");
        assert_eq!((c4.step, c4.alter_hundredths, c4.octave), ('C', 0, 4));
        let cs4 = pitch_from_hz(277.182_62).expect("C#4");
        assert_eq!((cs4.step, cs4.alter_hundredths, cs4.octave), ('C', 100, 4));
        // Quarter-tone sharp above A4 (~452.89 Hz -> +0.50 semitones or -0.50 from A#4).
        let quarter_up = pitch_from_hz(452.892_98).expect("quarter tone");
        assert_eq!(quarter_up.alter_hundredths.abs() % 100, 50);
    }

    #[test]
    fn barline_crossing_splits_with_ties_and_conserves_measure_durations() {
        // Measure 1 is 2.0s (1920 divisions). Start a 1.0s note at 1.5s so it
        // spans 0.5s in measure 1 and 0.5s in measure 2.
        let spec = SoundSpec {
            duration: 3.0,
            notes: vec![Note {
                start: 1.5,
                dur: 1.0,
                freq: 440.0,
                amp: 0.6,
            }],
        };
        let xml = musicxml_score(&spec, Some("Crossing <A & B>"));
        assert!(xml.contains("<work-title>Crossing &lt;A &amp; B&gt;</work-title>"));
        assert!(xml.contains("<measure number=\"1\">"));
        assert!(xml.contains("<measure number=\"2\">"));
        assert!(xml.contains("<tie type=\"start\"/>"));
        assert!(xml.contains("<tie type=\"stop\"/>"));
        assert!(xml.contains("<tied type=\"start\"/>"));
        assert!(xml.contains("<tied type=\"stop\"/>"));

        // Every measure's <duration> elements must sum to MEASURE_DIVISIONS.
        let measures: Vec<&str> = xml.split("<measure number=\"").skip(1).collect();
        assert_eq!(measures.len(), 2);
        for measure in measures {
            let sum: u32 = measure
                .split("<duration>")
                .skip(1)
                .map(|part| {
                    part.split("</duration>")
                        .next()
                        .expect("closing duration")
                        .parse::<u32>()
                        .expect("u32 duration")
                })
                .sum();
            assert_eq!(sum, MEASURE_DIVISIONS);
        }
    }

    #[test]
    fn microtonal_curves_and_shared_starts_match_midi_rules() {
        let spec = SoundSpec {
            duration: 1.0,
            notes: vec![
                Note {
                    start: 0.0,
                    dur: 0.5,
                    freq: 440.0,
                    amp: 0.5,
                },
                // Same start tick: last valid note in source order wins.
                Note {
                    start: 0.0,
                    dur: 0.5,
                    freq: 446.0, // ~+0.23 semitones above A4
                    amp: 0.5,
                },
                // Invalid notes must be omitted cleanly.
                Note {
                    start: 0.5,
                    dur: 0.0,
                    freq: 523.25,
                    amp: 0.5,
                },
                Note {
                    start: 0.5,
                    dur: 0.5,
                    freq: f32::NAN,
                    amp: 0.5,
                },
            ],
        };
        let xml = spec.musicxml(Some("Microtonal"));
        assert!(xml.contains("<step>A</step>"));
        assert!(xml.contains("<alter>0.23</alter>"));
        assert!(xml.contains("<octave>4</octave>"));
        assert_eq!(xml.matches("<pitch>").count(), 1);
    }

    #[test]
    fn subnormal_frequencies_xml_nonchars_and_bounded_budget_stay_valid() {
        let low = pitch_from_hz(1.0).expect("clamped C0");
        assert_eq!((low.step, low.octave), ('C', 0));
        let sub = pitch_from_hz(f32::MIN_POSITIVE).expect("subnormal clamped C0");
        assert_eq!(sub.octave, 0);

        let spec = SoundSpec::tone(440.0, 0.5, 0.5);
        let xml = musicxml_score(&spec, Some("  Safe\u{FFFE}Title\u{FFFF}  "));
        assert!(xml.contains("<work-title>SafeTitle</work-title>"));
        assert!(!xml.contains('\u{FFFE}'));
        assert!(!xml.contains('\u{FFFF}'));

        assert!(spec.musicxml_bounded(Some("TooSmall"), 128).is_none());
        assert!(spec.musicxml_bounded(Some("Fits"), 64_000).is_some());
    }
}

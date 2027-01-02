//! A small Standard MIDI File reader, and the JSON note list it falls back on.
//!
//! The reader handles the parts a note display needs: the header, one tempo
//! per file (the first tempo event wins), the track names, and every note on
//! with its channel, pitch, velocity and length. A file with several tempos
//! keeps the first one, which is stated in the panel.
//!
//! The JSON fallback is a list of `{"time": 1.5, "channel": 9, "note": 36,
//! "velocity": 0.8}` objects, where `time` is in seconds. It exists so a scene
//! can be tried without a `.mid` file, and so the tests need no binary fixture.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// One note, with its timing in seconds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    /// Seconds from the start of the file.
    pub time: f32,
    /// Seconds the note sounds.
    #[serde(default = "default_length")]
    pub length: f32,
    /// MIDI channel, 0 to 15. A drum track is usually 9.
    pub channel: u8,
    /// Pitch, 0 to 127.
    pub note: u8,
    /// How hard it was hit, 0 to 1.
    pub velocity: f32,
}

fn default_length() -> f32 {
    0.12
}

/// What a file holds once it is read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MidiFile {
    /// Bytes of the source file that was parsed. Not saved.
    pub source_bytes: u64,
    /// Beats per minute of the first tempo event.
    pub tempo: f32,
    /// Names of the tracks that have one.
    pub tracks: Vec<String>,
    /// Every note, in time order.
    pub notes: Vec<Note>,
}

impl MidiFile {
    /// Reads a file by its extension: `.json` as a note list, anything else as
    /// a Standard MIDI File. The error names the file and the reason.
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path)
            .map_err(|error| format!("cannot read MIDI {}: {error}", path.display()))?;
        let name = path.display().to_string();
        let json = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"));
        if json {
            return Self::parse_json(&bytes, &name);
        }
        Self::parse(&bytes).map_err(|reason| format!("MIDI {name}: {reason}"))
    }

    /// Reads a list of notes from JSON text.
    pub fn parse_json(bytes: &[u8], name: &str) -> Result<Self, String> {
        let notes: Vec<Note> = serde_json::from_slice(bytes)
            .map_err(|error| format!("note list {name} is not valid JSON: {error}"))?;
        for note in &notes {
            if !note.time.is_finite() || note.time < 0.0 {
                return Err(format!("note list {name} has a note before zero seconds"));
            }
        }
        Ok(Self {
            source_bytes: bytes.len() as u64,
            tempo: 120.0,
            tracks: Vec::new(),
            notes,
        })
    }

    /// Runtime bytes kept in memory for the loaded notes and track names:
    /// one desktop `Note` (16 bytes) per note plus the UTF-8 track name bytes.
    pub fn runtime_bytes(&self) -> u64 {
        self.notes.len() as u64 * std::mem::size_of::<Note>() as u64
            + self
                .tracks
                .iter()
                .map(|name| name.len() as u64)
                .sum::<u64>()
    }

    /// Reads the bytes of a Standard MIDI File.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < 14 || &bytes[..4] != b"MThd" {
            return Err("not a Standard MIDI File (no MThd header)".to_string());
        }
        let header_len = be_u32(bytes, 4) as usize;
        if bytes.len() < 8 + header_len {
            return Err("the header is cut short".to_string());
        }
        let track_count = be_u16(bytes, 10) as usize;
        let division = be_u16(bytes, 12);
        if division & 0x8000 != 0 {
            return Err("SMPTE timing is not read".to_string());
        }
        let ticks_per_beat = division.max(1) as f64;

        let mut out = MidiFile {
            source_bytes: bytes.len() as u64,
            tempo: 0.0,
            tracks: Vec::new(),
            notes: Vec::new(),
        };
        let mut at = 8 + header_len;
        let mut tracks_read = 0;
        while at + 8 <= bytes.len() && tracks_read < track_count {
            if &bytes[at..at + 4] != b"MTrk" {
                // An unknown chunk is skipped by its own length.
                let length = be_u32(bytes, at + 4) as usize;
                at += 8 + length;
                continue;
            }
            let length = be_u32(bytes, at + 4) as usize;
            let start = at + 8;
            let end = (start + length).min(bytes.len());
            if end <= start {
                return Err("a track is cut short".to_string());
            }
            read_track(&bytes[start..end], ticks_per_beat, &mut out);
            tracks_read += 1;
            at = start + length;
        }
        if out.tempo <= 0.0 {
            out.tempo = 120.0;
        }
        out.notes.sort_by(|left, right| {
            left.time
                .partial_cmp(&right.time)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        Ok(out)
    }

    /// Notes on one channel, in time order.
    pub fn channel(&self, channel: u8) -> Vec<Note> {
        let mut notes: Vec<Note> = self
            .notes
            .iter()
            .copied()
            .filter(|note| note.channel == channel)
            .collect();
        notes.sort_by(|left, right| {
            left.time
                .partial_cmp(&right.time)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        notes
    }

    /// Channels that hold at least one note, lowest first.
    pub fn channels(&self) -> Vec<u8> {
        let mut channels: Vec<u8> = self.notes.iter().map(|note| note.channel).collect();
        channels.sort_unstable();
        channels.dedup();
        channels
    }

    /// The strongest note sounding on `channel` at `seconds`, or 0 between
    /// notes.
    pub fn velocity_at(&self, channel: u8, seconds: f32) -> f32 {
        self.notes
            .iter()
            .filter(|note| note.channel == channel)
            .filter(|note| seconds + 1.0e-4 >= note.time && seconds < note.time + note.length)
            .fold(0.0f32, |best, note| best.max(note.velocity))
    }

    /// The strongest note sounding on `channel` at `frame`, with `fps` frames
    /// per second. This is what routing reads.
    pub fn velocity_at_frame(&self, channel: u8, frame: u32, fps: u32) -> f32 {
        let fps = fps.max(1) as f32;
        self.velocity_at(channel, frame as f32 / fps)
    }
}

fn be_u16(bytes: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([bytes[at], bytes[at + 1]])
}

fn be_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// Reads one track chunk into `out`.
fn read_track(bytes: &[u8], ticks_per_beat: f64, out: &mut MidiFile) {
    let mut at = 0usize;
    let mut tick: u64 = 0;
    let mut status: u8 = 0;
    // Notes waiting for their off event, by channel and pitch.
    let mut held: Vec<(u8, u8, u64, f32)> = Vec::new();
    while at < bytes.len() {
        let Some(delta) = read_vlq(bytes, &mut at) else {
            break;
        };
        tick += delta as u64;
        if at >= bytes.len() {
            break;
        }
        let byte = bytes[at];
        if byte & 0x80 != 0 {
            status = byte;
            at += 1;
        }
        if status >= 0xF0 {
            match status {
                0xFF => {
                    // A meta event: type, length, data.
                    if at >= bytes.len() {
                        break;
                    }
                    let kind = bytes[at];
                    at += 1;
                    let Some(length) = read_vlq(bytes, &mut at) else {
                        break;
                    };
                    let stop = (at + length as usize).min(bytes.len());
                    let data = &bytes[at..stop];
                    match kind {
                        0x51 if data.len() >= 3 && out.tempo <= 0.0 => {
                            let micros =
                                ((data[0] as u32) << 16) | ((data[1] as u32) << 8) | data[2] as u32;
                            if micros > 0 {
                                out.tempo = 60_000_000.0 / micros as f32;
                            }
                        }
                        0x03 => {
                            if let Ok(name) = std::str::from_utf8(data) {
                                let name = name.trim().to_string();
                                if !name.is_empty() {
                                    out.tracks.push(name);
                                }
                            }
                        }
                        0x2F => return,
                        _ => {}
                    }
                    at = stop;
                }
                _ => {
                    // A sysex event: skip its bytes.
                    let Some(length) = read_vlq(bytes, &mut at) else {
                        break;
                    };
                    at = (at + length as usize).min(bytes.len());
                }
            }
            continue;
        }
        let kind = status & 0xF0;
        let channel = status & 0x0F;
        let data_len = if kind == 0xC0 || kind == 0xD0 { 1 } else { 2 };
        if at + data_len > bytes.len() {
            break;
        }
        let first = bytes[at];
        let second = if data_len > 1 { bytes[at + 1] } else { 0 };
        at += data_len;
        match kind {
            0x90 if second > 0 => {
                held.push((channel, first, tick, second as f32 / 127.0));
            }
            // A note off, or a note on with no velocity.
            0x80 | 0x90 => {
                if let Some(index) = held
                    .iter()
                    .position(|(at_channel, pitch, _, _)| *at_channel == channel && *pitch == first)
                {
                    let (held_channel, pitch, start, velocity) = held.remove(index);
                    let length = ticks_to_seconds(tick, ticks_per_beat, out.tempo)
                        - ticks_to_seconds(start, ticks_per_beat, out.tempo);
                    out.notes.push(Note {
                        time: ticks_to_seconds(start, ticks_per_beat, out.tempo),
                        length: length.max(0.05),
                        channel: held_channel,
                        note: pitch,
                        velocity,
                    });
                }
            }
            _ => {}
        }
    }
    // A note with no off event keeps a short length, so it still shows.
    let tempo = out.tempo;
    for (channel, pitch, start, velocity) in held {
        out.notes.push(Note {
            time: ticks_to_seconds(start, ticks_per_beat, tempo),
            length: 0.12,
            channel,
            note: pitch,
            velocity,
        });
    }
}

fn ticks_to_seconds(ticks: u64, ticks_per_beat: f64, tempo: f32) -> f32 {
    let tempo = if tempo > 0.0 { tempo } else { 120.0 } as f64;
    ((ticks as f64 / ticks_per_beat) * (60.0 / tempo)) as f32
}

fn read_vlq(bytes: &[u8], at: &mut usize) -> Option<u32> {
    let mut value: u32 = 0;
    for _ in 0..4 {
        let byte = *bytes.get(*at)?;
        *at += 1;
        value = (value << 7) | (byte & 0x7F) as u32;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A two-track file: a tempo, a name and four drum hits on channel 9.
    fn sample_bytes() -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"MThd");
        out.extend_from_slice(&6u32.to_be_bytes());
        out.extend_from_slice(&1u16.to_be_bytes());
        out.extend_from_slice(&1u16.to_be_bytes());
        out.extend_from_slice(&480u16.to_be_bytes());

        let mut track = Vec::new();
        // Track name "Drums".
        track.extend_from_slice(&[0x00, 0xFF, 0x03, 0x05]);
        track.extend_from_slice(b"Drums");
        // Tempo 500000 us per beat, which is 120 bpm.
        track.extend_from_slice(&[0x00, 0xFF, 0x51, 0x03, 0x07, 0xA1, 0x20]);
        // Four hits, one per beat, each an eighth of a beat long.
        for beat in 0..4u32 {
            track.extend_from_slice(&vlq(if beat == 0 { 0 } else { 420 }));
            track.extend_from_slice(&[0x99, 0x24, 0x64]);
            track.extend_from_slice(&vlq(60));
            track.extend_from_slice(&[0x89, 0x24, 0x00]);
        }
        // End of track.
        track.extend_from_slice(&[0x00, 0xFF, 0x2F, 0x00]);
        out.extend_from_slice(b"MTrk");
        out.extend_from_slice(&(track.len() as u32).to_be_bytes());
        out.extend_from_slice(&track);
        out
    }

    fn vlq(mut value: u32) -> Vec<u8> {
        let mut bytes = vec![(value & 0x7F) as u8];
        value >>= 7;
        while value > 0 {
            bytes.insert(0, ((value & 0x7F) as u8) | 0x80);
            value >>= 7;
        }
        bytes.extend_from_slice(&[]);
        bytes
    }

    #[test]
    fn a_real_file_gives_its_tempo_name_and_notes() {
        let file = MidiFile::parse(&sample_bytes()).expect("reads");
        assert!((file.tempo - 120.0).abs() < 0.5, "tempo {}", file.tempo);
        assert_eq!(file.tracks, vec!["Drums".to_string()]);
        assert_eq!(file.notes.len(), 4);
        assert_eq!(file.notes[0].channel, 9);
        assert_eq!(file.notes[0].note, 36);
        assert!((file.notes[0].velocity - 0.79).abs() < 0.02);
        // At 120 bpm one beat is half a second.
        assert!(
            (file.notes[1].time - 0.5).abs() < 1.0e-4,
            "{}",
            file.notes[1].time
        );
        assert!((file.notes[3].time - 1.5).abs() < 1.0e-4);
        assert_eq!(file.source_bytes, sample_bytes().len() as u64);
        assert_eq!(file.runtime_bytes(), 4 * 16 + 5);
    }

    #[test]
    fn a_velocity_is_read_at_a_frame_and_zero_between_notes() {
        let file = MidiFile::parse(&sample_bytes()).expect("reads");
        // The note at 1.5 s sits on frame 36 at 24 fps.
        let at = file.velocity_at_frame(9, 36, 24);
        assert!((at - 0.79).abs() < 0.02, "frame 36 velocity {at}");
        // Between notes the value is zero.
        assert_eq!(file.velocity_at_frame(9, 30, 24), 0.0);
        assert_eq!(file.velocity_at_frame(9, 44, 24), 0.0);
        // Another channel has nothing.
        assert_eq!(file.velocity_at_frame(1, 36, 24), 0.0);
    }

    #[test]
    fn a_file_that_is_not_midi_names_the_reason() {
        let error = MidiFile::parse(b"not a midi file at all").expect_err("refused");
        assert!(error.contains("MThd"), "{error}");
    }

    #[test]
    fn a_json_note_list_reads() {
        let text = br#"[
            {"time": 1.5, "channel": 9, "note": 36, "velocity": 0.8},
            {"time": 2.0, "channel": 9, "note": 38, "velocity": 0.5}
        ]"#;
        let file = MidiFile::parse_json(text, "notes.json").expect("reads");
        assert_eq!(file.notes.len(), 2);
        assert!((file.velocity_at(9, 1.55) - 0.8).abs() < 1.0e-6);
        assert!(file.velocity_at(9, 1.9) < 1.0e-6, "between notes");
    }
}

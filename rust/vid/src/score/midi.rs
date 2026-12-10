//! A minimal MIDI file writer (format 0, one track), byte for byte as `score.py` wrote it.

/// Ticks per beat.
pub const TPB: u32 = 480;

/// Order of events at the same tick: tempo, then program and volume, then note offs, then note ons.
const TEMPO: u8 = 0;
const CONTROL: u8 = 1;
const OFF: u8 = 2;
const ON: u8 = 3;

/// MIDI's variable-length number.
pub fn vlq(mut n: u32) -> Vec<u8> {
    let mut out = vec![(n & 0x7F) as u8];
    n >>= 7;
    while n > 0 {
        out.push(0x80 | (n & 0x7F) as u8);
        n >>= 7;
    }
    out.reverse();
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    pub ch: u8,
    pub on: u32,
    pub off: u32,
    pub pitch: u8,
    pub vel: u8,
}

#[derive(Debug, Clone)]
pub struct Midi {
    bpm: f64,
    /// (tick, order, message) in the order they were added
    events: Vec<(u32, u8, Vec<u8>)>,
    notes: Vec<Note>,
}

impl Midi {
    pub fn new(bpm: f64) -> Midi {
        let tempo = ((60e6 / bpm) as u32).min(0xFF_FFFF);
        let mut msg = vec![0xFF, 0x51, 0x03];
        msg.extend_from_slice(&tempo.to_be_bytes()[1..]);
        Midi {
            bpm,
            events: vec![(0, TEMPO, msg)],
            notes: Vec::new(),
        }
    }

    pub fn bpm(&self) -> f64 {
        self.bpm
    }

    /// The instrument (General MIDI program) and volume of a channel.
    pub fn program(&mut self, ch: u8, prog: u8, volume: u8) {
        self.events.push((0, CONTROL, vec![0xC0 | ch, prog]));
        self.events.push((0, CONTROL, vec![0xB0 | ch, 7, volume]));
    }

    /// A note from `beat` for `dur` beats. Pitches outside 0–127 and lengths of 0 or less are skipped;
    /// the velocity is clamped to 1–127.
    pub fn note(&mut self, ch: u8, beat: f64, dur: f64, pitch: i32, vel: i32) {
        if !(0..128).contains(&pitch) || dur <= 0.0 {
            return;
        }
        let (on, off) = (
            (beat * TPB as f64) as u32,
            ((beat + dur) * TPB as f64) as u32,
        );
        let (pitch, vel) = (pitch as u8, vel.clamp(1, 127) as u8);
        self.events.push((on, ON, vec![0x90 | ch, pitch, vel]));
        self.events.push((off, OFF, vec![0x80 | ch, pitch, 0]));
        self.notes.push(Note {
            ch,
            on,
            off,
            pitch,
            vel,
        });
    }

    pub fn notes(&self) -> Vec<Note> {
        self.notes.clone()
    }

    /// When the last event happens, in seconds.
    pub fn end_seconds(&self) -> f64 {
        let last = self.events.iter().map(|e| e.0).max().unwrap_or(0);
        last as f64 / TPB as f64 * 60.0 / self.bpm
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut events: Vec<&(u32, u8, Vec<u8>)> = self.events.iter().collect();
        events.sort_by_key(|e| (e.0, e.1)); // stable, like Python's sorted
        let mut data = Vec::new();
        let mut last = 0;
        for (tick, _, msg) in events {
            data.extend(vlq(tick - last));
            data.extend_from_slice(msg);
            last = *tick;
        }
        data.extend_from_slice(&[0x00, 0xFF, 0x2F, 0x00]);
        let mut out = b"MThd".to_vec();
        out.extend_from_slice(&6u32.to_be_bytes());
        out.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(&1u16.to_be_bytes());
        out.extend_from_slice(&(TPB as u16).to_be_bytes());
        out.extend_from_slice(b"MTrk");
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend(data);
        out
    }
}

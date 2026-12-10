//! `vid score`: original background music that follows the story's moods, like a film score (was
//! `doodle/score.py`). Each mood stretch is composed note by note (`compose`), written as MIDI (`midi`),
//! played on the FluidR3 General MIDI sound font, levelled, and cross-faded into the next.

pub mod compose;
pub mod midi;

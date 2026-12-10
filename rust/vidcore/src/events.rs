//! The render events file (`render.mjs --events` output): `[{"t": seconds, "kind": "pop"}, ...]`.
//! Mood cues carry `mood`, stings carry `name`; other fields are ignored.

use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Event {
    pub t: f64,
    pub kind: String,
    #[serde(default)]
    pub mood: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum EventsError {
    #[error("could not read events file {path}: {msg}")]
    Read { path: String, msg: String },
}

pub fn read_events(path: &Path) -> Result<Vec<Event>, EventsError> {
    let err = |msg: String| EventsError::Read {
        path: path.display().to_string(),
        msg,
    };
    let text = std::fs::read_to_string(path).map_err(|e| err(e.to_string()))?;
    serde_json::from_str(&text).map_err(|e| err(e.to_string()))
}

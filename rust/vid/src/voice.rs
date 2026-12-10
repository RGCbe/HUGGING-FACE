//! `vid voice`: pieces read in the owner's own ElevenLabs voice clone ("Manoj kumar T"), acted from the script's
//! emotion tags. `[funny] Rank F.` is sent as `[playful] Rank F.`, an audio tag Eleven v3/v4 performs rather than
//! says. Follows `videos/kural/eleven.py`.
//!
//! The key is `ELEVENLABS_API_KEY` from the environment only, and [`vidcore::secrets`] lets it go to
//! `api.elevenlabs.io` and nowhere else.

use reqwest::{Method, Url};
use serde::Deserialize;
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};
use vidcore::http::{Http, HttpError, Req};
use vidcore::wav::write_wav_pcm16_bytes;

pub const ELEVEN_API: &str = "https://api.elevenlabs.io/v1/";
pub const KEY_ENV: &str = "ELEVENLABS_API_KEY";
/// ElevenLabs speaks 24 kHz, mono, 16-bit: 48000 bytes a second.
const RATE: u32 = 24000;
const TIMEOUT: Duration = Duration::from_secs(180);

/// The script's emotion tags (SCRIPT_STYLE.md) as the audio tags Eleven v3/v4 act on.
const TAGS: [(&str, &str); 8] = [
    ("excited", "[excited]"),
    ("funny", "[playful]"),
    ("mysterious", "[mysterious]"),
    ("shocked", "[surprised]"),
    ("serious", "[serious]"),
    ("warm", "[warmly]"),
    ("sad", "[sad]"),
    ("curious", "[curious]"),
];

/// The default settings are the owner's pick (sample "B", the more expressive one, 2 Nov 2026).
#[derive(Debug, Clone)]
pub struct VoiceOptions {
    /// Another seed gives another take of the same words.
    pub seed: u64,
    pub voice: String,
    pub model: String,
    /// Lower lets the voice move more with the emotion.
    pub stability: f64,
    /// How closely it keeps to the owner's clone.
    pub similarity: f64,
    /// Attempts for a busy answer (429, 500, 502, 503, 504) or a network error.
    pub tries: u32,
    /// The wait before retry k (from 0) is `backoff·2^k`.
    pub backoff: Duration,
}

impl Default for VoiceOptions {
    fn default() -> Self {
        VoiceOptions {
            seed: 7,
            voice: "Manoj kumar T".to_string(),
            model: "eleven_v4".to_string(),
            stability: 0.3,
            similarity: 0.9,
            tries: 5,
            backoff: Duration::from_secs(3),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum VoiceError {
    #[error(
        "{KEY_ENV} is not set: add it in the cloud environment's settings (a new session picks it up). \
         Never paste it into the chat."
    )]
    NoKey,
    #[error("--sections must be section numbers like 1,3, not {0:?}")]
    BadSections(String),
    #[error("section {n} is not in PIECES ({lines} lines)")]
    NoSection { n: usize, lines: usize },
    #[error("no voice named {name:?} in this ElevenLabs account: {own:?}")]
    NoVoice { name: String, own: Vec<String> },
    /// `body` is the first 300 bytes of the answer, redacted.
    #[error("ElevenLabs {path}: HTTP {status} {body}")]
    Api {
        path: String,
        status: u16,
        body: String,
    },
    #[error("ElevenLabs {path}: {err}")]
    Http { path: String, err: HttpError },
    #[error("{path}: {msg}")]
    Io { path: String, msg: String },
}

fn io_err(path: &Path, e: std::io::Error) -> VoiceError {
    VoiceError::Io {
        path: path.display().to_string(),
        msg: e.to_string(),
    }
}

/// The text to send for one piece, and its emotion tag. A known tag becomes its audio tag; an unknown one is removed.
pub fn act(line: &str) -> (String, Option<String>) {
    let Some((mood, rest)) = leading_tag(line) else {
        return (line.to_string(), None);
    };
    let text = match TAGS.iter().find(|(m, _)| *m == mood) {
        Some((_, tag)) => format!("{tag} {rest}"),
        None => rest.to_string(),
    };
    (text, Some(mood.to_string()))
}

/// `^\[([a-z]+)\]\s*`: the tag's name, and the text after the tag and its spaces.
fn leading_tag(line: &str) -> Option<(&str, &str)> {
    let inner = line.strip_prefix('[')?;
    let end = inner.find(|c: char| !c.is_ascii_lowercase())?;
    if end == 0 || !inner[end..].starts_with(']') {
        return None;
    }
    Some((&inner[..end], inner[end + 1..].trim_start()))
}

/// `"1, 3"` gives `[1, 3]`.
pub fn parse_sections(s: &str) -> Result<Vec<usize>, VoiceError> {
    s.split(',')
        .map(|x| {
            x.trim()
                .parse()
                .map_err(|_| VoiceError::BadSections(s.to_string()))
        })
        .collect()
}

#[derive(Deserialize)]
struct Voices {
    voices: Vec<Voice>,
}

#[derive(Deserialize)]
struct Voice {
    voice_id: String,
    name: String,
    #[serde(default)]
    category: Option<String>,
}

/// The ElevenLabs API. Build its [`Http`] with 0 retries: the retry rule lives here, shared by both requests.
pub struct Eleven {
    http: Http,
    base: Url,
    tries: u32,
    backoff: Duration,
}

impl Eleven {
    /// `base` ends in `/`, like [`ELEVEN_API`]. The voices lookup retries as [`VoiceOptions::default`] says until
    /// [`Eleven::retry`] changes it.
    pub fn new(http: Http, base: Url) -> Eleven {
        let d = VoiceOptions::default();
        Eleven {
            http,
            base,
            tries: d.tries,
            backoff: d.backoff,
        }
    }

    /// The retry rule for the voices lookup (`speak` takes its own from [`VoiceOptions`]).
    pub fn retry(mut self, tries: u32, backoff: Duration) -> Eleven {
        self.tries = tries;
        self.backoff = backoff;
        self
    }

    /// The voice's id: its name matches, trimmed and in any case, or it is the id itself.
    pub fn voice_id(&self, name: &str) -> Result<String, VoiceError> {
        let url = self.join("voices")?;
        let bytes = self.call(url, None, self.tries, self.backoff)?;
        let list: Voices = serde_json::from_slice(&bytes).map_err(|e| VoiceError::Http {
            path: "/voices".to_string(),
            err: HttpError::Json(self.http.keys().redact(&e.to_string())),
        })?;
        let want = name.trim().to_lowercase();
        if let Some(v) = list
            .voices
            .iter()
            .find(|v| v.name.trim().to_lowercase() == want || v.voice_id == name)
        {
            return Ok(v.voice_id.clone());
        }
        Err(VoiceError::NoVoice {
            name: name.to_string(),
            own: list
                .voices
                .into_iter()
                .filter(|v| v.category.as_deref() != Some("premade"))
                .map(|v| v.name)
                .collect(),
        })
    }

    /// `text` spoken by the voice: 16-bit PCM at 24 kHz, mono.
    pub fn speak(
        &self,
        voice_id: &str,
        text: &str,
        o: &VoiceOptions,
    ) -> Result<Vec<u8>, VoiceError> {
        let mut url = self.join("text-to-speech/")?;
        url.path_segments_mut()
            .map_err(|_| VoiceError::Http {
                path: "/text-to-speech".to_string(),
                err: HttpError::BadUrl(self.base.to_string()),
            })?
            .pop_if_empty()
            .push(voice_id);
        url.set_query(Some("output_format=pcm_24000"));
        let body = serde_json::json!({
            "text": text,
            "model_id": o.model,
            "seed": o.seed,
            "voice_settings": {"stability": o.stability, "similarity_boost": o.similarity},
        });
        self.call(url, Some(&body), o.tries, o.backoff)
    }

    fn join(&self, rel: &str) -> Result<Url, VoiceError> {
        self.base.join(rel).map_err(|e| VoiceError::Http {
            path: format!("/{rel}"),
            err: HttpError::BadUrl(e.to_string()),
        })
    }

    /// The URL's path below the base, as `eleven.py` names it in errors: `/voices`, `/text-to-speech/ID`.
    fn short_path(&self, url: &Url) -> String {
        match url.path().strip_prefix(self.base.path()) {
            Some(p) => format!("/{p}"),
            None => url.path().to_string(),
        }
    }

    /// GET (no body) or POST `url` with the key. A busy answer or a network error is tried again after
    /// `backoff·2^k`, up to `tries` attempts in all; any other failure stops at once.
    fn call(
        &self,
        url: Url,
        body: Option<&serde_json::Value>,
        tries: u32,
        backoff: Duration,
    ) -> Result<Vec<u8>, VoiceError> {
        let path = self.short_path(&url);
        let tries = tries.max(1);
        let mut k = 0;
        loop {
            let method = if body.is_some() {
                Method::POST
            } else {
                Method::GET
            };
            let mut req = Req::new(method, url.clone()).key(KEY_ENV).timeout(TIMEOUT);
            if let Some(b) = body {
                req = req.json(b);
            }
            let last = k + 1 >= tries;
            match self.http.send(req).and_then(|r| r.ok()?.bytes()) {
                Ok(bytes) => return Ok(bytes),
                Err(HttpError::Status { status, .. })
                    if matches!(status, 429 | 500 | 502 | 503 | 504) && !last => {}
                Err(HttpError::Network(_)) if !last => {}
                Err(HttpError::Status { status, body, .. }) => {
                    return Err(VoiceError::Api { path, status, body });
                }
                Err(err) => return Err(VoiceError::Http { path, err }),
            }
            std::thread::sleep(backoff.saturating_mul(2u32.saturating_pow(k)));
            k += 1;
        }
    }
}

/// Reads each chosen piece (the non-blank lines of `pieces`, trimmed, counted from 1) into `out_dir/sec_NN.wav`, and
/// writes one line to `log` as each finishes. Every section number is checked before any request.
pub fn run_voice(
    e: &Eleven,
    pieces: &Path,
    out_dir: &Path,
    sections: &[usize],
    o: &VoiceOptions,
    log: &mut dyn Write,
) -> Result<(), VoiceError> {
    let text = std::fs::read_to_string(pieces).map_err(|err| io_err(pieces, err))?;
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if let Some(&n) = sections.iter().find(|&&n| n == 0 || n > lines.len()) {
        return Err(VoiceError::NoSection {
            n,
            lines: lines.len(),
        });
    }
    let id = e.voice_id(&o.voice)?;
    std::fs::create_dir_all(out_dir).map_err(|err| io_err(out_dir, err))?;
    for &n in sections {
        let (body, mood) = act(lines[n - 1]);
        let start = Instant::now();
        let pcm = e.speak(&id, &body, o)?;
        let path = out_dir.join(format!("sec_{n:02}.wav"));
        write_wav_pcm16_bytes(&path, RATE, 1, &pcm).map_err(|err| io_err(&path, err))?;
        let mood = mood.map(|m| format!(", {m}")).unwrap_or_default();
        writeln!(
            log,
            "section {n}: {:.1}s in {:.0}s (eleven {}, seed {}{mood})",
            pcm.len() as f64 / (2 * RATE) as f64,
            start.elapsed().as_secs_f64(),
            o.model,
            o.seed
        )
        .and_then(|_| log.flush())
        .map_err(|err| io_err(Path::new("standard output"), err))?;
    }
    Ok(())
}

//! ffmpeg and ffprobe as child processes, with raw f32 audio through pipes.

use std::ffi::{OsStr, OsString};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;

#[derive(Debug, thiserror::Error)]
pub enum FfmpegError {
    #[error("program not found: {0}")]
    NotFound(String),
    #[error("{cmd} failed:\n{stderr_tail}")]
    Failed { cmd: String, stderr_tail: String },
    #[error("file error: {0}")]
    Io(String),
    #[error("could not read ffprobe output: {0}")]
    Parse(String),
}

/// `$FFMPEG` if set, else `ffmpeg` from the PATH.
pub fn ffmpeg_bin() -> PathBuf {
    std::env::var_os("FFMPEG")
        .map(PathBuf::from)
        .unwrap_or_else(|| "ffmpeg".into())
}

/// `$FFPROBE` if set, else `ffprobe` from the PATH.
pub fn ffprobe_bin() -> PathBuf {
    std::env::var_os("FFPROBE")
        .map(PathBuf::from)
        .unwrap_or_else(|| "ffprobe".into())
}

const BASE_ARGS: [&str; 5] = ["-hide_banner", "-nostdin", "-y", "-loglevel", "error"];

/// Runs ffmpeg with `-hide_banner -nostdin -y -loglevel error` before `args`.
pub fn run(args: &[&OsStr]) -> Result<(), FfmpegError> {
    let mut cmd = Command::new(ffmpeg_bin());
    cmd.args(BASE_ARGS).args(args);
    let child = spawn(&mut cmd, Stdio::null(), Stdio::null())?;
    finish(child, &cmd, None).map(|_| ())
}

/// Length of a media file in seconds.
pub fn probe_duration(path: &Path) -> Result<f64, FfmpegError> {
    let mut cmd = Command::new(ffprobe_bin());
    cmd.args([
        "-v",
        "error",
        "-show_entries",
        "format=duration",
        "-of",
        "default=nw=1:nk=1",
    ])
    .arg(path);
    let child = spawn(&mut cmd, Stdio::null(), Stdio::piped())?;
    let out = finish(child, &cmd, None)?;
    let text = String::from_utf8_lossy(&out);
    text.trim()
        .parse()
        .map_err(|_| FfmpegError::Parse(format!("{}: {:?}", path.display(), text.trim())))
}

/// Integrated loudness (LUFS) from ffmpeg's `ebur128` filter, read the way `clarity.py` read it: the last
/// `I: <number> LUFS` in the log. `None` if ffmpeg printed none. Runs at the default log level, which the
/// summary needs (`run`'s `-loglevel error` hides it).
pub fn integrated_lufs(path: &Path) -> Result<Option<f64>, FfmpegError> {
    let mut cmd = Command::new(ffmpeg_bin());
    cmd.args(["-nostdin", "-hide_banner", "-nostats", "-i"])
        .arg(path)
        .args(["-vn", "-af", "ebur128", "-f", "null", "-"]);
    let child = spawn(&mut cmd, Stdio::null(), Stdio::null())?;
    let out = child
        .wait_with_output()
        .map_err(|e| FfmpegError::Io(e.to_string()))?;
    let log = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() {
        let lines: Vec<&str> = log.lines().collect();
        return Err(FfmpegError::Failed {
            cmd: describe(&cmd),
            stderr_tail: lines[lines.len().saturating_sub(20)..].join("\n"),
        });
    }
    Ok(last_integrated(&log))
}

/// The last match of `I:\s+(-?[\d.]+) LUFS`.
fn last_integrated(log: &str) -> Option<f64> {
    let mut found = None;
    for (at, _) in log.match_indices("I:") {
        let rest = &log[at + 2..];
        let number = rest.trim_start();
        if number.len() == rest.len() {
            continue; // `\s+` needs at least one space
        }
        let digits = number
            .char_indices()
            .find(|&(i, c)| !(c.is_ascii_digit() || c == '.' || (i == 0 && c == '-')))
            .map_or(number.len(), |(i, _)| i);
        if number[digits..].starts_with(" LUFS")
            && let Ok(v) = number[..digits].parse()
        {
            found = Some(v);
        }
    }
    found
}

/// Decodes any audio ffmpeg reads to interleaved f32 samples at `sample_rate` with `channels` channels.
pub fn decode_audio_f32(
    path: &Path,
    sample_rate: u32,
    channels: u16,
) -> Result<Vec<f32>, FfmpegError> {
    let mut cmd = Command::new(ffmpeg_bin());
    cmd.args(BASE_ARGS).arg("-i").arg(path).args([
        "-f",
        "f32le",
        "-ac",
        &channels.to_string(),
        "-ar",
        &sample_rate.to_string(),
        "pipe:1",
    ]);
    let child = spawn(&mut cmd, Stdio::null(), Stdio::piped())?;
    let out = finish(child, &cmd, None)?;
    Ok(out
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect())
}

/// Encodes interleaved f32 samples to `out`, with `codec_args` (for example `["-c:a", "pcm_s16le"]`) before it.
pub fn encode_audio_f32(
    samples: &[f32],
    sample_rate: u32,
    channels: u16,
    out: &Path,
    codec_args: &[&str],
) -> Result<(), FfmpegError> {
    let mut cmd = Command::new(ffmpeg_bin());
    cmd.args(BASE_ARGS)
        .args([
            "-f",
            "f32le",
            "-ar",
            &sample_rate.to_string(),
            "-ac",
            &channels.to_string(),
            "-i",
            "pipe:0",
        ])
        .args(codec_args)
        .arg(out);
    let child = spawn(&mut cmd, Stdio::piped(), Stdio::null())?;
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    finish(child, &cmd, Some(bytes)).map(|_| ())
}

fn spawn(cmd: &mut Command, stdin: Stdio, stdout: Stdio) -> Result<Child, FfmpegError> {
    cmd.stdin(stdin).stdout(stdout).stderr(Stdio::piped());
    cmd.spawn().map_err(|e| {
        let prog = cmd.get_program().to_string_lossy().into_owned();
        if e.kind() == std::io::ErrorKind::NotFound {
            FfmpegError::NotFound(prog)
        } else {
            FfmpegError::Io(format!("{prog}: {e}"))
        }
    })
}

/// Feeds stdin and drains stderr on their own threads (so no pipe fills up), reads stdout, and checks the exit code.
fn finish(mut child: Child, cmd: &Command, input: Option<Vec<u8>>) -> Result<Vec<u8>, FfmpegError> {
    let writer: Option<JoinHandle<std::io::Result<()>>> = match (input, child.stdin.take()) {
        (Some(bytes), Some(mut stdin)) => Some(std::thread::spawn(move || stdin.write_all(&bytes))),
        _ => None,
    };
    let mut stderr = child.stderr.take();
    let err_reader = std::thread::spawn(move || {
        let mut s = Vec::new();
        if let Some(e) = stderr.as_mut() {
            let _ = e.read_to_end(&mut s);
        }
        s
    });
    let mut out = Vec::new();
    if let Some(mut stdout) = child.stdout.take() {
        stdout
            .read_to_end(&mut out)
            .map_err(|e| FfmpegError::Io(e.to_string()))?;
    }
    let status = child.wait().map_err(|e| FfmpegError::Io(e.to_string()))?;
    let write_result = writer.map(|w| w.join());
    let err = err_reader.join().unwrap_or_default();
    if !status.success() {
        let text = String::from_utf8_lossy(&err);
        let lines: Vec<&str> = text.lines().collect();
        return Err(FfmpegError::Failed {
            cmd: describe(cmd),
            stderr_tail: lines[lines.len().saturating_sub(20)..].join("\n"),
        });
    }
    if let Some(Ok(Err(e))) = write_result {
        return Err(FfmpegError::Io(format!("writing to ffmpeg: {e}")));
    }
    Ok(out)
}

fn describe(cmd: &Command) -> String {
    let mut parts: Vec<OsString> = vec![cmd.get_program().to_owned()];
    parts.extend(cmd.get_args().map(OsStr::to_owned));
    parts
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

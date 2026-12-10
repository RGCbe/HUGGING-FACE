//! 16-bit PCM WAV files: soundfile's default for `.wav`, and what `sfx.py` and `eleven.py` wrote.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Writes interleaved samples as 16-bit PCM: each is clamped to [-1, 1], times 32767, rounded.
pub fn write_wav_i16(
    path: &Path,
    sample_rate: u32,
    channels: u16,
    interleaved: &[f32],
) -> io::Result<()> {
    let pcm: Vec<u8> = interleaved
        .iter()
        .flat_map(|&x| ((x.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes())
        .collect();
    write_wav_pcm16_bytes(path, sample_rate, channels, &pcm)
}

/// Writes little-endian 16-bit PCM bytes as they are, after a 44-byte header. The file is written as
/// `<path>.part` and renamed, so a stopped run never leaves half a file under the real name.
pub fn write_wav_pcm16_bytes(
    path: &Path,
    sample_rate: u32,
    channels: u16,
    pcm: &[u8],
) -> io::Result<()> {
    let data = u32::try_from(pcm.len())
        .ok()
        .filter(|&n| n <= u32::MAX - 36)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "audio too long for WAV"))?;
    let block = channels * 2;
    let mut head = Vec::with_capacity(44);
    head.extend_from_slice(b"RIFF");
    head.extend_from_slice(&(36 + data).to_le_bytes());
    head.extend_from_slice(b"WAVEfmt ");
    head.extend_from_slice(&16u32.to_le_bytes());
    head.extend_from_slice(&1u16.to_le_bytes()); // PCM
    head.extend_from_slice(&channels.to_le_bytes());
    head.extend_from_slice(&sample_rate.to_le_bytes());
    head.extend_from_slice(&(sample_rate * block as u32).to_le_bytes());
    head.extend_from_slice(&block.to_le_bytes());
    head.extend_from_slice(&16u16.to_le_bytes());
    head.extend_from_slice(b"data");
    head.extend_from_slice(&data.to_le_bytes());

    let part = part_path(path);
    let result = (|| {
        let mut f = std::fs::File::create(&part)?;
        f.write_all(&head)?;
        f.write_all(pcm)?;
        f.sync_all()?;
        std::fs::rename(&part, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}

fn part_path(path: &Path) -> PathBuf {
    let mut s: OsString = path.as_os_str().to_owned();
    s.push(".part");
    PathBuf::from(s)
}

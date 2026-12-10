use clap::{Args, Parser, Subcommand};
use reqwest::Url;
use std::path::PathBuf;
use std::process::ExitCode;
use vid::work::{self, Selection};
use vidcore::http::Http;
use vidcore::hub::{HF_ENDPOINT, Hub};
use vidcore::secrets::KeyRules;

#[derive(Parser)]
#[command(name = "vid", about = "Video tools for the owner's channels")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Print the version and the source tree it was built from
    Version {
        /// Print only the git tree id of rust/
        #[arg(long)]
        tree: bool,
    },
    /// Is the voice clear on a phone speaker? One line per file; exit 1 if any is unclear
    Clarity {
        /// Videos or audio files
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    /// Sound effects (pop, stamp, whoosh, ding) on one mono track, from render events
    Sfx {
        /// render.mjs --events output
        events: PathBuf,
        /// Length of the track
        seconds: f64,
        /// WAV file to write
        out: PathBuf,
    },
    /// Music under a voiceover: voice polish, ducking, punchline pauses, effects and stings
    Mix {
        voice: PathBuf,
        music: PathBuf,
        out: PathBuf,
        #[arg(long, default_value_t = 0.30, allow_negative_numbers = true)]
        music_gain: f64,
        /// Loudness of the result (LUFS)
        #[arg(long, default_value_t = -14.0, allow_negative_numbers = true)]
        lufs: f64,
        /// render.mjs --events output (sound effects and punchlines)
        #[arg(long)]
        events: Option<PathBuf>,
        #[arg(long, default_value_t = 0.5, allow_negative_numbers = true)]
        sfx_gain: f64,
        /// `vid score`'s stings track
        #[arg(long)]
        stings: Option<PathBuf>,
        #[arg(long, default_value_t = 0.35, allow_negative_numbers = true)]
        sting_gain: f64,
        /// Skip the voice polish
        #[arg(long)]
        plain_voice: bool,
    },
    /// The explainer background loop (plucked bass, marimba, whistle, ticks)
    Music {
        /// WAV file to write
        out: PathBuf,
        seconds: f64,
        #[arg(long, default_value_t = 104.0, allow_negative_numbers = true)]
        bpm: f64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Music that follows the story's moods, plus a stings track (<OUT>_stings.wav) for punchlines
    Score {
        /// WAV file to write
        out: PathBuf,
        seconds: f64,
        /// render.mjs --events output (mood cues and stings)
        #[arg(long)]
        events: Option<PathBuf>,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// General MIDI sound font
        #[arg(long, default_value = vid::score::DEFAULT_SF2)]
        sf2: PathBuf,
    },
    /// Read pieces in the owner's ElevenLabs voice, acted from their emotion tags (OUT_DIR/sec_NN.wav)
    Voice {
        /// One piece per line
        pieces: PathBuf,
        out_dir: PathBuf,
        /// Section numbers, such as 1,3
        #[arg(long)]
        sections: String,
        /// Another seed gives another take of the same words
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value = "Manoj kumar T")]
        voice: String,
        #[arg(long, default_value = "eleven_v4")]
        model: String,
        /// Lower lets the voice move more with the emotion
        #[arg(long, default_value_t = 0.3)]
        stability: f64,
        /// How closely it keeps to the owner's clone
        #[arg(long, default_value_t = 0.9)]
        similarity: f64,
    },
    /// Keep a work folder in the owner's private Hugging Face dataset
    Work {
        #[command(subcommand)]
        cmd: WorkCmd,
    },
}

#[derive(Args)]
struct Target {
    /// Dataset, for example Rggroups/manoj-explains-work
    #[arg(long)]
    repo: String,
    /// Folder inside the dataset, for example the video's SLUG
    #[arg(long, default_value = "")]
    prefix: String,
}

#[derive(Subcommand)]
enum WorkCmd {
    /// List the files in the dataset (size and path)
    Ls {
        #[command(flatten)]
        target: Target,
    },
    /// Download files from the dataset into a folder
    Pull {
        #[command(flatten)]
        target: Target,
        #[arg(long)]
        dir: PathBuf,
        /// Only paths matching this pattern (`*` also matches `/`); may be repeated
        #[arg(long)]
        include: Vec<String>,
    },
    /// Upload a folder to the dataset (private only)
    Push {
        #[command(flatten)]
        target: Target,
        #[arg(long)]
        dir: PathBuf,
        #[arg(long)]
        include: Vec<String>,
        #[arg(long)]
        exclude: Vec<String>,
        #[arg(long)]
        message: Option<String>,
    },
}

const TREE: &str = env!("VID_SOURCE_TREE");

fn hub() -> Result<Hub, Box<dyn std::error::Error>> {
    let http = Http::new(KeyRules::from_env())?;
    Ok(Hub::new(http, Url::parse(HF_ENDPOINT)?))
}

/// SECONDS for sfx, music and score: NaN would make an empty file and inf would panic.
fn length(seconds: f64) -> Result<f64, String> {
    if seconds.is_finite() && seconds >= 0.0 {
        Ok(seconds)
    } else {
        Err(format!(
            "SECONDS must be a length of 0 seconds or more, not {seconds}"
        ))
    }
}

fn run(cmd: Cmd) -> Result<ExitCode, Box<dyn std::error::Error>> {
    match cmd {
        Cmd::Clarity { files } => {
            return Ok(if vid::clarity::run(&files) {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            });
        }
        Cmd::Version { tree: true } => println!("{TREE}"),
        Cmd::Version { tree: false } => println!("vid {} (tree {TREE})", env!("CARGO_PKG_VERSION")),
        Cmd::Sfx {
            events,
            seconds,
            out,
        } => {
            let seconds = length(seconds)?;
            let events = vidcore::events::read_events(&events)?;
            let track = vid::sfx::track(&events, seconds);
            vidcore::wav::write_wav_i16(&out, vid::sfx::SR, 1, &track)?;
            println!("wrote {}", out.display());
        }
        Cmd::Mix {
            voice,
            music,
            out,
            music_gain,
            lufs,
            events,
            sfx_gain,
            stings,
            sting_gain,
            plain_voice,
        } => {
            let o = vid::mix::MixOptions {
                music_gain,
                lufs,
                events,
                sfx_gain,
                stings,
                sting_gain,
                plain_voice,
            };
            vid::mix::mix(&voice, &music, &out, &o)?;
            println!("wrote {}", out.display());
        }
        Cmd::Music {
            out,
            seconds,
            bpm,
            seed,
        } => {
            let seconds = length(seconds)?;
            if !(bpm > 0.0 && bpm.is_finite()) {
                return Err(format!("--bpm must be above 0, not {bpm}").into());
            }
            let m = vid::music::render_music(seconds, &vid::music::MusicOptions { bpm, seed });
            vidcore::wav::write_wav_i16(&out, vid::music::SR, 2, &m)?;
            let secs = m.len() as f64 / 2.0 / vid::music::SR as f64;
            println!("wrote {}: {secs:.1}s at {bpm:.0} bpm", out.display());
        }
        Cmd::Score {
            out,
            seconds,
            events,
            seed,
            sf2,
        } => {
            let seconds = length(seconds)?;
            let events = match events {
                Some(p) => vidcore::events::read_events(&p)?,
                None => Vec::new(),
            };
            let o = vid::score::ScoreOptions { seed, sf2 };
            let s = vid::score::render_score(seconds, &events, &o)?;
            for line in &s.log {
                println!("{line}");
            }
            vidcore::wav::write_wav_i16(&out, vid::score::SR, 2, &s.music)?;
            let mut stings_path = out.with_extension("").into_os_string();
            stings_path.push("_stings.wav");
            let stings_path = PathBuf::from(stings_path);
            match &s.stings {
                Some(stings) => {
                    vidcore::wav::write_wav_i16(&stings_path, vid::score::SR, 2, stings)?
                }
                // an old stings file from an earlier run would be mixed in at the old times
                None => match std::fs::remove_file(&stings_path) {
                    Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                        return Err(format!("{}: {e}", stings_path.display()).into());
                    }
                    _ => {}
                },
            }
            let extra = if s.stings.is_some() {
                " and its stings"
            } else {
                ""
            };
            println!("wrote {}{extra}", out.display());
        }
        Cmd::Voice {
            pieces,
            out_dir,
            sections,
            seed,
            voice,
            model,
            stability,
            similarity,
        } => {
            use vid::voice::{ELEVEN_API, Eleven, KEY_ENV, VoiceError, VoiceOptions};
            let sections = vid::voice::parse_sections(&sections)?;
            if std::env::var(KEY_ENV).map_or(true, |v| v.trim().is_empty()) {
                return Err(VoiceError::NoKey.into());
            }
            let o = VoiceOptions {
                seed,
                voice,
                model,
                stability,
                similarity,
                ..VoiceOptions::default()
            };
            let opts = vidcore::http::HttpOptions {
                retries: 0, // Eleven retries both of its requests itself
                ..Default::default()
            };
            let http = Http::with_options(KeyRules::from_env(), opts)?;
            let e = Eleven::new(http, Url::parse(ELEVEN_API)?).retry(o.tries, o.backoff);
            vid::voice::run_voice(&e, &pieces, &out_dir, &sections, &o, &mut std::io::stdout())?;
        }
        Cmd::Work { cmd } => run_work(cmd)?,
    }
    Ok(ExitCode::SUCCESS)
}

fn run_work(cmd: WorkCmd) -> Result<(), Box<dyn std::error::Error>> {
    let repo = match &cmd {
        WorkCmd::Ls { target } | WorkCmd::Pull { target, .. } | WorkCmd::Push { target, .. } => {
            &target.repo
        }
    };
    // Refuse other owners before any key is loaded or any request is made.
    work::check_owner(repo)?;
    match cmd {
        WorkCmd::Ls { target } => {
            for f in work::ls(&hub()?, &target.repo, &target.prefix)? {
                println!("{}\t{}", f.size, f.path);
            }
        }
        WorkCmd::Pull {
            target,
            dir,
            include,
        } => {
            let sel = Selection {
                include,
                exclude: vec![],
            };
            let r = work::pull(&hub()?, &target.repo, &dir, &target.prefix, &sel)?;
            if r.listed == 0 {
                println!(
                    "nothing under {} in {}",
                    work::normalize_prefix(&target.prefix)?,
                    target.repo
                );
            } else {
                println!("downloaded {}, up to date {}", r.downloaded, r.up_to_date);
            }
        }
        WorkCmd::Push {
            target,
            dir,
            include,
            exclude,
            message,
        } => {
            let prefix = work::normalize_prefix(&target.prefix)?;
            let message = message.unwrap_or_else(|| format!("vid work push {prefix}"));
            let sel = Selection { include, exclude };
            let r = work::push(
                &hub()?,
                &KeyRules::from_env(),
                &target.repo,
                &dir,
                &prefix,
                &sel,
                &message,
            )?;
            for s in &r.skipped {
                println!("skipped: {s}");
            }
            let u = r.uploaded;
            if u.files == 0 {
                println!("nothing to upload");
            } else {
                println!(
                    "uploaded {} files ({} in LFS, {} already stored) to {}/{prefix}",
                    u.files, u.lfs, u.lfs_skipped, target.repo
                );
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse().cmd) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {}", KeyRules::from_env().redact(&e.to_string()));
            ExitCode::from(1)
        }
    }
}

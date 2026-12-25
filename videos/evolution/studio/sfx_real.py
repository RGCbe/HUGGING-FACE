"""Realistic sound for the cooker test: recorded-style effects from ElevenLabs sound generation, placed to the Sound
Director's spotting sheet (frame-exact), plus our own room tone, stereo steam jets and the beat bed.

    python3 sfx_real.py CUES_DIR OUT.wav [--music beat.wav]

CUES_DIR holds WAVs made with videos/manga/sfx_gen.py's generate() (ElevenLabs sound generation, commercial use
allowed on the owner's paid plan; the key goes only to api.elevenlabs.io). The prompts are in README.md. Files: burner,
rattle, slide, boil, build, whistle, clank. These are made sounds, never downloaded recordings, and never committed.

The owner (18 Dec 2026): "Need to improve the sound effects": our synthesised sfx.py sounded made-up next to the
picture. Levels: each cue is scaled by its own loudness (RMS of its active part) to a target in dB, so swapping a cue
file keeps the balance. The final loudness (-14 LUFS, peak under -1.5 dBFS) is set once in the video mix.
"""
import argparse, math, os
import numpy as np, soundfile as sf

SR, DUR = 44100, 10.0
NS = int(SR * DUR)
LAND = 208 / 24      # the weight lands (frame 208)
UP = 156 / 24        # the weight lifts (frame 156)
rng = np.random.default_rng(7)
mix = np.zeros((NS, 2))


def db(x):
    return 10 ** (x / 20)


def load(d, name):
    return load_path(os.path.join(d, name + ".wav"))


def load_path(path):
    x, sr = sf.read(path, always_2d=True)
    if sr != SR:
        t = np.arange(int(len(x) * SR / sr)) * sr / SR
        x = np.stack([np.interp(t, np.arange(len(x)), x[:, c]) for c in range(x.shape[1])], 1)
    if x.shape[1] == 1:
        x = np.repeat(x, 2, 1)
    return x


def active_rms(x):
    """Loudness of the part that sounds: RMS over the loudest half of 50 ms blocks."""
    m = x.mean(1); w = int(0.05 * SR)
    blocks = np.array([np.sqrt(np.mean(m[i:i + w] ** 2)) for i in range(0, len(m) - w, w)] or [1e-9])
    top = np.sort(blocks)[len(blocks) // 2:]
    return np.sqrt(np.mean(top ** 2)) + 1e-12


def fades(x, fin=0.01, fout=0.05):
    x = x.copy(); n = len(x)
    a, b = min(n, int(fin * SR)), min(n, int(fout * SR))
    if a: x[:a] *= np.linspace(0, 1, a)[:, None]
    if b: x[-b:] *= np.linspace(1, 0, b)[:, None]
    return x


def place(x, t, target_db, gain=None):
    """Put x at time t (s), scaled so its active part sits at target_db RMS; `gain` is extra automation (per sample)."""
    x = x / active_rms(x) * db(target_db)
    if gain is not None:
        x = x * gain[:len(x), None]
    i = int(round(t * SR))
    n = min(len(x), NS - i)
    if n > 0:
        mix[i:i + n] += x[:n]


def auto(points, t0, n):
    ts, ds = zip(*points)
    return db(np.interp(t0 + np.arange(n) / SR, ts, ds))


def cut(x, a, b):
    return x[int(a * SR):int(b * SR)]


def band_hp(x, fc):
    X = np.fft.rfft(x, axis=0); f = np.fft.rfftfreq(len(x), 1 / SR)
    X[f < fc] *= (f[f < fc] / fc)[:, None] ** 2
    return np.fft.irfft(X, len(x), axis=0)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cues"); ap.add_argument("out"); ap.add_argument("--music")
    a = ap.parse_args()
    C = lambda n: load(a.cues, n)

    # R  room tone (ours): soft, independent left and right, so the gaps never fall to digital silence
    room = band_hp(rng.standard_normal((NS, 2)), 150) * 0.2
    place(room, 0, -52)

    # B  gas burner, whole clip: close while the cooker is closed, further away once we are inside the pot
    b = C("burner")[:NS]
    place(b, 0, -28, auto([(0, 0), (2.0, 0), (2.3, -5), (2.8, -8), (10, -8)], 0, len(b)))

    # T  the weight rattling 0-2.0 s (the recording's first 0.25 s is quiet: start inside it), out under the slide
    r = cut(C("rattle"), 0.25, 2.35)
    place(fades(r, 0.01, 0.3), 0.0, -21)

    # W  cut-open: the slide peaks 0.4 s into the file; the cut moves fastest at about 2.35 s
    place(fades(C("slide"), 0.005, 0.15), 1.95, -22)

    # U  boiling from 1.92 s (two frames before we see inside), rising with the pressure; Z flash boil after the drop
    bo = C("boil")
    place(fades(bo, 0.25, 0.1), 46 / 24, -22,
          auto([(1.92, -8), (2.8, -5), (6.4, 0), (6.5, -4), (8.6, -4), (8.75, 2), (9.1, 1), (10, -2)], 46 / 24, len(bo)))

    # P  pressure build 2.9-6.42 s, rising; the 2-frame "breath" before the lift is a fade to nothing at 6.42 s
    bu = cut(C("build"), 0, 3.52)
    place(fades(bu, 0.4, 0.08), 2.9, -24, auto([(2.9, -10), (5.0, -5), (6.42, 0)], 2.9, len(bu)))

    # V  the whistle: from the lift (frame 156) to the landing (frame 208); it starts at full scream, so a 60 ms rise
    w = cut(C("whistle"), 0, LAND - UP)
    place(fades(w, 0.06, 0.05), UP, -18)

    # H  our stereo steam jets under the whistle (left and right, like the two jets on screen), dulling as they fade
    n = int((LAND - UP + 0.5) * SR); th = np.arange(n) / SR
    env = np.minimum(th / 0.04, 1) * np.where(th < LAND - UP - 0.17, 1, np.exp(-(th - (LAND - UP - 0.17)) / 0.18))
    jets = band_hp(rng.standard_normal((n, 2)), 1500)
    jets[:, 0] *= 0.75 + 0.25 * np.sin(th * 13); jets[:, 1] *= 0.75 + 0.25 * np.cos(th * 11)
    place(jets * env[:, None], UP, -30)

    # D  the weight lands at frame 208, on the frame
    place(fades(C("clank"), 0.001, 0.1), LAND, -18)

    # music: the beat bed, quiet, cut at 6.0 s, silent through the whistle, back at 9.0 s (the sheet)
    if a.music:
        m = load_path(a.music)
        m = np.pad(m, ((0, max(0, NS - len(m))), (0, 0)))[:NS]
        g = auto([(0, -6), (2.0, -6), (2.1, -3), (6.0, -3), (6.0001, -80), (8.7, -80), (8.95, -12), (9.0, -6), (10, -6)], 0, NS)
        place(m, 0, -30, g)

    # one fixed scale, soft limit near the top; the final loudness is set in the video mix
    pk = np.max(np.abs(mix))
    out = mix / pk * db(-1.5)
    sf.write(a.out, out.astype(np.float32), SR, subtype="PCM_16")
    print(f"wrote {a.out}")


if __name__ == "__main__":
    main()

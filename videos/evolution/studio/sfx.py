"""Our own sound for the 10 s cooker test, made to the Sound Director's spotting sheet (17 Dec 2026), stereo.

    python3 sfx.py OUT.wav [--music beat.wav]

Every sound is synthesised here with numpy (nothing downloaded, nothing to match a copyright claim). Times follow the
picture at 24 fps: rattle on frames 0-45, cut-open 2.0-2.8 s, pressure build 3.0-6.42 s, weight lifts at frame 156
(6.5 s), whistle, weight lands at frame 208 (8.667 s), flash boil, steam gathers again.
Levels are dB under the whistle peak. --music adds the beat bed with the sheet's shape (quiet start, full in the build,
cut at 6.0 s, silent through the whistle, back at 9.0 s). The final loudness is set once in the final mix.
Cue letters (R, B, T, ...) match the sheet: scratchpad sound_sheet.md, summarised in README.md.
"""
import argparse, math
import numpy as np, soundfile as sf

SR, DUR = 44100, 10.0
NS = int(SR * DUR)
rng = np.random.default_rng(7)
L, R = np.zeros(NS), np.zeros(NS)


def db(x):
    return 10 ** (x / 20)


def noise(n):
    return rng.standard_normal(n)


def fmask(n, fn):
    f = np.fft.rfftfreq(n, 1 / SR)
    return fn(f)


def band(x, lo=None, hi=None, edge=1 / 3):
    """Static filter by FFT with soft (raised-cosine, about 1/3 octave) edges."""
    def m(f):
        g = np.ones_like(f)
        lf = np.log2(np.maximum(f, 1.0))
        if lo:
            g *= np.clip((lf - math.log2(lo) + edge / 2) / edge, 0, 1)
        if hi:
            g *= np.clip((math.log2(hi) - lf + edge / 2) / edge, 0, 1)
        return 0.5 - 0.5 * np.cos(np.pi * g)
    return np.fft.irfft(np.fft.rfft(x) * fmask(len(x), m), len(x))


def shelf(x, fc, gain_db):
    return np.fft.irfft(np.fft.rfft(x) * fmask(len(x), lambda f: np.where(f > fc, db(gain_db), 1.0)), len(x))


def svf_bp(x, fc, q):
    """Time-varying band-pass (Chamberlin state-variable filter)."""
    fc = np.broadcast_to(np.asarray(fc, float), x.shape)
    f = 2 * np.sin(np.pi * np.minimum(fc, 7000) / SR)
    low = bnd = 0.0
    y = np.empty_like(x)
    for i in range(len(x)):
        low += f[i] * bnd
        high = x[i] - low - bnd / q
        bnd += f[i] * high
        y[i] = bnd
    return y


def jitter(n, rate):
    """Smooth random wobble, about +/-1, changing at roughly `rate` Hz."""
    k = max(2, int(n / SR * rate) + 2)
    pts = rng.uniform(-1, 1, k)
    return np.interp(np.linspace(0, k - 1, n), np.arange(k), pts)


def norm(x):
    return x / (np.max(np.abs(x)) + 1e-9)


def put(t, x, level_db, pan=0.0):
    """Add a mono cue at time t (s), at a fixed level, with constant-power pan (-1 left .. +1 right)."""
    i = int(round(t * SR))
    if i < 0:
        x, i = x[-i:], 0
    n = min(len(x), NS - i)
    if n <= 0:
        return
    a = (pan + 1) * math.pi / 4
    L[i:i + n] += x[:n] * db(level_db) * math.cos(a) * math.sqrt(2)
    R[i:i + n] += x[:n] * db(level_db) * math.sin(a) * math.sqrt(2)


def put_st(t, xl, xr, level_db):
    i = int(round(t * SR)); n = min(len(xl), NS - i)
    L[i:i + n] += xl[:n] * db(level_db); R[i:i + n] += xr[:n] * db(level_db)


def modal(freqs, decays, amps, d, detune=0.04):
    t = np.arange(int(d * SR)) / SR
    x = sum(a * np.sin(2 * np.pi * f * (1 + rng.uniform(-detune, detune)) * t) * np.exp(-k * t)
            for f, k, a in zip(freqs, decays, amps))
    att = min(len(t), int(0.001 * SR))
    x[:att] *= np.linspace(0, 1, att)
    return x


def ramp(points, n=NS):
    """Piecewise-linear automation in dB from [(t, dB), ...], returned as gain."""
    ts, ds = zip(*points)
    return db(np.interp(np.arange(n) / SR, ts, ds))


t_all = np.arange(NS) / SR
# The whistle peak sits at 0 dB here; RMS of each noise bed is normalised so the table levels mean the same thing.
def rms1(x):
    return x / (np.sqrt(np.mean(x ** 2)) + 1e-9) * 0.3


# R  room tone, whole clip, independent L/R
put_st(0, rms1(band(noise(NS), 150, 1500)), rms1(band(noise(NS), 150, 1500)), -40)

# B  gas burner: soft LPG roar with flicker, steps down as the camera goes inside
def burner():
    x = band(noise(NS), 250, 2500)
    x += 0.6 * band(noise(NS), 500, 900)
    return rms1(x * (1 + 0.15 * jitter(NS, 8)))
bg = ramp([(0, -18), (2.0, -18), (2.3, -24), (2.8, -28), (10, -28)])
put_st(0, burner() * bg, burner() * bg, 0)

# T  weight rattle: 16 dull metal ticks on frames 0, 3, ... 45, alternating tilt, each with a small steam puff
for k, fr in enumerate(range(0, 46, 3)):
    side = 1 if k % 2 else -1
    sc = 1.0 if side < 0 else 1.06
    tick = modal([850 * sc, 1930 * sc, 3350 * sc, 5200 * sc], [28, 45, 70, 110], [1, .6, .35, .15], 0.08)
    puff_n = int(0.06 * SR); tp = np.arange(puff_n) / SR
    puff = band(noise(puff_n), 3000) * np.minimum(tp / 0.003, 1) * np.exp(-tp * 40)
    x = np.zeros(int(0.08 * SR)); x += norm(tick); x[:puff_n] += db(-8) * norm(puff)
    g = -12 + rng.uniform(-2, 2) - (6 * (fr - 39) / 6 if fr >= 42 else 0)  # last two ticks fade under the whoosh
    put(fr / 24 + rng.uniform(-0.003, 0.003), x, g, 0.1 * side)

# L  steam leak under the weight, 0-2.3 s
n = int(2.3 * SR)
leak = rms1(band(noise(n), 4000) * (1 + 0.3 * jitter(n, 12)))
leak *= np.interp(np.arange(n) / SR, [0, 2.0, 2.3], [1, 1, 0])
put(0, leak, -30)

# W  cut-open 2.0-2.79 s: steel slide (swept band-pass + scrape) and an air whoosh, peaking at 2.35 s
n = int(0.79 * SR); tw = np.arange(n) / SR
envw = np.where(tw < 0.35, np.sin(np.pi / 2 * tw / 0.35), np.cos(np.pi / 2 * (tw - 0.35) / 0.44)) ** 2
slide = norm(svf_bp(noise(n), np.interp(tw, [0, 0.6, 0.79], [1800, 3200, 3200]), 8))
slide += db(-6) * norm(np.convolve(noise(n) * 0.02, modal([1800, 3200, 5100], [6, 9, 14], [1, .6, .4], 0.3), "same"))
air = np.empty(n); s = 0.0; xa = noise(n)
for i in range(n):
    a = 0.01 + 0.25 * (envw[i]) ** 1.2; s += a * (xa[i] - s); air[i] = s
cut = (0.6 * norm(slide) + norm(air)) * envw
for j in range(8):  # pan sweeps from centre to +0.4 with the sliding half
    a, b = j * n // 8, (j + 1) * n // 8
    put(2.0 + a / SR, cut[a:b], -10, 0.4 * j / 7)

# U  boiling: rolling bed + single bubbles, density rising through the build; J pre-lap from 1.92 s; Z flash boil
t0 = 46 / 24
n = NS - int(t0 * SR); tb = np.arange(n) / SR + t0
chop = np.maximum(0, jitter(n, 30)) ** 2
bed = rms1(band(noise(n), 200, 1200) * (0.3 + chop))
put(t0, bed * ramp([(1.92, -30), (2.8, -22), (6.4, -16), (6.5, -18), (10, -20)], n) / db(0) , 0)
def rate(t):
    if t < 2.8: return 6 + 6 * (t - 1.92) / 0.88
    if t < 6.4: return 12 + 33 * (t - 2.8) / 3.6
    if t < 8.7: return 20
    if t < 9.1: return 40
    return 20
t = t0
while t < DUR:
    t += rng.exponential(1 / rate(t))
    f0 = 300 * 2 ** (rng.random() * 2.3); k = rng.uniform(60, 120); m = int(0.04 * SR); tt = np.arange(m) / SR
    g = np.sin(2 * np.pi * f0 * tt * (1 + 6 * tt)) * np.exp(-tt * k)
    g = np.tanh(2 * g)
    lvl = -20 + 6 * min(max((t - 2.8) / 3.6, 0), 1) if t < 8.7 else (-14 if t < 9.1 else -18)
    put(t, g, lvl - 4, rng.uniform(-0.3, 0.3))

# P  pressure build 3.0-6.42 s: low rumble (with harmonics so phones hear it) + gathering hiss
n = int(3.42 * SR); tp = np.arange(n) / SR
curve = (np.exp(2.2 * tp / 3.42) - 1) / (math.exp(2.2) - 1)
rum = np.sin(2 * np.pi * 70 * tp) + .5 * np.sin(2 * np.pi * 140 * tp) + .3 * np.sin(2 * np.pi * 210 * tp)
rum = np.tanh(2 * rum * (1 + 0.2 * np.sin(2 * np.pi * 0.5 * tp))) * 0.3
put(3.0, rum * db(-30 + 12 * curve), 0)
hiss_b = rms1(svf_bp(noise(n), 2000 + 2500 * curve, 1.5))
put(3.0, hiss_b * db(-36 + 14 * curve), 0)

# K  lid strain ticks
for tk in (5.60, 6.10):
    put(tk, norm(modal([2400, 3900], [60, 90], [1, .5], 0.05)), -26)

# S  breath before the punch: dip everything so far by 6 dB over frames 154-155 (room tone and rumble mostly survive)
i0, i1 = int(6.42 * SR), int(6.50 * SR)
dip = np.ones(NS); dip[i0:i1] = db(-6); dip[i0:i0 + int(SR / 24)] = np.linspace(1, db(-6), int(SR / 24))
L *= dip; R *= dip

# X  weight unseats at 6.500 s: click + thump with harmonics
n = int(0.06 * SR); tx = np.arange(n) / SR
thump = (np.sin(2 * np.pi * 120 * tx) + .6 * np.sin(2 * np.pi * 240 * tx) + .4 * np.sin(2 * np.pi * 360 * tx)) * np.exp(-30 * tx)
put(6.5, norm(modal([1100, 2600, 4300], [50, 70, 100], [1, .5, .3], 0.06)) + 0.6 * norm(thump), -6)

# H + F  steam jets 6.50-9.2 s: two independent hisses, attack 40 ms, release from 8.5 s with the filter closing
n = int(2.7 * SR); th = np.arange(n) / SR + 6.5
envh = np.minimum((th - 6.5) / 0.04, 1) * np.where(th < 8.5, 1, np.exp(-(th - 8.5) / 0.18))
for pan in (-0.45, 0.45):
    x = shelf(band(noise(n), 1500), 4000, 5) * (1 + 0.2 * jitter(n, 15))
    closing = np.where(th < 8.5, 8000, np.interp(th, [8.5, 9.2], [8000, 1500]))
    tail = svf_bp(x, closing, 0.7)
    x = np.where(th < 8.5, x, tail * (np.std(x) / (np.std(tail[th >= 8.5]) + 1e-9)))
    put(6.5, rms1(x) * envh, -18, pan)

# V  the whistle 6.60-8.667 s: rising scream, rough, fluttering, choking and diving when the weight drops
n = int((208 / 24 - 6.6) * SR); u = np.arange(n) / SR; tv = u + 6.6
fc = 1200 + 1400 * (1 - np.exp(-u / 0.15))
fc += np.interp(tv, [7.05, 8.5], [0, 200]) * (tv > 7.05)
fc *= 1 + 0.015 * jitter(n, 8)
dive = tv >= 8.5
fc[dive] = np.interp(tv[dive], [8.5, 208 / 24], [fc[~dive][-1], 1500])
air_w = svf_bp(noise(n), fc, 40)
ph = 2 * np.pi * np.cumsum(fc) / SR
tone = np.sin(ph) + 0.3 * np.sin(2 * ph) + 0.12 * np.sin(3 * ph) + 0.08 * np.sin(1.47 * ph)
body = norm(air_w) + db(-6) * norm(tone)
fr = 30 * (1 + 0.2 * jitter(n, 3))
body *= 1 + 0.35 * np.tanh(4 * np.sin(2 * np.pi * np.cumsum(fr) / SR))
envv = np.minimum(u / 0.35, 1) ** 1.5 * db(2 * jitter(n, 1))
envv *= np.clip((208 / 24 - tv) / 0.06, 0, 1)
whistle = np.tanh(1.8 * norm(body) * envv) / math.tanh(1.8)
put(6.6, whistle, -15)  # balanced by measurement: whistle section about 6 dB over the build

# D  weight lands at frame 208 (8.667 s): chak + bounce 45 ms later + two settle ticks
td = 208 / 24
n = int(0.25 * SR); tdd = np.arange(n) / SR
thump = (np.sin(2 * np.pi * 160 * tdd) + .6 * np.sin(2 * np.pi * 320 * tdd) + .4 * np.sin(2 * np.pi * 480 * tdd)) * np.exp(-25 * tdd)
put(td, norm(modal([950, 2150, 3700], [35, 50, 80], [1, .6, .35], 0.25)) + 0.7 * norm(thump), -5)
put(td + 0.045, norm(modal([980, 2215, 3810], [45, 60, 90], [1, .6, .35], 0.12)), -15)
for dt_ in (0.09, 0.15):
    put(td + dt_, norm(modal([1500, 3100], [90, 120], [1, .5], 0.04)), -25)

# G  steam gathers again 9.1-10 s (no fade: it loops into the start)
n = NS - int(9.1 * SR); tg = np.arange(n) / SR
put(9.1, rms1(svf_bp(noise(n), 2000 + 500 * tg, 1.5)) * db(-34 + 4 * tg / tg[-1]), 0)


def music(path):
    """The beat bed with the sheet's shape: quiet low-passed start, fuller in the build, cut at 6.0 s, back at 9.0 s."""
    x, sr = sf.read(path, always_2d=True)
    x = x.mean(1)
    if sr != SR:
        x = np.interp(np.arange(int(len(x) * SR / sr)) * sr / SR, np.arange(len(x)), x)
    x = np.pad(x, (0, max(0, NS - len(x))))[:NS]
    soft = band(x, None, 1500)  # 0-2 s: kick and pad only (hats filtered out so they don't fight the rattle)
    mid = band(x, None, 5000)
    tm = np.arange(NS) / SR
    open_ = np.clip((tm - 4.5) / 1.5, 0, 1)
    full = mid * (1 - open_) + band(x, None, 8000) * open_
    y = np.where(tm < 2.0, soft, full)
    g = ramp([(0, -22), (2.0, -22), (2.1, -20), (6.0, -20), (6.0001, -80), (8.7, -80), (8.95, -30), (9.0, -22), (10, -22)])
    return rms1(y) * g


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out"); ap.add_argument("--music")
    a = ap.parse_args()
    global L, R
    if a.music:
        m = music(a.music)
        L += m; R += m
    st = np.stack([L, R], 1)
    pk = np.max(np.abs(st))
    st = st / pk * db(-3)  # fixed mix, scaled once; the final loudness is set in the video mix
    st = np.where(np.abs(st) > db(-3), np.sign(st) * (db(-3) + (1 - db(-3)) * np.tanh((np.abs(st) - db(-3)) / (1 - db(-3)))), st)
    sf.write(a.out, st.astype(np.float32), SR, subtype="PCM_16")
    print(f"wrote {a.out}: {DUR:.0f} s stereo")


if __name__ == "__main__":
    main()

"""Moving fire, steam and bubbles drawn over the Jolteon frames (the owner, 17 Dec 2026: "the fire, the pressure,
the evaporation, the whistle... look like solid blocks; a video needs motion").

    python3 vfx.py FRAMES_DIR OUT_DIR [--from 1 --to 240]

FRAMES_DIR holds Jolteon's r_0001.png ... and cams_1_240.json from a scene exported with FX_LAYER=1 (cooker.py then
leaves out the solid flame and steam cones). Each frame gets:
- 16 blue gas flames that flicker on their own, with a soft glow, hidden where the pot or the water is in front;
- steam as soft puffs that drift, grow and fade: a small leak from under the weight while the pressure builds, two
  strong side jets while the weight is lifted (6.5-8.5 s), and a faint haze rising inside the cut-open pot;
- bubbles rising through the cut-open water, wobbling, and popping at the surface.

Film effects are made this way too: the solid set is rendered, and fire and smoke are a separate layer on top.
All of it is our own code (numpy, OpenCV); a fixed random seed makes every run the same.
The numbers below must match cooker.py.
"""
import argparse, json, math, os
import numpy as np, cv2

FPS, N = 24, 240
BASE_Z, H, R, T = 0.065, 0.17, 0.115, 0.006
VENT_Z = BASE_Z + H + 0.012
WATER_TOP, WATER_R = BASE_Z + T + 0.07, R - T - 0.001
CUT_IN, CUT_DONE = int(2.0 * FPS), int(2.8 * FPS)
UP, DOWN = int(6.5 * FPS), int(8.5 * FPS)
W, HGT = 1080, 1920
FPX = 50 / 36 * HGT  # lens 50 mm, 36 mm sensor across the long side (checked against Jolteon's frames)
rng = np.random.default_rng(7)


def smooth(x):
    x = min(max(x, 0.0), 1.0)
    return x * x * (3 - 2 * x)


def cut_y(f):
    """The cut plane: everything at y < cut_y is gone (the cutter box slides in between CUT_IN and CUT_DONE)."""
    return -0.75 + 0.75 * smooth((f - CUT_IN) / (CUT_DONE - CUT_IN))


def weight_lift(f):
    if f < UP - 4 or f > DOWN + 4:
        return 0.0
    if f < UP:
        return 0.007 * smooth((f - UP + 4) / 4)
    if f > DOWN:
        return 0.007 * (1 - smooth((f - DOWN) / 4))
    return 0.007


class Cam:
    def __init__(self, c):
        self.p = np.array(c["pos"], float)
        fw = np.array(c["target"], float) - self.p
        self.f = fw / np.linalg.norm(fw)
        r = np.cross(self.f, [0, 0, 1.0])
        self.r = r / np.linalg.norm(r)
        self.u = np.cross(self.r, self.f)

    def project(self, P):
        d = np.atleast_2d(P) - self.p
        z = d @ self.f
        return np.stack([W / 2 + FPX * (d @ self.r) / z, HGT / 2 - FPX * (d @ self.u) / z], 1), z


def solid(P, cy):
    """Which points are inside something opaque: pot wall, bottom, lid, water (behind the cut), or the burner."""
    x, y, z = P[..., 0], P[..., 1], P[..., 2]
    r = np.hypot(x, y)
    kept = y >= cy
    wall = (r <= R) & (r >= R - T) & (z >= BASE_Z) & (z <= BASE_Z + H)
    bottom = (r <= R) & (z >= BASE_Z) & (z <= BASE_Z + T)
    lid = (r <= R + 0.004) & (z >= BASE_Z + H) & (z <= BASE_Z + H + 0.012)
    water = (r <= WATER_R) & (z >= BASE_Z + T) & (z <= WATER_TOP)
    burner = (r <= 0.13) & (z >= 0) & (z <= 0.03)
    return ((wall | bottom | lid | water) & kept) | burner


def visible(cam, P, cy, steps=40):
    """1 if nothing opaque lies between the camera and each point, else 0."""
    P = np.atleast_2d(P)
    t = np.linspace(0.02, 0.97, steps)[None, :, None]
    S = cam.p + (P[:, None, :] - cam.p) * t
    return (~solid(S, cy).any(1)).astype(float)


# ---------------- flames ----------------
FL_N = 16
FL_PHASE = rng.uniform(0, 2 * math.pi, (FL_N, 4))
OUTER, INNER = np.array([1.0, 0.42, 0.10]), np.array([1.0, 0.86, 0.62])  # BGR: deep blue and pale blue core


def flicker(t, i, k=0):
    ph = FL_PHASE[i]
    return (0.5 * math.sin(2 * math.pi * 3.1 * t + ph[k]) + 0.3 * math.sin(2 * math.pi * 7.3 * t + ph[(k + 1) % 4])
            + 0.2 * math.sin(2 * math.pi * 13.7 * t + ph[(k + 2) % 4]))


def draw_flames(img, cam, f):
    t, cy = f / FPS, cut_y(f)
    layer = np.zeros_like(img)
    for i in range(FL_N):
        a = i / FL_N * 2 * math.pi
        base = np.array([0.07 * math.cos(a), 0.07 * math.sin(a), 0.035])
        h = 0.021 * (1 + 0.2 * flicker(t, i))
        lean = 0.0025 * flicker(t, i, 2)
        tip = base + np.array([lean * -math.sin(a), lean * math.cos(a), h])
        axis_pts = base + (tip - base) * np.linspace(0.1, 0.9, 5)[:, None]
        vis = visible(cam, axis_pts, cy).mean()
        if vis <= 0:
            continue
        (b2, t2), z = cam.project(np.stack([base, tip]))
        width = FPX * 0.0052 / z[0]
        axis = t2 - b2
        L = np.linalg.norm(axis)
        if L < 2:
            continue
        ax = axis / L
        x0, y0 = np.floor(np.minimum(b2, t2) - width - 2).astype(int)
        x1, y1 = np.ceil(np.maximum(b2, t2) + width + 2).astype(int)
        x0, y0, x1, y1 = max(x0, 0), max(y0, 0), min(x1, W), min(y1, HGT)
        if x1 <= x0 or y1 <= y0:
            continue
        yy, xx = np.mgrid[y0:y1, x0:x1].astype(float)
        dx, dy = xx - b2[0], yy - b2[1]
        s = (dx * ax[0] + dy * ax[1]) / L
        d = np.abs(dx * -ax[1] + dy * ax[0]) / width
        prof = np.where(s < 0.2, np.sqrt(np.clip(s / 0.2, 0, 1)), np.clip((1 - s) / 0.8, 0, 1) ** 0.65)
        inside = (s >= 0) & (s <= 1)
        outer = np.clip(1 - d / np.maximum(prof, 1e-3), 0, 1) ** 0.7 * inside * (1 - 0.55 * np.clip(s, 0, 1))
        core = np.clip(1 - d / np.maximum(prof * 0.45, 1e-3), 0, 1) * inside * (s < 0.6) * (1 - s / 0.6)
        lay = layer[y0:y1, x0:x1]
        lay += vis * (outer[..., None] * OUTER * 0.85 + core[..., None] * INNER * 0.6)
    glow = cv2.GaussianBlur(layer, (0, 0), 18)
    img += layer + glow * 0.9
    return img


# ---------------- steam ----------------
def puff_sprites(n=8, size=128):
    out = []
    yy, xx = np.mgrid[-1:1:size * 1j, -1:1:size * 1j]
    rr = np.hypot(xx, yy)
    for k in range(n):
        noise = np.zeros((size, size))
        for octave, amp in [(4, 0.5), (8, 0.3), (16, 0.2)]:
            small = rng.random((octave, octave))
            noise += amp * cv2.resize(small, (size, size), interpolation=cv2.INTER_CUBIC)
        g = np.exp(-(rr ** 2) / 0.28) * (0.45 + 0.75 * noise)
        out.append(np.clip(g, 0, 1).astype(np.float32))
    return out


SPRITES = puff_sprites()


class Steam:
    def __init__(self):
        self.p = np.zeros((0, 3)); self.v = np.zeros((0, 3)); self.age = np.zeros(0); self.life = np.zeros(0)
        self.s0 = np.zeros(0); self.grow = np.zeros(0); self.alpha = np.zeros(0); self.drag = np.zeros(0)
        self.sprite = np.zeros(0, int); self.inside = np.zeros(0, bool); self.acc = {}

    def emit(self, key, rate, make):
        self.acc[key] = self.acc.get(key, 0.0) + rate / FPS
        while self.acc[key] >= 1:
            self.acc[key] -= 1
            p, v, life, s0, grow, alpha, drag, inside = make()
            self.p = np.vstack([self.p, p]); self.v = np.vstack([self.v, v]); self.age = np.append(self.age, 0.0)
            self.life = np.append(self.life, life); self.s0 = np.append(self.s0, s0); self.grow = np.append(self.grow, grow)
            self.alpha = np.append(self.alpha, alpha); self.drag = np.append(self.drag, drag)
            self.sprite = np.append(self.sprite, rng.integers(len(SPRITES))); self.inside = np.append(self.inside, inside)

    def step(self, f):
        dt = 1 / FPS
        lift = weight_lift(f)
        rim_z = VENT_Z + 0.022 + lift
        # 1. pressure building: small leaks from under the weight (it rattles during the first 2 s)
        leak = 3.0 if f < CUT_IN else (5.0 if f < UP else (0.0 if f < DOWN + 4 else 4.0 * max(0, 1 - (f - DOWN) / 30)))
        self.emit("leak", leak, lambda: (
            np.array([rng.normal(0, 0.004), rng.normal(0, 0.004), rim_z + 0.004]),
            np.array([rng.normal(0, 0.02), rng.normal(0, 0.02), 0.06 + rng.random() * 0.04]),
            1.4 + rng.random() * 0.6, 0.006, 0.03, 0.32, 1.2, False))
        # 2. the whistle: two strong jets sideways from under the weight's rim
        if UP <= f <= DOWN + 3:
            for side in (-1, 1):
                def jet(side=side):
                    ang = math.radians(70 + rng.normal(0, 7))
                    d = np.array([side * math.sin(ang), rng.normal(0, 0.12), math.cos(ang)])
                    return (np.array([side * 0.017, 0.0, rim_z]), d * (0.28 + rng.random() * 0.1),
                            0.8 + rng.random() * 0.4, 0.004, 0.05, 0.85, 3.0, False)
                self.emit(f"jet{side}", 90, jet)
        # 3. the pressure, shown as steam instead of arrows (the owner, 17 Dec 2026): steam rises off the boiling
        #    water and gathers under the lid, thicker and thicker; while the weight is up it rushes to the vent.
        if f >= CUT_DONE:
            def rise():
                y = rng.uniform(0.006, 0.08)
                xm = math.sqrt(max(WATER_R ** 2 - y ** 2, 0)) - 0.01
                return (np.array([rng.uniform(-xm, xm), y, WATER_TOP + 0.003]),
                        np.array([rng.normal(0, 0.008), 0.0, 0.03 + rng.random() * 0.03]),
                        3.5 + rng.random() * 1.5, 0.008, 0.012, 0.30, 0.5, True)
            build = smooth((f - CUT_DONE) / (UP - CUT_DONE))
            self.emit("rise", 18 + 50 * build if f < UP or f > DOWN else 30, rise)
        # move: buoyancy, drag, a gentle swirl
        if len(self.age):
            turb = np.stack([np.sin(self.p[:, 2] * 90 + f * 0.21 + self.sprite), np.cos(self.p[:, 0] * 80 + f * 0.17),
                             0.3 * np.sin(self.p[:, 1] * 70 + f * 0.13)], 1) * 0.08
            self.v += (np.array([0, 0, 0.12]) - self.drag[:, None] * self.v + turb) * dt
            self.p += self.v * dt
            self.age += dt
            top = BASE_Z + H - 0.006
            ins = self.inside
            under = ins & (self.p[:, 2] >= top - 0.002)  # trapped under the lid: spread sideways, stay
            self.v[under, 2] = np.minimum(self.v[under, 2], 0)
            self.v[under, 0] += np.sign(self.p[under, 0] + 1e-6) * 0.05 * dt
            self.p[ins, 2] = np.minimum(self.p[ins, 2], top)
            r = np.hypot(self.p[:, 0], self.p[:, 1])
            out = ins & (r > WATER_R - 0.004)
            self.p[out, :2] *= ((WATER_R - 0.004) / r[out])[:, None]
            if UP <= f <= DOWN:  # the weight is up: the trapped steam rushes to the vent and out
                goal = np.array([0.0, 0.0, top])
                d = goal - self.p[ins]
                self.v[ins] += d / (np.linalg.norm(d, axis=1, keepdims=True) + 1e-6) * 0.9 * dt
                gone = ins & (np.linalg.norm(self.p - goal, axis=1) < 0.012)
                self.age[gone] = self.life[gone]
            keep = self.age < self.life
            for k in ("p", "v", "age", "life", "s0", "grow", "alpha", "drag", "sprite", "inside"):
                setattr(self, k, getattr(self, k)[keep])

    def draw(self, img, cam):
        if not len(self.age):
            return img
        uv, z = cam.project(self.p)
        order = np.argsort(-z)
        col = np.array([0.96, 0.95, 0.94], np.float32)
        for i in order:
            if z[i] <= 0.01:
                continue
            size = self.s0[i] + self.grow[i] * self.age[i]
            px = int(FPX * size / z[i] * 2)
            if px < 3:
                continue
            k = self.age[i] / self.life[i]
            a = self.alpha[i] * min(1, self.age[i] / 0.08) * (1 - k) ** 1.6
            spr = cv2.resize(SPRITES[self.sprite[i]], (px, px), interpolation=cv2.INTER_LINEAR) * a
            x0, y0 = int(uv[i, 0] - px / 2), int(uv[i, 1] - px / 2)
            sx0, sy0, sx1, sy1 = max(0, -x0), max(0, -y0), px - max(0, x0 + px - W), px - max(0, y0 + px - HGT)
            if sx1 <= sx0 or sy1 <= sy0:
                continue
            m = spr[sy0:sy1, sx0:sx1, None]
            roi = img[y0 + sy0:y0 + sy1, x0 + sx0:x0 + sx1]
            roi *= 1 - m
            roi += m * col
        return img


# ---------------- bubbles ----------------
class Bubbles:
    def __init__(self):
        self.p = np.zeros((0, 3)); self.r = np.zeros(0); self.vz = np.zeros(0); self.ph = np.zeros(0); self.acc = 0.0

    def step(self, f):
        dt = 1 / FPS
        if f >= CUT_DONE + 4:
            rate = 14 + 36 * smooth((f - CUT_DONE) / (UP - CUT_DONE))
            self.acc += rate * dt
            while self.acc >= 1:
                self.acc -= 1
                y = rng.uniform(0.002, 0.012)
                xm = math.sqrt(WATER_R ** 2 - y ** 2) - 0.006
                self.p = np.vstack([self.p, [rng.uniform(-xm, xm), y, BASE_Z + T + 0.003 + rng.random() * 0.01]])
                self.r = np.append(self.r, 0.0012 + rng.random() * 0.0022)
                self.vz = np.append(self.vz, 0.035 + rng.random() * 0.05)
                self.ph = np.append(self.ph, rng.uniform(0, 6.28))
        if len(self.r):
            self.p[:, 2] += self.vz * dt
            self.vz += 0.02 * dt
            self.r *= 1 + 0.25 * dt
            self.p[:, 0] += 0.004 * np.cos(f * 0.6 + self.ph) * dt * 6
            keep = self.p[:, 2] + self.r < WATER_TOP - 0.001
            self.p, self.r, self.vz, self.ph = self.p[keep], self.r[keep], self.vz[keep], self.ph[keep]

    def draw(self, img, cam):
        if not len(self.r):
            return img
        uv, z = cam.project(self.p)
        for (u, v), zz, r in zip(uv, z, self.r):
            rp = FPX * r / zz
            if rp < 1.5:
                continue
            n = int(rp * 2 + 6)
            x0, y0 = int(u - n / 2), int(v - n / 2)
            if x0 < 0 or y0 < 0 or x0 + n > W or y0 + n > HGT:
                continue
            yy, xx = np.mgrid[0:n, 0:n] - n / 2 + 0.5
            d = np.hypot(xx, yy) / rp
            ring = np.exp(-((d - 1) / 0.18) ** 2) * 0.75 + (d < 1) * 0.10
            hi = np.exp(-(np.hypot(xx + rp * 0.35, yy + rp * 0.35) / (rp * 0.22)) ** 2) * 0.9
            m = np.clip(ring + hi, 0, 1)[..., None].astype(np.float32)
            roi = img[y0:y0 + n, x0:x0 + n]
            roi *= 1 - m * 0.8
            roi += m * 0.8 * np.array([0.98, 0.97, 0.95], np.float32)
        return img


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("frames"); ap.add_argument("out")
    ap.add_argument("--from", dest="f0", type=int, default=1); ap.add_argument("--to", dest="f1", type=int, default=N)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    cams = json.load(open(os.path.join(a.frames, "cams_1_240.json")))
    steam, bubbles = Steam(), Bubbles()
    for f in range(1, a.f1 + 1):  # always simulate from frame 1, so any range looks the same as a full run
        steam.step(f); bubbles.step(f)
        if f < a.f0:
            continue
        img = cv2.imread(os.path.join(a.frames, f"r_{f:04d}.png"), cv2.IMREAD_COLOR).astype(np.float32) / 255
        cam = Cam(cams[str(f)])
        img = bubbles.draw(img, cam)
        img = draw_flames(img, cam, f)
        img = steam.draw(img, cam)
        cv2.imwrite(os.path.join(a.out, f"v_{f:04d}.png"), np.clip(img * 255 + 0.5, 0, 255).astype(np.uint8))


if __name__ == "__main__":
    main()

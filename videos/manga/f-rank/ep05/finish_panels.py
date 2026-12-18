"""Episode 5's fixes made in code after drawing (the checker's round 2, 2 Dec 2026). Run from f-rank/ep05 after
draw.py and before letter.py:   python3 finish_panels.py

- p04, p14 and p21: a faded copy of Paati's face from the reference sits at the left edge. Cut it off.
- p12: cut the bottom 190 px (his bare legs), leaving 1024x834.
- p18: Viktor looks at his open palms, but the model drew no light in them. Paint a soft blue glow above the palms.

Each panel is made from its chosen take in out/takes/ (NAME_sSEED.png, the seed from episode.json), so running this
twice gives the same result. p12 has no take and is cut in place only while it is still 1024 high.
p27 is made by make_photo_panel.py.
"""
import json
import os

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
IMG, TAKES = os.path.join(HERE, "out", "img"), os.path.join(HERE, "out", "takes")
SEEDS = {p["name"]: p.get("seed", 7) for p in json.load(open(os.path.join(HERE, "episode.json"))) if "prompt" in p}
LEFT_CUT = {"p04": 100, "p14": 90, "p21": 105}  # px; the ghost face ends at x 80, 75 and 95


def take(name):
    return Image.open(os.path.join(TAKES, f"{name}_s{SEEDS[name]}.png")).convert("RGB")


def radial(h, w, cx, cy, r, power=2):
    """1 at (cx, cy), fading smoothly to 0 at radius r (a lower power keeps it bright further out)."""
    yy, xx = np.mgrid[0:h, 0:w]
    d = np.sqrt((xx - cx) ** 2 + (yy - cy) ** 2) / r
    return np.clip(1 - d, 0, 1) ** power


def glow(im, cx, cy):
    a = np.asarray(im).astype(np.float32) / 255
    h, w, _ = a.shape
    blue, core = np.array([0x4d, 0xa3, 0xff]) / 255, np.array([0xe6, 0xf4, 0xff]) / 255
    # a wide faint wash over both palms and the chest, then the blue orb, then a bright core (on white paper a
    # screen blend alone shows nothing, so the orb is laid over like paint and the core screened on top)
    wash = radial(h, w, cx, cy - 40, 320, 1.5)[..., None] * 0.35
    a = a * (1 - wash) + blue * wash
    orb = radial(h, w, cx, cy, 170, 1.2)[..., None] * 0.9
    a = a * (1 - orb) + blue * orb
    hot = radial(h, w, cx, cy, 95, 1.5)[..., None]
    a = 1 - (1 - a) * (1 - core * hot)
    rng = np.random.default_rng(18)  # a few light specks drifting up out of the palms
    for _ in range(16):
        sx, sy = cx + rng.normal(0, 110), cy - abs(rng.normal(60, 130))
        s = radial(h, w, sx, sy, rng.uniform(6, 13))[..., None]
        a = 1 - (1 - a) * (1 - core * s)
    return Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8))


for name, cut in LEFT_CUT.items():
    im = take(name)
    im.crop((cut, 0, im.width, im.height)).save(os.path.join(IMG, f"{name}.png"))
p12 = Image.open(os.path.join(IMG, "p12.png"))
if p12.height == 1024:
    p12.crop((0, 0, 1024, 834)).save(os.path.join(IMG, "p12.png"))
# the centre sits between his two open palms, just above them (left palm x 60-280, right palm x 290-640, y 780-960)
glow(take("p18"), 340, 800).save(os.path.join(IMG, "p18.png"))
print("finished p04 p12 p14 p18 p21")

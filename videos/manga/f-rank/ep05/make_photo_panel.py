"""Panel p27: the old photograph (drawn as a scene, out/takes/photo_s41.png, then aged here: sepia, worn white border,
scratches, tilted on a dark desk in red light). The model would not draw a photo inside a photo (2 Dec 2026)."""
import random
from PIL import Image, ImageDraw, ImageFilter, ImageOps

random.seed(5)
src = Image.open("out/takes/photo_s41.png").convert("L")
src = ImageOps.autocontrast(src, cutoff=2)
sepia = ImageOps.colorize(src, black="#2b1d12", white="#f1e2c4", mid="#a2805a").resize((620, 620), Image.LANCZOS)
# fade and scratches
fade = Image.new("RGB", sepia.size, "#e9d8b4")
sepia = Image.blend(sepia, fade, 0.18)
d = ImageDraw.Draw(sepia)
for _ in range(5):  # a few short faint scratches (long ones read as rain)
    x, y = random.randint(20, 600), random.randint(20, 560)
    d.line([(x, y), (x + random.randint(-12, 12), y + random.randint(30, 70))], fill="#e4d3b2", width=1)
# the white border, worn at the corners
card = Image.new("RGB", (680, 680), "#efe6d2")
card.paste(sepia, (30, 30))
cd = ImageDraw.Draw(card)
for cx, cy in ((0, 0), (680, 0), (0, 680), (680, 680)):
    cd.ellipse([cx - 26, cy - 26, cx + 26, cy + 26], fill="#c9b38c")
card = card.filter(ImageFilter.GaussianBlur(0.6))
# the dark desk in red light
bg = Image.new("RGB", (1024, 1024), "#120607")
glow = Image.new("L", (1024, 1024), 0)
ImageDraw.Draw(glow).ellipse([150, 120, 900, 870], fill=150)
glow = glow.filter(ImageFilter.GaussianBlur(160))
bg = Image.composite(Image.new("RGB", bg.size, "#6e1316"), bg, glow)
mask = Image.new("L", card.size, 255)
rot = card.rotate(-5, expand=True, resample=Image.BICUBIC)
rmask = mask.rotate(-5, expand=True)
shadow = Image.new("RGB", bg.size, "#000000")
smask = Image.new("L", bg.size, 0)
ox, oy = (1024 - rot.width) // 2, (1024 - rot.height) // 2 - 20
smask.paste(rmask, (ox + 18, oy + 22))
bg = Image.composite(shadow, bg, smask.filter(ImageFilter.GaussianBlur(14)).point(lambda v: v * 0.7))
bg.paste(rot, (ox, oy), rmask)
# a red tint over everything, the room's light
tint = Image.new("RGB", bg.size, "#ff3b30")
bg = Image.blend(bg, tint, 0.10)
bg.save("out/img/p27.png")
print("p27 made")

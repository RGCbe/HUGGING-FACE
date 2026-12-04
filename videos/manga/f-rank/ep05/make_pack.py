"""Make Episode 5's WEBTOON CANVAS pack (like ep04/upload): the slices, ep5thumb.jpg (202x142), thumb-square.jpg
(1080x1080, title in Bangers) and PUBLISH.txt.

    python3 make_pack.py THUMB_PANEL [focus_x focus_y]        (Episode 5 was packed with: p24 0.72 0.45)"""
import glob, os, shutil, sys
from PIL import Image, ImageDraw, ImageFont

EP = os.path.dirname(os.path.abspath(__file__))
FONT = os.path.join(EP, "..", "..", "fonts", "Bangers-Regular.ttf")
panel = sys.argv[1]
fx, fy = (float(sys.argv[2]), float(sys.argv[3])) if len(sys.argv) > 3 else (0.5, 0.4)
up = os.path.join(EP, "upload")
os.makedirs(up, exist_ok=True)
for f in glob.glob(os.path.join(up, "slice_*.jpg")):
    os.remove(f)
slices = sorted(glob.glob(os.path.join(EP, "out", "webtoon", "slice_*.jpg")))
for f in slices:
    shutil.copy(f, up)


def crop_to(im, w, h):
    """Crop im to the w:h aspect around the focus point, then resize."""
    W, H = im.size
    if W / H > w / h:
        cw, ch = int(H * w / h), H
    else:
        cw, ch = W, int(W * h / w)
    x = min(max(0, int(fx * W - cw / 2)), W - cw)
    y = min(max(0, int(fy * H - ch / 2)), H - ch)
    return im.crop((x, y, x + cw, y + ch)).resize((w, h), Image.LANCZOS)


src = Image.open(os.path.join(EP, "out", "img", f"{panel}.png")).convert("RGB")
crop_to(src, 202, 142).save(os.path.join(up, "ep5thumb.jpg"), quality=92)
sq = crop_to(src, 1080, 1080)
d = ImageDraw.Draw(sq)
font = ImageFont.truetype(FONT, 118)
text = "THE SECOND RECIPE"
tw = d.textlength(text, font=font)
d.text(((1080 - tw) / 2, 880), text, font=font, fill="#FFD83A", stroke_width=7, stroke_fill="black")
sq.save(os.path.join(up, "thumb-square.jpg"), quality=92)
open(os.path.join(up, "PUBLISH.txt"), "w").write(f"""WEBTOON CANVAS - The F-Rank Tea Seller, Episode 5
Series page: https://www.webtoons.com/en/canvas/the-f-rank-tea-seller/list?title_no=1182633

EPISODE 5
Episode title: Episode 5 - The Second Recipe
Episode thumbnail: ep5thumb.jpg (202 x 142; file names letters and numbers only)
Pages: upload slice_01.jpg to slice_{len(slices):02d}.jpg, in that order (all 800 px wide)
Creator's note: Created by Manoj · Made with AI tools. Paati taught Arjun the second recipe... but who is the little girl in that old photo? Tell me in the comments! The recap is on YouTube: Manoj Explains.

Content rating: the same answers as Episodes 1-4. Comedy and a mystery, no fighting, no blood, no injuries shown. No
sexual content. No strong language.

Preview the episode on the phone view before you publish.
""")
print(f"pack: {len(slices)} slices, thumbnails from {panel}")

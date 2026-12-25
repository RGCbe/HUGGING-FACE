"""Join moving clips (doodle/motion_cpu.py) and a finished song into a vertical film-like video with the words on screen.

    ENV/bin/python videos/music/film_video.py PLAN.json OUT.mp4 [--only s03]

PLAN.json: {"song": file, "title": "...", "title_until": 3.6, "shots": [{"name", "clip", "start" (the still picture),
"from", "to", "skip": frames to cut at the beginning (default 5)}], "lines": [[from, to, "words"], ...]}

Each clip loses its first frames (the model's colours jump there), gets the still picture's colours back with one fixed
curve for the whole clip, is slowed to fill its time (new frames in between, ffmpeg minterpolate), and gets light grain.
Finished shots are kept next to the clip as NAME.shot.mp4 and reused, so changing the words takes a minute.
ENV needs numpy and opencv-python-headless; ffmpeg needs libass. No text is drawn inside pictures: words are ASS.
"""
import argparse
import json
import os
import subprocess

import cv2
import numpy as np

FONTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../movies-explained/fonts")
FPS, W, H = 24, 1080, 1920
ff = lambda *x: subprocess.run(["ffmpeg", "-y", "-v", "error", *x], check=True)
lab = lambda im: cv2.cvtColor(im, cv2.COLOR_BGR2LAB).astype(np.float32)


def frames(path):
    c, out = cv2.VideoCapture(path), []
    while True:
        ok, f = c.read()
        if not ok:
            return out
        out.append(f)


def shot(s, out):
    F = frames(s["clip"])[s.get("skip", 5):]
    F = F[:s["keep"]] if s.get("keep") else F
    want, h, w = s["to"] - s["from"], *F[0].shape[:2]
    tmp = out + ".avi"
    if s.get("start"):
        q = np.linspace(0, 100, 65)
        ref = lab(cv2.resize(cv2.imread(s["start"]), (w, h), interpolation=cv2.INTER_AREA))
        some = np.stack([lab(f) for f in F[::10]])
        curve = [(np.percentile(some[..., k], q) + np.arange(65) * 1e-3, np.percentile(ref[..., k], q)) for k in range(3)]
        mix = s.get("match", .8)
        F = [cv2.cvtColor(np.clip(np.stack([mix * np.interp(g[..., k], *curve[k]) + (1 - mix) * g[..., k]
             for k in range(3)], -1), 0, 255).astype(np.uint8), cv2.COLOR_LAB2BGR) for g in map(lab, F)]
    v = cv2.VideoWriter(tmp, cv2.VideoWriter_fourcc(*"FFV1"), FPS, (w, h))
    for f in F:
        v.write(f)
    v.release()
    slow = max(1.0, (want + .1) / (len(F) / FPS))
    vf = f"setpts=PTS*{slow:.4f}," + (f"minterpolate=fps={FPS}:mi_mode=mci:mc_mode=aobmc:me_mode=bidir:vsbmc=1," if slow > 1.02 else "")
    vf += f"scale={W}:{H}:force_original_aspect_ratio=increase:flags=lanczos,crop={W}:{H},unsharp=5:5:0.5,noise=alls=5:allf=t"
    ff("-i", tmp, "-vf", vf + ",tpad=stop_mode=clone:stop_duration=1", "-frames:v",
       str(round(s["to"] * FPS) - round(s["from"] * FPS)), "-c:v", "libx264", "-crf", "15", "-preset", "veryfast",
       "-pix_fmt", "yuv420p", "-r", str(FPS), out)
    os.remove(tmp)
    print(s["name"], f"slowed {slow:.2f}x", flush=True)


def words(p, path):
    t = lambda x: f"{int(x // 3600)}:{int(x % 3600 // 60):02}:{x % 60:05.2f}"
    ev = [f"Dialogue: 0,{t(a)},{t(b)},Line,,0,0,0,,{{\\fad(180,180)}}{x}" for a, b, x in p["lines"]]
    if p.get("title"):
        ev.append(f"Dialogue: 0,{t(.0)},{t(p.get('title_until', 3.6))},Title,,0,0,0,,{{\\fad(0,350)}}{p['title']}")
    form = "Style: {},Mukta Malar ExtraBold,{},{},&H00FFFFFF,&H00101010,&H90000000,0,0,0,0,100,100,0,0,1,{},2,{},70,70,{},1\n"
    open(path, "w", encoding="utf-8").write(
        f"[Script Info]\nScriptType: v4.00+\nPlayResX: {W}\nPlayResY: {H}\nWrapStyle: 0\n\n[V4+ Styles]\n"
        "Format: Name,Fontname,Fontsize,PrimaryColour,SecondaryColour,OutlineColour,BackColour,Bold,Italic,Underline,"
        "StrikeOut,ScaleX,ScaleY,Spacing,Angle,BorderStyle,Outline,Shadow,Alignment,MarginL,MarginR,MarginV,Encoding\n"
        + form.format("Line", 104, "&H00FFFFFF", 6, 2, 430) + form.format("Title", 150, "&H0066D9FF", 8, 8, 200)
        + "\n[Events]\nFormat: Layer,Start,End,Style,Name,MarginL,MarginR,MarginV,Effect,Text\n" + "\n".join(ev) + "\n")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("plan")
    ap.add_argument("out")
    ap.add_argument("--only")
    a = ap.parse_args()
    p = json.load(open(a.plan, encoding="utf-8"))
    parts = []
    for s in p["shots"]:
        o = os.path.join(os.path.dirname(s["clip"]), s["name"] + ".shot.mp4")
        parts.append(o)
        if (not a.only or s["name"] in a.only.split(",")) and not os.path.exists(o):
            shot(s, o)
    if a.only:
        return
    lst, ass, end = a.out + ".txt", a.out + ".ass", p["shots"][-1]["to"]
    open(lst, "w").write("".join(f"file '{os.path.abspath(o)}'\n" for o in parts))
    words(p, ass)
    ff("-f", "concat", "-safe", "0", "-i", lst, "-i", p["song"], "-vf",
       f"ass={ass}:fontsdir={FONTS},fade=t=out:st={end - 1.2}:d=1.1", "-map", "0:v", "-map", "1:a", "-c:v", "libx264",
       "-crf", "20", "-preset", "veryfast", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "256k", "-t", str(end),
       "-movflags", "+faststart", a.out)
    os.remove(lst)


main()

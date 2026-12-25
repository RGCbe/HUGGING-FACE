"""Bring pictures to life as short clips on this machine's own CPU: nothing is sent to any outside service.

    ENV/bin/python videos/doodle/motion_cpu.py START.png OUT.mp4 --prompt "what moves" [--seconds 5] [--size 480x832]
    ENV/bin/python videos/doodle/motion_cpu.py --list clips.json     [{"start", "out", "prompt", "seconds", "seed"}, ...]

FastWan 2.2 TI2V 5B (FastVideo's 3-step version of Alibaba's Wan 2.2 5B, Apache-2.0), pinned to revision 3e187042,
safetensors only, no remote code. ENV and memory rules as in pictures_cpu.py (plus ftfy, av, imageio-ffmpeg). The first
picture is kept as frame 1 and the model imagines the rest at 24 frames a second, so check every clip.

Measured on 4 cores with AMX (24 Dec 2026): 5 seconds at 480x832 took 25 minutes, 16 of them drawing the frames. Things
to expect: colours jump in the first 5 frames (cut them and match the colours to the picture), small objects change
shape, and paper gets scribbles. A list reads all the words first, then moves every clip (kept as OUT.pt), then draws
them; finished parts are skipped, so a stopped run can be started again.
"""
import argparse
import gc
import json
import os
import time

os.environ["HF_HUB_OFFLINE"] = "1"
import numpy as np
import torch
from diffusers import AutoencoderKLWan, WanTransformer3DModel
from diffusers.utils import export_to_video
from PIL import Image, ImageOps
from transformers import AutoTokenizer, UMT5EncoderModel

ap = argparse.ArgumentParser()
ap.add_argument("start", nargs="?")
ap.add_argument("out", nargs="?")
ap.add_argument("--prompt")
ap.add_argument("--list")
ap.add_argument("--seconds", type=float, default=5)
ap.add_argument("--size", default="480x832")
ap.add_argument("--seed", type=int, default=42)
ap.add_argument("--model", default=os.path.expanduser("~/.cache/video-cpu/model"))
a = ap.parse_args()
W, H = (int(x) // 32 * 32 for x in a.size.split("x"))
clips = json.load(open(a.list, encoding="utf-8")) if a.list else [{"start": a.start, "out": a.out, "prompt": a.prompt}]
clips = [c for c in clips if not os.path.exists(c["out"])]
bf, t0 = torch.bfloat16, time.time()
say = lambda x: print(f"{time.time() - t0:5.0f} s  {x}", flush=True)
STEPS = [1000, 757, 522]


def read_words(clips):
    tok = AutoTokenizer.from_pretrained(a.model, subfolder="tokenizer")
    enc = UMT5EncoderModel.from_pretrained(a.model, subfolder="text_encoder", torch_dtype=bf)
    for c in clips:
        ids = tok([c["prompt"]], padding="max_length", max_length=512, truncation=True, return_tensors="pt")
        c["words"] = enc(ids.input_ids, ids.attention_mask).last_hidden_state.to(bf)
        c["words"][:, int(ids.attention_mask.sum()):] = 0


def move(net, c, first):
    frames = int(c.get("seconds", a.seconds) * 24) // 4 * 4 + 1
    rng = torch.Generator("cpu").manual_seed(c.get("seed", a.seed))
    shape = (1, first.shape[1], (frames - 1) // 4 + 1, first.shape[3], first.shape[4])
    keep = torch.ones(1, 1, *shape[2:])
    keep[:, :, 0] = 0  # frame 1 is the picture itself: no noise, time 0
    lat = torch.randn(shape, generator=rng)
    for k, t in enumerate(STEPS):
        lat = lat * keep + first * (1 - keep)
        when = (keep[0, 0][:, ::2, ::2] * t).flatten()[None]
        v = net(lat.to(bf), timestep=when, encoder_hidden_states=c["words"], return_dict=False)[0].float()
        lat = lat - t / 1000 * v
        if k + 1 < len(STEPS):
            s = STEPS[k + 1] / 1000
            lat = (1 - s) * lat + s * torch.randn(shape, generator=rng)
    return lat * keep + first * (1 - keep)


@torch.inference_mode()
def main():
    todo = [c for c in clips if not os.path.exists(c["out"] + ".pt")]
    vae = AutoencoderKLWan.from_pretrained(a.model, subfolder="vae", torch_dtype=bf)
    mean = torch.tensor(vae.config.latents_mean).view(1, -1, 1, 1, 1)
    std = torch.tensor(vae.config.latents_std).view(1, -1, 1, 1, 1)
    for m in vae.decoder.modules():  # this memory order draws the same frames in 40% less time on this CPU
        if isinstance(m, torch.nn.Conv3d):
            m.weight.data = m.weight.data.contiguous(memory_format=torch.channels_last_3d)
        elif isinstance(m, torch.nn.Conv2d):
            m.weight.data = m.weight.data.contiguous(memory_format=torch.channels_last)
    if todo:
        read_words(todo)
        gc.collect()
        say(f"words read for {len(todo)} clips")
        net = WanTransformer3DModel.from_pretrained(a.model, subfolder="transformer", torch_dtype=bf)
        for c in todo:
            im = ImageOps.fit(Image.open(c["start"]).convert("RGB"), (W, H), Image.LANCZOS)
            x = torch.from_numpy(np.array(im)).permute(2, 0, 1)[None, :, None].float() / 127.5 - 1
            lat = move(net, c, (vae.encode(x.to(bf)).latent_dist.mode().float() - mean) / std)
            torch.save(lat, c["out"] + ".pt")
            say("moved " + c["out"])
        del net  # 10 GB: the frames cannot be drawn beside it
        gc.collect()
    for c in clips:
        lat = torch.load(c["out"] + ".pt", weights_only=True)
        lat = (lat * std + mean).to(bf).contiguous(memory_format=torch.channels_last_3d)
        video = vae.decode(lat, return_dict=False)[0][0].float().clamp(-1, 1)
        part = c["out"] + ".part.mp4"
        export_to_video(list(((video.permute(1, 2, 3, 0) + 1) / 2).numpy()), part, fps=24, quality=9)
        os.replace(part, c["out"])
        say("done " + c["out"])


main()

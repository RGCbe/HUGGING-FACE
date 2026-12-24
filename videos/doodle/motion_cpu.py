"""Bring a picture to life as a short clip on this machine's own CPU: nothing is sent to any outside service.

    ENV/bin/python videos/doodle/motion_cpu.py START.png OUT.mp4 --prompt "what moves" [--seconds 5] [--size 480x832]

FastWan 2.2 TI2V 5B (FastVideo's 3-step version of Alibaba's Wan 2.2 5B, Apache-2.0), pinned to revision 3e187042,
safetensors only, no remote code. ENV and memory rules as in pictures_cpu.py (plus ftfy and av). The first picture is
kept as frame 1 and the model imagines the rest at 24 frames a second, so check every frame of a clip.
"""
import argparse
import gc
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
ap.add_argument("start")
ap.add_argument("out")
ap.add_argument("--prompt", required=True)
ap.add_argument("--seconds", type=float, default=5)
ap.add_argument("--size", default="480x832")
ap.add_argument("--seed", type=int, default=42)
ap.add_argument("--model", default=os.path.expanduser("~/.cache/video-cpu/model"))
a = ap.parse_args()
W, H = (int(x) // 32 * 32 for x in a.size.split("x"))
frames = int(a.seconds * 24) // 4 * 4 + 1
bf, t0 = torch.bfloat16, time.time()
say = lambda x: print(f"{time.time() - t0:5.0f} s  {x}", flush=True)
rng = torch.Generator("cpu").manual_seed(a.seed)


@torch.inference_mode()
def main():
    tok = AutoTokenizer.from_pretrained(a.model, subfolder="tokenizer")
    enc = UMT5EncoderModel.from_pretrained(a.model, subfolder="text_encoder", torch_dtype=bf)
    ids = tok([a.prompt], padding="max_length", max_length=512, truncation=True, return_tensors="pt")
    n = int(ids.attention_mask.sum())
    words = enc(ids.input_ids, ids.attention_mask).last_hidden_state.to(bf)
    words[:, n:] = 0
    del enc
    gc.collect()
    say("words read")
    vae = AutoencoderKLWan.from_pretrained(a.model, subfolder="vae", torch_dtype=bf)
    mean = torch.tensor(vae.config.latents_mean).view(1, -1, 1, 1, 1)
    std = torch.tensor(vae.config.latents_std).view(1, -1, 1, 1, 1)
    im = ImageOps.fit(Image.open(a.start).convert("RGB"), (W, H), Image.LANCZOS)
    x = torch.from_numpy(np.array(im)).permute(2, 0, 1)[None, :, None].float() / 127.5 - 1
    first = (vae.encode(x.to(bf)).latent_dist.mode().float() - mean) / std
    say("picture read")
    net = WanTransformer3DModel.from_pretrained(a.model, subfolder="transformer", torch_dtype=bf)
    shape = (1, first.shape[1], (frames - 1) // 4 + 1, first.shape[3], first.shape[4])
    keep = torch.ones(1, 1, *shape[2:])
    keep[:, :, 0] = 0  # frame 1 is the picture itself: no noise, time 0
    lat = torch.randn(shape, generator=rng)
    steps = [1000, 757, 522]
    for k, t in enumerate(steps):
        lat = lat * keep + first * (1 - keep)
        when = (keep[0, 0][:, ::2, ::2] * t).flatten()[None]
        v = net(lat.to(bf), timestep=when, encoder_hidden_states=words, return_dict=False)[0].float()
        lat = lat - t / 1000 * v
        if k + 1 < len(steps):
            s = steps[k + 1] / 1000
            lat = (1 - s) * lat + s * torch.randn(shape, generator=rng)
        say(f"step {k + 1} of {len(steps)}")
    lat = lat * keep + first * (1 - keep)
    del net
    gc.collect()
    video = vae.decode((lat * std + mean).to(bf), return_dict=False)[0][0].float().clamp(-1, 1)
    say("frames drawn")
    export_to_video(list(((video.permute(1, 2, 3, 0) + 1) / 2).numpy()), a.out, fps=24, quality=9)
    say(a.out)


main()

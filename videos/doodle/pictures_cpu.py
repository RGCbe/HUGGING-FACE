"""Draw pictures on this machine's own CPU, for when Cloudflare's daily allowance is used up and our Space is paused.

    ENV/bin/python videos/doodle/pictures_cpu.py images.json OUT_DIR [--only p1,p2] [--model DIR]

The same model as our Space and Cloudflare: FLUX.2 [klein] 4B (Apache-2.0), pinned to revision e7b7dc27, safetensors
only, no remote code; nothing leaves the machine. ENV: torch 2.13.0 (CPU), diffusers 0.43.0, transformers 5.20.2,
accelerate 1.15.0, pillow 13.0.0. Reads imagegen.py's images.json: "style", "width", "height", "images": [{"name",
"prompt", "seed", "refs": [picture files to follow, up to 3]}]. The words are read first and that half of the model
is let go before drawing, so 15 GB of memory is enough. Needs a CPU with AMX (lscpu | grep amx_bf16) to be quick.
"""
import argparse
import gc
import json
import os
import time

os.environ["HF_HUB_OFFLINE"] = "1"
import torch
from diffusers import Flux2KleinPipeline
from PIL import Image

ap = argparse.ArgumentParser()
ap.add_argument("spec")
ap.add_argument("out")
ap.add_argument("--only")
ap.add_argument("--model", default=os.path.expanduser("~/.cache/pictures-cpu/model"))
a = ap.parse_args()
spec = json.load(open(a.spec, encoding="utf-8"))
only = set(a.only.split(",")) if a.only else None
todo = [i for i in spec["images"] if (not only or i["name"] in only)
        and not os.path.exists(os.path.join(a.out, i["name"] + ".png"))]
os.makedirs(a.out, exist_ok=True)
t0 = time.time()
pipe = Flux2KleinPipeline.from_pretrained(a.model, transformer=None, vae=None, torch_dtype=torch.bfloat16)
words = {}
with torch.inference_mode():
    for i in todo:
        words[i["name"]] = pipe.encode_prompt(prompt=i["prompt"] + " " + spec.get("style", ""), device="cpu")[0]
print(f"words read in {time.time() - t0:.0f} s", flush=True)
del pipe
gc.collect()
pipe = Flux2KleinPipeline.from_pretrained(a.model, text_encoder=None, tokenizer=None, torch_dtype=torch.bfloat16)
for i in todo:
    t = time.time()
    refs = [Image.open(r).convert("RGB") for r in i.get("refs", [])][:3]
    im = pipe(prompt_embeds=words[i["name"]], image=refs or None, width=spec["width"] // 16 * 16,
              height=spec["height"] // 16 * 16, guidance_scale=1.0, num_inference_steps=4,
              generator=torch.Generator("cpu").manual_seed(i.get("seed", 7))).images[0]
    im.save(os.path.join(a.out, i["name"] + ".png"))
    print(f"{i['name']}: {time.time() - t:.0f} s", flush=True)

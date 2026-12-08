"""Can pictures be made right now? Run this FIRST, before research or voice, so a run with no picture engine
stops in a minute instead of after its script and voice are made (the owner's choice, 8 Dec 2026: saving usage).

    python3 videos/doodle/pictures_ready.py [--need N]

Checks, in order:
1. The owner's own private Space Rggroups/pictures (HF_TOKEN, sent only to huggingface.co): RUNNING or SLEEPING
   counts as ready. PAUSED does not: a paused Space needs the owner (and ZeroGPU needs his PRO plan).
2. Cloudflare Workers AI (CF_ACCOUNT_ID, CF_API_TOKEN, sent only to api.cloudflare.com): one small test picture.
   The free plan gives about 60 pictures a day (reset 00:00 UTC), so with only Cloudflare a run that needs more
   than 40 pictures (--need) is told it may run out.

Exit 0 and prints "ready: own" or "ready: cloudflare"; exit 1 and prints why when no engine can make pictures.
Never prints a key.
"""
import argparse
import json
import os
import sys
import urllib.error
import urllib.request

OWN_SPACE = "Rggroups/pictures"
CF_MODEL = "@cf/black-forest-labs/flux-2-klein-4b"

ap = argparse.ArgumentParser()
ap.add_argument("--need", type=int, default=12, help="pictures this run needs")
a = ap.parse_args()
why = []

tok = os.environ.get("HF_TOKEN", "").strip()
if tok:
    try:
        req = urllib.request.Request(f"https://huggingface.co/api/spaces/{OWN_SPACE}",
                                     headers={"Authorization": "Bearer " + tok})
        info = json.load(urllib.request.urlopen(req, timeout=30))
        stage = (info.get("runtime") or {}).get("stage")
        if info.get("private") and stage in ("RUNNING", "SLEEPING", "RUNNING_BUILDING", "BUILDING"):
            print("ready: own")
            sys.exit(0)
        why.append(f"own Space {OWN_SPACE} is {stage} (PAUSED needs the owner; ZeroGPU needs his HF PRO plan)")
    except (urllib.error.URLError, OSError, ValueError) as e:
        why.append(f"own Space not reachable: {e}")
else:
    why.append("HF_TOKEN is not set")

acc, cft = os.environ.get("CF_ACCOUNT_ID", "").strip(), os.environ.get("CF_API_TOKEN", "").strip()
if acc and cft:
    url = f"https://api.cloudflare.com/client/v4/accounts/{acc}/ai/run/{CF_MODEL}"
    b = "pr" + "eadycheck"
    body = (f"--{b}\r\nContent-Disposition: form-data; name=\"prompt\"\r\n\r\na plain white cup on a table\r\n"
            f"--{b}\r\nContent-Disposition: form-data; name=\"width\"\r\n\r\n256\r\n"
            f"--{b}\r\nContent-Disposition: form-data; name=\"height\"\r\n\r\n256\r\n--{b}--\r\n").encode()
    req = urllib.request.Request(url, data=body, method="POST", headers={
        "Authorization": "Bearer " + cft, "Content-Type": f"multipart/form-data; boundary={b}"})
    try:
        r = json.load(urllib.request.urlopen(req, timeout=120))
        if r.get("result", {}).get("image"):
            if a.need > 40:
                print(f"ready: cloudflare (warning: this run needs {a.need} pictures and the free plan gives about "
                      "60 a day, shared by every run)")
            else:
                print("ready: cloudflare")
            sys.exit(0)
        why.append("Cloudflare answered without a picture")
    except urllib.error.HTTPError as e:
        d = e.read().decode(errors="replace")
        why.append("Cloudflare daily picture allowance is used up (resets 00:00 UTC)"
                   if e.code == 429 or "neurons" in d.lower() else f"Cloudflare answered {e.code}")
    except (urllib.error.URLError, OSError, ValueError) as e:
        why.append(f"Cloudflare not reachable: {e}")
else:
    why.append("CF_ACCOUNT_ID or CF_API_TOKEN is not set")

print("NOT READY: " + "; ".join(why))
sys.exit(1)

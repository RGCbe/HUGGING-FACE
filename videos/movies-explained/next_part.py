"""Which part of the MCU story series (series/mcu-story.json) is next, and when it goes public.

    python3 next_part.py

Reads every upload on Manoj Explains (next_topic.py's uploads()) and picks the first part with no upload whose title
has "MCU" and "Part N". Its time is its planned publish_at, or, if that is less than 3 hours away or already past (a
run was missed), the next half hour at least 3 hours from now. Prints JSON {"part": {...}, "publish_at": ISO-UTC,
"uploaded_parts": [N, ...]}. Exits with status 2 when all parts are uploaded.
"""
import datetime
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from next_topic import token, uploads  # noqa: E402

series = json.load(open(os.path.join(HERE, "series", "mcu-story.json")))
_, titles, _ = uploads(token())
done = sorted({int(m.group(1)) for t in titles if "MCU" in t for m in [re.search(r"Part\s*(\d+)\b", t)] if m})
left = [p for p in series["parts"] if p["part"] not in done]
if not left:
    print(json.dumps({"uploaded_parts": done}))
    sys.exit(2)
p = left[0]
now = datetime.datetime.now(datetime.timezone.utc)
at = datetime.datetime.fromisoformat(p["publish_at"].replace("Z", "+00:00"))
soonest = now + datetime.timedelta(hours=3)
if at < soonest:
    at = soonest.replace(minute=0, second=0, microsecond=0)
    while at < soonest:
        at += datetime.timedelta(minutes=30)
print(json.dumps({"part": p, "publish_at": at.strftime("%Y-%m-%dT%H:%M:%SZ"), "uploaded_parts": done},
                 ensure_ascii=False, indent=1))

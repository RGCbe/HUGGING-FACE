"""Which part of a long-video series (series/NAME.json) is next, and when it goes public.

    python3 next_part.py [--series mcu-story] [--max-ahead-days 2]

Reads every upload on Manoj Explains (next_topic.py's uploads()) and picks the first part with no upload whose title
has the series' "match" words and its number ("number_re": "Part 20" for mcu-story, "#7" for mcu-characters). Its time
is its "publish_at", or, for a series with a "schedule", start + (part - 1) days at the schedule's time. If that is
less than 3 hours away or already past (a run was missed), it is the next half hour at least 3 hours from now.
Prints JSON {"part": {...}, "publish_at": ISO-UTC, "uploaded_parts": [N, ...]}.
Exits with status 2 when every part is uploaded, and with status 3 ("too_far_ahead") when the next part would go
public more than --max-ahead-days from now (the series is far enough ahead: make nothing).
"""
import argparse
import datetime
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from next_topic import token, uploads  # noqa: E402

ap = argparse.ArgumentParser()
ap.add_argument("--series", default="mcu-story")
ap.add_argument("--max-ahead-days", type=float, default=None)
a = ap.parse_args()
series = json.load(open(os.path.join(HERE, "series", a.series + ".json")))
_, titles, _ = uploads(token())
pat = re.compile(series.get("number_re", r"Part\s*(\d+)\b"))
done = sorted({int(m.group(1)) for t in titles if series.get("match", "MCU") in t for m in [pat.search(t)] if m})
left = [p for p in series["parts"] if p["part"] not in done]
if not left:
    print(json.dumps({"uploaded_parts": done}))
    sys.exit(2)
p = left[0]
now = datetime.datetime.now(datetime.timezone.utc)
if "publish_at" in p:
    at = datetime.datetime.fromisoformat(p["publish_at"].replace("Z", "+00:00"))
else:
    sc = series["schedule"]
    day = datetime.date.fromisoformat(sc["start"]) + datetime.timedelta(days=(p["part"] - 1) // sc.get("per_day", 1))
    hh, mm = map(int, sc["time_utc"].split(":"))
    at = datetime.datetime(day.year, day.month, day.day, hh, mm, tzinfo=datetime.timezone.utc)
if a.max_ahead_days is not None and at - now > datetime.timedelta(days=a.max_ahead_days):
    print(json.dumps({"too_far_ahead": True, "part": p, "publish_at": at.strftime("%Y-%m-%dT%H:%M:%SZ")}, ensure_ascii=False))
    sys.exit(3)
soonest = now + datetime.timedelta(hours=3)
if at < soonest:
    at = soonest.replace(minute=0, second=0, microsecond=0)
    while at < soonest:
        at += datetime.timedelta(minutes=30)
print(json.dumps({"part": p, "publish_at": at.strftime("%Y-%m-%dT%H:%M:%SZ"), "uploaded_parts": done},
                 ensure_ascii=False, indent=1))

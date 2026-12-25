"""A short song with ElevenLabs' Eleven Music, for when the private music Space is paused.

    python3 videos/music/eleven_song.py PLAN.json OUT.mp3      # needs ELEVENLABS_API_KEY; prints the credits used

PLAN.json: {"model_id": ..., "composition_plan": {positive_global_styles, negative_global_styles, sections: [{section_name,
positive_local_styles, negative_local_styles, duration_ms, lines}]}}. Never name an artist, a film or another song in it:
the tune and words must be our own. The key goes only to api.elevenlabs.io and is never printed. Do not commit audio.
"""
import json, os, sys, urllib.error, urllib.request
API = "https://api.elevenlabs.io/v1/"


def call(path, body=None):
    r = urllib.request.Request(API + path, data=json.dumps(body).encode() if body else None,
                               headers={"xi-api-key": os.environ["ELEVENLABS_API_KEY"], "Content-Type": "application/json"})
    try:
        return urllib.request.urlopen(r, timeout=110).read()
    except urllib.error.HTTPError as e:
        sys.exit(f"{path}: {e.code} {e.read()[:600].decode(errors='ignore')}")


used = lambda: json.loads(call("user/subscription"))["character_count"]
if __name__ == "__main__":
    a = used()
    d = call("music?output_format=mp3_44100_192", json.load(open(sys.argv[1], encoding="utf-8")))
    open(sys.argv[2], "wb").write(d)
    print(sys.argv[2], len(d) // 1024, "kB, credits used about", used() - a)

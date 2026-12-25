# The F-Rank Tea Seller: where things stand (3 Nov 2026)

## On WEBTOON
- Episode 1 is live: https://www.webtoons.com/en/canvas/the-f-rank-tea-seller/list?title_no=1182633
- Episode 2 ("A Glass to Go") is live since 6 Nov (the pack is in `ep02/upload/`). On 6 Nov the series had
  1 subscriber and 10 views.

## YouTube reviews (private, scheduled, owner's ElevenLabs voice, every word checked)
| Video | Link | Public |
|---|---|---|
| Ep 1 review, 8:18 | https://youtu.be/IkLUX6FkzD8 | Fri 6 Nov 12:30 UTC |
| Ep 1 Short, 1:15 | https://youtu.be/nAF-gsZIiUo | Sun 8 Nov 12:30 UTC |
| Ep 2 review, 6:48 | https://youtu.be/1wQCM-Jbk1E | Fri 13 Nov 12:30 UTC |
| Ep 2 Short, 0:57 | https://youtu.be/vEqxFJiWnIY | Sun 15 Nov 12:30 UTC |

The Ep 2 Short went up a day later (4 Nov): YouTube's daily upload limit (`uploadLimitExceeded`) refused it on
3 Nov. The old one in the earlier voice (`MiYxzFF3pFk`) is now private with no publish date, not deleted.
The owner deleted the other old versions on 3 Nov (Ep 1 review `tzr6iIxQg-0`, Ep 1 Short `3Q_9upx0e1k`,
Ep 2 review `aQ0Aad6XMIY`).

The custom thumbnails were refused (403) until the channel is phone-verified. They are in
`epNN/recap/out/recap_thumbnail.jpg`. TikTok parts (6 for each episode, `tiktok_parts` in recap.json)
are posted by the owner.

## The voice
`"voice_engine": "eleven"` in recap.json: the owner's own ElevenLabs clone **"Manoj kumar T"**, model Eleven v4,
stability 0.3, similarity 0.9 (his pick, sample B). The script's mood tags become audio tags
(`videos/kural/eleven.py`); the Whisper listening check (`videos/kural/check.py`) still hears every piece and
re-voices any piece with a word it can't hear. The key comes only from the environment (`ELEVENLABS_API_KEY`) or
the git-ignored `.env.local`; never ask for it in chat. The Creator plan gives about 161,000 characters a
month, and v4 uses about 0.45 credits a character.

A fresh container needs the voice tools for the listening check:
`KURAL_HOME=$HOME/.cache/tea-break VOICE_ENGINE=eleven FIXED_CLIPS=0 bash videos/kural/setup.sh`
(see `.claude/skills/tea-break-weekly/SKILL.md`).

## Update 19 Nov 2026: where things stand

### Episode 1 movie version (live-action look, every shot moving)
- Folder: `ep01/anime/` (plan `PLAN.md`, screenplay `SCRIPT.md`, full log of every round `LOG.md`).
- 48 approved pictures, 39 voices, 55 sound effects, cut 2 and cut 3 made. Big files are not in git: they are in
  the private Hugging Face dataset `Rggroups/frank-ep01-work` (`videos/manga/work_backup.py pull|push`).
- Clips: `all_shots.json` lists 53. 37 motion clips with Wan on the owner's own Space `Rggroups/anime-motion`
  (`videos/manga/zerogpu_clips.py`, 24 made on 19 Nov, 13 left); 16 talking shots (`"lipsync": true`) get
  LongCat-Video-Avatar lip-sync next (the owner liked the test: `out/clips_test/S17_longcat16.mp4`).
- Remakes still to do: S01 (armor turns copper), S05 (a stray flying figure).
- Automatic: a cloud scheduled task makes clips every day at 10:10 UTC on the PRO GPU time (40 min a day).

### Episode 4 webtoon ("The Night Shift")
- Script and lettering: `ep04/episode.json` (made by `ep04/make_episode.py`), 31 panels.
- To do: draw (`python draw.py f-rank/ep04/episode.json f-rank/ep04/out/img`, about 3 GPU minutes), check every
  panel, letter (`python letter.py f-rank/ep04/episode.json f-rank/ep04/out/img f-rank/ep04/out/webtoon`), upload
  pack like `ep03/upload/`.

### Working on the owner's computer
See `videos/manga/LOCAL_SETUP.md`.

## Update 2 Dec 2026: the webtoon episodes

| Episode | Upload pack | State |
|---|---|---|
| 3, "Not For Sale" | `ep03/upload/` (14 Nov) | ready; whether it is posted is not recorded here |
| 4, "The Night Shift" | `ep04/upload/`, 22 slices (21 Nov) | ready; whether it is posted is not recorded here |
| 5, "The Second Recipe" | `ep05/upload/`, 21 slices (2 Dec) | ready; waiting for the owner's OK before he posts it |

### Episode 5 ("The Second Recipe")
- Story: Paati teaches Arjun the second recipe. The first recipe spends his own life; the second wakes the drinker's
  own power.
  - Viktor feels his own power for the first time.
  - The Red Lotus boss holds an old photograph of the young Kettle Queen with a little girl.
  - The Gate's eye starts counting: "Gate Break in 7 days".
- Script and lettering: `ep05/make_episode.py` writes `ep05/episode.json` (29 panels).
- Making it, in order (from `videos/manga`):
  1. `python3 draw.py f-rank/ep05/episode.json f-rank/ep05/out/img`
  2. The redraws: `takes.json`, `takes2.json` and `takes3.json` go into `out/takes/`. The chosen seed is written into
     each panel, and the chosen take is copied to `out/img/`.
  3. `python3 f-rank/ep05/make_photo_panel.py` makes p27, the old photograph.
  4. `python3 f-rank/ep05/finish_panels.py` adds p18's glow and crops p04, p12, p14 and p21.
  5. `python3 letter.py f-rank/ep05/episode.json f-rank/ep05/out/img f-rank/ep05/out/webtoon`
  6. `python3 f-rank/ep05/make_pack.py p24 0.72 0.45` writes `ep05/upload/`.
- Checks: `ep05/review_panels.json` (checker card 08).
  - Round 1 failed 10 panels and round 2 failed 3. All were fixed on 2 Dec.
  - Round 3 passed p18 and accepted p01 and p24 as minor. p01 shows the stall empty and cold, because no take drew
    a padlocked shutter. p24's hunters share faces.
  - Its one fault left was a line of p14's bubble cut by a slice join. Fixed in `letter.py` for every episode:
    - a slice now ends just above any lettering a 1280 px cut would go through;
    - WEBTOON accepts shorter slices;
    - with no lettering on a join, the slices are the same as before.
- Older packs: re-lettering Episode 4 with the new `letter.py` shows two small cuts in its existing pack.
  - the bottom of "THWACK!" at the slice_08/09 join;
  - the top edge of the "Just a tea seller" bubble at the slice_18/19 join (the words are clear).
  - WEBTOON shows slices joined with no gap, so readers are unlikely to notice. Left as is.
- The panel pictures are not in git (`out/` is ignored). The upload pack's slices and thumbnails are, as for the
  earlier episodes.
- The GPU Space `Rggroups/manga-panels` is restarted only to draw and is paused again after each round, on the
  free daily time only.

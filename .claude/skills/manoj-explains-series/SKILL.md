---
name: manoj-explains-series
description: Make and schedule the next part of a long-video series on Manoj Explains: "MCU முழு கதை" (--series mcu-story) or one video per MCU character (--series mcu-characters) - the whole Marvel Cinematic Universe story, in order, up to Avengers: Doomsday, in 20 long Tamil videos (16:9, 5-8 minutes each), narrated by Manoj's 3D anime self with only our own pictures, music and voice (no film clips, stills, posters, logos or AI pictures of Marvel characters), checked, uploaded private and scheduled. Use for "make the next MCU part", "run the MCU series", or when a scheduled task asks for an MCU series run.
---

# MCU முழு கதை: one run makes one part

The owner, 3-4 Dec 2026: "I need long video for marvel ... 5 to 10 min" and "cover the entire marvel universe upto
doomsday ... 20" parts. The plan is `videos/movies-explained/series/mcu-story.json`: 20 parts, each with the films and
shows it covers and its publish time (two a day 5-11 Dec, one a day 12-16 Dec, part 20 on 17 Dec, the day before
Doomsday opens). Part 20 ("where every Avenger is") is the worked example: its work files are in the private dataset
`Rggroups/manoj-explains-work` under `long-avengers-status/` (`script_en.txt`, `script_ta.txt`, `sources.md`,
`shots.json`, `pics/images.json`).

Everything in `.claude/skills/manoj-explains/SKILL.md` holds unless this page says otherwise: read its "rules that are
never broken" (no clips, stills, posters, logos, actors' faces, or AI pictures of any character, costume, mask, shield
or weapon; every fact sourced; the AI and fan-channel lines in the description) and its steps 1 (ready the container),
5 (voice and listening check), 7 (clarity) and 8 (keep the work files). The owner decided on 4 Dec 2026 to keep the
series clip-free ("own pictures now").

**Do not commit or push. Never print a key.** Work in `$WORK=$HOME/manoj-explains/mcu-part-NN/` (NN = 01-20).

## 0. First: can pictures be made, and is there saved work? (the owner, 8 Dec 2026: save usage)

Before reading sources, writing or voicing anything:

1. Install nothing yet, and run `python3 videos/doodle/pictures_ready.py --need 45`. If it says NOT READY, make
   nothing: report its one line (and when Cloudflare resets, 00:00 UTC) and stop. A run that writes a script and
   voice and then cannot draw wastes the owner's Claude usage and voice credits.
2. Look in this recipe's private dataset for a folder of the same topic or part left by an earlier run that did not
   upload (a `STATUS.md`, `STATUS.txt` or `NEXT_RUN*.md`, a script, a `voice_*` folder). If there is one, download it
   and carry on from the first step it did not finish. Never write or voice again what is already there and checked.

## 1. Which part

```bash
python3 videos/movies-explained/next_part.py   # {"part": {part, title_en, covers, publish_at}, "publish_at": ...}
```

Exit status 2: every part is uploaded; report that and stop. Part 20 is already made: if it is next, upload it from
the dataset's `long-avengers-status/` (step 7) with its `out/ta/video.mp4`, and stop.

## 2. Research: `sources.md`

For every film or show in `covers`, read its English Wikipedia page's Plot (and the mid- and post-credits scenes) with
the web-fetch agent. Use only what is in the verbatim text it quotes; when it says a part was only summarised, leave
that fact out or read that section again. Write each fact with its page.

## 3. Script: 12-16 sections, 5-8 minutes

- `script_en.txt` (the outline, never voiced) then `script_ta.txt`, one section per line, each starting with an
  emotion tag. About 800-1,000 English words; in Tamil about 10,000-13,000 characters (the voice runs about 36
  characters a second, so 11,000 is about 5.5 minutes).
- Section 1 is the hook: the most surprising moment of this part as a claim with a concrete detail, in "you" words,
  then the question the part answers. Score it with `.claude/skills/yt-script/hookscore.py` (60 or more).
- Then the films in release order, each as 2-4 sections: what happens, the turn, and the one thing from it that matters
  later ("இது தான் Infinity War-க்கு முதல் படி"). Say which film and year at its start ("Iron Man, 2008").
- The last section: one line on what comes next ("அடுத்த Part-ல: ...") and a comment question with a one-word answer.
- Spoken Tamil the way Tamil Marvel fans talk: Marvel words stay English; numbers in words in the script, their digits
  in `shots.json` `caption_replace.ta`; no "...". A theory is called a theory.

## 4. Voice

As in the Shorts skill step 5: `eleven.py ... --sections 1,...,N --stability 0.5 --similarity 0.9`, then Whisper
(medium) on every section: Tamil at 0.8 or more, first and last words there. Long sections can be heard badly at the
start by the full-file pass: listen again to the first 8 seconds with `language="ta"` before re-voicing.

## 5. Pictures: 16:9, about one per 7 seconds (40-50)

`$WORK/pics/images.json` like part 20's: `"aspect": "16:9"`, the style string ending "wide horizontal widescreen
composition. No text, no letters, no logos, no symbols, no recognisable people, no superhero costumes, no armour.",
`k_intro` and `k_outro` with the narrator in outfit 4 (long compilations: `kavi_4.jpg` plus `kavi_face.png`), and the
story told with places, plain objects and dark silhouettes (a cave with sparks for Iron Man's escape, a cracked
desert crater for a hammer, a frozen plane in ice). Characters are never drawn: no armour, shield, hammer, gauntlet,
stones in a glove, or green cloak and mask. A villain is a shadow on a wall or a storm. Look at every picture on
contact sheets; redo any with text, a copied design, wrong limbs or a face that looks like an actor.

Draw: `python3 videos/doodle/imagegen.py $WORK/pics/images.json $WORK/pics --engine auto`.

## 6. The video

`$WORK/shots.json` with `"size": "landscape"` and `"music_style": "score"`, one section per script line (moods from
`doodle/score.py` MOODS), a card when each film starts (its year, e.g. `"2008"`), name cards for the film
(e.g. `IRON MAN · 2008` / Tamil `Iron Man · 2008`) and for each new hero. Then:

```bash
python3 videos/movies-explained/lore_video.py $WORK ta
python3 videos/doodle/clarity.py $WORK/out/ta/video.mp4   # CLEAR, or nothing is uploaded
```

Check frames at every card and name card (Tamil joined, nothing cut at the edges) and the length (5-8 minutes).

Thumbnail `$WORK/thumb.jpg`, 1280x720: the part's strongest picture, the narrator cut-out from `k_intro` on one side,
and big text in Tamil (the owner, 23 Dec 2026: "language now fully to tamil" for his videos): "பகுதி N" plus 2-4 Tamil
words, with the film's name small in English because people know it that way (Mukta Malar ExtraBold from `videos/movies-explained/fonts`).

## 7. Back up and upload

Back up `$WORK` to the private dataset `Rggroups/manoj-explains-work` under `mcu-part-NN/` (refuse if not private).

`$WORK/upload.json` as in the Shorts skill step 9, with:
- `"title"`: `MCU முழு கதை Part N | <Tamil words> ` plus the English film names, under 100 characters (no `#shorts`).
  It must contain "MCU" and "Part N": that is how `next_part.py` knows it is done.
- `"publish_at"`: next_part.py's `publish_at`. `"thumbnail"`: `$WORK/thumb.jpg`.
- `"playlists"`: `series.playlist_id` (`PLHBRptfmH7Kk`, "MCU முழு கதை தமிழில் | The Whole Marvel Story in Tamil"), and
  for parts 18-20 also "Before Avengers: Doomsday" (`PLZRvSHPm-ZK4`).
- Description: two lines on what this part covers; a line "Part N of 20: the whole MCU story before Avengers:
  Doomsday."; the chapters with Tamil names (`0:00 ...`, one per film, the film's name kept in English, from the section times in `out/ta/plan.json` or the voice
  lengths); "Sources:" with the Wikipedia pages; the AI and fan-channel lines; 3 hashtags.
- The English and the other `localize_to` titles and descriptions as in the Shorts skill ("The Whole MCU Story, Part N:
  ...").

`python3 videos/doodle/upload.py $WORK/upload.json`. A thumbnail refused with 403 (the channel is not phone-verified)
does not stop the run: say so in the report.

## The character series (`--series mcu-characters`)

The owner, 4 Dec 2026: "post long video about each character in mcu ... from today onward". The plan is
`videos/movies-explained/series/mcu-characters.json`: 40 characters, Doomsday's heroes first, one a day at 13:00
India time from 4 Dec. Everything above holds, with these changes:

- **Which part:** `python3 videos/movies-explained/next_part.py --series mcu-characters --max-ahead-days 2`. Exit
  status 3 (too_far_ahead) means the series is far enough ahead: make nothing, report one line and stop.
  `$WORK=$HOME/manoj-explains/mcu-char-NN/`; back up under `mcu-char-NN/`.
- **Research:** the character's own English Wikipedia page (the "Marvel Cinematic Universe" sections, or the
  character's MCU article such as "Thor (Marvel Cinematic Universe)") and the Plot of each film where they matter.
  Verbatim text only, as above.
- **Script, 12-16 sections, 5-8 minutes:** the hook (the character's most surprising fact or moment, in "you" words);
  who they are and where they come from; their journey film by film, in release order, each with the year (the 3-5
  moments everyone remembers, not every scene); what they can do (powers, skills, weapons named, never drawn); where
  they are before Avengers: Doomsday (or how their story ended); the comment question and subscribe line. A theory is
  called a theory.
- **Pictures:** places, objects and silhouettes from the character's story (Asgard's golden halls, a frozen ship in
  ice, a lab at night), never the character's costume, armour, mask, shield, hammer or face. Narrator outfit 1
  (`kavi_1.jpg`) for `k_intro` and `k_outro`.
- **Name cards:** the character's name (English and the plan's `name_ta`) at the start, and each film with its year.
- **Thumbnail:** "#N" plus the character's name big in Tamil (the plan's `name_ta`) and small in English, the narrator on one side.
- **Upload:** title `MCU Characters #N | <name_ta> முழு கதை | <English name>` (under 100 characters; must contain
  "MCU Characters #N"); playlists: the plan's `playlist_id` (`PLTAQipftAD1I`, "MCU Characters தமிழில்"), plus "Before
  Avengers: Doomsday" (`PLZRvSHPm-ZK4`) for characters listed in Doomsday's cast. English title "MCU Characters #N:
  The Whole Story of <name>". Description line 3: "MCU Characters #N: one Marvel character's whole story, every day."
- **Report:** as above, naming the character.

## Every video: the comment question and the subscribe line (the owner, 4 Dec 2026)

Views are not turning into subscribers (Manoj Explains on 4 Dec: 6,044 views, 9 subscribers, no comments on the Marvel
Shorts). So every video, Short or long:

- **The last spoken line** asks ONE question with a one-word answer, then says when the next one comes and asks for the
  subscribe, in the same breath: e.g. "Thanos பக்கமா, Avengers பக்கமா? ஒரே வார்த்தை கமெண்ட்ல. அடுத்த கேள்வி நாளைக்கு
  எட்டு மணிக்கு, subscribe பண்ணுங்க." Say the real next time from the schedule; never promise one that is not
  scheduled. Keep it one line, after the story's own ending, never instead of it.
- **The description** carries the same question in its first two lines (the only lines people see), with the one-word
  answers in capitals ("THANOS or AVENGERS? 👇").
- **The comment to pin:** write it in `$WORK/pin_comment.txt` (the question, the one-word answers, and "இந்த மாதிரி
  ... தினமும் ...: subscribe பண்ணுங்க") and put it in the report under "Comment to pin". The YouTube API cannot pin a
  comment, and runs do not post comments: the owner posts and pins it in YouTube Studio once the video is public.

## 8. Report

Send one message with send_message to session_01CysHuPAVRvMwaMX52ZGwXv (if that fails, put it in the run's final
message): the part, its link and when it goes public (India time), its length, the hook score, the clarity numbers,
anything redone and why, anything that failed.

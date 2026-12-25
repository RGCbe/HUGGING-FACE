---
name: tea-break-weekly
description: Make and schedule this week's Tea Break with Manoj videos - the next funny true history story from the topic list as a 2-5 minute illustrated doodle video in Tamil plus its 3 best moments as Tamil Shorts of 25-35 seconds, in Manoj's AI voice checked word by word, with original music and sound effects, uploaded private and scheduled (Tamil only: the English version is made as the working master and never uploaded). Use for "make this week's Tea Break video", "run the weekly Tea Break", or when a scheduled task asks for the weekly Tea Break run.
---

# Tea Break with Manoj, weekly

**Tamil only on YouTube** (the owner, 27 Nov 2026: "Stop posting English only tamil"). The English version is still
made in steps 4-8, because the Tamil video is built on its timings, boards and music (tamil.py), but it is **never
uploaded**: no English long video, no English Shorts, no English TikTok version. What goes up is the Tamil long video
and its 3 Tamil parts (step 9b), the Tamil long video at next.py's `long_at`. YouTube's automatic dubbing gives English
viewers an English track. Where the steps below talk about uploading or reporting English videos, skip that.

Every week, one long video (2 to 5 minutes, never longer: the channel's promise is a story you
finish in a tea break) and two Shorts about the next story in
`videos/teabreak/topics.json`, for the channel in `videos/teabreak/config.json`. The long video
goes public on Saturday at 18:00 India time and the Shorts on the Monday and Wednesday after it.
The finished example is The Pig War: its files are in `videos/teabreak/example/`
(`voiceover_en.txt`, `hooks.txt`, `images.json`, `scenes.js`, `thumbnail.js`, `shorts.json`,
`meta.json`, `caption_replace.json`). Copy the SHAPE of its files, never its sentences: its opening
("Before you laugh, this is real history..."), its "In this video, I'll tell you how..." line and
its comments line were written before `videos/SCRIPT_STYLE.md` and are banned now. Every video says
its own things in fresh words. Work from the repository root.

**This run uploads four Tamil videos (the long one and its 3 parts), no more. Do not commit, push or open pull requests,
and leave the repository's files as they are.** Everything you write goes in
`$KURAL_WORK/SLUG/`, outside the repository.

## Who it is for, and how Manoj talks

- One person: a busy working adult watching in English on a phone, in a tea break or on the
  commute. Not a history expert. They want a true story that makes them laugh and that they can
  retell at work tomorrow.
- Simple, clear English only, no Tamil or Tanglish. Funny and casual, like telling a friend a
  story over tea: everyday words, contractions, a mix of longer and shorter sentences that flow
  into each other, and Manoj's own reactions. The jokes come from the story; add one or two
  everyday comparisons ("just like a plan from your manager in a Monday meeting").
- **Read `videos/SCRIPT_STYLE.md` before writing, and follow it.** The voice is the show: a
  script that reads like a list of facts sounds like a computer, however good the voice.
- The greeting is exactly "Hello friends, I'm Manoj." and it comes AFTER the hook, never first.
- Never "dive in", "game-changer", "unlock", "let's get into it", or other stiff phrases.
- **Every fact has a source you can name.** No made-up numbers, dates or quotes. Where the two
  sources give different numbers, use a number both allow ("about sixty-five soldiers" for 64 and
  66) or leave it out. A legend or a doubtful detail is called a legend, or left out.

## 0. First: can pictures be made, and is there saved work? (the owner, 8 Dec 2026: save usage)

Before reading sources, writing or voicing anything:

1. Install nothing yet, and run `python3 videos/doodle/pictures_ready.py --need 40`. If it says NOT READY, make
   nothing: report its one line (and when Cloudflare resets, 00:00 UTC) and stop. A run that writes a script and
   voice and then cannot draw wastes the owner's Claude usage and voice credits.
2. Look in this recipe's private dataset for a folder of the same topic or part left by an earlier run that did not
   upload (a `STATUS.md`, `STATUS.txt` or `NEXT_RUN*.md`, a script, a `voice_*` folder). If there is one, download it
   and carry on from the first step it did not finish. Never write or voice again what is already there and checked.

## 1. Ready the container

```bash
for v in YT_CLIENT_ID YT_CLIENT_SECRET YT_REFRESH_TOKEN_ADULT HF_TOKEN CF_ACCOUNT_ID CF_API_TOKEN ELEVENLABS_API_KEY; do
  [ -n "${!v:-}" ] || echo "missing $v"; done
KURAL_HOME=$HOME/.cache/tea-break VOICE_ENGINE=eleven FIXED_CLIPS=0 bash videos/kural/setup.sh
source ~/.cache/tea-break/env.sh
```

(Use `voice_engine` from config.json for VOICE_ENGINE: "eleven" is the owner's own ElevenLabs voice clone,
"Manoj kumar T", made by `videos/kural/eleven.py`.) If a variable is missing or setup fails,
stop and report exactly that in one or two lines: the owner adds it in the cloud environment's
settings. Never ask for a key in chat, and never print one.

## 2. Which story

```bash
python3 videos/teabreak/next.py   # {"slug", "topic", "wikipedia", "more", "long_at", "shorts_at": [..], "uploaded"}
```

It reads every upload on the channel, scheduled and private ones too, and picks the first topic
not yet there, so a week that failed is simply made again. Exit status 2 means every topic is done:
stop and report that the owner should approve more topics. `mkdir -p "$KURAL_WORK/SLUG"`.

## 3. Research

Read the `wikipedia` page and a second reliable source: the topic's `more` page if it has one,
otherwise a museum, park service, university or encyclopaedia page found with WebSearch (WebFetch
both). Write `sources.md` in the video folder: every fact you will use, with where it came from.
Note where they disagree.

## 4. Write the script: `voiceover_en.txt`

One section per line, 13 to 16 lines, 25 to 60 words each, 450 to 650 words in all (3 to 4½
minutes, like the Pig War example: 648 words, 4:22; `build.py voice` stops if the video would run
past 5 minutes or under 2, and says how many words to cut or add). Spell every number as it is said ("eighteen fifty-nine", "two thousand one hundred and
forty"). No sound tags like [laugh]: the voice reads them out.

1. **Hook.** Write four or five hooks in a scratch file and score them:
   `python3 .claude/skills/yt-script/hookscore.py hooks.txt`. Use the best, at least 60
   (WORKABLE). What scores: "you" early, a date or number, a stake ("dead", "lose", "never"),
   and an open question at the end ("But how?"). The Pig War's scored 69, but its start ("Before
   you laugh, this is real history.") has been used in every video since: never use it again, and
   never start two videos the same way. Open straight on this story's strangest true fact.
2. "Hello friends, I'm Manoj." then one or two sentences in fresh words that tell the viewer
   what they're in for and that it really happened (never the same words as an earlier video;
   no "In this video, I'll tell you..."; see the Pig War example in `videos/SCRIPT_STYLE.md`).
3. The story in order, told the way Manoj would tell it, with 4 or 5 **punchlines**: a short line
   after a pause that makes the viewer laugh ("Over a pig.", "Happy anniversary.", "It was the
   alcohol."), a turn every 30 to 40 seconds, and his own reaction about once a minute.
4. Answer the hook's question near the end ("So who won? ...").
5. Last line: a question about this story for the comments, in fresh words each week, asking for
   their own funny true story or their side ("Would you have shot the pig? Tell me in the
   comments."). The sources are in the description; the voice doesn't have to say so.

Before voicing, check the script against the list at the end of `videos/SCRIPT_STYLE.md`.

**Direct the voice.** Start every line with the emotion it should be said in, like a director's
note: `[excited]` (the hook, big reveals), `[mysterious]` (a build-up, "but then..."), `[funny]`
(jokes and punchlines), `[shocked]` (twists, crazy numbers), `[serious]` (armies, danger),
`[warm]` (the greeting, calm moments, the comments line). The owner's ElevenLabs voice acts each tag
(eleven.py turns it into the model's own audio tag), and the script's rhythm and punctuation carry the
rest. Tags are never read out: the listening test fails a piece that says one. Change the emotion where
the story's feeling changes, not every line.

**The owner's own words.** If the topic in topics.json has a `my_take`, add it as its own line
just before the comments line, exactly as written there, starting with `[mytake]`:
`[mytake] This war was shorter than my tea break. ...`. That line is the owner's real recording,
not the AI voice. Give it its own board (the funniest picture again with a big "MY TAKE" stamp and
a few of its words), in a `warm` or `playful` mood, without `D.punch` (the music stays under it).
Put any numbers it says in `caption_replace.json`.

Also write:
- `hooks.txt`: two hook lines, one for each Short, each scored 55 or more, each about its Short's
  part of the story.
- `names.txt`: the names in the script, one per line (people, places), so the listening test
  accepts other spellings of them.
- `caption_replace.json`: `[["eighteen fifty-nine", "1859"], ["ten dollars", "$10"], ...]` so the
  captions show numbers as digits. Phrases must match the script's words exactly.

## 5. Voice

```bash
python3 videos/teabreak/build.py voice "$KURAL_WORK/SLUG"
```

It voices each line in the owner's voice (with `voice_only` on in config.json, the model takes only the
sound of his voice and speaks in its own livelier rhythm; his old sample is a flat bank announcement)
and listens to it with Whisper without the script; any word that is not
clear fails the line, and it tries six seeds. If it stops with "NOT CLEAR", reword the lines it
names the way a person would say them (more common words, a hard name said once less, a tiny first
word like "He" or "A" joined to the sentence before) and run it again; pieces that passed are kept.
Don't chop lines into short sentences to make them pass: that is what makes a script sound like a
computer. After three rewordings, stop and report. About 30-50 minutes.
Run nothing else heavy while it works (another voice job, a video render): two such jobs on the
container's 4 cores each run about ten times slower.

## 6. Pictures: `images.json`, then `build.py images`

`{"characters": "...", "images": [{"name": "p01", "seed": 11, "prompt": "..."}, ...]}`, about
one picture per 10 seconds of voice (20 to 24). `characters` says exactly how each person,
animal and thing looks (clothes, hair, colours), so every picture draws them the same way. The
channel style (cream paper, ink outlines, the top third left empty for words, no text) is added
by build.py. Each prompt: who is where (left / middle / right), what they are doing, their faces;
whoever is described in `characters` tends to appear in every picture, so end each prompt with
"No pig, no animals." (or "No people", "no farmers") for anyone who must not be there, such as an
animal after it has died. No flags, no blood, no gore: a shot
or a battle is shown before or after, never the wound. The last picture is the tea table with a
cup and phone; `end.png` (the channel's end card) is added for you.

```bash
python3 videos/teabreak/build.py images "$KURAL_WORK/SLUG"
```

Look at every picture (make contact sheets with ffmpeg and open them with Read). Redo any with
extra limbs or doubled objects, a missing main subject, writing, a character who should not be
there, or anything that contradicts the story: delete the png, change its seed or sharpen its
prompt, and run the step again (finished pictures are kept). Cloudflare's free allowance is
10,000 neurons a day, about 70 pictures (a picture the safety filter blocks costs too, and is
retried with another seed). If the step stops with "the free daily quota is used up", run it
again every 10 minutes: pictures made the day before stop counting about 24 hours after they
were made.

## 7. Boards: `scenes.js`, then `build.py stills`

Copy the example's `scenes.js` and change the boards. One `scene(time, 'pNN', () => {...})` per
picture, timed with `c(section, 'words')` (the words must be in that line of the script).
Handwriting, stamps and calendars go in the empty top third (y up to about 300; the board is
1920x1080). `D.punch(c(n, 'words'))` before each punchline's big words: the music stops just
before it and comes back after. Keep `D.tail = 3` and the end card scene.

**Direct the music like a film** (see the block at the top of the example's `scenes.js`). The
background music follows the story's feeling, so mark every change of mood with
`D.mood(time, 'mood')` (doodle/score.py composes a new piece for each stretch and fades between
them):

| Mood | When |
| --- | --- |
| `curious` | the hook's question, a puzzle, "who decides?" |
| `warm` | "Hello friends", a deal or a calm moment, the comments line and end card |
| `playful` | jokes, arguments, haggling, silly situations, parties |
| `sneaky` | someone sneaking, plotting or planning, an animal up to mischief |
| `suspense` | a threat, a decision hanging, "but then..." |
| `dramatic` | armies, warships, battles, big numbers of soldiers or guns |
| `triumphant` | a win, a ruling, a happy ending |
| `sad` | a loss, told with a wink ("the only casualty was the pig") |
| `silence` | a deliberate stop before a big reveal |

Give each mood at least 8 seconds (shorter ones are folded into the one before), change it where
the story turns rather than every line, and use 5 to 8 moods in a video. After the best
punchlines, play a sting: `D.sting(D.cueEnd(n, 'last words'), 'name')`: `rimshot` for a joke,
`wahwah` (sad trombone) for a let-down, `tada` for a happy surprise, `hit` for a dramatic number.
About one sting every 40 seconds, never the same one twice in a row. To hear a change without
drawing the video again: `python3 videos/teabreak/build.py sound "$KURAL_WORK/SLUG"`.

```bash
python3 videos/teabreak/build.py stills "$KURAL_WORK/SLUG"
```

Open every `stills/sheet_N.png`. Fix words that cover faces or each other, run off the board, or
are hard to read, and run it again until they are clean.

## 8. Video, thumbnail and Shorts

`thumbnail.js`: the funniest picture, at most four big words, and the year in a stamp (see the
example). Then:

```bash
python3 videos/teabreak/build.py video "$KURAL_WORK/SLUG"
```

`shorts.json`: two Shorts, each 35 to 55 seconds of the long video that makes sense on its own
(a setup and its punchline), found in `timing.json` (section offsets plus word times):

```json
[{"title": "THE PIG WAR (1859)", "subtitle": "One pig, two countries", "hook": 1,
  "segments": [{"from": 41.2, "to": 79.9}]}, ...]
```

`from` starts on a word's `t0` and `to` ends just after a word's `t1` (a punchline). Then:

```bash
python3 videos/teabreak/build.py shorts "$KURAL_WORK/SLUG"
```

(No English Shorts or English TikTok version since 27 Nov 2026: skip `build.py shorts` and `build.py tiktok`. The
3 Tamil parts in step 9b are the Shorts.)

Watch for problems: open a few frames of each output (`ffmpeg -ss T -i out/X.mp4 -frames:v 1
f.png`) and check the lengths with ffprobe (long video 2-5 minutes; Shorts under 60 seconds).

Before uploading, every video that goes up (the Tamil long video and its 3 parts in 9b) must pass `python3 videos/doodle/clarity.py <video> ...` (CLEAR on every line): the owner's rule, 22 Nov 2026, "my video
have good voice and crystal clear". UNCLEAR means the voice is muddy or the loudness is off: fix it (mix.py's
VOICE_POLISH must be on) and never upload it.

## 9. Upload

`meta.json`:
- `title`: under 60 characters, the story's name people search for, then the hook ("The Pig War:
  When One Pig Nearly Started a War (1859)"). Score options with
  `python3 .claude/skills/yt-package/title.py titles.txt`.
  The title must contain the topic's `match` words from topics.json (the name people search for,
  such as "Anglo-Zanzibar War"): a catchy title without the name ("The Shortest War Ever") is not
  found by search.
- `description`: two sentences saying what happened, then `Sources:` (both links), `Chapters:`
  (from `timing.json` section offsets: the first at 0:00, at least 3, each at least 10 seconds
  long), a short paragraph of the story with the main names and numbers, and "Do you know a funny
  true story like this? Tell me in the comments." (build.py adds the AI note.)
- `tags`: 10 to 12, from what people search ("pig war", "pig war 1859", "funny history", ...).
- `long_at`, `shorts_at`: from next.py.
- `shorts`: a title (under 60 characters, ending in "#shorts") and a two-line description for each
  (build.py adds "Watch the full story: <link>" and upload.py fills in the long video's link, so do
  not write a link yourself).
- `tiktok`: `title` (the story and year in capitals, "THE PIG WAR (1859)"), `subtitle` (at most
  five words, "One pig. Two countries."), and `caption`: one or two sentences that tease the story,
  an emoji, and 5 or 6 hashtags (#history #funnyhistory #truestory, the story's own, #learnontiktok).

**Do not upload the English video** (Tamil only since 27 Nov 2026): skip `build.py upload` and `upload.py` for
the English files. Write `meta.json` anyway (title, description and sources in English): its title and description
become the English title and description of the Tamil long video (`meta_ta.json` "localizations", step 9b), and its
sources and chapters are checked against the Tamil one. In `meta_ta.json` the chapter names are in Tamil (the owner,
23 Dec 2026: "language now fully to tamil" for his videos), with the same times.

build.py, tamil.py and tamil_shorts.py write `"meta": "tea-break"` in the upload defaults, so every
video uploaded is also queued for the Tea Break Facebook Page and Instagram (`videos/meta/README.md`) and a
scheduled `meta.py run` posts it there at its YouTube time. A queueing warning does not stop the run; report it.

Everything goes up private, with YouTube's AI-content label, and goes public by itself at its
time, so the owner can watch it in YouTube Studio first. The channel has three playlists (config.json
`playlists`; the owner, 27 Nov 2026: "i only need 2 playlist", then "new playlist" for finance): every
history video, English and Tamil, full video and Shorts, goes to "history" ("Funny True History |
வேடிக்கையான உண்மை வரலாறு"); the office Shorts and the finance (Money Tea Talks) Shorts have their own.
Never make another playlist without the owner's yes. `python3 playlists.py sync` lists any video in
the wrong one. A custom thumbnail fails with 403 until
the channel's phone number is verified; that is not an error to fix, just report it.

## 9b. Tamil: the same story in Tamil, and its Shorts as 3 parts

Tamil does better than English on this channel (21 Nov 2026: Tamil Shorts 560 to 1,355 views, English 139 to 1,211;
Tamil full videos beat English ones too), so every story also goes out in Tamil on the same channel. Read the
docstrings of `videos/teabreak/tamil.py` and `videos/teabreak/tamil_shorts.py` once. Write in
`$KURAL_WORK/SLUG/tamil/`:

- `voiceover_ta.txt`: one line for each line of `voiceover_en.txt`, the same emotion tags, in spoken Tamil the way
  Manoj tells a friend (names stay names; numbers in words, with their digits in `caption_replace_ta.json`). Keep
  each line about as short as the English one: it must fit the English line's time (tamil.py speeds a line up by at
  most 1.15 times and stops if it would need more).
- `onscreen_ta.json`: the Tamil for every text on the boards (scenes.js write, big, stamp and calendar texts).
- `thumbnail_ta.js` (like `thumbnail.js`, Tamil words) and `meta_ta.json`: `{"title": "<Tamil title> | <English
  name> (<year>) | Tea Break தமிழ்", "description", "tags", "publish_at": next.py's long_at, "localizations":
  {"en": {"title": meta.json title, "description": meta.json description}}}` (the Saturday 18:00 slot the English video
  used to take; the English title and description are what viewers whose YouTube is in English see).
- `shorts_ta.json`: `{"title": "<the story and year in Tamil>", "shorts": [], "parts": [three of {"yt_title":
  "<a Tamil hook> | பகுதி K/3 #shorts", "yt_text": "<one or two Tamil lines>", "publish_at": ...}]}`. Part 1 the
  day after the long videos, parts 2 and 3 the two days after that, all at 20:00 India time (14:30 UTC).

```bash
python3 videos/teabreak/tamil.py voice "$KURAL_WORK/SLUG"        # checked: every line heard as Tamil
python3 videos/teabreak/tamil.py video "$KURAL_WORK/SLUG"
python3 videos/teabreak/tamil.py upload "$KURAL_WORK/SLUG"
python3 videos/teabreak/tamil_shorts.py parts "$KURAL_WORK/SLUG"
python3 videos/teabreak/tamil_shorts.py parts_upload "$KURAL_WORK/SLUG"
```

**Which sections each part plays** (the owner, 23 Dec 2026; this replaces "the whole story in 3 parts of about a
minute", also where a scheduled task's prompt still says it). **25 to 35 seconds, and the action starts by second 5** (the owner, 23 Dec 2026, after the channel's own retention
numbers: on our 14 most-viewed Tamil Shorts nearly everyone is there at second 5, about 58% at second 12 and 39% at
second 30, and people watch 22-25 seconds however long the Short is).
- Give every part `"sections": [n, ...]` in `shorts_ta.json`: the 2 or 3 voice sections of one strong moment (a setup and
  its punchline), 25 to 35 seconds with the end line, in story order over the three parts. `parts` prints each length.
  The full story is the long video, which every part links to.
- **Never the greeting section** ("வணக்கம் நண்பர்களே, நான் மனோஜ்") in a Short: Great Stink part 1 first had it from
  second 11 to 23, exactly where viewers leave.
- A part's first section opens on the event itself, and something happens by second 5. Plan for this in the script:
  the sections that will open parts start on the action, not on a date, a background or a person's title.
- `"english"` must name a json file with the music settings (`music`, `music_gain`, `music_follows`, `stings`, `data`,
  `background`, as build.py's step_shorts writes them), because no English Shorts are made any more.

The parts are 3 Shorts cut between sentences, each with "பகுதி K/3" under the title and Manoj's
voice at the end: "அடுத்த பகுதி சீக்கிரமே வருது, காத்திருங்க!" after parts 1 and 2 (the owner: "we need to tell
at end like stay tune for next part"), a subscribe-and-comment line after part 3. They replace the two Tamil
moment Shorts. Look at a frame of each part before uploading (title, "பகுதி K/3", Tamil letters joined, the end
line); each part's description links the parts before it and the full Tamil video, and parts_upload then adds
"அடுத்த பகுதி: <link>" to parts 1 and 2. In the report, list the Tamil links and times too.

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

## 10. Report

Send the owner the Tamil long video and its 3 parts with SendUserFile (they may post the parts on TikTok). Then a
few lines: the story, the four Tamil titles with their YouTube links and when each goes public (India time), a
TikTok caption in Tamil in a block to copy (and a reminder to switch on "AI-generated content" under More options
when posting), anything you had to reword or redo, and anything that failed with what the owner needs to do.

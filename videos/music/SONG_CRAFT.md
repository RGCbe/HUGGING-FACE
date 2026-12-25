# Song craft: how a Tamil song is built

What every song run follows (the owner, 26 Nov 2026: study "all elements in the songs", "for our model"). The study
with sources, laid out as a page: https://claude.ai/artifact/9kwFX6kp44Lcr3UoZNMNzt (private to the owner).
`lyrics_check.py` scores lyrics against this file; the skill is `.claude/skills/tamil-song/SKILL.md`.

## The owner's standing wishes (in his words)

| Wish | Date |
|---|---|
| "feel him and his playing in the songs": the song is about the person and what makes them special, with real facts | 25 Nov 2026 |
| "words are crystal clear and understandable, not like the reading or AI script" | 25 Nov 2026 |
| "We need 2 min songs" | 25 Nov 2026 |
| Background music "unique one like a rapkuthu"; he picked sample D (rap-kuthu, 100 BPM) | 25-26 Nov 2026 |
| ~~"use my voice only"~~ replaced: "I do not want songs in my voice. I do not like it" (translated from Tamil) | 26 Nov, changed 24 Dec 2026 |
| Six lyrics tried on 24 Dec; the words still lack the feel of a song, and he cannot say what is missing: study a song he loves before writing another | 24 Dec 2026 |
| "I want like songs": sung with a melody, never spoken or read | 26 Nov 2026 |

## The parts, in order

A Tamil film song borrows its form from the Carnatic kriti: pallavi, anupallavi, charanam. Since the Ilaiyaraaja era
most film songs have two charanams with instrumental preludes and interludes between them (older songs had three).
For a 2-minute song keep one charanam and one interlude.

| Part | What it does | Length (100 BPM, bar = 2.4 s) |
|---|---|---|
| தொகையறா thogaiyara | Slow, free-rhythm verse before the song, no drums (like the Carnatic viruttam); sets the feeling, then the drums hit | 2-4 short lines, ~12 s |
| முன்னிசை prelude | Instrumental opening with the signature riff | 4 bars |
| பல்லவி pallavi | The hook and the title line; 2-4 easy lines; comes back after every part; singable after one listen | 8 bars (2 a line) |
| அனுபல்லவி anupallavi | "Next to the pallavi": 2-4 lines that climb higher, then land back on the pallavi (optional) | 4 bars |
| இடையிசை interlude | Instrumental break; in kuthu the dance break with call-and-response and crowd shouts | 4 bars |
| சரணம் charanam | The story; every charanam has the same tune; its last line leads back into the pallavi; in rap-kuthu it is rapped | 8 bars (1 a rap line) |
| கூட்டுக்குரல் gang | The crowd answers the lead: "ஹே!", the name, the last word of a line | in brackets in the lyrics |
| சங்கதி sangathi | A repeated line changes its melody a little each time | the last pallavi |
| முடிவு ending | The pallavi a key higher, a final shout or held note, one last hit | ~8 s |

The 2-minute map: thogaiyara 0:00, prelude 0:12, pallavi 0:22, anupallavi 0:41, half pallavi 0:51, interlude 1:00,
charanam 1:10, pallavi (key up) 1:29, ending 1:48-1:56. The hook must be heard by about 0:25.

## Word craft

- **மெட்டு metu first.** In Tamil cinema the composer usually makes the tune and the lyricist writes to it
  (Vairamuthu wrote almost all of his 8,000-odd songs to a tune). The composer shows the syllable pattern with
  **தத்தகாரம் tatthakaram** ("தன னா தன னா").
- **சந்தம் santham.** Long and short syllables sit on the beat; this is what makes words sung, not read. A sung line
  is at most 14 syllables (2 bars at 100 BPM); a rapped line at most 20 (1 bar). Our first song had 12 lines over 14
  and the owner could not follow the words.
- **மோனை monai**: the same first letter: "**வை**பவ் **வ**ந்தா **வெ**றித்தனம்", "**ப**ந்து **ப**றக்குது".
- **எதுகை etukai**: the same second letter in a couplet: "அ**டி**ச்சா சிக்ஸ் தான் / மு**டி**ச்சா மேட்ச் தான்".
- **இயைபு iyaibu**: the same ending: "வயசு தான் **டா** / சிங்கம் **டா**".
- Spoken, everyday Tamil, the way fans talk (சிக்ஸ், பவுலர், ஸ்டாண்டு), never essay Tamil (ஆகிறது, இருக்கின்றன,
  மேலும்). One idea per line. The hook word repeated at least four times. Gang answers in brackets.
- The person's real story and moves, checked in two sources (for Vaibhav: Samastipur, six off his first IPL ball, a
  35-ball hundred at 14; ESPNcricinfo, Sky Sports). A claim from the owner's message is marked as his.

## The beat

Kuthu is led by percussion: parai, thavil and urumi figures layered on each other, clipped accents, hand claps, a
strong downbeat; since the 2000s with big drops and crowd shouts. Rap-kuthu puts 808 bass and hip-hop drums under the
same folk drums: the pallavi is sung (each syllable has room, the last vowel is held), the charanam rapped (two or three
syllables a half-beat, the stressed word on the beat).

## How a song is made, and the step we lack

1. Situation (the story and the feeling). 2. Metu and tatthakaram. 3. Lyrics to the metu. 4. Guide track.
5. **The singer**: several takes, the best phrases joined. 6. Arrangement (interludes, gang, key change).
7. Mix and master (-14 LUFS, true peak -1 dB).

Steps 1-4, 6 and 7 are automatic here. Step 5 in the owner's own voice, sung and clear, is not solved yet. What was
measured (faster-whisper medium, share of the lyric letters heard; sample D = rap-kuthu, verse + chorus, 45 s):

| How the vocal was made | Words heard | The owner |
|---|---|---|
| ACE-Step singer, Tamil script, 128 BPM (sample A) | 37% | - |
| ACE-Step singer, romanised Tamil, 128 BPM (B) | 57% | - |
| ACE-Step singer, Tamil script, 100 BPM (C) | 71% | - |
| ACE-Step singer, romanised Tamil, 100 BPM (D) | 49% | likes the music, "the words I can't understand" |
| Any of these re-voiced by Seed-VC from 15 s of his speech | 0-12% | - |
| The same re-voiced by ElevenLabs' voice changer | 0% | - |
| His ElevenLabs voice speaking each line on the beat, gang of his takes (rap.py) | 84-86% | "voices are good", "like he speaks or reading" |
| His ElevenLabs voice asked to sing, tuned to the key (rap.py, sing) | 74% | still not a song |

These numbers were measured with whisper's no-speech filters on, which throw sung lines away; the low re-voiced scores
are partly that. With the filters off (song.py check, from 26 Nov 2026), the full v3 song (`vaibhav/guide_v3.json`,
one SOLO AI singer, no gang, Tamil script, 100 BPM, 4 seeds; take 11 the clearest):

| Take 11 vocal | Words heard | Sounds like his real voice (CAMPPlus cosine) |
|---|---|---|
| ACE-Step solo singer | 53% | 0.30 |
| Re-voiced by Seed-VC, zero-shot from 15 s of his real speech | 52% | 0.73 |
| Re-voiced by Seed-VC fine-tuned on 74 s of his real speech, 200 steps (`/learn`) | 41% | 0.71 |
| (his ElevenLabs clone, for comparison) | - | 0.37 |

So the automatic route that meets "sung" and "his voice only": a SOLO AI guide singer (no gang: a crowd cannot be
re-voiced), re-voiced zero-shot from his real speech, and every other voice made from his re-voiced take (doubles, and
a crowd of him in the hook: `song.py mix` with `"doubles": true` and `"orig_under": 0`). The fine-tuned model is not
better yet; more of his real speech (a few minutes of talking, no singing) may change that.
Earlier, still true: a slower beat (100 BPM) and short lines help the AI singer most; text-to-speech is clear but is
not singing. A real sung take in his voice is what step 5 needs:
his own singing (best), Suno Voices (his app; his voice data goes to Suno, which reportedly may train on it; check
their privacy terms with him first), or a singing model trained on 10-30 minutes of his singing.

## What made v4 the clearest (26 Nov 2026)

| Step | Words heard on his vocal | On the full mix |
|---|---|---|
| v3: 22 s intro, rapped verse; the take ran out before the last pallavi | 62% | 7-13% |
| v3 + Mel-Band RoFormer separation (no AI voice left in the beat) | 64% | 32% |
| v4: 6 s intro, SUNG verse, 130 s, best of 6 takes (71% for the AI singer) | 65% | 57% |
| v4 + 4 weak lines re-sung (`fixlines.py`, spliced) | **68%** | **63%** |

- Ask for a short intro and give the lyrics the time they need: check that the last pallavi and the ending are sung.
- Sing the verse: the rapped Tamil verse was the least clear part (6-19% of its words heard; sung lines 45-80%).
- Separate with Mel-Band RoFormer (`"separator": "melroformer"`): HDemucs leaves the AI singer's voice in the beat,
  where it sings the same words a little off under his and smears them.
- Re-sing weak lines by splicing only the re-sung stretch: keeping the whole re-encoded song after each punch-in wore
  it down (12 punch-ins: his vocal fell to 17%).
- The AI singer is now the limit: re-singing adds a few points per line; a line it cannot pronounce (பந்து பறக்குது
  வானத்துல, 5-10%) is better rewritten in easier words than re-sung again.

## Eleven Music, for when the music Space is paused (24 Dec 2026)

`eleven_song.py` with `music_v2_5` made "டீ டீ டீ" (`tea-tea-tea/plan.json`, 41 s, about 600 credits a take, at most 2
calls at once). Its AI singer was the clearest so far: nearly every line heard on the separated vocal (large-v3).
The first take was the best of four; always hear them all.

His voice: ElevenLabs' voice changer on the separated vocal kept 67% of the words but lost the tune (29% of the notes
within a semitone, a rough measure). Putting the guide's pitch on that voice with WORLD (pyworld: his timbre, the
song's notes) brought it to 78%. Whether it sounds like him, and like singing, is for the owner's ears.

## Words to a beat (24 Dec 2026, the owner: "the idea is good, but the words did not come out right as a song")

Tamil film lyricists mostly write to a finished tune, and the metre (sandham) comes first: Vivek says so of himself, and
that about 7,960 of Vairamuthu's 8,000 songs were written that way (Silverscreen interview, 2016). Sandham verse counts a
short syllable as 1 and a long or closed one as 2, a short one at the line's end as 2, and every foot in a line has the
same count (Bharathidasan France's lessons). `metre.py` counts this.

- "டீ டீ டீ" had lines from 6 to 20 beats, so the singer had to rush some and stretch others.
- "டீ வந்தாச்சு" (`tea-tea-tea/song2.json`) keeps every line of a part within 2 beats: verse lines are all "- . - - / - -"
  shapes of 13 or 14. The same maker, asked the same way, then sang every line so that the listening check heard it.
- One story in the whole song, the same word position for the joke in every line ("... வந்தா ...", "... கேட்டா ..."), one
  word with two meanings (கேட்டா: asked / heard), and a last chorus that turns the first one over.
- Even beats are not enough: the owner rejected "டீ வந்தாச்சு" too ("you still don't know how to write a song"). Both tea
  songs were lists of jokes. Before the first line, settle who is singing, to whom, and what they feel; then one story
  that moves and turns (`christmas/`: a grown son who sees that his father was the Santa; a Santa who arrives in Chennai
  to give and is given a meal), with things you can see (the tear in the shirt), and a last chorus that changes the first.
- "A song must not sound like AI wrote it" (the owner, 24 Dec 2026). What gave it away in the first Christmas pair, and
  was cut: lines that explain the feeling ("I understood your love"), a tidy moral at the end, a last chorus that mirrors
  the first word for word. Instead: one small real thing carries the story (a Burma Bazaar price sticker left on
  "Santa's" toy car; the grown son now peels one off and hears his father's cough), people talk as they talk (a
  watchman asking Santa for the OTP), and the song stops before anyone explains it.
- `music_v2_5` sang both so that a second listener (ElevenLabs Scribe) wrote down nearly every line right. Words ending
  in a vowel followed by a vowel ("அப்பா ஆனேன்") melted together: avoid them.

## His voice without the music Space (24 Dec 2026)

Seed-VC, the Space's own `/voice` code, runs on this machine's CPU: 72 s of singing took 12.5 minutes at 12 steps, after
3-4 minutes for the Mel-Band RoFormer separation. "எங்க வீட்டு சாண்டா", from an Eleven Music guide at 0 semitones:

| | AI singer | In his voice |
|---|---|---|
| Lyric lines heard (Scribe, average) | 94% | 94% |
| Notes kept, within a semitone | - | 98% |
| Like his real speech (CAMPPlus cosine) | 0.19 | 0.75 |

The best so far on all three. What was different: a slow song, a guide close to his own range (not an octave above),
one singer with a sparse band, and a clean separation. `voice_cpu.py` holds the code and how to run it.

## "It sounds like an AI singing, not a real human" (the owner, 24 Dec 2026)

- Our own request made it worse, we think: "each word pronounced slowly, fully and separately, consonants crisp" is how
  a machine sings. Ask for a person: how old, how close to the microphone, breath, slides between notes, a little
  behind the beat, vibrato only at the end of long notes.
- Write lyrics the way they are spoken, not spelled: செவப்பு சட்ட இல்லயே, not சிவப்புச் சட்டை இல்லையே.
- Six 33-second tests of the same lines (`music_v2_5` and `music_v2`): Tamil script 88-93% of the words heard, romanised
  Tamil 81%, so keep Tamil script. Measured pitch drift, slides and breaths moved only a little with the wording of the
  request (13 to 14-19 cents off the grid; his real speech 25), so the request alone may not be enough. He picked the sample with one male
  voice and one guitar, "home recording" ("I like 4"): the full song is `christmas/appa-santa.plan.json`.
- No independent test of Tamil singing across Suno, Eleven Music and Udio was found; seller pages only.

"""Builds f-rank/ep05/episode.json: Episode 5, "The Second Recipe"."""
import json

ARJUN = ("1boy, male focus, solo, young man, dark-skinned male, dark skin, brown skin, short black hair, messy hair, "
         "brown eyes, white kurta, red sash, red string bracelet")
VIKTOR = "1boy, male focus, solo, adult, tall, blonde hair, short hair, slicked back hair, blue eyes, silver armor, black cape"
MEERA = ("1girl, solo, young woman, dark-skinned female, brown skin, long black hair, single braid over shoulder, "
         "brown eyes, white robe, gold trim, holding staff with crystal, healer")
PAATI = ("1girl, solo, elderly woman, old woman, grandmother, about 70 years old, wrinkled face, deep wrinkles, "
         "grey hair in a bun, white cotton sari covering her body down to her feet, wooden walking stick")
LIEUT = ("1boy, solo, adult man in a black suit and black sunglasses, slicked back black hair, red lotus pin on his "
         "chest, black tie")
GOONS = "several big men in red armor with red lotus symbols on their chests"
BOSS = "1girl, solo, woman seen from behind, long black hair in a low bun, red blazer, red lotus earrings"

L, P, S = (1216, 832), (832, 1216), (1024, 1024)
# Paati alone, cropped from ep03 p29 (the full panel brought its night lanterns and a second old face into ep05)
PAATI_REF = "../ref/paati.jpg"
# close-ups and upper-body shots: no walking stick in the words (the p04 close-up got two)
PAATI_FACE = ("1girl, solo, elderly woman, old woman, grandmother, about 70 years old, wrinkled face, deep wrinkles, "
              "grey hair in a bun, white cotton sari")
NEG_PAATI = "bare legs, knees, thighs, glasses, extra people, multiple girls, young woman, night, lantern"
LIEUT_REF = "../ep03/out/img/p12.png"


def panel(name, prompt, size, before=None, after=None, bubbles=None, sfx=None, status=None, ref=None, ref_scale=None,
          gap=None, seed=7, negative=None):
    p = {"name": name, "prompt": prompt, "seed": seed, "w": size[0], "h": size[1]}
    if negative:
        p["negative"] = negative
    if ref:
        p["ref"], p["ref_scale"] = ref, ref_scale or 0.5
    for key, val in (("before", before), ("after", after), ("bubbles", bubbles), ("sfx", sfx), ("status", status),
                     ("gap", gap)):
        if val:
            p[key] = val
    return p


def nar(*texts):
    return [{"text": t} for t in texts]


def b(text, x, y, w, to=None, kind=None, size=None):
    d = {"text": text, "x": x, "y": y, "w": w}
    if to:
        d["to"] = to
    if kind:
        d["kind"] = kind
    if size:
        d["size"] = size
    return d


def fx(text, x, y, size=110, rotate=0, color=None):
    d = {"text": text, "x": x, "y": y, "size": size, "rotate": rotate}
    if color:
        d["color"] = color
    return d


LEFT, RIGHT = (0.24, 0.12), (0.76, 0.12)
YOUNG_QUEEN = ("old faded sepia photograph, a young woman in a white sari holding a steel tea kettle, smiling, standing "
               "next to a little girl with long black hair and a red ribbon holding a small steel cup, worn photo edges")
eps = [
    # p01 failed twice with a queue in it (the model drew a market, never the closed stall): the stall alone now,
    # and the queue waits in p02. No take drew the padlocked shutter; seed 31 is the stall empty and cold, which the
    # narration carries
    panel("p01", "no humans, scenery, close-up of a small roadside tea stall closed for the day, grey metal rolling "
          "shutter pulled all the way down, a big padlock on the shutter, small steel cups stacked upside down on a "
          "wooden counter, a cold clay stove, street, soft morning light", L,
          negative="people, 1boy, 1girl, crowd, portal, vortex, door in wall, sign, text, signboard, night, lantern",
          before=nar("The next morning."), after=nar("For the first time, the tea stall did not open."), seed=31),
    panel("p02", "several hunters in armor standing in a line in a street, disappointed, comedy, one big man holding an "
          "empty small steel cup, sweatdrops, morning, upper body", L,
          bubbles=[b("CLOSED?!", *LEFT, 0.2, [0.36, 0.34], size=30),
                   b("But I have a dungeon at nine!", *RIGHT, 0.3, [0.66, 0.36], size=24)]),
    panel("p03", "duo, 1boy, 1girl, an old grandmother with deep wrinkles and grey hair in a bun in a white sari, and a "
          "dark-skinned young man with short messy black hair in a white kurta with a red sash, crouching side by side "
          "at a small clay stove, two small steel pots on the fire, tiny courtyard, morning sunlight, steam, from the "
          "side", L, negative="solo, grey-haired boy, night, lantern", before=nar("Behind the stall..."),
          bubbles=[b("Two pots, beta. Two recipes.", 0.17, 0.09, 0.28, [0.3, 0.19])], seed=23),
    panel("p04", f"{PAATI_FACE}, close-up, face focus, serious, index finger raised, steam, daytime, soft morning light",
          S, ref=PAATI_REF, ref_scale=0.5, negative=NEG_PAATI + ", walking stick",
          bubbles=[b("The first recipe pours YOUR life into the glass. Strong. But it empties you.", *LEFT, 0.38,
                     [0.39, 0.2], size=22)], seed=23),  # finish_panels.py cuts 100 px off the left
    panel("p05", f"{ARJUN}, curious, leaning forward, eager, morning light, upper body", S,
          ref="../ref/arjun_face.jpg", ref_scale=0.55,
          bubbles=[b("And the second one?", *RIGHT, 0.28, [0.58, 0.2])]),
    panel("p06", f"{PAATI_FACE}, holding up a single tiny green cardamom pod between two fingers, gentle smile, "
          "daytime, soft morning light, upper body", S, ref=PAATI_REF, ref_scale=0.5,
          negative=NEG_PAATI + ", leaf, walking stick",
          bubbles=[b("The second one gives nothing. It wakes up the fire that's already inside them.", *LEFT, 0.38,
                     [0.45, 0.14], size=22)], seed=11),
    panel("p07", f"{ARJUN}, thoughtful, hand on his chin, looking at a steaming steel pot, morning, upper body", S,
          ref="../ref/arjun_face.jpg", ref_scale=0.55,
          bubbles=[b("...Inside them?", *RIGHT, 0.26, [0.58, 0.3], "thought")]),
    panel("p08", f"{ARJUN}, panicking, a steel pot on a small clay stove boiling over wildly, white foam spilling "
          "everywhere, comedy, motion lines, morning", L, ref="../ref/arjun.jpg", ref_scale=0.4,
          before=nar("Attempt one."), sfx=[fx("BLUB BLUB BLUB", 0.74, 0.16, 84, 6)]),
    panel("p09", f"{VIKTOR}, sitting on a small wooden stool, holding a small steel cup, hiccupping, cheeks puffed, "
          "comedy, sweatdrop, a tray of empty steel cups beside him, morning", S, ref="../ref/viktor.jpg",
          ref_scale=0.5, before=nar("Attempt six. Volunteer: Viktor Hale."),
          sfx=[fx("HIC!", 0.82, 0.78, 100, 8)],
          bubbles=[b("Why... do I smell... flowers?", *LEFT, 0.3, [0.42, 0.32])]),
    panel("p10", f"{VIKTOR}, his blonde hair standing straight up, crackling sparks of static electricity around his "
          "head, shocked face, comedy, morning, upper body", S, ref="../ref/viktor.jpg", ref_scale=0.45,
          before=nar("Attempt nineteen."), sfx=[fx("bzzt", 0.82, 0.8, 90, -6)]),
    panel("p11", f"{MEERA}, laughing, covering her mouth with one hand, holding her staff, morning light, upper body",
          S, ref="../ref/meera.jpg", ref_scale=0.5,
          bubbles=[b("Should I heal that... or film it?", *RIGHT, 0.3, [0.58, 0.3])]),
    panel("p12", f"{ARJUN}, sitting on the ground, head in his hands, frustrated, tired, a steel pot beside him, "
          "morning", S, ref="../ref/arjun_face.jpg", ref_scale=0.5,
          bubbles=[b("I can't do it, Paati. The first recipe was easy!", *LEFT, 0.34, [0.42, 0.2], size=24)]),
    panel("p13", f"{PAATI_FACE}, upper body, kind smile, daytime, warm morning light, plain courtyard wall", S,
          ref=PAATI_REF, ref_scale=0.5, negative=NEG_PAATI,
          bubbles=[b("The first was easy because it was about you. This one is about them.", *RIGHT, 0.36,
                     [0.56, 0.3], size=22)], seed=11),
    panel("p14", f"{PAATI_FACE}, close-up, face focus, wise smile, index finger touching her ear, daytime, soft light",
          S, ref=PAATI_REF, ref_scale=0.55, negative=NEG_PAATI + ", walking stick",
          bubbles=[b("Don't push into the pot, beta. Listen to who you're making it for.", *LEFT, 0.36, [0.4, 0.2],
                     size=22)], seed=23),  # finish_panels.py cuts 90 px off the left
    panel("p15", f"{ARJUN}, both eyes closed, calm, stirring a steel pot with a ladle, soft steam swirling, faint warm "
          "glow, quiet, peaceful, upper body", L, ref="../ref/arjun_face.jpg", ref_scale=0.45,
          negative="wink, one eye closed", before=nar("Attempt twenty."),
          bubbles=[b("Viktor. Loud. Scared of looking weak. Hasn't slept since the live stream.", 0.76, 0.2, 0.36,
                     [0.56, 0.5], "thought", size=22)], seed=11),
    panel("p16", "close-up of a dark-skinned young man's hands pouring tea from a steel pot into a small steel cup on a "
          "wooden table, a long thin stream of tea, steam, warm light, gentle, red string bracelet", S,
          negative="big pot, cauldron, pale skin",
          bubbles=[b("For you, Viktor. Less sugar.", *RIGHT, 0.3, [0.5, 0.22])], seed=23),
    panel("p17", f"{VIKTOR}, drinking from a small steel cup, a soft blue glow rising from his chest, surprised, eyes "
          "wide, morning light", P, ref="../ref/viktor.jpg", ref_scale=0.45,
          sfx=[fx("fwoosh...", 0.74, 0.86, 90, -6)]),
    panel("p18", f"{VIKTOR}, looking down at his own open palms, soft blue glow in his hands, amazed, teary eyes, closed "
          "mouth, moved, upper body", S, ref="../ref/viktor.jpg", ref_scale=0.45,
          negative="shouting, open mouth, angry, white fire, extra hands",
          bubbles=[b("This isn't your power...", *LEFT, 0.3, [0.42, 0.15]),
                   b("...It's mine.", 0.78, 0.56, 0.22, [0.68, 0.66], size=26)], seed=23),
    panel("p19", f"{MEERA}, gentle smile, looking at someone off to the side, morning light, upper body", S,
          ref="../ref/meera_face.jpg", ref_scale=0.55,
          bubbles=[b("And you, Arjun? How do you feel?", *RIGHT, 0.3, [0.58, 0.2])]),
    panel("p20", f"{ARJUN}, stretching both arms up, energetic, big smile, bright morning light, upper body", S,
          ref="../ref/arjun.jpg", ref_scale=0.5,
          bubbles=[b("...Not tired at all!", *LEFT, 0.28, [0.42, 0.2], size=26)]),
    panel("p21", f"{PAATI_FACE}, upper body, grinning, thumbs up, wink, playful, plain wall, daytime", S, ref=PAATI_REF,
          ref_scale=0.5, negative=NEG_PAATI + ", walking stick",
          bubbles=[b("Costs you nothing. That's the second recipe.", *RIGHT, 0.32, [0.55, 0.18])], seed=11),
    # finish_panels.py cuts 105 px off the left
    panel("p22", "1boy, a dark-skinned young man with short messy black hair in a white kurta with a red sash, lifting "
          "the metal shutter of a small tea stall with both hands, smiling, a long queue of hunters in armor cheering "
          "in front of the stall, street, bright noon sunlight, wide shot", L,
          negative="corridor, hallway, empty street",
          before=nar("Noon."),
          bubbles=[b("Sorry for the wait! New recipe today!", *LEFT, 0.34, [0.48, 0.52], size=24),
                   b("FINALLY!!", 0.86, 0.34, 0.18, [1.0, 0.55], size=26)], seed=23),
    panel("p23", "a big bearded hunter in heavy armor holding a small steel cup of tea, suspicious squint, comedy, "
          "noon, upper body", S,
          bubbles=[b("Same price?", *LEFT, 0.22, [0.38, 0.2]),
                   b("Ten rupees a glass.", 0.8, 0.88, 0.28, [0.98, 0.8], size=24)]),
    panel("p24", "many happy hunters in fantasy and leather armor without helmets, swords on their backs, laughing, "
          "each holding a small steel cup, each person with a soft aura of a different colour, red aura, blue aura, "
          "green aura, purple aura, in front of a small tea stall, crowd, noon", L, ref="out/img/p02.png",
          ref_scale=0.35, negative="school uniform, sailor collar, mask, neon, signboard, text, kanji, creature, "
          "monster, night, helmet",
          after=nar("Every glass glowed a different colour. Their own."), seed=29),
    panel("p25", "scenery, night, a very tall dark glass skyscraper towering over a glowing city, red lights at its "
          "top, ominous, low angle", P, negative="logo, sign, emblem, flame symbol",
          before=nar("That night. Red Lotus Tower."), seed=23),
    panel("p26", f"{BOSS}, sitting at a dark desk, opening a small old wooden box, dark office, red light, "
          "mysterious", L),
    # p27: draw.py makes the scene (photo.json, seed 41); make_photo_panel.py ages it into the photograph panel
    panel("p27", f"holding photo, photo (object), close-up of a hand with red nails holding an {YOUNG_QUEEN}, red "
          "lotus ring, dark desk, red light", S, negative="full color scene, standing woman, teapot on table",
          before=nar("An old photograph.")),
    panel("p28", "close-up of a woman's mouth with red lipstick, a cold small smile, the rest of her face in deep "
          "shadow, red lotus earring, dark, red light, dramatic", L,
          bubbles=[b("Hello again...", *LEFT, 0.26, [0.4, 0.4]),
                   b("...Teacher.", 0.78, 0.6, 0.22, [0.62, 0.62], size=28)]),
    panel("p29", "no humans, giant glowing portal at night, a giant red eye with a slit pupil inside the portal, wide "
          "open, cracks spreading through the air around the portal like broken glass, red lightning, ominous, city "
          "skyline, small tea stall far below", L,
          before=nar("And deep inside the Gate..."), after=nar("...the eye had stopped watching. It was counting."),
          sfx=[fx("KRRRK", 0.84, 0.48, 110, 8, "#ff5a4f")],  # at y 0.14 it sat on the slice_20/21 join
          status=[{"title": "[ WARNING ]", "x": 0.5, "y": 0.82, "w": 0.7, "lines": ["Gate Break in 7 days."]}],
          gap=120),  # keeps the warning box off the slice_20/21 join
    {"name": "end", "card": "To be continued", "h": 360},
]
json.dump(eps, open("episode.json", "w"), indent=1, ensure_ascii=False)
# 2 Dec 2026: the panel check (review_panels.json) failed p01 p03 p04 p13 p14 p18 p21 p22 p24 p27 (major) and noted
# p06 p15 p16 p25 (minor). Each is redrawn in a few seeds into out/takes/ (python draw.py f-rank/ep05/takes.json
# f-rank/ep05/out/takes); the chosen take is copied to out/img/ and its seed written into the panel above.
TAKES = {n: [11, 23, 41] for n in ("p01", "p03", "p18", "p22", "p24", "p27")}
TAKES.update({n: [11, 23] for n in ("p04", "p06", "p13", "p14", "p15", "p16", "p21", "p25")})
# the second check failed p01 (no stall) and p24 (no hunters) again: new prompts, new seeds (round2 -> takes2.json);
# round 2's p24 seed 29 passed, its p01 still showed no closed stall: p01 alone, without the queue (round3)
ROUND = next((a for a in __import__("sys").argv[1:] if a.startswith("round")), "")
if ROUND == "round2":
    TAKES = {"p01": [5, 17, 29], "p24": [5, 17, 29]}
if ROUND == "round3":
    TAKES = {"p01": [3, 13, 31]}
takes = [dict(p, name=f"{p['name']}_s{seed}", seed=seed) for p in eps if p["name"] in TAKES for seed in TAKES[p["name"]]]
json.dump(takes, open(f"takes{ROUND[5:]}.json" if ROUND else "takes.json", "w"), indent=1, ensure_ascii=False)
print(len(takes), "takes")
print(len(eps), "items")

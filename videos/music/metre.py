"""Do the lines of a Tamil lyric sit on the same tune? Counts beats the way Tamil sandham verse does.

    python3 videos/music/metre.py song.json

A short syllable (kuril) is 1; a long one (nedil), or any syllable closed by a consonant (otru), is 2. Lines sung to
the same tune must have (nearly) the same count, and long vowels should fall in the same places. Prints each line's
count and its pattern (. = 1, - = 2) and marks neighbours in a part that differ by more than 2.
"""
import json
import re
import sys

LONG = set("ாீூேைோௌ")
LONG_ALONE = set("ஆஈஊஏஐஓஔ")
PULLI = "\u0bcd"


def syllables(word):
    out, i = [], 0
    while i < len(word):
        c = word[i]
        n = word[i + 1] if i + 1 < len(word) else ""
        if "\u0b95" <= c <= "\u0bb9" and n == PULLI:  # a bare consonant closes the syllable before it
            if out:
                out[-1] = 2
            i += 2
        elif "\u0b85" <= c <= "\u0b94":
            out.append(2 if c in LONG_ALONE else 1)
            i += 1
        elif "\u0b95" <= c <= "\u0bb9":
            sign = "\u0bbe" <= n <= "\u0bcc" if n else False
            # ai is long only at the start of a word; elsewhere it is sung short
            out.append(2 if sign and n in LONG and not (n == "ை" and out) else 1)
            i += 2 if sign else 1
        else:
            i += 1
    return out


def line_pattern(line):
    line = re.sub(r"\(.*?\)", "", line)
    words = [syllables(w) for w in re.findall("[\u0b80-\u0bff]+", line)]
    if words and words[-1] and words[-1][-1] == 1:
        words[-1][-1] = 2  # the last syllable of a line is held
    return words


def main():
    lyrics = json.load(open(sys.argv[1], encoding="utf-8"))["lyrics"]
    bad = 0
    for part in lyrics.strip().split("\n\n"):
        head, *lines = part.strip().split("\n")
        print(head)
        counts = [sum(map(sum, line_pattern(x))) for x in lines]
        for x, n in zip(lines, counts):
            near = sorted(counts)[len(counts) // 2]
            off = abs(n - near) > 2
            bad += off
            print(f"  {n:3d} {'OFF' if off else '   '} {' '.join(''.join('.-'[v - 1] for v in w) for w in line_pattern(x)):42s} {x}")
    print("every line fits its part" if not bad else f"{bad} line(s) do not fit the others in their part")


if __name__ == "__main__":
    main()

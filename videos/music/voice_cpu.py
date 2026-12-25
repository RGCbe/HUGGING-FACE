"""Re-voice a sung vocal with the owner's voice on the CPU, with the music Space's own /voice code (space/app.py).

    python3 -m venv ENV; ENV/bin/pip install --only-binary :all: torch==2.11.0 torchaudio==2.11.0 \
        --index-url https://download.pytorch.org/whl/cpu --extra-index-url https://pypi.org/simple
    ENV/bin/pip install --only-binary :all: transformers==4.57.6 huggingface_hub==0.36.2 einops==0.8.2 \
        soundfile==0.14.0 scipy==1.18.1 librosa==1.0.1 munch==4.0.0 pyyaml==6.0.4 matplotlib==3.11.2 numba==0.68.1
    ENV/bin/python videos/music/voice_cpu.py WORKDIR VOCAL.wav REFERENCE.wav OUT.wav [steps 12] [semitones 0]

VOCAL: one singer, separated cleanly (song.py melroformer_vocals). REFERENCE: 5-25 s of the owner's real speech, from
the private dataset; never commit it or the result. About 10 s of work per second of song at 12 steps on 4 cores.
Same pinned models and safe loading as the Space; nothing is uploaded.
"""
import os
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def prepare(work):
    sys.path.insert(0, HERE)
    from build_space import SEEDVC  # the pinned Seed-VC commit
    code, stub = os.path.join(work, "seedvc"), os.path.join(work, "stub")
    if not os.path.isdir(os.path.join(code, "modules")):
        os.makedirs(code, exist_ok=True)
        for c in (["init", "-q"], ["fetch", "-q", "--depth", "1", SEEDVC[0], SEEDVC[1]], ["checkout", "-q", "FETCH_HEAD"]):
            subprocess.run(["git", "-C", code] + c, check=True)
    shutil.copytree(os.path.join(HERE, "space", "dac"), os.path.join(stub, "dac"), dirs_exist_ok=True)
    with open(os.path.join(stub, "spaces.py"), "w") as f:  # stands in for the ZeroGPU decorator
        f.write("def GPU(*a, **k):\n    return a[0] if a and callable(a[0]) else (lambda f: f)\n")
    with open(os.path.join(stub, "gradio.py"), "w") as f:
        f.write("class Error(Exception):\n    pass\n")
    s = open(os.path.join(HERE, "space", "app.py"), encoding="utf-8").read()
    head = s[:s.index("\ndef ", s.index("all models ready"))]
    a, b = s.index("# ---- /voice ----"), s.index('    path = os.path.join(tempfile.mkdtemp(), "voice.wav")')
    run = os.path.join(work, "run.py")
    with open(run, "w", encoding="utf-8") as f:
        f.write(head + "\n\n" + s[a:b] + "    sf.write(sys.argv[3], np.concatenate(chunks), sr)\n\n\n"
                "voice(sys.argv[1], sys.argv[2], int(sys.argv[4]), 0.7, int(sys.argv[5]))\n")
    return run, stub


def main():
    if len(sys.argv) < 5:
        sys.exit(__doc__)
    work, vocal, ref, out = map(os.path.abspath, sys.argv[1:5])
    steps, semitones = (sys.argv[5:] + ["12", "0"][len(sys.argv) - 5:])[:2]
    run, stub = prepare(work)
    env = {k: v for k, v in os.environ.items() if not any(x in k for x in ("TOKEN", "KEY", "SECRET"))}  # it needs none
    env.update(MUSIC_DEVICE="cpu", MUSIC_SONGS="0", PYTHONPATH=stub)
    subprocess.run([sys.executable, run, vocal, ref, out, steps, semitones], env=env, check=True)


if __name__ == "__main__":
    main()

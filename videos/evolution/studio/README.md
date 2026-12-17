# Evolution Studio: our own 3D pipeline for "கல்லிலிருந்து இன்றுவரை" (from stone to today)

All the code here is ours. Outside engines do only the heavy maths and can be swapped:

| Step | Tool | Why |
|---|---|---|
| Build the scene, the cut, the motion | Blender 5.3.1 (official build, SHA-256 checked), driven only by our script | Free, exact booleans, keyframes |
| Export one flat GLB per frame + camera | `export_frames.py` (ours) | Every object baked in world space, cuts applied |
| Render | Jolteon (wrong-nebula/jolteon, built from source at commit 211fdc4) | About 0.5 s a frame at 1080x1920 on 4 CPU cores (Blender Cycles: about 30 s) |
| Linked motion (gears, pistons, exploded views) | BoneDry 0.2.0 (built from source, serde_json 1.0.157) | Joints and gear ratios; not for simple lifts |
| Heavy or broken meshes only | Hullyeah 0.4.0 | Repairs shapes but rewrites materials; not for our own parts |
| Sound | `sfx.py` (ours) + `videos/doodle/score.py` beat | Nothing for a copyright claim to match |

Read `../MISTAKES.md` before every run.

## The pressure cooker test (17 Dec 2026)

```bash
BL=path/to/blender-5.3.1-linux-x64/blender      # official build, checked against blender-5.3.1.sha256
J=path/to/jolteon/target/release/jolteon
OUT=$HOME/evolution/cooker
# 1. scene + 240 flat frames (41 s)
$BL --background --factory-startup --disable-autoexec --python cooker.py --python export_frames.py -- $OUT none 12 $OUT 1-240
# 2. render (about 2.6 min)
cd $OUT && for f in $(seq 1 240); do python3 make_jolt.py cams_1_240.json $f > s.jolt; $J eval s.jolt --out r_$(printf %04d $f).png; done
# 3. sound
python3 videos/doodle/score.py beat.wav 10 --events ev.json   # ev.json: [{"t":0,"kind":"mood","mood":"beat"}]
python3 sfx.py sfx.wav
```

Then ffmpeg puts the frames, the Tamil captions (MuktaMalar ExtraBold, inside the Shorts safe band 48..888 x 288..1248) and the sound together. Check loudness with ebur128 after encoding: about -14 LUFS, peak under -1 dBFS.

## Security notes

- Blender runs with `--factory-startup --disable-autoexec`: no add-ons, no scripts inside .blend files.
- Jolteon, BoneDry and Hullyeah: no network code, no telemetry; MCP over stdio only. Built from source; never with the `curl | sh` installers.
- BlendRelay is not used: it starts Claude Code with `--dangerously-skip-permissions` by default.
- Videos and frames are never committed: they live outside the repository.

## Motion layer and sound (17 Dec 2026)

- `FX_LAYER=1` when exporting (`cooker.py`): the solid flame cones, steam cones and pressure arrows are left out.
- `vfx.py FRAMES_DIR OUT_DIR`: draws moving flames (flicker, glow, hidden behind the pot), steam (leak, whistle jets,
  steam gathering under the lid as the pressure, rushing to the vent when the weight lifts) and bubbles over Jolteon's
  frames. Our own numpy/OpenCV code, about 0.35 s a frame. It is the look test; once the owner approves the look it
  is to be rewritten in Rust.
- `sfx.py OUT.wav --music beat.wav`: stereo sound to the Sound Director's spotting sheet (17 cues timed to the frame:
  room tone, gas burner, rattle, cut-open slide, boil with rising bubbles, pressure rumble and hiss, whistle that rises,
  flutters and dives, landing at frame 208, flash boil). Final mix about -14 LUFS, peak under -1.5 dBFS.

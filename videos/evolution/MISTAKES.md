# Mistakes log: "கல்லிலிருந்து இன்றுவரை" (from stone to today) 3D series

The owner's rule (17 Dec 2026): "ஒவ்வொரு முறையும் நம்ம மிஸ்டேக்கை ரெக்கார்ட் பண்ணிகிட்டே வா" (record our mistakes every
time). Every run that makes a mistake adds a line here: what went wrong, why, and the fix or the rule that stops it
happening again. Read this file before every run.

| Date | Mistake | Why it happened | Fix / rule from now on |
|---|---|---|---|
| 17 Dec 2026 | Called the six tools from the reel "Python code" in planning talk; four are Rust, one is Python, one is only text. | Assumed without checking. | Check the language and licence of every repo before planning a rewrite. |
| 17 Dec 2026 | First search missed two of the six repos (make-the-film, BlendRelay). | The reel's audio misspelled the names and I searched only the first maker's account. | Search each name separately on the web, not only one owner's account. |
| 17 Dec 2026 | Sculta and BoneDry ship serde_json 1.0.154 with 3 known issues. | The maker's lockfile is old. | Run `cargo update -p serde_json` (now 1.0.157) and an OSV check before every build. |
| 17 Dec 2026 | First test frame was blown out to white. | Area lights of 120-220 W for a 20 cm cooker: light power was sized for a room, not a tabletop. | Tabletop scenes: key about 45 W, rim 30 W, top 12 W, sky 0.25; look at frame 1 before rendering the rest. |
| 17 Dec 2026 | Two render runs looked like they did nothing. | My command filtered Blender's output with grep and hid the real message. | Always save the full log to a file and read its last lines; never filter it away. |
| 17 Dec 2026 | Stove flames showed inside the cooker. | The pot's base (z 0.03 m) sat lower than the flame tips (0.05 m). | Put every object on its real height; check that nothing pokes through another in the cut-open frame. |
| 17 Dec 2026 | Water looked like a strange glass disc. | Full glass-like transmission (1.0) refracts the burner and arrows. | Water in a cut-open view: blue, transmission about 0.35, roughness 0.15. |
| 17 Dec 2026 | The whistle weight was cut in half and floated 22 mm up. | The cutter cut every object, and the lift was not real. | Cut only the body, lid, gasket and water; keep moving parts whole. A real weight lifts a few mm (we use 7 mm). |
| 17 Dec 2026 | Steam came out of the top of the weight, then floated beside it. | Drew the steam where it looks dramatic, not where it really escapes. | Steam leaves from under the weight's rim, sideways. Check real mechanics in two sources before animating (the comments on the top videos punish wrong parts). |
| 17 Dec 2026 | Flames rendered as white cones. | Emission strength 12 burns out to white. | Emission 3-4 keeps the colour. |
| 17 Dec 2026 | One frame took about 44 s at 8 samples. | Exact (slow) booleans rebuilt every frame, no persistent data. | Use the Manifold boolean solver, persistent data and adaptive sampling; time 3 frames before a full render. |
| 17 Dec 2026 | The first caption covered the whistle weight, the one part the clip is about. | Put captions at the top of the safe band without looking where the key part sits. | Look at the frame with the caption on it before rendering; captions go where nothing important is (here the lower safe band, over the plain pot body). |
| 17 Dec 2026 | Picked Blender Cycles for the test without working out the time for a full video: 31 s a frame means about 12 hours for a 60-second Short on this 4-core machine. | Judged only the picture quality, not speed × length. | Before choosing a renderer, multiply seconds per frame by the frames in the real video. Jolteon renders a frame in about 1 s; use it for daily videos and keep Cycles for thumbnails or hero shots. |
| 17 Dec 2026 | First Jolteon render lost the cut-open view, steam, arrows, tile wall and our camera. | Sent it a plain GLB export; Jolteon frames the camera itself and does not read Blender's procedural tile texture. | Drive Jolteon through a .jolt scene with our own camera and materials; check every object made it across before rendering a whole clip. |
| 17 Dec 2026 | Jolteon colour overrides turned the whole cooker blue. | `hero \| mat(..., from="water")` recolours the whole imported model, not one material; the last `mat` wins. | Set each part's colour in Blender (it travels in the GLB); do not override materials on an imported model in Jolteon. |
| 17 Dec 2026 | The clip came out at -16.2 LUFS, then a gain fix pushed the peak to +1.0 dBFS (clipping). | One-pass loudnorm is inaccurate on a 10-second clip, and a gain boost without a real peak limit clips after AAC encoding. | Measure with ebur128 after encoding; raise gain with a limiter at 0.70 (`level=false`) and check that the peak stays under -1 dBFS. |

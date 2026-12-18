"""Export each frame as a flat GLB (every object baked in world space, cuts applied) + the camera per frame."""
import bpy, sys, json, os
a = sys.argv[sys.argv.index("--") + 1:]
out, frames = a[3], a[4]
os.makedirs(out, exist_ok=True)
src = bpy.context.scene
cam = src.camera
target = [o for o in src.objects if o.type == "EMPTY"][0]
if "-" in frames:
    lo, hi = (int(x) for x in frames.split("-")); FR = range(lo, hi + 1)
else:
    FR = [int(x) for x in frames.split(",")]; lo, hi = FR[0], FR[-1]
camlog = {}
for fr in FR:
    src.frame_set(fr)
    dg = bpy.context.evaluated_depsgraph_get()
    tmp = bpy.data.scenes.new("tmp")
    for o in src.objects:
        if o.type != "MESH" or o.hide_render:
            continue
        ev = o.evaluated_get(dg)
        if min(abs(v) for v in ev.matrix_world.to_scale()) < 1e-4:
            continue  # scaled to zero at this frame: not shown
        me = bpy.data.meshes.new_from_object(ev, preserve_all_data_layers=True, depsgraph=dg)
        me.transform(ev.matrix_world)
        n = bpy.data.objects.new(o.name, me)
        tmp.collection.objects.link(n)
    bpy.context.window.scene = tmp
    bpy.ops.export_scene.gltf(filepath=f"{out}/f_{fr:04d}.glb", use_active_scene=True, export_cameras=False,
                              export_lights=False, export_animations=False, export_apply=False)
    for o in list(tmp.objects):
        m = o.data; bpy.data.objects.remove(o); bpy.data.meshes.remove(m)
    bpy.context.window.scene = src
    bpy.data.scenes.remove(tmp)
    camlog[fr] = {"pos": list(cam.matrix_world.translation), "target": list(target.matrix_world.translation),
                  "lens": cam.data.lens}
json.dump(camlog, open(f"{out}/cams_{lo}_{hi}.json", "w"))

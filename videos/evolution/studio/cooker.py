"""Pressure cooker cut-open test (10 s, 1080x1920, 30 fps). Our own model, our own script.
Run: blender --background --factory-startup --disable-autoexec --python cooker.py -- OUTDIR [frame|anim] [samples]
"""
import bpy, math, sys
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:]
OUT, MODE = argv[0], (argv[1] if len(argv) > 1 else "frame")
SAMPLES = int(argv[2]) if len(argv) > 2 else 32
FPS, SECS = 24, 10
FX_LAYER = bool(__import__("os").environ.get("FX_LAYER"))  # 1: flames and steam come from vfx.py, not solid cones
N = FPS * SECS

bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
sc.frame_start, sc.frame_end = 1, N
sc.render.fps = FPS
sc.render.engine = "CYCLES"
sc.cycles.device = "CPU"
sc.cycles.samples = SAMPLES
sc.cycles.use_denoising = True
sc.cycles.denoiser = "OPENIMAGEDENOISE"
sc.cycles.max_bounces = 6
sc.render.use_persistent_data = True
sc.cycles.use_adaptive_sampling = True
sc.cycles.transmission_bounces = 6
sc.render.resolution_x, sc.render.resolution_y = 1080, 1920
sc.view_settings.view_transform = "AgX"
sc.view_settings.look = "AgX - Medium High Contrast"
sc.render.image_settings.file_format = "PNG"


def mat(name, color, metal=0.0, rough=0.4, emit=None, alpha=1.0, trans=0.0, ior=1.33):
    m = bpy.data.materials.new(name)
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*color, 1)
    b.inputs["Metallic"].default_value = metal
    b.inputs["Roughness"].default_value = rough
    b.inputs["Transmission Weight"].default_value = trans
    b.inputs["IOR"].default_value = ior
    b.inputs["Alpha"].default_value = alpha
    if emit:
        b.inputs["Emission Color"].default_value = (*emit[0], 1)
        b.inputs["Emission Strength"].default_value = emit[1]
    return m


ALU = mat("alu", (0.80, 0.81, 0.83), metal=1, rough=0.28)
ALU_IN = mat("alu_in", (0.62, 0.63, 0.66), metal=1, rough=0.45)
CUT = mat("cut_face", (0.95, 0.55, 0.15), rough=0.5)          # orange cut edge, reads at phone size
BLACK = mat("bakelite", (0.02, 0.02, 0.025), rough=0.35)
STEEL = mat("steel", (0.55, 0.56, 0.58), metal=1, rough=0.18)
WATER = mat("water", (0.25, 0.55, 0.95), rough=0.15, trans=0.35, ior=1.33)
STEAM = mat("steam", (1, 1, 1), rough=1, emit=((1, 1, 1), 1.5), alpha=0.55)
ARROW = mat("arrow", (1.0, 0.35, 0.05), emit=((1.0, 0.35, 0.05), 3.0))
FLOOR = mat("floor", (0.86, 0.84, 0.80), rough=0.55)
TILE = mat("tile", (0.93, 0.93, 0.91), rough=0.25)
GASKET = mat("gasket", (0.08, 0.08, 0.09), rough=0.8)
FLAME = mat("flame", (0.1, 0.3, 1.0), emit=((0.1, 0.35, 1.0), 4.0))


def obj(o, m, smooth=True):
    o.data.materials.append(m)
    if smooth:
        bpy.ops.object.shade_smooth()
    return o


def cyl(r, d, loc, m, v=96):
    bpy.ops.mesh.primitive_cylinder_add(vertices=v, radius=r, depth=d, location=loc)
    return obj(bpy.context.object, m)


def add_mod(o, kind, **kw):
    md = o.modifiers.new(kind, kind)
    for k, v in kw.items():
        setattr(md, k, v)
    return md


# --- kitchen corner: warm floor + white wall tiles (the Tamil home twist) ---
bpy.ops.mesh.primitive_plane_add(size=4, location=(0, 0, 0))
obj(bpy.context.object, FLOOR, smooth=False)
bpy.ops.mesh.primitive_plane_add(size=4, location=(0, 0.45, 2), rotation=(math.radians(90), 0, 0))
wall = obj(bpy.context.object, TILE, smooth=False)
nt = TILE.node_tree
brick = nt.nodes.new("ShaderNodeTexBrick")
brick.offset = 0.0
brick.inputs["Scale"].default_value = 9.0
brick.inputs["Mortar Size"].default_value = 0.012
brick.inputs["Color1"].default_value = (0.94, 0.94, 0.92, 1)
brick.inputs["Color2"].default_value = (0.90, 0.91, 0.90, 1)
brick.inputs["Mortar"].default_value = (0.70, 0.70, 0.68, 1)
nt.links.new(brick.outputs["Color"], nt.nodes["Principled BSDF"].inputs["Base Color"])

# real grout lines as geometry, so renderers that cannot read Blender's tile pattern still show tiles
GROUT = mat("grout", (0.66, 0.66, 0.64), rough=0.6)
for k in range(-9, 10):
    bpy.ops.mesh.primitive_cube_add(size=1, location=(k * 0.222, 0.449, 1.0))
    g = obj(bpy.context.object, GROUT, smooth=False); g.scale = (0.006, 0.004, 2.0)
for k in range(0, 10):
    bpy.ops.mesh.primitive_cube_add(size=1, location=(0, 0.449, k * 0.222))
    g = obj(bpy.context.object, GROUT, smooth=False); g.scale = (4.0, 0.004, 0.006)

# --- stove burner (dark ring + small blue flames) ---
cyl(0.13, 0.03, (0, 0, 0.015), BLACK)
for i in range(16):
    a = i / 16 * 2 * math.pi
    bpy.ops.mesh.primitive_cone_add(radius1=0.006, depth=0.02, location=(0.07 * math.cos(a), 0.07 * math.sin(a), 0.045))
    fl = obj(bpy.context.object, FLAME)
    fl.hide_render = FX_LAYER  # vfx.py draws moving flames instead

# --- cooker body: hollow pot with thick wall, then lid, gasket, vent pipe, weight, safety valve ---
BASE_Z = 0.065
H, R, T = 0.17, 0.115, 0.006
pot = cyl(R, H, (0, 0, BASE_Z + H / 2), ALU)
inner = cyl(R - T, H, (0, 0, BASE_Z + H / 2 + T), ALU_IN)
add_mod(pot, "BOOLEAN", operation="DIFFERENCE", object=inner, solver="MANIFOLD" if "MANIFOLD" in [i.identifier for i in bpy.types.BooleanModifier.bl_rna.properties["solver"].enum_items] else "FAST")
inner.hide_render = inner.hide_viewport = True
pot.data.materials.append(CUT)  # material slot 1 gets the cut faces below

lid = cyl(R + 0.004, 0.012, (0, 0, BASE_Z + H + 0.006), ALU)
gasket = cyl(R - 0.002, 0.006, (0, 0, BASE_Z + H - 0.002), GASKET)
handle = None
bpy.ops.mesh.primitive_cube_add(size=1, location=(0.21, 0, BASE_Z + H - 0.01))
handle = obj(bpy.context.object, BLACK)
handle.scale = (0.16, 0.035, 0.03)
add_mod(handle, "BEVEL", width=0.01, segments=4)
VENT_Z = BASE_Z + H + 0.012
vent = cyl(0.007, 0.03, (0, 0, VENT_Z + 0.015), STEEL, v=48)
ventbore = cyl(0.0025, 0.2, (0, 0, VENT_Z), STEEL, v=24)
add_mod(vent, "BOOLEAN", operation="DIFFERENCE", object=ventbore, solver="MANIFOLD" if "MANIFOLD" in [i.identifier for i in bpy.types.BooleanModifier.bl_rna.properties["solver"].enum_items] else "FAST")
add_mod(lid, "BOOLEAN", operation="DIFFERENCE", object=ventbore, solver="MANIFOLD" if "MANIFOLD" in [i.identifier for i in bpy.types.BooleanModifier.bl_rna.properties["solver"].enum_items] else "FAST")
ventbore.hide_render = ventbore.hide_viewport = True

weight = cyl(0.017, 0.03, (0, 0, VENT_Z + 0.035), STEEL, v=64)
add_mod(weight, "BEVEL", width=0.004, segments=4)
cap = cyl(0.008, 0.012, (0, 0, VENT_Z + 0.056), STEEL, v=48)
cap.parent = weight
cap.location = (0, 0, 0.021)
safety = cyl(0.009, 0.012, (0.06, 0.03, VENT_Z + 0.004), BLACK, v=48)  # safety valve plug on the lid

water = cyl(R - T - 0.001, 0.07, (0, 0, BASE_Z + T + 0.035), WATER)

# --- the cut: one box slides in and removes the front half of everything ---
bpy.ops.mesh.primitive_cube_add(size=1, location=(0, -0.6, 0.15))
cutter = bpy.context.object
cutter.scale = (0.6, 0.5, 0.5)
cutter.hide_render = True
cutter.display_type = "WIRE"
for o in (pot, lid, gasket, water):
    add_mod(o, "BOOLEAN", operation="DIFFERENCE", object=cutter, solver="MANIFOLD" if "MANIFOLD" in [i.identifier for i in bpy.types.BooleanModifier.bl_rna.properties["solver"].enum_items] else "FAST")

CUT_IN, CUT_DONE = int(2.0 * FPS), int(2.8 * FPS)
cutter.location.y = -1.0
cutter.keyframe_insert("location", index=1, frame=CUT_IN)
cutter.location.y = -0.25  # covers y < 0: front half gone
cutter.keyframe_insert("location", index=1, frame=CUT_DONE)

# --- pressure arrows rising inside (appear after the cut) ---
arrows = []
for i, (x, y) in enumerate([(-0.05, 0.03), (0.0, 0.05), (0.05, 0.02), (-0.02, 0.07), (0.03, 0.06)]):
    bpy.ops.mesh.primitive_cone_add(vertices=32, radius1=0.012, depth=0.025, location=(x, y, 0.12))
    a = obj(bpy.context.object, ARROW)
    a.hide_render = FX_LAYER  # with the effects layer, steam itself shows the pressure (owner, 17 Dec 2026)
    bpy.ops.mesh.primitive_cylinder_add(vertices=24, radius=0.004, depth=0.03, location=(x, y, 0.095))
    s = obj(bpy.context.object, ARROW)
    s.hide_render = FX_LAYER
    s.parent = a
    s.location = (0, 0, -0.027)
    arrows.append((a, i))
for a, i in arrows:
    a.scale = (0, 0, 0)
    a.keyframe_insert("scale", frame=CUT_DONE + 3 * i)
    a.scale = (1, 1, 1)
    a.keyframe_insert("scale", frame=CUT_DONE + 3 * i + 8)
    # rise in a loop from water level toward the lid, 1.2 s per trip
    z0, z1 = BASE_Z + 0.09, BASE_Z + H - 0.02
    f = CUT_DONE + 3 * i
    while f < N:
        a.location.z = z0
        a.keyframe_insert("location", index=2, frame=f)
        a.location.z = z1
        a.keyframe_insert("location", index=2, frame=f + 36)
        f += 37

# --- the whistle: weight lifts at 6.5 s, steam jet, drops at 8.5 s; lid jitters before the cut ---
UP, DOWN = int(6.5 * FPS), int(8.5 * FPS)
wz = weight.location.z
for f, dz in [(1, 0), (UP - 4, 0), (UP, 0.007), (DOWN, 0.007), (DOWN + 4, 0), (N, 0)]:
    weight.location.z = wz + dz
    weight.keyframe_insert("location", index=2, frame=f)
for f in range(1, CUT_IN, 3):  # tiny shake: the pressure is building
    weight.rotation_euler.x = math.radians(2.5 if (f // 3) % 2 else -2.5)
    weight.keyframe_insert("rotation_euler", index=0, frame=f)
weight.rotation_euler.x = 0
weight.keyframe_insert("rotation_euler", index=0, frame=CUT_IN)

jets = []
from mathutils import Matrix
for side in (-1, 1):
    bpy.ops.mesh.primitive_cone_add(vertices=48, radius1=0.002, radius2=0.016, depth=0.06, location=(0, 0, 0))
    j = obj(bpy.context.object, STEAM)
    j.data.transform(Matrix.Translation((0, 0, 0.03)))  # narrow end at the origin
    j.location = (side * 0.016, 0, VENT_Z + 0.022)       # right under the weight's rim
    j.rotation_euler = (0, side * math.radians(70), 0)
    j.hide_render = FX_LAYER  # vfx.py draws moving steam instead
    jets.append(j)
for jet in jets:
    jet.scale = (0, 0, 0)
    jet.keyframe_insert("scale", frame=UP)
    jet.scale = (1, 1, 1)
    jet.keyframe_insert("scale", frame=UP + 5)
    jet.keyframe_insert("scale", frame=DOWN)
    jet.scale = (0, 0, 0)
    jet.keyframe_insert("scale", frame=DOWN + 5)

# --- light: big soft key, rim, and a soft sky ---
world = bpy.data.worlds.new("w")
sc.world = world
world.node_tree.nodes["Background"].inputs["Color"].default_value = (0.75, 0.82, 0.92, 1)
world.node_tree.nodes["Background"].inputs["Strength"].default_value = 0.25
for name, loc, energy, size in [("key", (-0.6, -0.8, 1.0), 45, 1.2), ("rim", (0.7, 0.5, 0.8), 30, 0.6),
                                ("top", (0, -0.1, 1.4), 12, 1.5)]:
    bpy.ops.object.light_add(type="AREA", location=loc)
    L = bpy.context.object
    L.data.energy, L.data.size = energy, size
    L.rotation_euler = (Vector((0, 0, 0.12)) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()

# --- camera: 3/4 view, pushes in toward the lid after the cut ---
bpy.ops.object.camera_add()
cam = bpy.context.object
sc.camera = cam
cam.data.lens = 50
bpy.ops.object.empty_add(location=(0, 0, 0.12))
target = bpy.context.object
tc = cam.constraints.new("TRACK_TO")
tc.target = target
tc.track_axis, tc.up_axis = "TRACK_NEGATIVE_Z", "UP_Y"
for f, loc, tz in [(1, (0.33, -0.78, 0.42), 0.12), (CUT_DONE, (0.30, -0.70, 0.36), 0.12),
                   (int(5.5 * FPS), (0.16, -0.46, 0.33), 0.17), (N, (0.15, -0.46, 0.33), 0.18)]:
    cam.location = loc
    cam.keyframe_insert("location", frame=f)
    target.location.z = tz
    target.keyframe_insert("location", index=2, frame=f)
for o in bpy.data.objects:
    if o.animation_data and o.animation_data.action:
        for fc in getattr(o.animation_data.action, "fcurves", []):
            for k in fc.keyframe_points:
                k.interpolation = "BEZIER"

sc.render.filepath = OUT + "/f_"
if MODE == "none":
    pass
elif MODE == "anim":
    bpy.ops.render.render(animation=True)
else:
    for fr in [int(x) for x in MODE.split(",")]:
        sc.frame_set(fr)
        sc.render.filepath = f"{OUT}/test_{fr:04d}.png"
        bpy.ops.render.render(write_still=True)

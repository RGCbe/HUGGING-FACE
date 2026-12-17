import json, sys
cams = json.load(open(sys.argv[1])); fr = sys.argv[2]; c = cams[fr]
p, t = c["pos"], c["target"]
print(f'''hero = import("f_{int(fr):04d}.glb", as="hero")
rig = env("studio_soft", ev=1.0, rot=200)
  + area_light("key", size=(1.0, 1.0), ev=2.8, temp=5600) | aim(hero, az=-125, el=40, dist=1.2)
  + area_light("rim", size=(0.5, 0.5), ev=1.6, temp=7200) | aim(hero, az=50, el=30, dist=0.9)
cam = camera(lens={c["lens"]}, pos=({p[0]:.4f}, {p[1]:.4f}, {p[2]:.4f}), target=({t[0]:.4f}, {t[1]:.4f}, {t[2]:.4f}))
render(engine="fast", res=(1080, 1920), tone="agx", bloom=0.04, strict=false)''')

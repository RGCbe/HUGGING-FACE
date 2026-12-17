"""Our own sound effects for the 10 s cooker test, timed to the picture (24 fps)."""
import numpy as np, soundfile as sf, sys
SR=44100; T=10; out=np.zeros(SR*T); rng=np.random.default_rng(7)
def at(t,x,g=1.0):
    i=int(t*SR); n=min(len(x),len(out)-i); out[i:i+n]+=g*x[:n]
def noise(d): return rng.standard_normal(int(d*SR))
def lp(x,a):  # one-pole low-pass
    y=np.empty_like(x); s=0.0
    for i,v in enumerate(x): s+=a*(v-s); y[i]=s
    return y
def env(n,att,rel):
    e=np.ones(n); a=int(att*SR); r=int(rel*SR)
    if a: e[:a]=np.linspace(0,1,a)
    if r: e[-r:]=np.linspace(1,0,r)
    return e
# 0-2 s: the weight rattles (a metal tick every 3 frames) over a low simmer
for k in range(0,48,3):
    d=0.04; n=int(d*SR); t=np.arange(n)/SR
    tick=(np.sin(2*np.pi*3100*t)+0.6*np.sin(2*np.pi*4700*t))*np.exp(-t*90)
    at(k/24,tick,0.25)
sim=lp(noise(10),0.02); at(0,sim*env(len(sim),0.5,0.5),0.5)
# 2.0-2.8 s: whoosh as the cut slides in (noise swept up through a moving low-pass)
n=int(0.9*SR); x=noise(0.9); y=np.empty(n); s=0.0
for i in range(n):
    a=0.01+0.25*(i/n)**1.5; s+=a*(x[i]-s); y[i]=s
at(1.95,y*np.sin(np.linspace(0,np.pi,n))**1.5,1.4)
# 2.8-10 s: soft bubbling inside
for k in range(70):
    t0=2.8+rng.random()*7.0; d=0.05; m=int(d*SR); tt=np.arange(m)/SR
    f=rng.uniform(250,600); at(t0,np.sin(2*np.pi*f*tt*(1+4*tt))*np.exp(-tt*60),0.10)
# 6.5-8.5 s: the whistle: steam hiss + a tonal shriek with a little wobble, then the weight drops (thunk)
n=int(2.1*SR); tt=np.arange(n)/SR
hiss=noise(2.1)-lp(noise(2.1),0.08)
tone=np.sin(2*np.pi*(2350*tt+18*np.sin(2*np.pi*6*tt)/ (2*np.pi*6)))+0.35*np.sin(2*np.pi*4700*tt)
e=env(n,0.12,0.35)
at(6.45,(0.55*hiss+0.45*tone)*e,0.55)
m=int(0.12*SR); tt=np.arange(m)/SR
at(8.55,np.sin(2*np.pi*180*tt)*np.exp(-tt*40)+0.4*np.sin(2*np.pi*2600*tt)*np.exp(-tt*80),0.6)
peak=np.max(np.abs(out)); out=out/peak*0.8
sf.write(sys.argv[1],out,SR)

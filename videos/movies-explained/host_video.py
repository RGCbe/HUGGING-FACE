"""Comedy-host Short: a title, a picture box, word captions and a small host who reacts. No model runs here.

    python3 videos/movies-explained/host_video.py WORK      # writes WORK/final.mp4 (about 45 s to run)

WORK holds script_ta.txt (one line per section), voice_ta/sec_NN.wav, pics/NAME.png (16:9 pictures, and host poses on
magenta or with a transparent background; the poses are in the private dataset Rggroups/manoj-explains-work, intro-doom/pics/h_*.png) and spec.json:
  sections: one per line: [[[start 0-1, picture, title], ...], [[start 0-1, pose], ...], "rimshot"/"wahwah"/null, mood]
  colors: {title: outline colour BBGGRR}; join: caption words kept together, or [spoken, shown]; cy: {picture: crop height 0-1};
  host_h: the host's height in pixels (830);
  bg: [[B,G,R] centre, [B,G,R] edge]. Give every video its own colours, pictures and story: YouTube does not pay for
  videos that look made from one template (videos/MONETIZE.md).
"""
import sys,os,json,re,subprocess,cv2,numpy as np
from concurrent.futures import ProcessPoolExecutor
from PIL import Image,ImageDraw,ImageFont
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/';sys.path[:0]=[R+'movies-explained',R+'doodle']
os.chdir(os.environ.setdefault('HOST_WORK',os.path.abspath(sys.argv[1] if len(sys.argv)>1 else '.')));cv2.setNumThreads(0);import multiprocessing as mp
import lore_video as lv
from voicefx import VOICE_CLEAR,shorten_pauses
W,H,FPS,SR=1080,1920,30,44100;SPEED=1.18;SPEC=json.load(open('spec.json',encoding='utf-8'));P=SPEC['sections'];COL=SPEC.get('colors',{});BG=SPEC.get('bg',[[225,75,130],[88,18,42]])
BX,BY,BW,BH=60,255,960,560
def fit(n,w,h,cy=.5):
    im=Image.open(f'pics/{n}.png').convert('RGB');s=max(w/im.width,h/im.height)*1.12;im=im.resize((round(im.width*s),round(im.height*s)),3)
    x=(im.width-w*1.12)/2;y=(im.height-h*1.12)*cy;return im.crop((int(x),int(y),int(x+w*1.12),int(y+h*1.12)))
def font(s,f='MuktaMalar-ExtraBold.ttf'): return ImageFont.truetype(R+'movies-explained/fonts/'+f,s,layout_engine=ImageFont.Layout.RAQM)
def pics():
    out={}
    for s in P:
        for _,n,_ in s[0]:
            if n in out: continue
            c=fit(n,BW,BH,SPEC.get('cy',{}).get(n,.4))
            out[n]=cv2.cvtColor(np.array(c),cv2.COLOR_RGB2BGR)
    return out
def host(n,h=SPEC.get('host_h',830)):
    im=cv2.imread(f'pics/{n}.png',-1).astype(np.float32)
    if im.shape[2]==4: a=im[...,3]/255;im=im[...,:3]*a[...,None]
    else: b,g,r=cv2.split(im);m=np.minimum(r,b)-g;a=1-np.clip((m-18)/55,0,1);ex=np.clip(m,0,None);im=np.dstack([b-ex,g,r-ex])
    a=cv2.erode(a,np.ones((3,3)));n_,lab,st,_=cv2.connectedComponentsWithStats((a>.5).astype(np.uint8));k=1+np.argmax(st[1:,4]);keep=cv2.dilate((lab==k).astype(np.uint8),np.ones((5,5)));a=a*keep
    ys,xs=np.where(a>.4);cx=(xs.min()+xs.max())/2;y0,y1=ys.min(),ys.max();s=h/(y1-y0);C=np.float32([[s,0,450-cx*s],[0,s,h+40-y1*s]])
    return cv2.warpAffine(im,C,(900,h+50),flags=cv2.INTER_AREA),cv2.warpAffine(a.astype(np.float32),C,(900,h+50),flags=cv2.INTER_AREA)
def timeline():
    lines=[l.strip() for l in open('script_ta.txt',encoding='utf-8') if l.strip()];t=.12;v=[np.zeros(int(t*SR),np.float32)];secs=[];words=[]
    for i,l in enumerate(lines):
        subprocess.run(['ffmpeg','-v','error','-y','-i',f'voice_ta/sec_{i+1:02d}.wav','-af',f'atempo={SPEED}','-ar',str(SR),'tmp.wav'],check=True)
        x=shorten_pauses(lv.load('tmp.wav'),SR);sp=lv.speech_spans(x);x=x[max(0,int((sp[0][0]-.04)*SR)):int((sp[-1][1]+.10)*SR)];d=len(x)/SR
        for w in lv.word_times(re.sub(r'^\[[a-z]+\]\s*','',l).split(),lv.speech_spans(x)): w['t0']+=t;w['t1']+=t;words.append(w)
        gap=.42 if P[i][2] else .14;secs.append((t,t+d+gap));v+=[x,np.zeros(int(gap*SR),np.float32)];t+=d+gap
    v.append(np.zeros(int(.7*SR),np.float32));return np.concatenate(v),secs,words,t+.7
def events(secs,total):
    pc,po=[],[]
    for (a,b),s in zip(secs,P):
        pc+=[(a+f*(b-a),n,ti) for f,n,ti in s[0]];po+=[(a+f*(b-a),n) for f,n in s[1]]
    pc[0]=(0,)+pc[0][1:];po[0]=(0,)+po[0][1:];return pc,po
def seg(a):
    f0,f1,out,pc,po,env=a;PI=np.load('pics.npy',allow_pickle=True).item();HO=np.load('host.npy',allow_pickle=True).item()
    y,x=np.mgrid[0:H,0:W].astype(np.float32);d=np.clip(np.hypot((x-W/2)/W,(y-H*.62)/H)*1.5,0,1)[...,None];bg=(np.float32(BG[0])*(1-d)+np.float32(BG[1])*d)
    ang=np.arctan2(y-H*.7,x-W/2);bg*= (1+.05*np.sign(np.sin(ang*14)))[...,None]
    yb=np.zeros((H,W),np.uint8);cv2.rectangle(yb,(BX-9,BY-9),(BX+BW+8,BY+BH+8),255,-1);bg[yb>0]=(255,255,255)
    wr=subprocess.Popen(['ffmpeg','-v','error','-y','-f','rawvideo','-pix_fmt','bgr24','-s',f'{W}x{H}','-r',str(FPS),'-i','-','-c:v','libx264','-preset','veryfast','-crf','17','-pix_fmt','yuv420p',out],stdin=subprocess.PIPE)
    for f in range(f0,f1):
        t=f/FPS;im=bg.copy();p=[q for q in pc if q[0]<=t+1e-6][-1];i=pc.index(p);e=(pc[i+1][0] if i+1<len(pc) else t+3);u=(t-p[0]);I=PI[p[1]];h,w=I.shape[:2]
        if 1:
            z=1.12-(.10*min(1,u/max(.5,e-p[0])))  # slow push in
            cw,ch=BW*z*w/(BW*1.12),BH*z*h/(BH*1.12);x0,y0=(w-cw)/2,(h-ch)/2;M=np.float32([[BW/cw,0,-x0*BW/cw],[0,BH/ch,-y0*BH/ch]]);Z=cv2.warpAffine(I,M,(BW,BH),flags=cv2.INTER_LINEAR,borderMode=cv2.BORDER_REPLICATE)
        k=min(1,u/.13);Z=Z.astype(np.float32)
        if k<1 and i>0: Z=Z+(1-k)*150
        im[BY:BY+BH,BX:BX+BW]=np.clip(Z,0,255)
        q=[r for r in po if r[0]<=t+1e-6][-1];v=t-q[0];c,al=HO[q[1]];h2,w2=al.shape
        bo=np.exp(-v*9)*np.cos(v*26);sx,sy=1+.10*bo,1-.13*bo;lift=env[min(f,len(env)-1)]*16;rot=np.sin(t*3.1)*.012
        M=np.float32([[sx,rot*sx,W/2-w2/2*sx-rot*h2],[0,sy,1800-h2*sy-lift]])
        c2=cv2.warpAffine(c,M,(W,H),flags=cv2.INTER_LINEAR);a2=cv2.warpAffine(al,M,(W,H),flags=cv2.INTER_LINEAR)[...,None]
        sh=np.exp(-(((x-W/2)/(270*sx))**2+((y-1785)/26)**2))[1700:1860,:,None]*.55;im[1700:1860]*=1-sh
        im=im*(1-a2)+c2*a2;wr.stdin.write(np.clip(im,0,255).astype(np.uint8).tobytes())
    wr.stdin.close();wr.wait()
def captions(words,pc,total):
    lv.L=dict(lv.LAYOUT['vertical']);lv.subtitles('cap.ass','ta',[],[],[],total);L=[open('cap.ass',encoding='utf-8').read().rstrip('\n')];T=lv.ass_time
    g=lv.chunks(lv.replace_phrases(words,[x if isinstance(x,list) else [x,x] for x in SPEC.get('join',[])]),'ta')
    for i,c in enumerate(g):
        nxt=g[i+1][0]['t0'] if i+1<len(g) else c[-1]['t1']+.3;end=nxt if nxt-c[-1]['t1']<.5 else c[-1]['t1']+.08
        for k,w in enumerate(c):
            e=c[k+1]['t0'] if k+1<len(c) else end;tx=' '.join(('{\\c&H0035D7FF&}'+z['w']+'{\\c&H00FFFFFF&}') if j==k else z['w'] for j,z in enumerate(c))
            L.append(f"Dialogue: 1,{T(w['t0'])},{T(e)},Cap,,0,0,0,,{{\\pos(540,905)\\fs96"+("\\fscx114\\fscy114\\t(0,80,\\fscx100\\fscy100)" if k==0 else '')+"}"+tx)
    for i,(a,n,ti) in enumerate(pc):
        e=pc[i+1][0] if i+1<len(pc) else total
        if ti: L.append(f"Dialogue: 2,{T(a)},{T(e)},Cap,,0,0,0,,{{\\pos(540,185)\\fs112\\3c&H{COL.get(ti,'3A7A1B')}&}}{ti}")
    open('cap.ass','w',encoding='utf-8').write('\n'.join(L)+'\n')
def sound(v,secs,pc,po,total):
    import soundfile as sf
    ev=[{'kind':'mood','t':round(a if i else 0,2),'mood':s[3]} for i,((a,b),s) in enumerate(zip(secs,P))]+[{'kind':'sting','t':round(b-.40,2),'name':s[2]} for (a,b),s in zip(secs,P) if s[2]]
    json.dump(ev,open('ev.json','w'));subprocess.run(['python3',R+'doodle/score.py','music.wav',f'{total:.2f}','--events','ev.json','--seed','14'],check=True)
    lv.save('v.wav',v);subprocess.run(['ffmpeg','-v','error','-y','-i','v.wav','-af',VOICE_CLEAR,'vc.wav'],check=True);v=lv.load('vc.wav')[:len(v)];n=len(v)
    f=lambda p:(lambda q:np.pad(q,(0,max(0,n-len(q))))[:n])(lv.load(p));m,s=f('music.wav'),f('music_stings.wav');rv=np.sqrt(np.mean(v[np.abs(v)>1e-3]**2));m*=rv*10**(-15/20)/(np.sqrt(np.mean(m**2))+1e-9);s*=.42*np.abs(v).max()/(np.abs(s).max()+1e-9)
    fx=np.zeros(n,np.float32);T=np.arange(int(.09*SR))/SR;pop=np.sin(2*np.pi*(420*T+3800*T*T))*np.exp(-T*38);wh=lv.whoosh(.28)
    def put(t,x,g): i=max(0,int(t*SR));x=x[:n-i];fx[i:i+len(x)]+=g*x
    for t,_ in po[1:]: put(t,pop,.20)
    for t,_,_ in pc[1:]: put(t-.12,wh,.13)
    lv.save('mix.wav',v+m+s+fx)
if __name__=='__main__':
    np.save('pics.npy',pics(),allow_pickle=True);np.save('host.npy',{n:host(n) for n in {q for s in P for _,q in s[1]}},allow_pickle=True)
    v,secs,words,total=timeline();pc,po=events(secs,total);print('total',round(total,1),[round(a,1) for a,b in secs]);N=round(total*FPS)
    e=np.array([np.sqrt(np.mean(v[int(f*SR/FPS):int((f+1)*SR/FPS)]**2)+1e-12) for f in range(N)]);e=np.convolve(e/e.max(),np.ones(3)/3,'same')
    captions(words,pc,total);c=np.linspace(0,N,5).astype(int)
    with ProcessPoolExecutor(5,mp_context=mp.get_context('spawn')) as x:
        j=x.submit(sound,v,secs,pc,po,total);list(x.map(seg,[(int(c[i]),int(c[i+1]),f's{i}.mp4',pc,po,e) for i in range(4)]));j.result()
    open('l.txt','w').write(''.join(f"file 's{i}.mp4'\n" for i in range(4)))
    subprocess.run(['ffmpeg','-v','error','-y','-f','concat','-i','l.txt','-i','mix.wav','-vf',f'ass=cap.ass:fontsdir={R}movies-explained/fonts:shaping=complex','-af','loudnorm=I=-14:TP=-1.5:LRA=11','-c:v','libx264','-preset','veryfast','-crf','20','-pix_fmt','yuv420p','-c:a','aac','-b:a','192k','-ar','48000','-shortest','final.mp4'],check=True);print('BUILT')

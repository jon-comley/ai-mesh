import numpy as np, subprocess, os, json, re, sys
from scipy.io import wavfile
from scipy.signal import fftconvolve, butter, sosfilt
G=float(sys.argv[1]); VSTART=float(sys.argv[2]); TAG=sys.argv[3]; LABEL=sys.argv[4]
SP='/tmp/claude-1000/-home-jonno-repos/0513b9f9-c090-4ca3-895c-581f9935b360/scratchpad/'; W="/mnt/c/Users/jonno/AppData/Roaming/REAPER/reaper_www_root"; C=os.path.expanduser('~/.cache/room-setup/angeles/')
J=json.load(open(C+'sync.json')); t0=J['jack_time_at_that_point']; end=J['jack_end']+1.5; offj=float(open(SP+'offj.txt').read())
def load(p):
    sr,x=wavfile.read(p); return sr,x.astype(float)/np.iinfo(x.dtype).max
sr,g=load(J['guitar_wav']); _,m=load(J['mic_wav']); _,v=load(open(SP+'vocal.txt').read())
g=g[int(t0*sr):int(end*sr)]; m=m[int(t0*sr):int(end*sr)]; n=len(g)
g=sosfilt(butter(2,70,'hp',fs=sr,output='sos'),g); m=sosfilt(butter(2,90,'hp',fs=sr,output='sos'),m)
a=int((t0-offj)*sr); v=sosfilt(butter(2,100,'hp',fs=sr,output='sos'),v); voc=np.zeros(n); k=min(len(v)-a,n); voc[:k]=v[a:a+k]
rms=lambda x:np.sqrt(np.mean(x**2))
def compress(x,thr_db,ratio,att=0.008,rel=0.18):
    e=np.abs(x); env=np.zeros(len(x)); a1=np.exp(-1/(att*sr)); r1=np.exp(-1/(rel*sr)); p=0.0
    for i in range(len(x)):
        c=a1 if e[i]>p else r1; p=c*p+(1-c)*e[i]; env[i]=p
    thr=10**(thr_db/20); over=np.maximum(env/thr,1.0); return x*over**(1/ratio-1)
ev=np.sqrt(np.convolve(voc**2,np.ones(4800)/4800,'same')); act=voc[ev>ev.max()*0.05]; voc=compress(voc/rms(act),-14,4.0)
ev=np.sqrt(np.convolve(voc**2,np.ones(4800)/4800,'same')); act=voc[ev>ev.max()*0.05]
m*=rms(g)/rms(m)*10**(1/20); voc*=rms(m)/rms(act)*10**(-1/20)
# both voice tracks silent until just before the first word, then faded in over 0.3 s (the breathing before it is gone)
gate=np.zeros(n); i0=int((VSTART-0.35)*sr); i1=int((VSTART-0.05)*sr); gate[i0:i1]=np.linspace(0,1,i1-i0); gate[i1:]=1
m*=gate; voc*=gate
rng=np.random.default_rng(7)
def rev(sig,T,pre,lo,hi):
    t=np.arange(int((T+0.4)*sr))/sr; ir=rng.standard_normal(len(t))*10**(-3*t/T); ir=sosfilt(butter(2,[lo,hi],'bp',fs=sr,output='sos'),ir); ir/=np.sqrt((ir**2).sum())
    return fftconvolve(sig,np.concatenate([np.zeros(int(pre*sr)),ir]))[:n]
rg=rev(g,1.2,0.02,300,6000)*10**(-13/20); rm=rev(m,1.5,0.025,250,6500)*10**(-13/20); rv=rev(voc,1.7,0.03,250,6500)*10**(-12/20)
L=g*G+rg+m*1.00+voc*0.75+rm+rv; R=g*G+rg+m*0.75+voc*1.00+rm+rv
y=np.stack([L,R],1); kk=int(1.5*sr); y[-kk:]*=np.linspace(1,0,kk)[:,None]; y/=np.abs(y).max()*1.1
wavfile.write(SP+'t8.wav',sr,(y*32767).astype(np.int16)); name=f'angeles-live-double-{TAG}.mp3'
subprocess.run(['ffmpeg','-y','-loglevel','error','-i',SP+'t8.wav','-af','acompressor=threshold=-20dB:ratio=3:attack=15:release=200:makeup=2,loudnorm=I=-15:TP=-1.5:LRA=10','-ar','48000','-b:a','192k',W+'/'+name],check=True)
p=W+'/room.html'; s=open(p,encoding='utf-8').read()
s2=re.sub(r'<p><b>Live take with the second vocal[^<]*</b></p><audio controls data-src="[^"]*"',f'<p><b>{LABEL}</b></p><audio controls data-src="{name}"',s,count=1); assert s2!=s
open(p,'w',encoding='utf-8',newline='').write(s2)
for f in os.listdir(W):
    if f.startswith('angeles-live-double') and f!=name: os.remove(W+'/'+f)
print(name)

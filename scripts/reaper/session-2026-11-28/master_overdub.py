import sys,numpy as np,subprocess,os,re,json
from scipy.io import wavfile
from scipy.signal import fftconvolve, butter, sosfilt
VOC_DB=float(sys.argv[1]); REV_DB=float(sys.argv[2]); TAG=sys.argv[3]; LABEL=sys.argv[4]
SP='/tmp/claude-1000/-home-jonno-repos/0513b9f9-c090-4ca3-895c-581f9935b360/scratchpad/'; W="/mnt/c/Users/jonno/AppData/Roaming/REAPER/reaper_www_root"; C=os.path.expanduser('~/.cache/room-setup/angeles/')
J=json.load(open(C+'sync.json')); offj=float(open(SP+'offj.txt').read()); t0=J['jack_time_at_that_point']
def load(p):
    sr,x=wavfile.read(p); return sr,x.astype(float)/np.iinfo(x.dtype).max
sr,g=load(J['guitar_wav']); _,v=load(open(SP+'vocal.txt').read())
END=float(sys.argv[5]) if len(sys.argv)>5 else 144.5
g=g[int(t0*sr):int(END*sr)]; n=len(g); g=sosfilt(butter(2,70,'hp',fs=sr,output='sos'),g)
a=int((t0-offj)*sr)                       # the vocal sample that sits at the mix's first sample
v=sosfilt(butter(2,100,'hp',fs=sr,output='sos'),v); v=v+0.35*sosfilt(butter(2,[2500,6000],'bp',fs=sr,output='sos'),v)
voc=np.zeros(n); m=min(len(v)-a,n); voc[:m]=v[a:a+m]
rms=lambda x:np.sqrt(np.mean(x**2)); ev=np.sqrt(np.convolve(voc**2,np.ones(4800)/4800,'same')); act=voc[ev>ev.max()*0.05]
def compress(x,thr_db,ratio,att=0.008,rel=0.18):
    e=np.abs(x); env=np.zeros(len(x)); a1=np.exp(-1/(att*sr)); r1=np.exp(-1/(rel*sr)); p=0.0
    for i in range(len(x)):
        c=a1 if e[i]>p else r1; p=c*p+(1-c)*e[i]; env[i]=p
    thr=10**(thr_db/20); over=np.maximum(env/thr,1.0); return x*over**(1/ratio-1)
voc=compress(voc/rms(act),-14,5.0); voc=compress(voc,-6,3.0,0.002,0.08)
ev2=np.sqrt(np.convolve(voc**2,np.ones(4800)/4800,'same')); act2=voc[ev2>ev2.max()*0.05]
voc*=rms(g)/rms(act2)*10**(VOC_DB/20)
d=int(0.115*sr); slap=np.zeros(n); slap[d:]=voc[:-d]; voc_fx=voc+slap*10**(-13/20)
rng=np.random.default_rng(3)
def rev(sig,T,pre,lo,hi):
    t=np.arange(int((T+0.4)*sr))/sr; ir=rng.standard_normal(len(t))*10**(-3*t/T); ir=sosfilt(butter(2,[lo,hi],'bp',fs=sr,output='sos'),ir); ir/=np.sqrt((ir**2).sum())
    return fftconvolve(sig,np.concatenate([np.zeros(int(pre*sr)),ir]))[:n]
g=g+0.55*sosfilt(butter(2,4500,'hp',fs=sr,output='sos'),g)-0.3*sosfilt(butter(2,[180,380],'bp',fs=sr,output='sos'),g)
tt=np.arange(n)
def chorus(sig,base_ms,depth_ms,rate,phase):
    dd=(base_ms+depth_ms*np.sin(2*np.pi*rate*tt/sr+phase))*sr/1000.0; return np.interp(tt-dd,tt,sig,left=0.0)
out=[]
for ch in range(2):
    gc=g+0.45*chorus(g,(14,21)[ch],2.5,(0.31,0.23)[ch],(0.0,1.7)[ch])
    out.append(gc+rev(g,1.6,0.02,400,8000)*10**(-9/20)+voc_fx+rev(voc,1.9,0.03,250,6500)*10**(REV_DB/20))
y=np.stack(out,1); k=int(2*sr); y[-k:]*=np.linspace(1,0,k)[:,None]; y/=np.abs(y).max()*1.1
wavfile.write(SP+'t5m.wav',sr,(y*32767).astype(np.int16))
name=f'angeles-t5-master-{TAG}.mp3'
subprocess.run(['ffmpeg','-y','-loglevel','error','-i',SP+'t5m.wav','-af','acompressor=threshold=-20dB:ratio=3:attack=15:release=200:makeup=2,loudnorm=I=-15:TP=-1.5:LRA=9','-ar','48000','-b:a','192k',W+'/'+name],check=True)
p=W+'/room.html'; s=open(p,encoding='utf-8').read()
s2=re.sub(r'<p><b>Take 5 master[^<]*</b></p><audio controls data-src="[^"]*"', f'<p><b>{LABEL}</b></p><audio controls data-src="{name}"', s, count=1)
if s2==s:
    i=s.index('<p><b>SING TO THIS'); s2=s[:i]+f'<p><b>{LABEL}</b></p><audio controls data-src="{name}" style="width:100%"></audio> <small class="st"></small>'+s[i:]
open(p,'w',encoding='utf-8',newline='').write(s2)
for fn in os.listdir(W):
    if fn.startswith('angeles-t5-master') and fn!=name: os.remove(W+'/'+fn)
print(name, 'length %.0f s'%(n/sr))

#!/usr/bin/env python3
"""Tempo and tuning of one recorded take, in 15 second windows.

Usage: take_analyse.py FILE.wav   (use the pickup track: it hears the guitar only)

Worked by hand on Angeles, 28 Nov 2026: the first cut of the "Practice a song"
tile's BPM and pitch meter. Tempo is rough on dense fingerpicking, good on strumming.
"""
import sys, numpy as np
from scipy.io import wavfile
from scipy.signal import stft, find_peaks
sr,x=wavfile.read(sys.argv[1]); x=x.astype(float); x/= (np.abs(x).max() or 1)
if x.ndim>1: x=x.mean(1)
# ---- tempo: spectral flux, autocorrelation per window
hop=480; f,t,Z=stft(x,sr,nperseg=2048,noverlap=2048-hop); M=np.log1p(50*np.abs(Z))
flux=np.maximum(0,np.diff(M,axis=1)).sum(0); flux-=np.convolve(flux,np.ones(50)/50,'same'); flux=np.maximum(flux,0)
fr=sr/hop
def tempo(seg):
    seg=seg-seg.mean(); ac=np.correlate(seg,seg,'full')[len(seg)-1:]
    best=None
    for bpm in np.arange(95,141,0.25):
        lag=60/bpm*fr; s=0
        for k in (1,2,4):   # beat, 2 beats, bar
            l=lag*k; i=int(l); s+=ac[i]*(1-(l-i))+ac[i+1]*(l-i)
        for k in (0.5,):    # eighths
            l=lag*k; i=int(l); s+=0.5*(ac[i]*(1-(l-i))+ac[i+1]*(l-i))
        if best is None or s>best[0]: best=(s,bpm)
    return best[1]
W=15; n=int(len(x)/sr//W)
print("TEMPO per 15 s:")
for w in range(n):
    seg=flux[int(w*W*fr):int((w+1)*W*fr)]
    print(f"  {w*W:3d}-{(w+1)*W:3d}s  {tempo(seg):6.1f}")
print("  whole take", tempo(flux[:int(n*W*fr)]))
# ---- tuning: spectral peaks vs equal temperament
N=16384; f2,t2,Z2=stft(x,sr,nperseg=N,noverlap=N-4096,window='hann'); A=np.abs(Z2)
names=['C','C#','D','D#','E','F','F#','G','G#','A','A#','B']
allc=[]; print("TUNING per 15 s (cents from concert pitch, + is sharp):")
pcs=np.zeros(12); notes={}
for w in range(n):
    cs=[]
    for j in np.where((t2>=w*W)&(t2<(w+1)*W))[0]:
        a=A[:,j]; lo,hi=int(75*N/sr),int(700*N/sr)
        pk,_=find_peaks(a[lo:hi],height=a[lo:hi].max()*0.15); pk+=lo
        for p in pk:
            y0,y1,y2=np.log(a[p-1]+1e-12),np.log(a[p]+1e-12),np.log(a[p+1]+1e-12)
            d=0.5*(y0-y2)/(y0-2*y1+y2); fq=(p+d)*sr/N
            m=69+12*np.log2(fq/440); c=(m-round(m))*100
            cs.append(c); pcs[int(round(m))%12]+=a[p]
            notes.setdefault(int(round(m)),[]).append(c)
    cs=np.array(cs); allc+=list(cs)
    print(f"  {w*W:3d}-{(w+1)*W:3d}s  median {np.median(cs):+5.1f}  spread(IQR) {np.percentile(cs,75)-np.percentile(cs,25):4.1f}  n={len(cs)}")
allc=np.array(allc); print(f"  whole: median {np.median(allc):+.1f} cents, IQR {np.percentile(allc,75)-np.percentile(allc,25):.1f}")
print("NOTES heard most (pitch class share):", ' '.join(f"{names[i]}:{100*pcs[i]/pcs.sum():.0f}%" for i in np.argsort(-pcs)[:7]))
print("PER NOTE median cents (n>40):")
for m in sorted(notes):
    v=notes[m]
    if len(v)>40: print(f"  {names[m%12]}{m//12-1}: {np.median(v):+5.1f}  n={len(v)}")

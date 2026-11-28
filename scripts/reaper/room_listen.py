#!/usr/bin/env python3
"""Record one short "go" in REAPER through the ai-mesh Lua daemon and measure it.

Usage: room_listen.py <label> <seconds> [--out DIR] [--track NAME]
       room_listen.py --analyse FILE.wav

Step 1 of the "Set up room" process (28 Nov 2026): worked by hand here first,
then ported into the REAPER tile. Prints the measurements as JSON.
"""
import argparse, json, os, sys, time
import numpy as np
from scipy.io import wavfile
from scipy.signal import welch

SCRIPTS = os.environ.get(
    "REAPER_WSL_SCRIPTS_PATH", "/mnt/c/Users/jonno/AppData/Roaming/REAPER/Scripts")

BANDS = [  # name, low Hz, high Hz, what it is on an acoustic guitar and a voice
    ("rumble", 20, 80), ("boom", 80, 200), ("mud", 200, 400), ("body", 400, 1000),
    ("mid", 1000, 2000), ("harsh", 2000, 5000), ("air", 5000, 12000)]


def lua(code, wait=8.0):
    """Run Lua in REAPER through the daemon; return its message or raise."""
    rid = f"room-{time.time_ns()}"
    with open(f"{SCRIPTS}/ai_mesh_cmd.lua", "w", newline="\n") as f:
        f.write(code)
    with open(f"{SCRIPTS}/ai_mesh_id.txt", "w") as f:
        f.write(rid)
    end = time.time() + wait
    while time.time() < end:
        try:
            raw = open(f"{SCRIPTS}/ai_mesh_result.txt", "rb").read().decode("utf-8", "replace")
        except OSError:
            raw = ""
        if raw.startswith(rid) and raw.endswith("\x1e"):
            _, status, msg = raw[:-1].split("\t", 2)
            if status != "ok":
                raise RuntimeError(f"REAPER Lua error: {msg}")
            return msg
        time.sleep(0.1)
    raise RuntimeError("REAPER daemon did not answer: is REAPER running?")


def wsl_path(win):
    win = win.strip()
    if len(win) > 2 and win[1] == ":":
        return f"/mnt/{win[0].lower()}/" + win[3:].replace("\\", "/")
    return win


def record(label, seconds, track):
    name = track.lower().replace("'", "")
    lua("reaper.Main_OnCommand(40043, 0)\nreaper.Main_OnCommand(1013, 0)\nreturn 'recording'")
    for left in range(int(seconds), 0, -1):
        print(f"  recording '{label}': {left}", file=sys.stderr, flush=True)
        time.sleep(1)
    lua("reaper.Main_OnCommand(40667, 0)\nreturn 'stopped'")
    time.sleep(0.5)
    fn = lua(f"""
local tr = nil
for i = 0, reaper.CountTracks(0) - 1 do
  local t = reaper.GetTrack(0, i)
  local _, nm = reaper.GetSetMediaTrackInfo_String(t, 'P_NAME', '', false)
  if nm:lower() == '{name}' then tr = t; break end
end
if not tr then error('no track named {name}') end
local n = reaper.CountTrackMediaItems(tr)
if n == 0 then error('nothing was recorded: is the track armed?') end
local take = reaper.GetActiveTake(reaper.GetTrackMediaItem(tr, n - 1))
reaper.GetSetMediaItemTakeInfo_String(take, 'P_NAME', 'room: {label}', true)
reaper.UpdateArrange()
return reaper.GetMediaSourceFileName(reaper.GetMediaItemTake_Source(take), '')
""")
    return wsl_path(fn)


def db(x):
    return float(20 * np.log10(max(float(x), 1e-10)))


def analyse(path):
    sr, x = wavfile.read(path)
    if x.ndim > 1:
        x = x[:, 0]
    if x.dtype == np.int16:
        x = x / 32768.0
    elif x.dtype == np.int32:
        x = x / 2147483648.0
    elif x.dtype == np.uint8:
        x = (x - 128) / 128.0
    x = x.astype(np.float64)
    x = x[int(0.3 * sr):]  # drop the start click
    if len(x) < sr:
        raise RuntimeError("under a second of audio")
    x = x - np.mean(x)

    n = int(0.05 * sr)
    frames = x[: len(x) // n * n].reshape(-1, n)
    frms = np.sqrt(np.mean(frames ** 2, axis=1))
    floor = float(np.percentile(frms, 10))
    # Within 30 dB of the loudest moment. (10 dB over the quietest tenth was wrong:
    # someone playing all the way through has no quiet tenth.)
    loud = frms > max(float(frms.max()) * 0.0316, 1e-6)
    active = frames[loud].ravel() if loud.sum() * n > sr else x

    f, p = welch(active, sr, nperseg=8192)
    total = np.trapezoid(p[(f >= 20) & (f <= 12000)], f[(f >= 20) & (f <= 12000)])
    bands = {}
    for name, lo, hi in BANDS:
        m = (f >= lo) & (f < hi)
        bands[name] = round(10 * np.log10(max(np.trapezoid(p[m], f[m]), 1e-20) / max(total, 1e-20)), 1)

    # Narrow peaks: a bin well above the level around it. A ring or a hum stays
    # put through the whole go, so each peak also gets the share of frames it is in.
    pdb = 10 * np.log10(np.maximum(p, 1e-20))
    peaks = []
    for i in range(8, len(f) - 8):
        if not 40 <= f[i] <= 8000 or pdb[i] != pdb[i - 3:i + 4].max():
            continue
        lo, hi = np.searchsorted(f, f[i] / 1.26), np.searchsorted(f, f[i] * 1.26)
        around = np.median(pdb[lo:hi + 1])
        if pdb[i] - around >= 12:
            peaks.append((round(float(pdb[i] - around), 1), round(float(f[i]))))
    peaks.sort(reverse=True)
    rings = []
    win = 8192
    hops = [active[i:i + win] for i in range(0, len(active) - win, win)]
    for prom, hz in peaks[:6]:
        k = int(round(hz * win / sr))
        held = 0
        for h in hops:
            s = np.abs(np.fft.rfft(h * np.hanning(win)))
            if s[max(k - 2, 0):k + 3].max() >= 4 * np.median(s[max(k - 40, 1):k + 41]):
                held += 1
        rings.append({"hz": hz, "above_db": prom,
                      "held": round(held / max(len(hops), 1), 2)})

    return {
        "file": path, "seconds": round(len(x) / sr, 1), "srate": int(sr),
        "peak_db": round(db(np.abs(x).max()), 1),
        "rms_db": round(db(np.sqrt(np.mean(active ** 2))), 1),
        "floor_db": round(db(floor), 1),
        "clipped": int((np.abs(x) >= 0.999).sum()),
        "active_share": round(float(loud.mean()), 2),
        "bands_db": bands,
        "narrow_peaks": rings,
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("label", nargs="?")
    ap.add_argument("seconds", nargs="?", type=float, default=15)
    ap.add_argument("--track", default="Guitar")
    ap.add_argument("--out")
    ap.add_argument("--analyse")
    a = ap.parse_args()
    if a.analyse:
        res = analyse(a.analyse)
    else:
        if not a.label:
            ap.error("label needed")
        res = analyse(record(a.label, a.seconds, a.track))
        res["label"] = a.label
    if a.out:
        os.makedirs(a.out, exist_ok=True)
        name = (a.label or "file") + time.strftime("-%H%M%S") + ".json"
        json.dump(res, open(os.path.join(a.out, name), "w"), indent=1)
    print(json.dumps(res, indent=1))


if __name__ == "__main__":
    main()

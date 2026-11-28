# REAPER by voice: what Jon asked for on 28 Nov 2026, and what each ask did

Kept so the "Practice a song" tile and the voice tools can be built from real use (Jon: "I hope we are catching
all the REAPER usage as I asked for later voice and ai-mesh control"). Everything here was driven from the
terminal through the Lua daemon (`room_listen.lua()`), on the Angeles project. The two Python files beside this
are the mixes as they ran that night, lifted from the session: they have hard-coded paths and are a record, not
a tool yet.

## What he said, and what it has to do

| He says | What it does | How it was done |
| --- | --- | --- |
| "go", "start recording" | Record from the top on the armed tracks | actions 40042 (go to start), 1013 (record); then read the play state back, 5 = rolling |
| "stop" ("top") | Stop and keep the take, save | 40667, `Main_SaveProject` |
| "stop and analyse" | Stop, keep, then levels, tempo and tuning | `room_listen.py --analyse` for levels and clipping, `take_analyse.py` on the pickup track |
| "bin it", "delete and go again" | Remove the take's items and delete its files, record again | `DeleteTrackMediaItem`, delete the wavs by their time stamp, then 1013 |
| "lose the false starts" | Trim to the last full run | find quiet gaps of 0.7 s or more on the pickup track; set `D_STARTOFFS`, position 0, new length |
| "delete all the tracks and start from scratch" | Empty the project, two fresh armed tracks | copy the .rpp first, `DeleteTrack` each, `InsertTrackAtIndex`, inputs 0 and 1 |
| "floor", "test" | 10 seconds to read the room or the levels | record at the end of the project (40043), measure, remove the clip |
| "put it on the iPad", "send it to the iPad" | A mix as MP3 on the recordings page | numpy mix, ffmpeg loudnorm, a new file name each time, one entry a song on `room.html` |
| "turn the vocal down", "too echoey", "guitar up", "sprinkle some magic on it" | Remix with one thing changed | level in dB against the guitar's RMS; reverb send; EQ and a slow stereo chorus on the pickup |
| "voice needs more effect to even it out" | Compress the vocal | two passes, 5 to 1 then 3 to 1 on the peaks, a 115 ms repeat, more reverb. Never pitch |
| "mute the vocals at the start, you can hear me breathing" | Both voice tracks silent until the first word | a gate that opens 0.35 s before the first word, found from the vocal's level |
| "let me sing to it", "add the beeps" | A backing for the iPad: 4 beeps, a gap, a count of four, the guitar | 1000, 1500, 2000 and 2500 Hz beeps 0.5 s apart, guitar at 10.5 s, written to `sync.json` |
| "line it up" | Put an overdubbed vocal in time with the guitar | see below |
| "how was the singing pitch" | Pitch of the voice against the notes | autocorrelation pitch track, held frames only, cents from the nearest note, by note and through the song |
| "what's the BPM", "am I in time" | Tempo through the take | `take_analyse.py`, 15 second windows, against the click |
| "reset the REAPER view" | Whole project in view, live tracks at the top | 40295, 40913 |

## Lining up an overdub: what worked, in order of trust

1. **The iPad's sound in the background of the vocal mic** (no earplugs): cross-correlate the vocal with the
   guitar. Exact, and a clear single peak.
2. **The four beeps with an earplug held on the mic:** search only the quiet before the singing, one narrow band
   a beep, at the 0.5 s spacing, then refine on the waveform. Clear when all four show; twice only two showed.
3. **Phrasing against the guide vocal** (when the backing has his earlier voice in it): cross-correlate the
   speech-band envelopes, the guitar taken out of the old mic's envelope first. A 13 sd single peak.
4. **Where he comes in on an earlier take** (8 and a half bars after the guitar starts), scaled by tempo: an
   estimate, good to a beat.
5. Matching sung notes to the guitar's chords: did not give a single answer. Not to be used alone.

**The rule it taught:** say whether a line-up is measured or estimated. The first one that night was a false
match on faint beeps and was presented as measured.

## Things the tools must do that cost time by hand

- Start REAPER rolling the moment he says he will play, and say "rolling": a vocal was lost waiting for "go".
- Check the pickup track has signal after every take: three takes had the guitar unplugged.
- Read clipping after every take and say which dial: the Scarlett's mic gain is the one by the XLR socket, not
  the Mini's. About quarter to 2 was clean; 3 o'clock clipped on 9% of what he sang.
- Before a new take, move the last take's items to muted tracks, chosen by track, never by item index.
- A dialog in REAPER freezes the daemon ("Record Warning" when nothing is armed, "Save Project" on an untitled
  project): list REAPER's windows, close it, re-arm, go again.
- The click through the iPad's speaker is recorded by the mic and reads as a perfect 118: use the silent, flash
  only click, or measure tempo on the pickup track.
- He records best live, guitar and voice together. Do not offer stitching or rearranging. Never tune the voice.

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

## The commands to build, so one ask is one call (Jon, 28 Nov: "let's make sure we have the rich API commands ready")

**There today (coordinator `intent.rs`, 16 tools):** `reaper_online`, `reaper_get_project`, `reaper_save_project`,
`reaper_transport`, `reaper_action`, `reaper_script` (any Lua), `reaper_undo`, `reaper_set_tempo`,
`reaper_metronome`, `reaper_add_track`, `reaper_set_track`, `reaper_remove_track`, `reaper_remove_all_tracks`,
`reaper_add_fx`, `reaper_list_fx`, `reaper_list_fx_params`. Enough to do everything inside REAPER by hand
through `reaper_script`, which is how this session ran. Nothing below exists as its own command yet.

**To build, each one call, each answering with what it did and what it measured:**

| Command | Does | Answers with |
| --- | --- | --- |
| `session_record(tracks?)` | Arm the named tracks (default the live pair), park anything already on them, go to the start, record | "rolling", confirmed from the play state 2 seconds later |
| `session_stop(keep=true)` | Stop and keep, or stop and bin (items and files) | the take's files and length |
| `take_analyse()` | Levels and clipping on each track, tempo in 15 s windows and tuning by string on the pickup; says so if the pickup is silent | the numbers, and which dial to turn if it clipped |
| `take_trim(last_full_run)` | Find the false starts by the quiet gaps and trim to the last full run, undoably | where it cut |
| `take_bin()` / `take_park(name)` | Delete the live take and its files / move it to muted tracks | what went |
| `level_test(seconds)` | Record at the end, measure, remove | peak and floor on each input |
| `backing_make(with_beeps, guide_vocal_db?)` | The sing-to file: beeps, gap, count at the take's tempo, the guitar, a guide vocal if asked | the file, on the iPad page, and its sync record |
| `overdub_align()` | Line a new vocal up: bleed, then beeps, then phrasing, then the earlier entry point | the offset, and "measured" or "estimated" with how |
| `voice_pitch()` | Pitch of the voice on its own track: on the note, flat, sharp, by note, through the song | the numbers. Never changes pitch |
| `mix_publish(changes)` | Remix with named changes (vocal dB, reverb, guitar dB, chorus, compress, mute before first word) and replace the song's entry on the iPad page | the entry's name |
| `project_reset(song)` | Back up the .rpp, clear the tracks, two fresh armed ones | the backup's name |
| `reaper_unblock()` | Find and close a dialog that has frozen the daemon, re-arm if that was the cause | what the dialog said |

Each is the hand procedure in the table at the top, with its checks built in. Order to build: `session_record`,
`session_stop`, `take_analyse` first (most used), then `mix_publish`, then the overdub three.

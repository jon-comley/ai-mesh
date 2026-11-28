//! "Set up room": the REAPER tile that gets an amp, a mic and an interface to a
//! good recording level and tone before a song is recorded.
//!
//! The process was worked by hand on 28 Nov 2026 (a Martin D-18 and a Shure 10A
//! through a Fishman Loudbox Mini, a Rode on the amp into a Scarlett Solo) and
//! this module is that process written down:
//!
//! 0. Ask how the guitar and the voice reach the interface: through the amp, or
//!    straight in ([`Layout`]). That decides the tracks, the dials and the advice.
//! 1. Show a starting position for every dial; the player sets them and ticks each.
//! 2. Listen in short "goes": silence, guitar only, voice only, both together.
//! 3. Measure each go inside REAPER (`measure.lua`): level, clipping, noise floor
//!    and a third-octave spectrum.
//! 4. Turn the numbers into dial moves with the fixed rules in [`advise`]. No
//!    model is involved: numbers in, rules out.
//! 5. The player makes the moves, ticks them, and the same go is heard again
//!    until it asks for nothing. Then the next go.
//!
//! The tile cannot see a dial, so every position here is what the player was last
//! told and ticked. Tone numbers from fifteen seconds of playing move two or
//! three dB from one go to the next on their own, so the rules have wide dead
//! bands and move a dial an hour at a time.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The measuring script, run inside REAPER. `TRACK` and `BACK` are filled in by
/// [`measure_lua`].
const MEASURE_LUA: &str = include_str!("measure.lua");

/// Third-octave band centres `measure.lua` reports, in order.
pub const BANDS_HZ: [u32; 23] = [
    63, 80, 100, 125, 160, 200, 250, 315, 400, 500, 630, 800, 1000, 1250, 1600, 2000, 2500, 3150,
    4000, 5000, 6300, 8000, 10000,
];

/// A dial position, in minutes of travel up from 7 o'clock (fully down) to
/// 5 o'clock (fully up). The amp's dials have a line and no numbers, so every
/// position is spoken as a clock time.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Dial(pub u16);

impl Dial {
    pub const DOWN: Dial = Dial(0);
    pub const UP: Dial = Dial(600);

    /// The position at a clock time: `clock(10, 0)`, `clock(2, 30)`. Hours 7 to
    /// 12 are the left half of the dial, 1 to 5 the right.
    pub fn clock(hour: u16, minute: u16) -> Dial {
        let travel = if hour >= 7 { hour - 7 } else { hour + 5 };
        Dial((travel * 60 + minute).min(Self::UP.0))
    }

    /// Hours of travel from fully down.
    pub fn hours(self) -> f64 {
        f64::from(self.0) / 60.0
    }

    /// This position moved by `hours` (negative is down), to the nearest five
    /// minutes, stopping at the ends of the dial.
    pub fn moved(self, hours: f64) -> Dial {
        let minutes = (f64::from(self.0) + hours * 60.0).clamp(0.0, f64::from(Self::UP.0));
        Dial(((minutes / 5.0).round() * 5.0) as u16)
    }

    /// The position as a player would say it: "10 o'clock", "half past 2",
    /// "twenty to 2".
    pub fn words(self) -> String {
        let total = 7 * 60 + (self.0.min(Self::UP.0) / 5) * 5;
        let twelve = |h: u16| if h > 12 { h - 12 } else { h };
        let (hour, minute) = (total / 60, total % 60);
        let (h, next) = (twelve(hour), twelve(hour + 1));
        match minute {
            0 => format!("{h} o'clock"),
            5 => format!("five past {h}"),
            10 => format!("ten past {h}"),
            15 => format!("quarter past {h}"),
            20 => format!("twenty past {h}"),
            25 => format!("twenty-five past {h}"),
            30 => format!("half past {h}"),
            35 => format!("twenty-five to {next}"),
            40 => format!("twenty to {next}"),
            45 => format!("quarter to {next}"),
            50 => format!("ten to {next}"),
            _ => format!("five to {next}"),
        }
    }
}

/// How one sound reaches the interface.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// Through the amp, with the Rode in front of the amp.
    #[default]
    Amp,
    /// Straight into the interface: the guitar's lead into the jack socket, or
    /// the Rode in front of the singer.
    Direct,
}

/// The first stage of the tile: amp or direct, for the guitar and for the voice.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Layout {
    pub guitar: Source,
    pub vocal: Source,
}

/// What a track holds.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Guitar and voice together, as the Rode hears them off the amp.
    Room,
    Guitar,
    Vocal,
}

/// A REAPER track the goes are recorded on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Track {
    pub role: Role,
    pub name: &'static str,
    /// REAPER's mono input index: 0 is Input 1.
    pub input: u8,
}

impl Layout {
    /// A Scarlett Solo has one mic socket and one jack socket. The amp can only
    /// be heard through the mic socket, so a guitar on the amp and a voice
    /// straight in would both need it.
    pub fn check(self) -> Result<(), &'static str> {
        if self.guitar == Source::Amp && self.vocal == Source::Direct {
            return Err(
                "Not possible on the Scarlett Solo: the amp and a vocal mic would both need \
                 its one mic socket. Put the guitar straight in too, or the voice through the amp.",
            );
        }
        Ok(())
    }

    /// One track when everything comes off the amp; otherwise the guitar on the
    /// jack socket (Input 1) and the Rode on the mic socket (Input 2).
    pub fn tracks(self) -> Vec<Track> {
        if self.guitar == Source::Amp {
            return vec![Track {
                role: Role::Room,
                name: "Room",
                input: 1,
            }];
        }
        vec![
            Track {
                role: Role::Guitar,
                name: "Guitar",
                input: 0,
            },
            Track {
                role: Role::Vocal,
                name: "Vocal",
                input: 1,
            },
        ]
    }

    fn uses_amp(self) -> bool {
        self.guitar == Source::Amp || self.vocal == Source::Amp
    }

    /// Whether a dial of the kit is in play for this layout.
    fn uses(self, dial: &str) -> bool {
        match dial {
            d if d.starts_with("inst_") => self.guitar == Source::Amp,
            d if d.starts_with("mic_") => self.vocal == Source::Amp,
            "master" => self.uses_amp(),
            "scarlett_inst_gain" => self.guitar == Source::Direct,
            _ => true,
        }
    }

    /// Which track is judged for the guitar, and for the voice.
    fn role_for(self, step: Step) -> Option<Role> {
        let one_track = self.guitar == Source::Amp;
        match step {
            Step::Guitar => Some(if one_track { Role::Room } else { Role::Guitar }),
            Step::Voice => Some(if one_track { Role::Room } else { Role::Vocal }),
            _ => None,
        }
    }
}

/// One dial of the kit in the room.
pub struct DialSpec {
    pub id: &'static str,
    pub device: &'static str,
    pub label: &'static str,
    pub start: Dial,
}

/// The dials of the room this was built in, with the positions the first night
/// ended on as the starting point for a new song. Measured that night and used
/// by the rules: the Loudbox Mini's gain and tone dials give about 3 dB an hour
/// (its Mid works from about 630 to 1250 Hz), the Scarlett Solo's mic gain about
/// 10 dB an hour between 2 and 3 o'clock, with little below that.
pub fn kit() -> Vec<DialSpec> {
    let d = |id, device, label, start| DialSpec {
        id,
        device,
        label,
        start,
    };
    const INST: &str = "Loudbox Mini, instrument channel";
    const MIC: &str = "Loudbox Mini, mic channel";
    vec![
        d("inst_gain", INST, "Gain", Dial::clock(10, 0)),
        d("inst_low", INST, "Low", Dial::clock(9, 0)),
        d("inst_mid", INST, "Mid", Dial::clock(2, 0)),
        d("inst_high", INST, "High", Dial::clock(2, 0)),
        d("inst_reverb", INST, "Reverb", Dial::DOWN),
        d("inst_chorus", INST, "Chorus", Dial::DOWN),
        d("mic_gain", MIC, "Gain", Dial::clock(3, 0)),
        d("mic_low", MIC, "Low", Dial::clock(9, 0)),
        d("mic_high", MIC, "High", Dial::clock(2, 0)),
        d("mic_reverb", MIC, "Reverb", Dial::DOWN),
        d("master", "Loudbox Mini", "Master", Dial::clock(9, 0)),
        d(
            "scarlett_gain",
            "Scarlett Solo",
            "Mic gain",
            Dial::clock(1, 40),
        ),
        // Not measured yet: no take has been made through the jack socket.
        d(
            "scarlett_inst_gain",
            "Scarlett Solo",
            "Instrument gain (Input 1)",
            Dial::clock(12, 0),
        ),
    ]
}

/// Things to set that are not clock dials, for a layout. Shown with the starting
/// dials, each with its own tick.
pub fn fixed_notes(layout: Layout) -> Vec<String> {
    let mut n: Vec<&str> = Vec::new();
    match layout.guitar {
        Source::Amp => {
            n.push("Guitar lead: into the Loudbox Mini's instrument input");
            n.push("Loudbox Mini: Phase button out");
        }
        Source::Direct => {
            n.push("Guitar lead: into the Scarlett's jack socket (Input 1), INST button on");
        }
    }
    n.push("Guitar pickup (Anthem): volume wheel full");
    n.push("Guitar pickup (Anthem): mix wheel three quarters to mic");
    match layout.vocal {
        Source::Amp => n.push("Shure: into the Loudbox Mini's mic input"),
        Source::Direct => n.push(
            "Rode: in front of your mouth, 15 to 20 cm away, tilted up and away from the guitar",
        ),
    }
    if layout.uses_amp() {
        n.push(
            "Rode: 25 cm from the amp's grille, aimed between the middle of the speaker and its \
             edge, facing away from you",
        );
        n.push("Reverb stays off on the amp: it goes on in REAPER, where it can be undone");
    }
    n.push("Scarlett Solo: 48V on, the Rode in the mic socket (Input 2)");
    n.into_iter().map(String::from).collect()
}

/// dB per hour of dial the rules assume for the amp's gain and tone dials.
const AMP_DB_PER_HOUR: f64 = 3.0;
/// dB per hour of the interface's mic gain, in the part of its travel that does
/// anything.
const INTERFACE_DB_PER_HOUR: f64 = 10.0;

/// What the guitar should sound like. A mahogany dreadnought such as a D-18 is
/// dry with a forward midrange, so its target wants more from 630 to 1250 Hz.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    #[default]
    ForwardMids,
    Neutral,
}

/// Where the process has got to.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// Set every starting dial and tick it.
    Dials,
    Silence,
    Guitar,
    Voice,
    Both,
    Done,
}

impl Step {
    /// Seconds recorded for this step's go.
    pub fn seconds(self) -> u64 {
        match self {
            Step::Silence => 5,
            Step::Guitar | Step::Voice => 15,
            Step::Both => 20,
            Step::Dials | Step::Done => 0,
        }
    }

    fn next(self) -> Step {
        match self {
            Step::Dials => Step::Silence,
            Step::Silence => Step::Guitar,
            Step::Guitar => Step::Voice,
            Step::Voice => Step::Both,
            Step::Both | Step::Done => Step::Done,
        }
    }

    /// What the player is asked to do for this go.
    pub fn ask(self) -> &'static str {
        match self {
            Step::Dials => "Set each of these, tick it, then press Listen.",
            Step::Silence => "Silence: amp on, hands off the strings, nobody sings.",
            Step::Guitar => "Guitar only: play it as you will on the recording.",
            Step::Voice => "Voice only: sing it as you will on the recording, no guitar.",
            Step::Both => "Both together: sing and play as you will on the recording.",
            Step::Done => "The room is set up.",
        }
    }
}

/// What `measure.lua` found in one go.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    pub secs: f64,
    pub peak_db: f64,
    pub rms_db: f64,
    pub floor_db: f64,
    pub clipped: u64,
    pub ring_hz: f64,
    pub ring_db: f64,
    pub bands_db: Vec<f64>,
}

impl Measurement {
    /// Read the one line of JSON `measure.lua` returns. Anything else (a Lua
    /// error, a timeout) is the error text itself.
    pub fn parse(reply: &str) -> Result<Measurement, String> {
        let m: Measurement =
            serde_json::from_str(reply.trim()).map_err(|_| reply.trim().to_string())?;
        if m.bands_db.len() != BANDS_HZ.len() {
            return Err(format!(
                "the measurement has {} bands, not {}",
                m.bands_db.len(),
                BANDS_HZ.len()
            ));
        }
        Ok(m)
    }

    /// Mean level of the bands centred from `lo` to `hi` Hz.
    fn mean(&self, lo: u32, hi: u32) -> f64 {
        let picked: Vec<f64> = BANDS_HZ
            .iter()
            .zip(&self.bands_db)
            .filter(|(hz, _)| (lo..=hi).contains(*hz))
            .map(|(_, db)| *db)
            .collect();
        picked.iter().sum::<f64>() / picked.len().max(1) as f64
    }

    /// The body of a guitar or a voice, 315 to 500 Hz: what the rest is judged
    /// against.
    fn body(&self) -> f64 {
        self.mean(315, 500)
    }

    /// Midrange, 630 to 1250 Hz, against the body.
    pub fn mids(&self) -> f64 {
        self.mean(630, 1250) - self.body()
    }

    /// Top end, 2 to 5 kHz, against the body.
    pub fn top(&self) -> f64 {
        self.mean(2000, 5000) - self.body()
    }

    /// Bottom, 100 to 200 Hz, against the body.
    pub fn boom(&self) -> f64 {
        self.mean(100, 200) - self.body()
    }

    /// Where the words of a voice are heard, 2 to 4 kHz, against 315 to 630 Hz.
    pub fn presence(&self) -> f64 {
        self.mean(2000, 4000) - self.mean(315, 630)
    }

    /// The chest of a voice close to a mic: the strongest band from 160 to
    /// 250 Hz against 400 to 630 Hz.
    pub fn chest(&self) -> f64 {
        let low = BANDS_HZ
            .iter()
            .zip(&self.bands_db)
            .filter(|(hz, _)| (160..=250).contains(*hz))
            .map(|(_, db)| *db)
            .fold(f64::MIN, f64::max);
        low - self.mean(400, 630)
    }
}

/// One thing for the player to do, with its tick box.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Move {
    /// The whole instruction: "Loudbox Mini, mic channel, Gain: from 12 o'clock
    /// up to 3 o'clock".
    pub text: String,
    /// The dial it moves and where to, so the session can keep the position.
    /// `None` for a note such as the Rode's place.
    pub dial: Option<(String, Dial)>,
}

/// One go that was heard: a measurement for each track recorded.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Go {
    pub step: Step,
    /// Where the interface's mic gain stood, so a guitar go and a voice go at
    /// different gains can still be compared.
    pub interface_gain: Dial,
    pub heard: Vec<(Role, Measurement)>,
}

/// A song being set up, and afterwards the record of how it was set.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub song: String,
    pub capo: u8,
    pub style: String,
    pub target: Target,
    pub layout: Layout,
    pub step: Step,
    /// Every dial's position as last told to the player and ticked.
    pub dials: BTreeMap<String, Dial>,
    /// What the player still has to do before the next go.
    pub pending: Vec<Move>,
    /// What the last go showed, in plain words.
    pub findings: Vec<String>,
    pub goes: Vec<Go>,
}

impl Session {
    /// A new song. Its dials start from `from` (the last song set up in this
    /// room with the same layout) or from the kit's own starting positions.
    pub fn start(
        song: &str,
        capo: u8,
        style: &str,
        target: Target,
        layout: Layout,
        from: Option<&BTreeMap<String, Dial>>,
    ) -> Result<Session, &'static str> {
        layout.check()?;
        let kit = kit();
        let dials: BTreeMap<String, Dial> = kit
            .iter()
            .map(|d| {
                let pos = from.and_then(|f| f.get(d.id)).copied().unwrap_or(d.start);
                (d.id.to_string(), pos)
            })
            .collect();
        let note = |text: String| Move { text, dial: None };
        let mut pending: Vec<Move> = fixed_notes(layout).into_iter().map(note).collect();
        pending.extend(kit.iter().filter(|d| layout.uses(d.id)).map(|d| {
            note(format!(
                "{}, {}: {}",
                d.device,
                d.label,
                dials[d.id].words()
            ))
        }));
        if capo > 0 {
            pending.push(note(format!("Capo on fret {capo}, and tune with it on")));
        }
        Ok(Session {
            song: song.trim().to_string(),
            capo,
            style: style.trim().to_string(),
            target,
            layout,
            step: Step::Dials,
            dials,
            pending,
            findings: Vec::new(),
            goes: Vec::new(),
        })
    }

    /// The player has ticked everything pending: keep the new positions.
    pub fn apply_pending(&mut self) {
        for m in self.pending.drain(..) {
            if let Some((id, to)) = m.dial {
                self.dials.insert(id, to);
            }
        }
    }

    /// The step whose go is recorded when Listen is pressed.
    pub fn listening_step(&self) -> Step {
        if self.step == Step::Dials {
            Step::Silence
        } else {
            self.step
        }
    }

    /// Take in a go that was just measured: work out the moves, and go on to the
    /// next step when there are none.
    pub fn heard(&mut self, step: Step, heard: Vec<(Role, Measurement)>) {
        let advice = advise(self, step, &heard);
        self.goes.push(Go {
            step,
            interface_gain: self.dials["scarlett_gain"],
            heard,
        });
        self.findings = advice.findings;
        self.pending = advice.moves;
        self.step = if self.pending.is_empty() {
            step.next()
        } else {
            step
        };
    }

    /// Leave the current step as it is and go on.
    pub fn skip(&mut self) {
        self.apply_pending();
        self.findings.clear();
        self.step = self.step.next();
    }

    /// The room track's level in the last go of `step`, as it would read with
    /// the interface's gain fully down, so goes at different gains compare.
    fn room_level_of(&self, step: Step) -> Option<f64> {
        let go = self.goes.iter().rev().find(|g| g.step == step)?;
        let (_, m) = go.heard.iter().find(|(r, _)| *r == Role::Room)?;
        Some(m.rms_db - go.interface_gain.hours() * INTERFACE_DB_PER_HOUR)
    }
}

/// What a go showed and what to do about it.
#[derive(Debug, Default, PartialEq)]
pub struct Advice {
    pub findings: Vec<String>,
    pub moves: Vec<Move>,
}

impl Advice {
    fn say(&mut self, text: impl Into<String>) {
        self.findings.push(text.into());
    }

    /// Something to do that is not a clock dial.
    fn note(&mut self, text: &str) {
        if !self.moves.iter().any(|m| m.text == text) {
            self.moves.push(Move {
                text: text.to_string(),
                dial: None,
            });
        }
    }

    /// Move a dial by `hours`. At the end of its travel the dial cannot help,
    /// and the finding says what can.
    fn turn(&mut self, s: &Session, id: &str, hours: f64, instead: &str) {
        if self
            .moves
            .iter()
            .any(|m| m.dial.as_ref().is_some_and(|(d, _)| d == id))
        {
            return; // one move a go for each dial
        }
        let spec = kit().into_iter().find(|d| d.id == id).expect("known dial");
        let from = s.dials[id];
        let to = from.moved(hours);
        if to == from {
            let end = if hours > 0.0 { "up" } else { "down" };
            self.say(format!(
                "{} {} is already fully {end}. {instead}",
                spec.device, spec.label
            ));
            return;
        }
        let way = if to > from { "up" } else { "back" };
        self.moves.push(Move {
            text: format!(
                "{}, {}: from {} {way} to {}",
                spec.device,
                spec.label,
                from.words(),
                to.words()
            ),
            dial: Some((id.to_string(), to)),
        });
    }

    /// Bring a track's recorded peak to `aim` dB with its gain dial on the
    /// interface, when it is outside `low..=high`.
    fn level(&mut self, s: &Session, role: Role, peak: f64, (low, high, aim): (f64, f64, f64)) {
        let name = track_label(role);
        if (low..=high).contains(&peak) {
            self.say(format!("{name} level: peaks at {peak:.0} dB. Good."));
            return;
        }
        let word = if peak > high { "too hot" } else { "low" };
        self.say(format!(
            "{name} level: peaks at {peak:.0} dB, {word}. Aiming for {aim:.0}."
        ));
        let hours = ((aim - peak) / INTERFACE_DB_PER_HOUR).clamp(-1.5, 1.5);
        let instead = if s.layout.uses_amp() && role != Role::Guitar {
            "Turn the amp's Master instead."
        } else {
            "Move the mic, or turn the pickup's volume wheel."
        };
        self.turn(s, gain_dial(role), hours, instead);
    }
}

fn track_label(role: Role) -> &'static str {
    match role {
        Role::Room => "Recording",
        Role::Guitar => "Guitar track",
        Role::Vocal => "Vocal track",
    }
}

/// The interface dial that sets a track's recorded level.
fn gain_dial(role: Role) -> &'static str {
    match role {
        Role::Guitar => "scarlett_inst_gain",
        Role::Room | Role::Vocal => "scarlett_gain",
    }
}

/// Peak window and aim for a track, alone and with everything playing. The room
/// track holds both sounds, so the guitar alone is kept lower on it.
fn peak_window(role: Role, step: Step) -> (f64, f64, f64) {
    match (role, step) {
        (Role::Room, Step::Guitar) => (-19.0, -10.0, -14.0),
        (Role::Room, _) => (-11.0, -6.0, -8.0),
        (Role::Guitar, _) => (-18.0, -8.0, -12.0),
        (Role::Vocal, _) => (-14.0, -6.0, -10.0),
    }
}

/// Hours to move an amp dial for a shortfall of `db`, a whole hour at a time and
/// never more than `most`.
fn amp_hours(db: f64, most: f64) -> f64 {
    (db / AMP_DB_PER_HOUR).round().clamp(-most, most)
}

/// The rules. The thresholds came from the takes of 28 Nov 2026, all made
/// through the amp; the numbers either side of each move that night are in the
/// tests. Straight into the interface there are no amp dials, so the same
/// measurements lead to the pickup's mix wheel and the mic's place instead:
/// those moves have not been tried on a real take yet.
pub fn advise(s: &Session, step: Step, heard: &[(Role, Measurement)]) -> Advice {
    let mut a = Advice::default();
    let get = |role: Role| heard.iter().find(|(r, _)| *r == role).map(|(_, m)| m);

    // A track with nothing on it, or one that clipped, stops everything else.
    for (role, m) in heard {
        // A mic always hears the room. A guitar lead is silent until played.
        let should_sound = *role != Role::Guitar || matches!(step, Step::Guitar | Step::Both);
        if should_sound && m.peak_db < if *role == Role::Guitar { -70.0 } else { -90.0 } {
            a.say(format!(
                "{}: nothing is reaching REAPER (peak {:.0} dB).",
                track_label(*role),
                m.peak_db
            ));
            a.note(match role {
                Role::Guitar => {
                    "Check the guitar lead is in the Scarlett's jack socket, INST is on, and \
                     the pickup's volume wheel is up"
                }
                _ => "Check the Rode's lead, the 48V light, and that the mic gain dial is up",
            });
        } else if m.clipped > 0 {
            a.say(format!(
                "{} clipped: {} samples hit the top. That is in the take for good.",
                track_label(*role),
                m.clipped
            ));
            a.turn(
                s,
                gain_dial(*role),
                -1.0,
                "Play or sing further from the mic.",
            );
        }
    }
    if !a.moves.is_empty() {
        return a;
    }

    match step {
        Step::Silence => {
            for (role, m) in heard {
                silence(&mut a, *role, m);
            }
        }
        Step::Guitar => {
            if let Some(role) = s.layout.role_for(step)
                && let Some(m) = get(role)
            {
                a.level(s, role, m.peak_db, peak_window(role, step));
                guitar_tone(&mut a, s, m);
            }
        }
        Step::Voice => {
            if let Some(role) = s.layout.role_for(step)
                && let Some(m) = get(role)
            {
                if role == Role::Room {
                    balance(&mut a, s, m);
                    if m.peak_db > -6.0 {
                        a.level(s, role, m.peak_db, (-90.0, -6.0, -9.0));
                    }
                } else {
                    a.level(s, role, m.peak_db, peak_window(role, step));
                }
                voice_tone(&mut a, s, m);
            }
        }
        Step::Both => {
            for (role, m) in heard {
                a.level(s, *role, m.peak_db, peak_window(*role, step));
            }
        }
        Step::Dials | Step::Done => {}
    }
    if a.moves.is_empty() && step != Step::Dials && step != Step::Done {
        a.say("Nothing to change.");
    }
    a
}

fn silence(a: &mut Advice, role: Role, m: &Measurement) {
    let name = track_label(role);
    if role == Role::Guitar {
        // A lead with nobody playing should be near silent.
        if m.floor_db > -70.0 {
            a.say(format!(
                "{name}: {:.0} dB of noise on the guitar lead with nobody playing.",
                m.floor_db
            ));
            a.note("Move the guitar lead away from power leads and chargers");
        } else {
            a.say(format!("{name}: silent with nobody playing. Good."));
        }
        return;
    }
    if m.floor_db <= -55.0 {
        a.say(format!(
            "{name}: noise floor {:.0} dB. Quiet enough.",
            m.floor_db
        ));
    } else {
        a.say(format!(
            "{name}: noise floor {:.0} dB, which is high. Something in the room is running, or \
             the Rode is close to the amp's hiss.",
            m.floor_db
        ));
    }
    // With nobody playing, a line standing out of the noise is hum or a ring.
    // With someone playing it is a note, so only the silence go is asked.
    if m.ring_db >= 20.0 {
        let hum = [50.0, 100.0, 150.0]
            .iter()
            .any(|h| (m.ring_hz - h).abs() <= h * 0.04);
        if hum {
            a.say(format!(
                "Mains hum at {:.0} Hz stands {:.0} dB out of the noise.",
                m.ring_hz, m.ring_db
            ));
            a.note("Move the mic and guitar leads away from power leads and chargers");
        } else {
            a.say(format!(
                "A steady tone at {:.0} Hz stands {:.0} dB out of the noise: the start of \
                 feedback.",
                m.ring_hz, m.ring_db
            ));
            a.note("Loudbox Mini: press the Phase button");
        }
    }
}

fn guitar_tone(a: &mut Advice, s: &Session, m: &Measurement) {
    let amp = s.layout.guitar == Source::Amp;
    let (mids, top, boom) = (m.mids(), m.top(), m.boom());
    // The pickup's mix wheel is the one tone control a guitar has straight in,
    // so only the first fault found gets to move it.
    let wheel = |a: &mut Advice, text: &str| {
        if !a.moves.iter().any(|m| m.text.starts_with("Guitar pickup")) {
            a.note(text);
        }
    };
    if boom > 0.0 {
        a.say(format!(
            "Bottom (100 to 200 Hz) is {boom:.0} dB over the body: boomy."
        ));
        if amp {
            let hours = if boom > 4.0 { -2.0 } else { -1.0 };
            a.turn(s, "inst_low", hours, "Move the Rode back from the amp.");
        } else {
            wheel(a, "Guitar pickup (Anthem): mix wheel a little toward piezo");
        }
    }
    if top < -25.0 {
        a.say(format!(
            "Top end (2 to 5 kHz) is {:.0} dB under the body: dull.",
            -top
        ));
        if amp {
            a.turn(
                s,
                "inst_high",
                1.0,
                "Aim the Rode nearer the middle of the speaker.",
            );
        } else {
            wheel(a, "Guitar pickup (Anthem): mix wheel a little toward piezo");
        }
    } else if top > -12.0 {
        a.say(format!(
            "Top end (2 to 5 kHz) is only {:.0} dB under the body: harsh.",
            -top
        ));
        if amp {
            a.turn(
                s,
                "inst_high",
                -1.0,
                "Aim the Rode nearer the edge of the speaker.",
            );
        } else {
            wheel(a, "Guitar pickup (Anthem): mix wheel a little toward mic");
        }
    }
    let (want, floor, ceiling) = match s.target {
        Target::ForwardMids => (-9.0, -11.5, -4.0),
        Target::Neutral => (-11.0, -15.0, -6.0),
    };
    if mids < floor || mids > ceiling {
        let word = if mids < floor { "scooped" } else { "honky" };
        a.say(format!(
            "Mids (630 to 1250 Hz) sit {:.0} dB under the body: {word} for this guitar.",
            -mids
        ));
        if amp {
            a.turn(
                s,
                "inst_mid",
                amp_hours(want - mids, 2.0),
                "Move the pickup's mix wheel instead.",
            );
        } else if mids < floor {
            wheel(a, "Guitar pickup (Anthem): mix wheel a little toward mic");
        } else {
            wheel(a, "Guitar pickup (Anthem): mix wheel a little toward piezo");
        }
    } else {
        a.say(format!("Mids sit {:.0} dB under the body. Good.", -mids));
    }
}

/// Voice against guitar, when both are on the one room track.
fn balance(a: &mut Advice, s: &Session, m: &Measurement) {
    let Some(guitar) = s.room_level_of(Step::Guitar) else {
        a.say("Balance: no guitar go to compare the voice with.");
        return;
    };
    let voice = m.rms_db - s.dials["scarlett_gain"].hours() * INTERFACE_DB_PER_HOUR;
    let over = voice - guitar;
    if (3.0..=6.0).contains(&over) {
        a.say(format!(
            "Balance: voice {over:.0} dB over the guitar. Good."
        ));
        return;
    }
    let word = if over < 3.0 { "too quiet" } else { "too loud" };
    a.say(format!(
        "Balance: voice {over:+.0} dB against the guitar, {word}. It should be 3 to 6 over."
    ));
    a.turn(
        s,
        "mic_gain",
        amp_hours(4.5 - over, 3.0),
        "Turn the instrument channel's Gain the other way.",
    );
}

fn voice_tone(a: &mut Advice, s: &Session, m: &Measurement) {
    let amp = s.layout.vocal == Source::Amp;
    let (presence, chest) = (m.presence(), m.chest());
    if presence < -15.0 {
        a.say(format!(
            "Words (2 to 4 kHz) are {:.0} dB under the voice's body: muffled.",
            -presence
        ));
        if amp {
            let hours = if presence < -17.0 { 2.0 } else { 1.0 };
            a.turn(
                s,
                "mic_high",
                hours,
                "Sing closer to the middle of the mic.",
            );
        } else {
            a.note("Rode: aim it straight at your mouth");
        }
    } else if presence > -6.0 {
        a.say("Words (2 to 4 kHz) are very forward: sharp.");
        if amp {
            a.turn(s, "mic_high", -1.0, "Sing a little off the mic's axis.");
        } else {
            a.note("Rode: turn it a little to one side of your mouth");
        }
    } else {
        a.say("Words are clear.");
    }
    if chest > 7.0 {
        a.say(format!(
            "Chest (around 200 Hz) is {chest:.0} dB over the voice's middle: boomy, from \
             singing close to the mic."
        ));
        if amp {
            let hours = if chest > 10.0 { -2.0 } else { -1.0 };
            a.turn(
                s,
                "mic_low",
                hours,
                "Sing a hand's width further from the mic.",
            );
        } else {
            a.note("Rode: a hand's width further from your mouth");
        }
    }
}

fn lua_str(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\'', "\\'")
        .replace(['\n', '\r'], " ")
}

fn find_track_lua(track: &str) -> String {
    let target = lua_str(&track.to_lowercase());
    format!(
        "local tr = nil\n\
         for i = 0, reaper.CountTracks(0) - 1 do\n\
         \x20 local t = reaper.GetTrack(0, i)\n\
         \x20 local _, nm = reaper.GetSetMediaTrackInfo_String(t, 'P_NAME', '', false)\n\
         \x20 if nm:lower() == '{target}' then tr = t; break end\n\
         end\n\
         if not tr then error(\"no track named '{target}'\") end\n"
    )
}

/// Lua: make sure the layout's tracks exist, are the only armed tracks, are on
/// their inputs, and do not play their input back (a mic in the room with the
/// speakers feeds back).
pub fn ensure_tracks_lua(tracks: &[Track]) -> String {
    let mut lua = String::from(
        "for i = 0, reaper.CountTracks(0) - 1 do\n\
         \x20 reaper.SetMediaTrackInfo_Value(reaper.GetTrack(0, i), 'I_RECARM', 0)\n\
         end\n\
         local function ready(name, input)\n\
         \x20 local tr = nil\n\
         \x20 for i = 0, reaper.CountTracks(0) - 1 do\n\
         \x20   local t = reaper.GetTrack(0, i)\n\
         \x20   local _, nm = reaper.GetSetMediaTrackInfo_String(t, 'P_NAME', '', false)\n\
         \x20   if nm:lower() == name:lower() then tr = t; break end\n\
         \x20 end\n\
         \x20 if not tr then\n\
         \x20   local idx = reaper.CountTracks(0)\n\
         \x20   reaper.InsertTrackAtIndex(idx, true)\n\
         \x20   tr = reaper.GetTrack(0, idx)\n\
         \x20   reaper.GetSetMediaTrackInfo_String(tr, 'P_NAME', name, true)\n\
         \x20 end\n\
         \x20 reaper.SetMediaTrackInfo_Value(tr, 'I_RECINPUT', input)\n\
         \x20 reaper.SetMediaTrackInfo_Value(tr, 'I_RECARM', 1)\n\
         \x20 reaper.SetMediaTrackInfo_Value(tr, 'I_RECMON', 0)\n\
         end\n",
    );
    for t in tracks {
        lua.push_str(&format!("ready('{}', {})\n", lua_str(t.name), t.input));
    }
    lua.push_str(
        "reaper.TrackList_AdjustWindows(false)\nreaper.UpdateArrange()\nreturn 'tracks ready'\n",
    );
    lua
}

/// Lua, first half of finding the mic on a one-track layout: listen on inputs 1
/// and 2 together.
pub fn probe_inputs_lua(track: &str) -> String {
    format!(
        "{}reaper.SetMediaTrackInfo_Value(tr, 'I_RECINPUT', 1024)\n\
         reaper.Track_GetPeakHoldDB(tr, 0, true)\n\
         reaper.Track_GetPeakHoldDB(tr, 1, true)\n\
         return 'probing'\n",
        find_track_lua(track)
    )
}

/// Lua, second half, a couple of seconds later: put the track on whichever input
/// was louder. The newer Scarlett Solo has its mic socket on Input 2, the older
/// ones on Input 1, so the tile looks rather than assumes. Returns
/// `input=<1|2> in1=<dB> in2=<dB>`.
pub fn pick_input_lua(track: &str) -> String {
    format!(
        "{}local a = reaper.Track_GetPeakHoldDB(tr, 0, false) * 100\n\
         local b = reaper.Track_GetPeakHoldDB(tr, 1, false) * 100\n\
         local pick = b > a and 1 or 0\n\
         reaper.SetMediaTrackInfo_Value(tr, 'I_RECINPUT', pick)\n\
         reaper.UpdateArrange()\n\
         return string.format('input=%d in1=%.0f in2=%.0f', pick + 1, a, b)\n",
        find_track_lua(track)
    )
}

/// Lua: start recording at the end of the project. 40043 is "Go to end of
/// project", 1013 "Record" (REAPER's own names, checked on 7.86).
pub fn record_lua() -> String {
    "reaper.Main_OnCommand(40043, 0)\nreaper.Main_OnCommand(1013, 0)\nreturn 'recording'\n".into()
}

/// Lua: stop and keep what was recorded. 40667 is "Stop (save all recorded
/// media)": plain Stop can put a save-or-delete dialog on REAPER's screen.
pub fn stop_lua() -> String {
    "reaper.Main_OnCommand(40667, 0)\nreturn 'stopped'\n".into()
}

/// Lua: name the go just recorded on a track so it can be told from a real take.
pub fn label_lua(track: &str, song: &str, step: Step) -> String {
    let label = lua_str(&format!("room setup: {song} ({step:?})"));
    format!(
        "{}local n = reaper.CountTrackMediaItems(tr)\n\
         if n == 0 then error('nothing was recorded: is the track armed?') end\n\
         local take = reaper.GetActiveTake(reaper.GetTrackMediaItem(tr, n - 1))\n\
         reaper.GetSetMediaItemTakeInfo_String(take, 'P_NAME', '{label}', true)\n\
         reaper.UpdateArrange()\n\
         return 'named'\n",
        find_track_lua(track)
    )
}

/// Lua: measure the newest go on a track.
pub fn measure_lua(track: &str) -> String {
    MEASURE_LUA
        .replace("'TRACK'", &format!("'{}'", lua_str(&track.to_lowercase())))
        .replace("local back = BACK", "local back = 0")
}

#[cfg(test)]
mod tests {
    use super::*;

    const AMP: Layout = Layout {
        guitar: Source::Amp,
        vocal: Source::Amp,
    };
    const DIRECT: Layout = Layout {
        guitar: Source::Direct,
        vocal: Source::Direct,
    };

    /// A measurement with every band at -10 dB, to bend in a test.
    fn flat(peak: f64, rms: f64) -> Measurement {
        Measurement {
            secs: 14.7,
            peak_db: peak,
            rms_db: rms,
            floor_db: -45.0,
            clipped: 0,
            ring_hz: 780.0,
            ring_db: 25.0,
            bands_db: vec![-10.0; BANDS_HZ.len()],
        }
    }

    fn set(m: &mut Measurement, lo: u32, hi: u32, db: f64) {
        for (i, hz) in BANDS_HZ.iter().enumerate() {
            if (lo..=hi).contains(hz) {
                m.bands_db[i] = db;
            }
        }
    }

    /// The guitar as it ended that night: mids -9.6, top -21.5, boom -12.2.
    fn good_guitar(peak: f64, rms: f64) -> Measurement {
        let mut m = flat(peak, rms);
        set(&mut m, 630, 1250, -19.6);
        set(&mut m, 2000, 5000, -31.5);
        set(&mut m, 100, 200, -22.2);
        m
    }

    fn session(layout: Layout) -> Session {
        Session::start(
            "Test song",
            7,
            "fingerpicking",
            Target::ForwardMids,
            layout,
            None,
        )
        .unwrap()
    }

    fn room(s: &Session, step: Step, m: Measurement) -> Advice {
        advise(s, step, &[(Role::Room, m)])
    }

    fn moved(a: &Advice, id: &str) -> Option<Dial> {
        a.moves
            .iter()
            .filter_map(|m| m.dial.clone())
            .find(|(d, _)| d == id)
            .map(|(_, to)| to)
    }

    fn texts(a: &Advice) -> Vec<&str> {
        a.moves.iter().map(|m| m.text.as_str()).collect()
    }

    #[test]
    fn dial_positions_read_as_clock_times() {
        assert_eq!(Dial::DOWN.words(), "7 o'clock");
        assert_eq!(Dial::UP.words(), "5 o'clock");
        assert_eq!(Dial::clock(10, 0).words(), "10 o'clock");
        assert_eq!(Dial::clock(12, 0).words(), "12 o'clock");
        assert_eq!(Dial::clock(2, 30).words(), "half past 2");
        assert_eq!(Dial::clock(1, 40).words(), "twenty to 2");
        assert_eq!(Dial::clock(2, 45).words(), "quarter to 3");
        assert_eq!(Dial::clock(12, 35).words(), "twenty-five to 1");
        assert_eq!(Dial::clock(12, 15).words(), "quarter past 12");
    }

    #[test]
    fn a_dial_stops_at_the_ends_of_its_travel() {
        assert_eq!(Dial::clock(4, 30).moved(2.0), Dial::UP);
        assert_eq!(Dial::clock(8, 0).moved(-3.0), Dial::DOWN);
        assert_eq!(Dial::clock(12, 0).moved(2.0), Dial::clock(2, 0));
        assert_eq!(Dial::clock(2, 0).moved(-0.33), Dial::clock(1, 40));
    }

    #[test]
    fn the_solo_cannot_take_an_amp_and_a_vocal_mic() {
        let bad = Layout {
            guitar: Source::Amp,
            vocal: Source::Direct,
        };
        assert!(
            bad.check()
                .unwrap_err()
                .starts_with("Not possible on the Scarlett Solo")
        );
        assert!(Session::start("x", 0, "", Target::Neutral, bad, None).is_err());
        for ok in [
            AMP,
            DIRECT,
            Layout {
                guitar: Source::Direct,
                vocal: Source::Amp,
            },
        ] {
            assert!(ok.check().is_ok());
        }
    }

    #[test]
    fn the_layout_decides_the_tracks() {
        assert_eq!(
            AMP.tracks(),
            vec![Track {
                role: Role::Room,
                name: "Room",
                input: 1
            }]
        );
        let two = DIRECT.tracks();
        assert_eq!((two[0].name, two[0].input), ("Guitar", 0));
        assert_eq!((two[1].name, two[1].input), ("Vocal", 1));
    }

    #[test]
    fn through_the_amp_lists_every_amp_dial_and_note_to_tick() {
        let s = session(AMP);
        assert_eq!(s.step, Step::Dials);
        let all: Vec<&str> = s.pending.iter().map(|m| m.text.as_str()).collect();
        assert!(all.contains(&"Loudbox Mini, mic channel, Gain: 3 o'clock"));
        assert!(all.contains(&"Scarlett Solo, Mic gain: twenty to 2"));
        assert!(all.contains(&"Guitar lead: into the Loudbox Mini's instrument input"));
        assert!(all.contains(&"Capo on fret 7, and tune with it on"));
        assert!(!all.iter().any(|t| t.contains("Instrument gain (Input 1)")));
        assert_eq!(s.listening_step(), Step::Silence);
    }

    #[test]
    fn straight_in_lists_no_amp_dials() {
        let s = session(DIRECT);
        let all: Vec<&str> = s.pending.iter().map(|m| m.text.as_str()).collect();
        assert!(!all.iter().any(|t| t.contains("Loudbox Mini")));
        assert!(
            all.contains(&"Guitar lead: into the Scarlett's jack socket (Input 1), INST button on")
        );
        assert!(all.contains(&"Scarlett Solo, Instrument gain (Input 1): 12 o'clock"));
        assert!(
            all.iter()
                .any(|t| t.starts_with("Rode: in front of your mouth"))
        );
        assert!(!all.iter().any(|t| t.contains("amp's grille")));
    }

    #[test]
    fn guitar_straight_in_with_the_voice_on_the_amp_keeps_the_mic_channel() {
        let s = session(Layout {
            guitar: Source::Direct,
            vocal: Source::Amp,
        });
        let all: Vec<&str> = s.pending.iter().map(|m| m.text.as_str()).collect();
        assert!(all.contains(&"Loudbox Mini, mic channel, Gain: 3 o'clock"));
        assert!(all.contains(&"Loudbox Mini, Master: 9 o'clock"));
        assert!(!all.iter().any(|t| t.contains("instrument channel")));
        assert!(all.iter().any(|t| t.contains("amp's grille")));
    }

    #[test]
    fn a_new_song_starts_from_the_last_songs_dials() {
        let mut last = BTreeMap::new();
        last.insert("inst_mid".to_string(), Dial::clock(1, 0));
        let s = Session::start("Next", 0, "strumming", Target::Neutral, AMP, Some(&last)).unwrap();
        assert_eq!(s.dials["inst_mid"], Dial::clock(1, 0));
        assert_eq!(s.dials["mic_gain"], Dial::clock(3, 0));
        assert!(!s.pending.iter().any(|m| m.text.starts_with("Capo")));
    }

    #[test]
    fn a_dead_mic_input_is_named_before_anything_else() {
        // 00:46: the Rode was on Input 2 and the track on Input 1.
        let a = room(&session(AMP), Step::Silence, flat(-99.6, -112.6));
        assert_eq!(
            a.findings[0],
            "Recording: nothing is reaching REAPER (peak -100 dB)."
        );
        assert_eq!(a.moves.len(), 1);
    }

    #[test]
    fn a_silent_guitar_lead_is_right_in_silence_and_wrong_when_playing() {
        let s = session(DIRECT);
        let mut lead = flat(-96.0, -104.0);
        lead.floor_db = -105.0;
        let mut mic = flat(-56.0, -68.0);
        mic.floor_db = -69.0;
        mic.ring_db = 12.0;
        let quiet = advise(
            &s,
            Step::Silence,
            &[(Role::Guitar, lead.clone()), (Role::Vocal, mic.clone())],
        );
        assert!(quiet.moves.is_empty());
        assert_eq!(
            quiet.findings[0],
            "Guitar track: silent with nobody playing. Good."
        );
        let playing = advise(
            &s,
            Step::Guitar,
            &[(Role::Guitar, lead), (Role::Vocal, mic)],
        );
        assert!(playing.findings[0].starts_with("Guitar track: nothing is reaching REAPER"));
        assert!(texts(&playing)[0].starts_with("Check the guitar lead"));
    }

    #[test]
    fn a_quiet_room_passes_and_ignores_a_weak_line() {
        // 00:50: floor -69 dB, a 149 Hz line 16 dB out.
        let mut m = flat(-56.2, -68.1);
        m.floor_db = -69.2;
        m.ring_hz = 149.0;
        m.ring_db = 16.0;
        let a = room(&session(AMP), Step::Silence, m);
        assert!(a.moves.is_empty());
        assert_eq!(
            a.findings[0],
            "Recording: noise floor -69 dB. Quiet enough."
        );
    }

    #[test]
    fn hum_and_a_ring_in_silence_get_different_cures() {
        let mut m = flat(-50.0, -60.0);
        m.floor_db = -62.0;
        m.ring_db = 24.0;
        m.ring_hz = 100.0;
        let hum = room(&session(AMP), Step::Silence, m.clone());
        assert!(texts(&hum)[0].starts_with("Move the mic and guitar leads"));
        m.ring_hz = 412.0;
        let ring = room(&session(AMP), Step::Silence, m);
        assert_eq!(texts(&ring), ["Loudbox Mini: press the Phase button"]);
    }

    #[test]
    fn a_played_note_is_not_called_a_ring() {
        // Every guitar go that night had a line near 775 Hz 20 to 28 dB out: the
        // octave of a G that kept being played.
        let a = room(&session(AMP), Step::Guitar, good_guitar(-14.0, -30.0));
        assert!(!a.findings.iter().any(|f| f.contains("feedback")));
        assert!(a.moves.is_empty());
    }

    #[test]
    fn a_low_guitar_level_goes_up_on_the_interface() {
        // 00:55: peaks at -23.5.
        let mut s = session(AMP);
        s.dials.insert("scarlett_gain".into(), Dial::clock(12, 0));
        let a = room(&s, Step::Guitar, good_guitar(-23.5, -40.6));
        assert_eq!(moved(&a, "scarlett_gain"), Some(Dial::clock(12, 55)));
        assert_eq!(
            a.findings[0],
            "Recording level: peaks at -24 dB, low. Aiming for -14."
        );
    }

    #[test]
    fn scooped_mids_bring_the_mid_dial_up_for_a_d18() {
        // 00:57, Mid at 12: mids 12 dB under the body.
        let mut s = session(AMP);
        s.dials.insert("inst_mid".into(), Dial::clock(12, 0));
        let mut m = good_guitar(-14.0, -28.0);
        set(&mut m, 630, 1250, -22.3);
        assert_eq!(
            moved(&room(&s, Step::Guitar, m.clone()), "inst_mid"),
            Some(Dial::clock(1, 0))
        );
        // The same mids are left alone when the target is neutral.
        s.target = Target::Neutral;
        assert_eq!(moved(&room(&s, Step::Guitar, m), "inst_mid"), None);
    }

    #[test]
    fn straight_in_the_same_faults_move_the_mix_wheel_once() {
        let s = session(DIRECT);
        let mut m = good_guitar(-12.0, -28.0);
        set(&mut m, 630, 1250, -22.3); // scooped
        set(&mut m, 2000, 5000, -37.0); // and dull
        let a = advise(
            &s,
            Step::Guitar,
            &[(Role::Guitar, m), (Role::Vocal, flat(-40.0, -55.0))],
        );
        assert_eq!(
            texts(&a),
            ["Guitar pickup (Anthem): mix wheel a little toward piezo"]
        );
        assert!(a.findings.iter().any(|f| f.contains("dull")));
        assert!(a.findings.iter().any(|f| f.contains("scooped")));
    }

    #[test]
    fn the_guitar_as_it_ended_asks_for_nothing() {
        // 01:19: peak -16.3.
        let mut s = session(AMP);
        s.heard(Step::Guitar, vec![(Role::Room, good_guitar(-16.3, -32.6))]);
        assert!(s.pending.is_empty());
        assert_eq!(s.findings.last().unwrap(), "Nothing to change.");
        assert_eq!(s.step, Step::Voice);
    }

    #[test]
    fn a_quiet_muffled_voice_gets_gain_high_and_low() {
        // 01:14: voice 7.7 dB under the guitar once the gains are allowed for,
        // words 18 dB down, chest 7.7 over.
        let mut s = session(AMP);
        s.dials.insert("mic_gain".into(), Dial::clock(12, 0));
        s.dials.insert("mic_high".into(), Dial::clock(12, 0));
        s.dials.insert("mic_low".into(), Dial::clock(11, 0));
        s.goes.push(Go {
            step: Step::Guitar,
            interface_gain: Dial::clock(2, 45),
            heard: vec![(Role::Room, flat(-6.7, -22.0))],
        });
        s.dials.insert("scarlett_gain".into(), Dial::clock(2, 30));
        let mut m = flat(-17.6, -32.2);
        set(&mut m, 2000, 4000, -28.0);
        set(&mut m, 160, 250, -2.3);
        let a = room(&s, Step::Voice, m);
        assert_eq!(moved(&a, "mic_gain"), Some(Dial::clock(3, 0)));
        assert_eq!(moved(&a, "mic_high"), Some(Dial::clock(2, 0)));
        assert_eq!(moved(&a, "mic_low"), Some(Dial::clock(10, 0)));
    }

    #[test]
    fn a_hot_voice_comes_down_on_the_interface_not_the_amp() {
        // 01:18: balance right, but peaks at -3.
        let mut s = session(AMP);
        s.dials.insert("scarlett_gain".into(), Dial::clock(2, 30));
        s.goes.push(Go {
            step: Step::Guitar,
            interface_gain: Dial::clock(2, 30),
            heard: vec![(Role::Room, flat(-10.0, -25.5))],
        });
        let a = room(&s, Step::Voice, flat(-3.0, -21.1));
        assert_eq!(moved(&a, "mic_gain"), None);
        assert_eq!(moved(&a, "scarlett_gain"), Some(Dial::clock(1, 55)));
    }

    #[test]
    fn a_voice_straight_in_is_set_by_level_and_the_mics_place() {
        let s = session(DIRECT);
        let mut m = flat(-20.0, -34.0);
        set(&mut m, 2000, 4000, -28.0); // muffled
        set(&mut m, 160, 250, -1.0); // chesty
        let a = advise(
            &s,
            Step::Voice,
            &[(Role::Guitar, flat(-80.0, -90.0)), (Role::Vocal, m)],
        );
        assert_eq!(moved(&a, "scarlett_gain"), Some(Dial::clock(2, 40)));
        assert_eq!(moved(&a, "mic_gain"), None);
        assert!(texts(&a).contains(&"Rode: aim it straight at your mouth"));
        assert!(texts(&a).contains(&"Rode: a hand's width further from your mouth"));
        assert!(!a.findings.iter().any(|f| f.starts_with("Balance")));
    }

    #[test]
    fn both_together_holds_each_track_in_its_window() {
        let mut s = session(AMP);
        s.dials.insert("scarlett_gain".into(), Dial::clock(2, 0));
        // 01:20: peaks at -5.
        let hot = room(&s, Step::Both, flat(-5.0, -21.8));
        assert_eq!(moved(&hot, "scarlett_gain"), Some(Dial::clock(1, 40)));
        assert!(room(&s, Step::Both, flat(-8.0, -24.0)).moves.is_empty());

        let two = advise(
            &session(DIRECT),
            Step::Both,
            &[
                (Role::Guitar, flat(-4.0, -20.0)),
                (Role::Vocal, flat(-9.0, -24.0)),
            ],
        );
        assert_eq!(moved(&two, "scarlett_inst_gain"), Some(Dial::clock(11, 10)));
        assert_eq!(moved(&two, "scarlett_gain"), None);
    }

    #[test]
    fn clipping_stops_everything_else() {
        let mut m = flat(0.0, -12.0);
        m.clipped = 50;
        let a = room(&session(AMP), Step::Guitar, m);
        assert_eq!(a.moves.len(), 1);
        assert_eq!(moved(&a, "scarlett_gain"), Some(Dial::clock(12, 40)));
    }

    #[test]
    fn a_dial_at_its_end_says_what_to_do_instead() {
        let mut s = session(AMP);
        s.dials.insert("inst_mid".into(), Dial::UP);
        let mut m = good_guitar(-14.0, -28.0);
        set(&mut m, 630, 1250, -25.0);
        let a = room(&s, Step::Guitar, m);
        assert_eq!(moved(&a, "inst_mid"), None);
        assert!(a.findings.iter().any(|f| f
            == "Loudbox Mini, instrument channel Mid is already fully up. Move the pickup's \
                mix wheel instead."));
    }

    #[test]
    fn ticked_moves_become_the_dials_and_the_same_go_is_heard_again() {
        let mut s = session(AMP);
        s.apply_pending();
        s.dials.insert("scarlett_gain".into(), Dial::clock(2, 0));
        s.step = Step::Both;
        s.heard(Step::Both, vec![(Role::Room, flat(-5.0, -21.8))]);
        assert_eq!(s.step, Step::Both);
        assert_eq!(
            s.pending[0].text,
            "Scarlett Solo, Mic gain: from 2 o'clock back to twenty to 2"
        );
        s.apply_pending();
        assert_eq!(s.dials["scarlett_gain"], Dial::clock(1, 40));
        s.heard(Step::Both, vec![(Role::Room, flat(-8.0, -24.0))]);
        assert_eq!(s.step, Step::Done);
    }

    #[test]
    fn a_session_survives_being_saved_and_read_back() {
        let mut s = session(DIRECT);
        s.heard(
            Step::Silence,
            vec![
                (Role::Guitar, flat(-96.0, -104.0)),
                (Role::Vocal, flat(-56.0, -68.0)),
            ],
        );
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Session>(&json).unwrap(), s);
    }

    #[test]
    fn a_measurement_is_read_from_the_scripts_json_or_is_its_error() {
        let bands = vec!["-10.0"; BANDS_HZ.len()].join(",");
        let json = format!(
            "{{\"secs\":14.7,\"peak_db\":-16.3,\"rms_db\":-32.6,\"floor_db\":-40.8,\
             \"clipped\":0,\"ring_hz\":782,\"ring_db\":27.9,\"bands_db\":[{bands}]}}"
        );
        let m = Measurement::parse(&json).unwrap();
        assert_eq!(m.peak_db, -16.3);
        assert_eq!(m.bands_db.len(), 23);
        assert_eq!(
            Measurement::parse("REAPER Lua error: no track named 'room'"),
            Err("REAPER Lua error: no track named 'room'".into())
        );
        let short = json.replace(&bands, "1");
        assert!(Measurement::parse(&short).unwrap_err().contains("1 bands"));
    }

    #[test]
    fn the_lua_arms_only_the_layouts_tracks_and_keeps_monitoring_off() {
        let lua = ensure_tracks_lua(&DIRECT.tracks());
        assert!(lua.contains("ready('Guitar', 0)\nready('Vocal', 1)\n"));
        assert!(lua.contains("reaper.SetMediaTrackInfo_Value(tr, 'I_RECMON', 0)"));
        assert!(lua.starts_with("for i = 0, reaper.CountTracks(0) - 1 do\n  reaper.SetMediaTrackInfo_Value(reaper.GetTrack(0, i), 'I_RECARM', 0)"));
        assert!(stop_lua().contains("40667"));
        let measure = measure_lua("Jon's Room");
        assert!(measure.contains("local target = 'jon\\'s room'"));
        assert!(measure.contains("local back = 0"));
        assert!(pick_input_lua("Room").contains("local pick = b > a and 1 or 0"));
        assert!(label_lua("Room", "Blues", Step::Voice).contains("'room setup: Blues (Voice)'"));
    }
}

//! The controls (automatable parameters) and the lock-free channel
//! between the audio thread and the editor.

use crate::dsp::band::Rules;
use crate::dsp::band::SEATS;
use crate::dsp::engine::{SECTIONS, Settings, role};
use crate::dsp::kit::{PIECES, Tone};
use crate::dsp::player::Style;
use crate::dsp::space::PLACES;
use std::sync::atomic::{AtomicU32, Ordering};
use truce::prelude::*;

#[derive(ParamEnum)]
pub enum RoleP {
    Band,
    Horns,
    Trumpets,
    Trombones,
    Tenor,
    Sousaphone,
    Drums,
}

#[derive(ParamEnum)]
pub enum VoicingP {
    Section,
    Solo,
}

#[derive(ParamEnum)]
pub enum OverlapP {
    Slur,
    Stack,
}

#[derive(ParamEnum)]
pub enum PlaceP {
    Studio,
    Club,
    Street,
    Bridge,
}

#[derive(Params)]
pub struct SecondBrassParams {
    // ---- the keyboard --------------------------------------------------
    /// Who the keyboard is: everybody (drums, sousaphone, horns from left to
    /// right) or one section.
    #[param(name = "Keys", group = "Keys", default = 0)]
    pub role: EnumParam<RoleP>,
    /// Everybody plays all the time, or every key is one player.
    #[param(name = "Voicing", group = "Keys", default = 0)]
    pub voicing: EnumParam<VoicingP>,
    /// A key pressed over a held one: where the nearest voice goes next, or
    /// one more note.
    #[param(name = "Overlap", group = "Keys", default = 0)]
    pub overlap: EnumParam<OverlapP>,
    /// Horns that double a note take the octave that suits them.
    #[param(name = "Octaves", group = "Keys", default = 1)]
    pub octaves: BoolParam,
    /// Lowest key of the horns when the keyboard is the whole band.
    #[param(name = "Split", group = "Keys", range = "discrete(36, 60)", default = 48, format = "fmt_key")]
    pub split: IntParam,
    #[param(name = "Bend Range", short_name = "Bend", group = "Keys", range = "linear(1, 12)", default = 2.0, format = "fmt_st")]
    pub bend_range: FloatParam,
    /// MIDI channels 2 to 6 and 10 go straight to a section.
    #[param(name = "MIDI Channels", short_name = "Channels", group = "Keys", default = 1)]
    pub channels: BoolParam,
    /// One channel per note (MPE controllers).
    #[param(name = "MPE", group = "Keys", default = 0)]
    pub mpe: BoolParam,

    // ---- who is out today ----------------------------------------------
    #[param(name = "Trumpets", group = "Band", range = "discrete(0, 3)", default = 3)]
    pub trumpets: IntParam,
    #[param(name = "Trombones", group = "Band", range = "discrete(0, 4)", default = 4)]
    pub trombones: IntParam,
    #[param(name = "Tenor", group = "Band", default = 1)]
    pub tenor: BoolParam,
    #[param(name = "Sousaphone", group = "Band", default = 1)]
    pub sousaphone: BoolParam,
    #[param(name = "Snare", group = "Band", default = 1)]
    pub snare: BoolParam,
    #[param(name = "Bass Drum", group = "Band", default = 1)]
    pub drum: BoolParam,
    /// The people behind the band: how many of them clap.
    #[param(name = "Claps", group = "Band", range = "discrete(0, 8)", default = 8)]
    pub claps: IntParam,
    #[param(name = "Trumpets Level", short_name = "Tp Level", group = "Mix", range = "linear(-24, 12)", default = 0.0, unit = "dB")]
    pub lv_trumpets: FloatParam,
    #[param(name = "Trombones Level", short_name = "Tb Level", group = "Mix", range = "linear(-24, 12)", default = 0.0, unit = "dB")]
    pub lv_trombones: FloatParam,
    #[param(name = "Tenor Level", short_name = "Ts Level", group = "Mix", range = "linear(-24, 12)", default = 0.0, unit = "dB")]
    pub lv_tenor: FloatParam,
    #[param(name = "Sousaphone Level", short_name = "Sou Level", group = "Mix", range = "linear(-24, 12)", default = 0.0, unit = "dB")]
    pub lv_sousaphone: FloatParam,
    #[param(name = "Snare Level", short_name = "Sn Level", group = "Mix", range = "linear(-24, 12)", default = 0.0, unit = "dB")]
    pub lv_snare: FloatParam,
    #[param(name = "Bass Drum Level", short_name = "BD Level", group = "Mix", range = "linear(-24, 12)", default = 0.0, unit = "dB")]
    pub lv_drum: FloatParam,
    #[param(name = "Cymbal Level", short_name = "Cy Level", group = "Mix", range = "linear(-24, 12)", default = 0.0, unit = "dB")]
    pub lv_cymbal: FloatParam,
    #[param(name = "Claps Level", short_name = "Cl Level", group = "Mix", range = "linear(-24, 12)", default = 0.0, unit = "dB")]
    pub lv_claps: FloatParam,
    #[param(name = "Trumpets Pan", short_name = "Tp Pan", group = "Mix", range = "linear(-1, 1)", default = 0.45, format = "fmt_pan")]
    pub pan_trumpets: FloatParam,
    #[param(name = "Trombones Pan", short_name = "Tb Pan", group = "Mix", range = "linear(-1, 1)", default = -0.45, format = "fmt_pan")]
    pub pan_trombones: FloatParam,
    #[param(name = "Tenor Pan", short_name = "Ts Pan", group = "Mix", range = "linear(-1, 1)", default = 0.15, format = "fmt_pan")]
    pub pan_tenor: FloatParam,
    #[param(name = "Sousaphone Pan", short_name = "Sou Pan", group = "Mix", range = "linear(-1, 1)", default = -0.10, format = "fmt_pan")]
    pub pan_sousaphone: FloatParam,
    #[param(name = "Snare Pan", short_name = "Sn Pan", group = "Mix", range = "linear(-1, 1)", default = 0.25, format = "fmt_pan")]
    pub pan_snare: FloatParam,
    #[param(name = "Bass Drum Pan", short_name = "BD Pan", group = "Mix", range = "linear(-1, 1)", default = -0.02, format = "fmt_pan")]
    pub pan_drum: FloatParam,
    #[param(name = "Claps Pan", short_name = "Cl Pan", group = "Mix", range = "linear(-1, 1)", default = 0.0, format = "fmt_pan")]
    pub pan_claps: FloatParam,

    // ---- how they play -------------------------------------------------
    /// Harder or softer than the keys say, in dynamic marks.
    #[param(name = "Blow", group = "Style", range = "linear(-1.5, 1.5)", default = 0.0, format = "fmt_steps")]
    pub blow: FloatParam,
    /// From breathed to spat.
    #[param(name = "Tongue", group = "Style", range = "linear(0, 1)", default = 0.6, unit = "%")]
    pub tongue: FloatParam,
    /// Slurs: at once, or smeared.
    #[param(name = "Slide", group = "Style", range = "linear(0, 1)", default = 0.35, unit = "%")]
    pub slide: FloatParam,
    /// Notes that start below themselves.
    #[param(name = "Scoop", group = "Style", range = "linear(0, 1)", default = 0.25, unit = "%")]
    pub scoop: FloatParam,
    /// Notes that fall off when let go (also CC 67).
    #[param(name = "Fall", group = "Style", range = "linear(0, 1)", default = 0.0, unit = "%")]
    pub fall: FloatParam,
    #[param(name = "Vibrato", group = "Style", range = "linear(0, 50)", default = 14.0, format = "fmt_cents")]
    pub vibrato: FloatParam,
    #[param(name = "Vibrato Rate", short_name = "Rate", group = "Style", range = "linear(3, 8)", default = 5.4, format = "fmt_hz")]
    pub rate: FloatParam,
    /// Singing into the horn.
    #[param(name = "Growl", group = "Style", range = "linear(0, 1)", default = 0.0, unit = "%")]
    pub growl: FloatParam,
    /// Hit, drop back, grow.
    #[param(name = "Swell", group = "Style", range = "linear(0, 1)", default = 0.0, unit = "%")]
    pub swell: FloatParam,
    /// How far they are from each other, in time and in tune, and how far
    /// each of them is from standing still.
    #[param(name = "Loose", group = "Style", range = "linear(0, 1)", default = 0.45, unit = "%")]
    pub loose: FloatParam,
    #[param(name = "Air", group = "Style", range = "linear(0, 1)", default = 0.3, unit = "%")]
    pub air: FloatParam,
    /// How soon a loud wave tears, 100 % as built.
    #[param(name = "Brass", group = "Style", range = "linear(0, 2)", default = 1.0, unit = "%")]
    pub edge: FloatParam,
    /// Bells towards us, or up the street.
    #[param(name = "Aim", group = "Style", range = "linear(0, 1)", default = 0.15, format = "fmt_aim")]
    pub aim: FloatParam,
    #[param(name = "Concert Pitch", short_name = "Pitch", group = "Style", range = "linear(415, 466)", default = 440.0, format = "fmt_a4")]
    pub a4: FloatParam,

    // ---- the drums -----------------------------------------------------
    #[param(name = "Bass Drum Tune", short_name = "BD Tune", group = "Drums", range = "linear(-7, 7)", default = 0.0, format = "fmt_tune")]
    pub drum_tune: FloatParam,
    /// The pillow in it.
    #[param(name = "Muffle", group = "Drums", range = "linear(0, 1)", default = 0.10, unit = "%")]
    pub muffle: FloatParam,
    #[param(name = "Snare Tune", short_name = "Sn Tune", group = "Drums", range = "linear(-7, 7)", default = 0.0, format = "fmt_tune")]
    pub snare_tune: FloatParam,
    /// From loose to choked.
    #[param(name = "Wires", group = "Drums", range = "linear(0, 1)", default = 0.50, format = "fmt_wires")]
    pub wires: FloatParam,
    /// How long the cymbal is let ring, 100 % as built.
    #[param(name = "Cymbal Ring", short_name = "Ring", group = "Drums", range = "linear(0.05, 2)", default = 1.0, unit = "%")]
    pub ring: FloatParam,

    // ---- where ---------------------------------------------------------
    #[param(name = "Place", group = "Place", default = 0)]
    pub place: EnumParam<PlaceP>,
    #[param(name = "Room", group = "Place", range = "linear(0, 1)", default = 0.45, unit = "%")]
    pub room: FloatParam,
    /// From arm's length to the end of the block.
    #[param(name = "Distance", group = "Place", range = "linear(0, 1)", default = 0.08, unit = "%")]
    pub far: FloatParam,
    #[param(name = "Glue", group = "Place", range = "linear(0, 1)", default = 0.55, unit = "%")]
    pub glue: FloatParam,
    #[param(name = "Output", group = "Place", range = "linear(-24, 12)", default = -3.5, unit = "dB")]
    pub output: FloatParam,

    #[skip]
    pub ui: UiShared,
}

impl SecondBrassParams {
    pub fn fmt_st(&self, v: f64) -> String {
        format!("{v:.1} st")
    }
    pub fn fmt_tune(&self, v: f64) -> String {
        format!("{v:+.1} st")
    }
    pub fn fmt_cents(&self, v: f64) -> String {
        format!("±{v:.0} ct")
    }
    pub fn fmt_hz(&self, v: f64) -> String {
        format!("{v:.1} Hz")
    }
    pub fn fmt_a4(&self, v: f64) -> String {
        format!("{v:.0} Hz")
    }
    pub fn fmt_key(&self, v: f64) -> String {
        const N: [&str; 12] = ["C", "D♭", "D", "E♭", "E", "F", "G♭", "G", "A♭", "A", "B♭", "B"];
        let k = v.round() as i32;
        format!("{}{}", N[k.rem_euclid(12) as usize], k.div_euclid(12) - 1)
    }
    pub fn fmt_steps(&self, v: f64) -> String {
        match v {
            v if v < -0.9 => "Whisper".into(),
            v if v < -0.3 => "Cool".into(),
            v if v <= 0.3 => "As played".into(),
            v if v <= 0.9 => "Hot".into(),
            _ => "On fire".into(),
        }
    }
    pub fn fmt_aim(&self, v: f64) -> String {
        match v {
            v if v < 0.15 => "At us".into(),
            v if v < 0.5 => "Past us".into(),
            v if v < 0.8 => "Aside".into(),
            _ => "Away".into(),
        }
    }
    pub fn fmt_wires(&self, v: f64) -> String {
        if v <= 0.0 { "Off".into() } else { format!("{:.0}%", (100.0 * v).max(1.0)) }
    }
    pub fn fmt_pan(&self, v: f64) -> String {
        match (100.0 * v).round() as i32 {
            0 => "C".into(),
            p if p < 0 => format!("L{}", -p),
            p => format!("R{p}"),
        }
    }
}

/// The value of any control as a preset writes it down.
trait Plain {
    fn plain(&self) -> f64;
}
impl Plain for FloatParam {
    fn plain(&self) -> f64 {
        f64::from(self.value())
    }
}
impl Plain for IntParam {
    fn plain(&self) -> f64 {
        self.value() as f64
    }
}
impl Plain for BoolParam {
    fn plain(&self) -> f64 {
        f64::from(u8::from(self.value()))
    }
}
impl<T: ParamEnum> Plain for EnumParam<T> {
    fn plain(&self) -> f64 {
        self.value().to_index() as f64
    }
}

macro_rules! controls {
    ($($k:ident),* $(,)?) => {
        /// Names of the controls, as in a preset file.
        pub const KEYS: [&str; [$(stringify!($k)),*].len()] = [$(stringify!($k)),*];

        impl SecondBrassParams {
            pub fn values(&self) -> Values {
                Values([$(self.$k.plain()),*])
            }
        }
    };
}
controls!(
    role,
    voicing,
    overlap,
    octaves,
    split,
    bend_range,
    channels,
    mpe,
    trumpets,
    trombones,
    tenor,
    sousaphone,
    snare,
    drum,
    claps,
    lv_trumpets,
    lv_trombones,
    lv_tenor,
    lv_sousaphone,
    lv_snare,
    lv_drum,
    lv_cymbal,
    lv_claps,
    pan_trumpets,
    pan_trombones,
    pan_tenor,
    pan_sousaphone,
    pan_snare,
    pan_drum,
    pan_claps,
    blow,
    tongue,
    slide,
    scoop,
    fall,
    vibrato,
    rate,
    growl,
    swell,
    loose,
    air,
    edge,
    aim,
    a4,
    drum_tune,
    muffle,
    snare_tune,
    wires,
    ring,
    place,
    room,
    far,
    glue,
    output,
);

/// Everything the controls say, in the order of [`KEYS`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Values(pub [f64; KEYS.len()]);

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// The place of a control in [`KEYS`], looked up by the compiler.
const fn at(key: &str) -> usize {
    let mut i = 0;
    while !same(KEYS[i], key) {
        i += 1;
    }
    i
}

macro_rules! v {
    ($s:ident, $k:ident) => {{
        const I: usize = at(stringify!($k));
        $s.0[I]
    }};
}

impl Values {
    pub fn set(&mut self, key: &str, v: f64) -> bool {
        let Some(i) = KEYS.iter().position(|k| *k == key) else { return false };
        self.0[i] = v;
        true
    }

    /// On top of the defaults, those of a `.preset` file's `[params]` table.
    pub fn from_preset(text: &str) -> Result<Self, String> {
        let mut c = SecondBrassParams::new().values();
        let mut in_params = false;
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.starts_with('[') {
                in_params = line == "[params]";
                continue;
            }
            if !in_params || line.is_empty() {
                continue;
            }
            let (k, v) = line.split_once('=').ok_or_else(|| format!("bad line: {line}"))?;
            let v: f64 = v.trim().parse().map_err(|_| format!("bad value: {line}"))?;
            if !c.set(k.trim(), v) {
                return Err(format!("unknown parameter: {}", k.trim()));
            }
        }
        Ok(c)
    }

    /// What the engine makes of them.
    pub fn settings(&self) -> Settings {
        let s = self;
        let f = |v: f64| v as f32;
        let on = |v: f64| v >= 0.5;
        let n = |v: f64| v.round().max(0.0) as usize;
        let db = |v: f64, out: f64| if out >= 0.5 { 10f32.powf(v as f32 / 20.0) } else { 0.0 };
        Settings {
            rules: Rules {
                role: role(n(v!(s, role))),
                channels: on(v!(s, channels)),
                mpe: on(v!(s, mpe)),
                solo: on(v!(s, voicing)),
                stack: on(v!(s, overlap)),
                octaves: on(v!(s, octaves)),
                split: n(v!(s, split)).clamp(29, 72) as u8,
                bend: f(v!(s, bend_range)),
                trumpets: n(v!(s, trumpets)),
                trombones: n(v!(s, trombones)),
                tenor: on(v!(s, tenor)),
                sousaphone: on(v!(s, sousaphone)),
            },
            style: Style {
                blow: f(v!(s, blow)),
                attack: f(v!(s, tongue)),
                slide: f(v!(s, slide)),
                scoop: f(v!(s, scoop)),
                fall: f(v!(s, fall)),
                vibrato: f(v!(s, vibrato)),
                rate: f(v!(s, rate)),
                growl: f(v!(s, growl)),
                swell: f(v!(s, swell)),
                loose: f(v!(s, loose)),
                air: f(v!(s, air)),
                edge: f(v!(s, edge)),
                pitch: f(1200.0 * (v!(s, a4) / 440.0).log2()),
            },
            tone: Tone { bass: f(v!(s, drum_tune)), snare: f(v!(s, snare_tune)), muffle: f(v!(s, muffle)), wires: f(v!(s, wires)), ring: f(v!(s, ring)), claps: n(v!(s, claps)), loose: f(v!(s, loose)) },
            level: [
                db(v!(s, lv_trumpets), 1.0),
                db(v!(s, lv_trombones), 1.0),
                db(v!(s, lv_tenor), 1.0),
                db(v!(s, lv_sousaphone), 1.0),
                db(v!(s, lv_snare), v!(s, snare)),
                db(v!(s, lv_drum), v!(s, drum)),
                db(v!(s, lv_cymbal), v!(s, drum)),
                db(v!(s, lv_claps), 1.0),
            ],
            pan: [f(v!(s, pan_trumpets)), f(v!(s, pan_trombones)), f(v!(s, pan_tenor)), f(v!(s, pan_sousaphone)), f(v!(s, pan_snare)), f(v!(s, pan_drum)), f(v!(s, pan_drum)) - 0.06, f(v!(s, pan_claps))],
            aim: f(v!(s, aim)),
            far: f(v!(s, far)),
            place: PLACES[n(v!(s, place)).min(3)],
            room: f(v!(s, room)),
            glue: f(v!(s, glue)),
            gain: db(v!(s, output), 1.0),
        }
    }
}

/// Editor ⇄ audio thread, lock-free.
pub struct UiShared {
    /// Loudest of each horn, Pa at a metre, and its key (0: silent).
    pub horns: [AtomicU32; SEATS],
    pub notes: [AtomicU32; SEATS],
    pub drums: [AtomicU32; PIECES],
    /// Bumped by the editor when it loads a preset: everybody stops.
    pub preset_epoch: AtomicU32,
}

impl Default for UiShared {
    fn default() -> Self {
        Self { horns: std::array::from_fn(|_| AtomicU32::new(0)), notes: std::array::from_fn(|_| AtomicU32::new(0)), drums: std::array::from_fn(|_| AtomicU32::new(0)), preset_epoch: AtomicU32::new(0) }
    }
}

const _: () = assert!(SECTIONS == 8);

#[inline]
pub fn store_f32(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}

/// Leave the louder of the two; the picture takes it away.
#[inline]
pub fn raise_f32(a: &AtomicU32, v: f32) {
    if v > load_f32(a) {
        store_f32(a, v);
    }
}

#[inline]
pub fn take_f32(a: &AtomicU32) -> f32 {
    f32::from_bits(a.swap(0, Ordering::Relaxed))
}

#[inline]
pub fn load_f32(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

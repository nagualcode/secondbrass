use super::*;
use crate::dsp::band::{SOUSA, TENOR, TRUMPETS};
use crate::dsp::engine::{SECTIONS, Settings};
use crate::dsp::kit::PIECES;
use crate::params::SecondBrassParamsParamId as P;
use crate::params::{KEYS, Values};
use std::time::Duration;
use truce_test::{InputSource, assert_no_audio_alloc, assertions, driver};

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

fn settings(changes: &[(&str, f64)]) -> Settings {
    let mut v = SecondBrassParams::new().values();
    for (k, x) in changes {
        assert!(v.set(k, *x), "{k}");
    }
    v.settings()
}

/// People without moods, in a room without walls.
const PLAIN: [(&str, f64); 7] = [("loose", 0.0), ("scoop", 0.0), ("vibrato", 0.0), ("air", 0.0), ("room", 0.0), ("glue", 0.0), ("far", 0.0)];

fn plain(changes: &[(&str, f64)]) -> Settings {
    settings(&[&PLAIN[..], changes].concat())
}

fn engine(fs: f64, s: &Settings) -> Engine {
    let mut e = Engine::new(fs);
    e.set(s);
    e
}

fn render(e: &mut Engine, seconds: f64) -> Vec<f32> {
    let n = (e.host_rate() * seconds) as usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    e.process(&mut l, &mut r);
    l
}

/// Pitch near `guess`, Hz, from how the sound repeats itself.
fn pitch(x: &[f32], fs: f64, guess: f64) -> f64 {
    let p = fs / guess;
    let n = (x.len() / 2).min((60.0 * p) as usize);
    // Over many periods, so that a sample is a fraction of a cent.
    let many = ((x.len() - n) as f64 / p).floor().clamp(1.0, 40.0);
    let like = |lag: usize| x[..n].iter().zip(&x[lag..lag + n]).map(|(a, b)| f64::from(a * b)).sum::<f64>();
    let mut best = p;
    let mut k = 1.0;
    loop {
        let (lo, hi) = ((best * k * (1.0 - 0.03 / k)) as usize, ((best * k * (1.0 + 0.03 / k)) as usize + 2).min(x.len() - n - 2));
        let j = (lo.max(1)..hi).max_by(|a, b| like(*a).total_cmp(&like(*b))).expect("a lag");
        let (a, b, c) = (like(j - 1), like(j), like(j + 1));
        best = (j as f64 + 0.5 * (a - c) / (a - 2.0 * b + c)) / k;
        if k >= many {
            return fs / best;
        }
        k = (k * 2.0).min(many);
    }
}

fn hz(key: f64) -> f64 {
    440.0 * 2f64.powf((key - 69.0) / 12.0)
}

fn cents(f: f64, key: f64) -> f64 {
    1200.0 * (f / hz(key)).log2()
}

// ---------------------------------------------------------------------------
// The plug-in
// ---------------------------------------------------------------------------

#[test]
fn info_and_buses_are_valid() {
    truce_test::assert_valid_info::<Plugin>();
    truce_test::assert_bus_config_instrument::<Plugin>();
    truce_test::assert_no_duplicate_param_ids::<Plugin>();
    truce_test::assert_param_defaults_match::<Plugin>();
    truce_test::assert_param_normalized_clamped::<Plugin>();
    truce_test::assert_param_normalized_roundtrip::<Plugin>();
    truce_test::assert_au_type_codes_ascii::<Plugin>();
    truce_test::assert_fourcc_roundtrip::<Plugin>();
}

#[test]
fn state_round_trips_and_survives_garbage() {
    truce_test::assert_state_round_trip::<Plugin>();
    truce_test::assert_corrupt_state_no_crash::<Plugin>();
    truce_test::assert_empty_state_no_crash::<Plugin>();
}

/// Every preset key is a parameter, and every parameter a preset key.
#[test]
fn preset_keys_match_the_parameters() {
    assert_eq!(SecondBrassParams::new().param_infos().len(), KEYS.len());
    for k in KEYS {
        assert!(crate::ui::library::key_id(k).is_some(), "{k}");
    }
}

/// A plug-in just loaded shows the name of its first preset, because it is
/// that preset.
#[test]
fn a_fresh_instance_is_the_first_preset() {
    let p = SecondBrassParams::new();
    let first = &crate::presets::library()[0];
    assert_eq!(first.name, "Straight to Tape");
    for (k, v) in &first.values {
        let id: u32 = crate::ui::library::key_id(k).unwrap().into();
        let have = p.get_plain(id).unwrap();
        assert!((have - v).abs() < 1e-3 * v.abs().max(1.0), "{k}: {have} in the plug-in, {v} in the preset");
    }
}

#[test]
fn untouched_it_is_silent() {
    let r = driver!(Plugin).sample_rate(48_000.0).channels(2).block_size(256).duration(Duration::from_millis(500)).input(InputSource::Silence).run();
    assertions::assert_no_nans(&r);
    assert_eq!(peak(&r.output[0]), 0.0);
}

#[test]
fn a_key_sounds_and_stops() {
    let r = driver!(Plugin)
        .sample_rate(44_100.0)
        .channels(2)
        .block_size(128)
        .duration(Duration::from_millis(5000))
        .script(|s| {
            s.wait_ms(100);
            s.note_on(62, 0.8);
            s.wait_ms(1000);
            s.note_off(62);
        })
        .run();
    assertions::assert_no_nans(&r);
    let sr = 44_100;
    let on = db(rms(&r.output[0][sr / 4..sr]));
    let late = db(rms(&r.output[0][sr * 9 / 2..]));
    assert!(on > -34.0, "too quiet: {on:.1} dBFS");
    assert!(late < on - 60.0, "does not stop: {on:.1} -> {late:.1}");
}

// ---------------------------------------------------------------------------
// In tune, on time
// ---------------------------------------------------------------------------

/// Held notes of every horn, at three sample rates.
#[test]
fn keys_are_in_tune() {
    for fs in [44_100.0, 48_000.0, 96_000.0] {
        for (role, keys) in [(2.0, &[54u8, 60, 65, 70, 77, 82][..]), (3.0, &[38, 46, 53, 58, 65, 70]), (4.0, &[46, 53, 58, 62, 68, 74]), (5.0, &[28, 34, 39, 46, 53])] {
            for &key in keys {
                let mut e = engine(fs, &plain(&[("role", role), ("voicing", 1.0), ("octaves", 0.0)]));
                e.note_on(key, 0.6, 0);
                let x = render(&mut e, 1.7);
                let off = cents(pitch(&x[(fs * 0.8) as usize..], fs, hz(f64::from(key))), f64::from(key));
                // Recorded players are within ten of the piano on a good day.
                assert!(off.abs() < 9.0, "role {role} key {key} at {fs}: {off:+.1} cents");
            }
        }
    }
}

/// From a whisper to the full lungs, the ear keeps the note where it is;
/// and more breath is louder and brighter.
#[test]
fn harder_is_louder_and_brighter_and_still_in_tune() {
    let fs = 48_000.0;
    for (role, key) in [(2.0, 70u8), (3.0, 58), (4.0, 62), (5.0, 39)] {
        let run = |v: f32| {
            let mut e = engine(fs, &plain(&[("role", role), ("voicing", 1.0), ("octaves", 0.0)]));
            e.note_on(key, v, 0);
            let x = render(&mut e, 1.5);
            // The bass does not lean on a note for long.
            let (begins, x) = (&x[4_800..16_800], &x[40_000..]);
            let d: Vec<f32> = begins.windows(2).map(|w| w[1] - w[0]).collect();
            (db(rms(begins)), db(rms(&d)) - db(rms(begins)), cents(pitch(x, fs, hz(f64::from(key))), f64::from(key)))
        };
        let (soft, hard) = (run(0.25), run(1.0));
        assert!(hard.0 > soft.0 + 6.0, "role {role}: {:.1} -> {:.1} dB", soft.0, hard.0);
        assert!(hard.1 > soft.1 + 1.5, "role {role}: brightness {:.1} -> {:.1} dB", soft.1, hard.1);
        assert!(soft.2.abs() < 12.0 && hard.2.abs() < 12.0, "role {role}: {:+.1} {:+.1} cents", soft.2, hard.2);
    }
}

/// A tongued note is there in the time a player takes: most of it within
/// fifty milliseconds, whatever the horn.
#[test]
fn notes_speak_at_once() {
    let fs = 48_000.0;
    for (role, key) in [(2.0, 58u8), (2.0, 65), (2.0, 74), (3.0, 46), (3.0, 53), (3.0, 63), (4.0, 50), (4.0, 65), (5.0, 34), (5.0, 41)] {
        let mut e = engine(fs, &plain(&[("role", role), ("voicing", 1.0), ("octaves", 0.0), ("tongue", 0.8)]));
        e.note_on(key, 0.8, 0);
        let x = render(&mut e, 0.9);
        let w = (2.0 * fs / hz(f64::from(key))) as usize;
        let full = rms(&x[24_000..40_000]);
        let there = x.windows(w).step_by(48).position(|w| rms(w) > 0.7 * full).expect("a note") as f64 / 1000.0 + w as f64 / fs;
        assert!(there < 0.050 + 2.5 / hz(f64::from(key)), "role {role} key {key}: {:.0} ms", 1e3 * there);
    }
}

/// An overlapping key goes on in one breath and gets there.
#[test]
fn an_overlapping_key_is_a_slur() {
    let fs = 48_000.0;
    for (role, from, to) in [(2.0, 65u8, 70u8), (3.0, 53, 58), (3.0, 58, 57), (4.0, 57, 62), (4.0, 62, 55), (5.0, 34, 41)] {
        let mut e = engine(fs, &plain(&[("role", role), ("voicing", 1.0), ("octaves", 0.0), ("slide", 0.5)]));
        e.note_on(from, 0.8, 0);
        let a = render(&mut e, 0.8);
        e.note_on(to, 0.8, 0);
        e.note_off(from, 0);
        let way = render(&mut e, 0.5);
        let b = render(&mut e, 0.9);
        let off = cents(pitch(&b, fs, hz(f64::from(to))), f64::from(to));
        assert!(off.abs() < 12.0, "role {role} {from} -> {to}: {off:+.1} cents");
        // Nobody stops blowing on the way.
        let floor = way.chunks(2400).map(rms).fold(f32::MAX, f32::min);
        assert!(floor > 0.12 * rms(&a[24_000..]), "role {role} {from} -> {to}: a hole in the slur");
    }
}

#[test]
fn bend_wheel_and_pedals_do_their_jobs() {
    let fs = 48_000.0;
    let s = plain(&[("role", 3.0), ("voicing", 1.0), ("octaves", 0.0)]);
    // Two semitones by default.
    let mut e = engine(fs, &s);
    e.note_on(58, 0.7, 0);
    render(&mut e, 0.4);
    e.band.set_bend(0, 1.0);
    let x = render(&mut e, 1.4);
    let off = cents(pitch(&x[30_000..], fs, hz(60.0)), 60.0);
    assert!(off.abs() < 12.0, "bent {off:+.1} cents off");
    // One key alone (per-note bend).
    let mut e = engine(fs, &s);
    e.note_on(58, 0.7, 0);
    e.band.set_key_bend(58, -1.0);
    let x = render(&mut e, 1.6);
    let off = cents(pitch(&x[40_000..], fs, hz(57.0)), 57.0);
    assert!(off.abs() < 12.0, "bent {off:+.1} cents off");
    // Sustain keeps a released key; letting go stops it.
    let mut e = engine(fs, &s);
    e.control(64, 1.0);
    e.note_on(58, 0.7, 0);
    render(&mut e, 0.3);
    e.note_off(58, 0);
    let held = rms(&render(&mut e, 0.3));
    e.control(64, 0.0);
    render(&mut e, 0.5);
    let gone = rms(&render(&mut e, 0.1));
    assert!(gone < 0.02 * held, "{held} -> {gone}");
    // The foot on the soft pedal: falls instead of stops.
    let fall = |foot: f32| {
        let mut e = engine(fs, &s);
        e.note_on(58, 0.8, 0);
        render(&mut e, 0.5);
        e.control(67, foot);
        e.note_off(58, 0);
        let x = render(&mut e, 0.35);
        rms(&x[4_800..9_600])
    };
    assert!(fall(1.0) > 4.0 * fall(0.0), "no fall");
    // Breath shuts them up.
    let mut e = engine(fs, &s);
    e.note_on(58, 0.8, 0);
    let open = rms(&render(&mut e, 0.5)[12_000..]);
    e.control(2, 0.0);
    render(&mut e, 0.4);
    let shut = rms(&render(&mut e, 0.2));
    assert!(shut < 0.02 * open, "{open} -> {shut}");
}

/// Where a note is from one hundredth of a second to the next, semitones from
/// `key`.
fn track(x: &[f32], fs: f64, key: f64) -> Vec<f64> {
    let p = fs / hz(key);
    let n = (2.5 * p).max(0.010 * fs) as usize;
    let (lo, hi) = ((p / 1.9) as usize, (p / 0.7) as usize);
    x.chunks_exact((0.01 * fs) as usize)
        .enumerate()
        .map_while(|(i, c)| x.get(i * c.len()..i * c.len() + n + hi))
        .map(|w| {
            let like = |k: usize| w[..n].iter().zip(&w[k..k + n]).map(|(a, b)| f64::from(a * b)).sum::<f64>() / w[k..k + n].iter().map(|x| f64::from(x * x)).sum::<f64>().sqrt().max(1e-9);
            let best = (lo..hi).max_by(|a, b| like(*a).total_cmp(&like(*b))).expect("a lag");
            12.0 * (p / best as f64).log2()
        })
        .collect()
}

/// Past the middle the wheel shakes: as long on the note as on the resonance
/// above it, and on nothing in between. Where that is too far away the horn is
/// shaken instead, and the tenor has a jaw.
#[test]
fn a_shake_goes_up_and_comes_back() {
    let fs = 48_000.0;
    let run = |role: f64, key: u8, vel: f32| {
        let mut e = engine(fs, &plain(&[("role", role), ("voicing", 1.0), ("octaves", 0.0)]));
        e.control(1, 1.0);
        e.note_on(key, vel, 0);
        let t = track(&render(&mut e, 1.5)[9_600..], fs, f64::from(key));
        let part = |f: &dyn Fn(f64) -> bool| t.iter().filter(|x| f(**x)).count() as f64 / t.len() as f64;
        (part(&|x| x.abs() < 0.8), part(&|x| x > 1.4), t)
    };
    for (role, keys, step) in [(2.0, [63u8, 66, 70, 74, 77], [5.0, 4.0, 3.9, 3.2, 2.7]), (3.0, [50, 53, 58, 62, 65], [5.0, 5.0, 3.9, 3.2, 2.7])] {
        for (key, step) in keys.into_iter().zip(step) {
            for vel in [0.4, 0.9] {
                let (down, up, t) = run(role, key, vel);
                assert!(down > 0.33 && up > 0.33 && down + up > 0.85, "role {role} key {key} at {vel}: {down:.2} down, {up:.2} up, {t:.1?}");
                let mut above: Vec<f64> = t.into_iter().filter(|x| *x > 1.4).collect();
                above.sort_by(f64::total_cmp);
                let mid = above[above.len() / 2];
                assert!((mid - step).abs() < 1.3, "role {role} key {key} at {vel}: up by {mid:.1}, not {step}");
            }
        }
    }
    for (role, key) in [(3.0, 44), (4.0, 58), (5.0, 34)] {
        let (_, _, t) = run(role, key, 0.7);
        let (lo, hi) = t.iter().fold((9.0f64, -9.0f64), |(a, b), x| (a.min(*x), b.max(*x)));
        assert!(lo.abs() < 0.4 && (0.7..2.0).contains(&hi), "role {role} key {key}: {lo:.1} to {hi:.1}");
    }
}

/// Whoever falls off a note goes on blowing, reeds too: a third of a second
/// later it can still be heard, several semitones further down.
#[test]
fn a_fall_is_blown_to_the_end() {
    let fs = 48_000.0;
    for (role, keys) in [(2.0, [62u8, 70, 77]), (3.0, [50, 58, 65]), (4.0, [50, 58, 68]), (5.0, [34, 41, 48])] {
        for key in keys {
            let mut e = engine(fs, &plain(&[("role", role), ("voicing", 1.0), ("octaves", 0.0), ("fall", 1.0)]));
            e.note_on(key, 0.7, 0);
            let held = rms(&render(&mut e, 0.5)[12_000..]);
            e.note_off(key, 0);
            render(&mut e, 0.28);
            let x = render(&mut e, 0.12);
            let mut t = track(&x, fs, f64::from(key));
            t.sort_by(f64::total_cmp);
            let there = t[t.len() / 2];
            assert!((-6.2..-2.5).contains(&there), "role {role} key {key}: {there:.1} semitones after a third of a second, {t:.1?}");
            assert!(rms(&x) > 0.04 * held, "role {role} key {key}: {held} -> {}", rms(&x));
        }
    }
}

/// A bent note is the note that it is bent to, also where that has a
/// resonance of its own; and it does not blare on the way.
#[test]
fn a_bend_arrives() {
    use crate::dsp::brass::tests::Treble;
    let fs = 48_000.0;
    for (role, keys) in [(2.0, [57u8, 58, 64, 70, 76]), (3.0, [46, 52, 57, 58, 62]), (4.0, [47, 55, 59, 63, 70]), (5.0, [33, 34, 40, 45, 50])] {
        for key in keys {
            for bend in [-1.0, 1.0] {
                let mut e = engine(fs, &plain(&[("role", role), ("voicing", 1.0), ("octaves", 0.0)]));
                e.note_on(key, 0.6, 0);
                let mut treble = Treble::default();
                let mut most = |x: &[f32]| x.iter().fold(0.0f32, |m, x| m.max(treble.of(*x)));
                render(&mut e, 0.3);
                let before = most(&render(&mut e, 0.2));
                e.band.set_bend(0, bend);
                let on_the_way = most(&render(&mut e, 0.25));
                let there = render(&mut e, 0.5);
                let after = most(&there);
                let to = f64::from(key) + 2.0 * f64::from(bend);
                let off = cents(pitch(&there, fs, hz(to)), to);
                assert!(off.abs() < 20.0, "role {role}, {key} bent to {to}: {off:+.0} cents off");
                assert!(on_the_way < 5.0 * before.max(after), "role {role}, {key} bent to {to}: {before} -> {on_the_way} -> {after}");
            }
        }
    }
}

/// Hosts that begin by sending zeros do not mute the band; a player who
/// stops blowing does.
#[test]
fn a_breath_controller_at_zero_is_nobody() {
    let run = |cc: &'static [f32]| {
        let r = driver!(Plugin)
            .sample_rate(48_000.0)
            .channels(2)
            .block_size(64)
            .duration(Duration::from_millis(900))
            .script(move |s| {
                for v in cc {
                    s.cc(11, *v);
                }
                s.note_on(62, 0.8);
            })
            .run();
        assertions::assert_no_nans(&r);
        db(rms(&r.output[0][12_000..40_000]))
    };
    let open = run(&[]);
    assert!((run(&[0.0]) - open).abs() < 0.5);
    assert!(run(&[1.0, 0.0]) < open - 30.0);
}

/// Channels 2 to 6 and 10 are the sections, whatever the keyboard is.
#[test]
fn channels_reach_their_sections() {
    let s = settings(&[]);
    for (chan, seat) in [(1u8, 0usize), (2, TRUMPETS), (3, TENOR), (4, SOUSA)] {
        let mut e = engine(48_000.0, &s);
        e.note_on(58, 0.8, chan);
        render(&mut e, 0.4);
        let shown = e.show();
        for (i, n) in shown.notes.iter().enumerate() {
            let same = crate::dsp::engine::part_of(i) == crate::dsp::engine::part_of(seat);
            assert!(*n == 0.0 || same, "channel {}: seat {i} plays {n}", chan + 1);
        }
        assert!(shown.horns[seat] > 0.1, "channel {}: {:?}", chan + 1, shown.horns);
    }
    let mut e = engine(48_000.0, &s);
    e.note_on(36, 0.8, 9);
    render(&mut e, 0.1);
    let shown = e.show();
    assert!(shown.drums[0] > 0.5 && shown.horns.iter().all(|h| *h == 0.0));
}

/// A drum falls where it was put, to the sample, however the host cuts its
/// blocks; the plug-in says how much later than that it is heard.
#[test]
fn drums_are_on_time() {
    for fs in [48_000.0, 96_000.0] {
        for at in [0usize, 5, 16, 100, 1001] {
            let mut e = engine(fs, &plain(&[]));
            let late = e.latency() as usize;
            let mut out = render(&mut e, at as f64 / fs + 1e-9);
            out.resize(at, 0.0);
            e.note_on(38, 0.9, 9);
            out.extend(render(&mut e, 0.05));
            let top = peak(&out);
            let first = out.iter().position(|x| x.abs() > 0.01 * top).expect("a drum");
            assert!((first as i64 - (at + late) as i64).unsigned_abs() < (0.0006 * fs) as u64, "at {at} of {fs}: heard at {first}, announced {}", at + late);
        }
    }
}

// ---------------------------------------------------------------------------
// Manners
// ---------------------------------------------------------------------------

#[test]
fn panic_silences_everything_at_once() {
    let r = driver!(Plugin)
        .sample_rate(48_000.0)
        .channels(2)
        .block_size(64)
        .duration(Duration::from_millis(1600))
        .script(|s| {
            s.set_param(P::Room, 1.0);
            s.set_param(P::Place, 3.0);
            s.cc(64, 1.0);
            for n in [24, 26, 27, 34, 53, 58, 62, 70] {
                s.note_on(n, 1.0);
            }
            s.wait_ms(1000);
            s.cc(120, 0.0);
            s.wait_ms(580);
        })
        .run();
    assertions::assert_no_nans(&r);
    let sr = 48_000;
    let before = rms(&r.output[0][sr * 8 / 10..sr]);
    let after = peak(&r.output[0][sr + sr / 50..sr + sr / 4]);
    assert!(before > 0.01, "nothing sounding before the panic");
    assert!(after < 1e-4, "still sounding after it: {after}");
}

#[test]
fn process_is_allocation_free() {
    assert!(truce_core::rt::is_active(), "run with --features rt-paranoid");
    truce_core::rt::set_check_dealloc(true);
    assert_no_audio_alloc(|| {
        driver!(Plugin)
            .duration(Duration::from_millis(500))
            .script(|s| {
                s.cc(64, 1.0);
                for n in [24, 26, 27, 34, 48, 55, 60, 64] {
                    s.note_on(n, 0.9);
                }
                s.set_param(P::Slide, 1.0);
                s.set_param(P::Growl, 0.7);
                s.set_param(P::DrumTune, 3.0);
                s.set_param(P::Wires, 0.9);
                s.wait_ms(60);
                for n in [53, 60, 65, 69] {
                    s.note_on(n, 0.7);
                }
                s.cc(1, 1.0);
                s.pitch_bend(0.7);
                s.set_param(P::Place, 3.0);
                s.set_param(P::Trumpets, 3.0);
                s.set_param(P::Trombones, 4.0);
                s.wait_ms(60);
                s.cc(64, 0.0);
                s.set_param(P::Voicing, 1.0);
                s.note_on(70, 1.0);
                s.set_param(P::Tenor, 0.0);
                s.set_param(P::Role, 1.0);
                s.note_on(72, 0.8);
                s.wait_ms(60);
                s.set_param(P::A4, 452.0);
                s.set_param(P::Overlap, 1.0);
                for n in 40..90 {
                    s.note_on(n, 0.5);
                }
                s.set_param(P::Role, 6.0);
                for n in 35..60 {
                    s.note_on(n, 0.9);
                }
                s.wait_ms(40);
                s.cc(120, 0.0);
                s.wait_ms(40);
            })
            .run()
    });
    truce_core::rt::set_check_dealloc(false);
}

/// The gate above is only worth something if it can fail.
#[test]
fn the_rt_checker_catches_an_allocation() {
    assert!(truce_core::rt::is_active(), "run with --features rt-paranoid");
    truce_test::assert_audio_alloc(|| {
        let _rt = truce_core::rt::RtSection::enter();
        std::hint::black_box(vec![0u8; 64]);
    });
}

#[test]
fn extreme_settings_stay_finite_and_bounded() {
    let choices = [P::Role, P::Voicing, P::Overlap, P::Octaves, P::Channels, P::Mpe, P::Place, P::Split];
    for (hi, role, solo, stack, place) in [(true, 0.0, 0.0, 0.0, 0.0), (true, 1.0, 1.0, 1.0, 1.0), (true, 2.0, 1.0, 0.0, 2.0), (true, 4.0, 0.0, 0.0, 3.0), (false, 0.0, 0.0, 1.0, 1.0), (false, 5.0, 0.0, 0.0, 0.0)] {
        let r = driver!(Plugin)
            .sample_rate(48_000.0)
            .channels(2)
            .duration(Duration::from_millis(3000))
            .script(move |s| {
                for i in &SecondBrassParams::new().param_infos() {
                    if choices.iter().all(|q| u32::from(*q) != i.id) {
                        s.set_param(i.id, i.range.denormalize(if hi { 1.0 } else { 0.0 }));
                    }
                }
                if !hi {
                    // Somebody has to play.
                    for p in [P::Trumpets, P::Trombones, P::Tenor, P::Sousaphone, P::Snare, P::Drum] {
                        s.set_param(p, 1.0);
                    }
                }
                s.set_param(P::Role, role);
                s.set_param(P::Voicing, solo);
                s.set_param(P::Overlap, stack);
                s.set_param(P::Place, place);
                s.cc(64, 1.0);
                s.cc(1, 1.0);
                for n in (0..128u8).step_by(3) {
                    s.note_on(n, 1.0);
                    s.wait_ms(8);
                }
                s.pitch_bend(1.0);
                for n in (1..128u8).step_by(3) {
                    s.note_on(n, 1.0);
                }
                s.wait_ms(900);
            })
            .run();
        assertions::assert_no_nans(&r);
        assertions::assert_peak_below(&r, 1.0);
        // With every fader down there is not much, but there is something.
        assert!(peak(&r.output[0]) > 1e-4, "nobody plays");
    }
}

/// Numbers that are not numbers go in where controllers do; nothing but
/// sound comes out, and the next note is as good as new.
#[test]
fn nonsense_from_a_controller_does_not_stay() {
    let fs = 48_000.0;
    let mut e = engine(fs, &settings(&[]));
    e.note_on(60, 0.8, 0);
    render(&mut e, 0.2);
    e.band.set_bend(0, f32::NAN);
    e.control(1, f32::NAN);
    e.control(2, f32::INFINITY);
    e.band.set_pressure(0, f32::NAN);
    e.band.set_key_bend(60, f32::NAN);
    e.note_on(64, f32::NAN, 0);
    let x = render(&mut e, 0.3);
    assert!(x.iter().all(|v| v.is_finite() && v.abs() < 1.0));
    e.control(121, 0.0);
    e.panic();
    e.note_on(60, 0.8, 0);
    let x = render(&mut e, 0.5);
    assert!(x.iter().all(|v| v.is_finite()) && peak(&x) > 0.01, "the band does not recover");
}

#[test]
fn every_preset_parses_sounds_and_stays_bounded() {
    let mut count = 0;
    for cat in std::fs::read_dir("factory").unwrap() {
        for file in std::fs::read_dir(cat.unwrap().path()).unwrap() {
            let path = file.unwrap().path();
            let v = Values::from_preset(&std::fs::read_to_string(&path).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let mut e = engine(48_000.0, &v.settings());
            for n in [36u8, 38, 51, 53, 58, 62, 70] {
                e.note_on(n, 0.85, 0);
            }
            let (mut l, mut r) = (vec![0.0f32; 512], vec![0.0f32; 512]);
            let (mut top, mut sum) = (0.0f32, 0.0f32);
            for k in 0..220 {
                if k == 90 {
                    for n in [60u8, 63, 67, 72] {
                        e.note_on(n, 0.8, 0);
                    }
                }
                e.process(&mut l, &mut r);
                for s in l.iter().chain(&r) {
                    assert!(s.is_finite() && s.abs() < 1.0, "{}", path.display());
                    top = top.max(s.abs());
                    sum += s * s;
                }
            }
            assert!(top > 0.03, "{} is silent ({top})", path.display());
            println!("{:30} peak {:5.1} rms {:5.1} dBFS", path.file_stem().unwrap().to_string_lossy(), db(top), db((sum / (220.0 * 1024.0)).sqrt()));
            count += 1;
        }
    }
    assert!(count >= 20);
}

/// The output does not depend on how the host slices time.
#[test]
fn block_size_does_not_matter() {
    for fs in [48_000.0, 96_000.0] {
        let run = |sizes: &[usize]| {
            let mut e = engine(fs, &settings(&[]));
            for k in [24, 26, 27, 34, 58, 62, 70] {
                e.note_on(k, 0.8, 0);
            }
            let mut out = Vec::new();
            let mut k = 0;
            while out.len() < 48_000 {
                let n = sizes[k % sizes.len()].min(48_000 - out.len());
                let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
                e.process(&mut l, &mut r);
                out.extend_from_slice(&l);
                k += 1;
            }
            out
        };
        let a = run(&[512]);
        for sizes in [&[32usize][..], &[2048], &[1, 7, 64, 333, 1024, 3]] {
            assert!(a == run(sizes), "blocks of {sizes:?} differ at {fs}");
        }
    }
}

/// With nobody playing, the engine stops and gives exact zeros; a key wakes
/// it at once.
#[test]
fn a_silent_band_sleeps_and_wakes_on_a_key() {
    let fs = 48_000.0;
    let mut e = engine(fs, &settings(&[("place", 3.0), ("room", 1.0)]));
    for k in [24, 26, 27, 34, 58, 62] {
        e.note_on(k, 0.8, 0);
    }
    render(&mut e, 0.5);
    assert!(!e.is_asleep(), "asleep under a held key");
    for k in [34, 58, 62] {
        e.note_off(k, 0);
    }
    render(&mut e, 14.0);
    assert!(e.is_asleep(), "still at it fourteen seconds after the last note");
    assert!(render(&mut e, 0.01).iter().all(|v| *v == 0.0));
    e.note_on(65, 0.7, 0);
    let top = peak(&render(&mut e, 0.2));
    assert!(top > 0.01, "no sound after waking: {top}");
}

/// Wires at 0 are off: a thirtieth of a second after the stroke there is next
/// to nothing left of the treble. At 1 % they are on, if only just.
#[test]
fn wires_can_be_thrown_off() {
    use crate::dsp::brass::tests::Treble;
    let rest = |wires: f64| {
        let mut e = engine(48_000.0, &plain(&[("wires", wires)]));
        e.strike(crate::dsp::kit::Stroke::Snare, 0.8);
        let mut treble = Treble::default();
        let x: Vec<f32> = render(&mut e, 0.2).into_iter().map(|x| treble.of(x)).collect();
        db(rms(&x[1_440..4_800]))
    };
    let (off, loose, on) = (rest(0.0), rest(0.01), rest(0.45));
    assert!(off < loose - 20.0 && off < on - 25.0, "{off:.0} dB off, {loose:.0} loose, {on:.0} on");
}

/// A screw, a pillow or a lever that is moved while the drum rings: nothing
/// flies off, and above five kilohertz it is hardly more than there would
/// have been with the one setting or the other.
#[test]
fn a_drum_can_be_tuned_while_it_rings() {
    use crate::dsp::brass::tests::Treble;
    use crate::dsp::kit::Stroke;
    type Turn = (fn(&mut Settings, f32), f32, f32);
    let turns: [Turn; 8] = [
        (|s, v| s.tone.bass = v, -7.0, 7.0),
        (|s, v| s.tone.bass = v, 0.0, 0.5),
        (|s, v| s.tone.snare = v, 0.0, 0.5),
        (|s, v| s.tone.muffle = v, 0.0, 1.0),
        (|s, v| s.tone.wires = v, 0.0, 1.0),
        (|s, v| s.tone.wires = v, 0.0, 0.45),
        (|s, v| s.tone.wires = v, 0.45, 0.50),
        (|s, v| s.tone.ring = v, 0.3, 2.0),
    ];
    // The treble, millisecond by millisecond, and the loudest of it all.
    let listen = |turn: fn(&mut Settings, f32), stroke: Stroke, from: f32, to: f32, when: usize| {
        let mut s = plain(&[]);
        turn(&mut s, from);
        let mut e = engine(48_000.0, &s);
        e.strike(stroke, 0.8);
        let (mut treble, mut top) = (Treble::default(), 0.0f32);
        let t: [f32; 200] = std::array::from_fn(|ms| {
            if ms == when {
                turn(&mut s, to);
                e.set(&s);
            }
            let x = render(&mut e, 0.001);
            top = top.max(peak(&x));
            x.into_iter().fold(0.0f32, |m, x| m.max(treble.of(x)))
        });
        (t, top)
    };
    let most = |t: &[f32]| t.iter().fold(0.0f32, |m, x| m.max(*x));
    for (n, (turn, a, b)) in turns.into_iter().enumerate() {
        for stroke in [Stroke::Bass, Stroke::Snare, Stroke::Ting] {
            let still = [a, b].map(|v| listen(turn, stroke, v, v, 0));
            // Wires part from the head and meet it again when they please: one
            // moment is no evidence.
            for when in [20, 27, 35, 48, 61, 77, 100, 131] {
                for (from, to) in [(a, b), (b, a)] {
                    let (t, _) = listen(turn, stroke, from, to, when);
                    // Without wires the head rings on: put on late, they have
                    // as much to do as they would have had at first.
                    let since = if matches!(n, 4 | 5) && from == 0.0 { 5 } else { when - 15 };
                    let least = still.iter().map(|(t, top)| most(&t[since..when + 60]).max(0.007 * top)).fold(0.0, f32::max);
                    let seam = most(&t[when..when + 60]);
                    assert!(seam < 3.0 * least, "{n}, {stroke:?} after {when} ms, {from} to {to}: {least} -> {seam}");
                }
            }
        }
    }
}

/// A knob, a wheel, a pedal or another place, all the way at once: in the
/// middle of a chord, and while the chord falls off. Above five kilohertz
/// that is hardly more than there would have been without it.
#[test]
fn nothing_one_can_turn_ticks() {
    use crate::dsp::brass::tests::Treble;
    use crate::dsp::space::Place;
    type Turn = fn(&mut Engine, &mut Settings, bool);
    const CHORD: [u8; 6] = [41, 58, 62, 65, 70, 74];
    let people: [(&str, Turn); 19] = [
        ("blow", |_, s, up| s.style.blow = if up { 1.0 } else { -1.0 }),
        ("tongue", |_, s, up| s.style.attack = f32::from(up)),
        ("slide", |_, s, up| s.style.slide = f32::from(up)),
        ("scoop", |_, s, up| s.style.scoop = f32::from(up)),
        ("fall", |_, s, up| s.style.fall = f32::from(up)),
        ("vibrato", |_, s, up| s.style.vibrato = 50.0 * f32::from(up)),
        ("rate", |_, s, up| (s.style.vibrato, s.style.rate) = (30.0, if up { 8.0 } else { 3.0 })),
        ("growl", |_, s, up| s.style.growl = f32::from(up)),
        ("swell", |_, s, up| s.style.swell = f32::from(up)),
        ("loose", |_, s, up| s.style.loose = f32::from(up)),
        ("air", |_, s, up| s.style.air = f32::from(up)),
        ("brass", |_, s, up| s.style.edge = 2.0 * f32::from(up)),
        ("concert pitch", |_, s, up| s.style.pitch = if up { 50.0 } else { -50.0 }),
        ("bend", |e, _, up| e.band.set_bend(0, f32::from(up))),
        ("bend down", |e, _, up| e.band.set_bend(0, -f32::from(up))),
        ("wheel", |e, _, up| e.control(1, 0.5 * f32::from(up))),
        ("pressure", |e, _, up| e.band.set_pressure(0, f32::from(up))),
        ("breath", |e, _, up| e.control(11, if up { 1.0 } else { 0.3 })),
        ("soft pedal", |e, _, up| e.control(67, f32::from(up))),
    ];
    let desk: [(&str, Turn); 8] = [
        ("glue", |_, s, up| s.glue = f32::from(up)),
        ("place", |_, s, up| s.place = if up { Place::Bridge } else { Place::Studio }),
        ("room", |_, s, up| s.room = f32::from(up)),
        ("aim", |_, s, up| s.aim = f32::from(up)),
        ("distance", |_, s, up| s.far = f32::from(up)),
        ("level", |_, s, up| s.level = [1.0 + f32::from(up); SECTIONS]),
        ("pan", |_, s, up| s.pan = [f32::from(up) - 0.5; SECTIONS]),
        ("output", |_, s, up| s.gain = 1.0 + f32::from(up)),
    ];
    let loudest = |turn: Turn, falling: bool, from: bool, to: bool| {
        let mut s = plain(&[("fall", if falling { 0.8 } else { 0.0 })]);
        let mut e = Engine::new(48_000.0);
        turn(&mut e, &mut s, from);
        e.set(&s);
        for key in CHORD {
            e.note_on(key, 0.5, 0);
        }
        let (mut treble, mut most) = (Treble::default(), 0.0f32);
        for ms in 0..960 {
            if falling && ms == 870 {
                for key in CHORD {
                    e.note_off(key, 0);
                }
            }
            if ms == 900 {
                turn(&mut e, &mut s, to);
                e.set(&s);
            }
            let x = render(&mut e, 0.001).into_iter().fold(0.0f32, |m, x| m.max(treble.of(x)));
            if ms >= 900 {
                most = most.max(x);
            }
        }
        most
    };
    for (falling, turns) in [(false, &people[..]), (false, &desk[..]), (true, &people[..])] {
        for &(name, turn) in turns {
            let still = loudest(turn, falling, false, false).max(loudest(turn, falling, true, true));
            for up in [true, false] {
                let t = loudest(turn, falling, !up, up);
                assert!(t < 3.0 * still, "{name}, {}{}: {still} -> {t}", if up { "up" } else { "down" }, if falling { ", falling" } else { "" });
            }
        }
    }
}

/// Too much level is turned down, not squared off.
#[test]
fn the_ceiling_is_never_reached() {
    let mut e = engine(48_000.0, &settings(&[("output", 12.0), ("blow", 1.5), ("trumpets", 3.0), ("trombones", 4.0)]));
    for k in [24, 26, 27, 34, 53, 58, 62, 70] {
        e.note_on(k, 1.0, 0);
    }
    let x = render(&mut e, 1.0);
    assert!((0.7..1.0).contains(&peak(&x)), "{}", peak(&x));
}

/// Silence for one section does not touch the others, and the faders move
/// what they say.
#[test]
fn faders_move_their_own_section() {
    const NAMES: [&str; SECTIONS] = ["lv_trumpets", "lv_trombones", "lv_tenor", "lv_sousaphone", "lv_snare", "lv_drum", "lv_cymbal", "lv_claps"];
    let hits: [(u8, u8); SECTIONS] = [(70, 1), (53, 2), (58, 3), (34, 4), (38, 9), (36, 9), (51, 9), (39, 9)];
    for (i, (key, chan)) in hits.into_iter().enumerate() {
        let run = |level: f64, other: f64| {
            let set: Vec<(&str, f64)> = NAMES.iter().enumerate().map(|(j, n)| (*n, if i == j { level } else { other })).collect();
            let mut e = engine(48_000.0, &plain(&set));
            e.note_on(key, 0.7, chan);
            db(rms(&render(&mut e, 0.5)))
        };
        let (full, less, without) = (run(0.0, 0.0), run(-12.0, 0.0), run(0.0, -24.0));
        assert!((full - less - 12.0).abs() < 1.5, "{}: {full:.1} -> {less:.1} dB", NAMES[i]);
        assert!((full - without).abs() < 0.3, "{} is not alone: {full:.1} {without:.1}", NAMES[i]);
    }
}

// ---------------------------------------------------------------------------
// Pictures
// ---------------------------------------------------------------------------

/// What the picture sees in the middle of a tune.
fn pose(params: &SecondBrassParams, horns: &[(usize, f32, f32)], drums: [f32; PIECES]) {
    let ui = &params.ui;
    for s in 0..ui.horns.len() {
        store_f32(&ui.horns[s], 0.0);
        store_f32(&ui.notes[s], 0.0);
    }
    for &(s, key, pa) in horns {
        store_f32(&ui.horns[s], pa);
        store_f32(&ui.notes[s], key);
    }
    for (a, v) in ui.drums.iter().zip(drums) {
        store_f32(a, v);
    }
}

fn load(params: &SecondBrassParams, name: &str) {
    let preset = crate::presets::library().iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no preset {name}"));
    for (k, v) in &preset.values {
        params.set_plain(crate::ui::library::key_id(k).unwrap().into(), *v);
    }
}

fn shoot(path: &str, params: &Arc<SecondBrassParams>, w: u32, h: u32) {
    let mut editor = SecondBrass::editor(params.clone());
    editor.set_scale_factor(2.0);
    assert!(editor.set_size(w, h) || (w, h) == (ui::WINDOW_W, ui::WINDOW_H), "{w}x{h} refused");
    let (px, pw, ph) = editor.screenshot(params.clone()).expect("the editor renders headless");
    truce_test::save_png(std::path::Path::new(path), &px, pw, ph);
}

const TUTTI: [(usize, f32, f32); 6] = [(0, 77.0, 12.0), (1, 70.0, 6.0), (3, 58.0, 9.0), (4, 47.0, 3.0), (7, 62.0, 5.0), (8, 34.0, 9.0)];

/// How much memory a band takes, once everybody has played, and how long it
/// takes to build one.
/// `cargo test --release --lib engine_memory -- --ignored --nocapture`
#[test]
#[cfg(target_os = "linux")]
#[ignore = "a measurement"]
fn engine_memory() {
    let private = || -> usize {
        let s = std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
        s.lines().find_map(|l| l.strip_prefix("Private_Dirty:")).and_then(|l| l.trim().trim_end_matches(" kB").trim().parse().ok()).unwrap_or(0)
    };
    let s = settings(&[]);
    let (mut l, mut r) = (vec![0.0f32; 512], vec![0.0f32; 512]);
    let mut play = |fs: f64| {
        let t = std::time::Instant::now();
        let mut e = engine(fs, &s);
        let built = 1e3 * t.elapsed().as_secs_f64();
        for k in [24, 26, 27, 34, 58, 62, 65, 70] {
            e.note_on(k, 0.8, 0);
        }
        for _ in 0..(fs / 512.0) as usize {
            e.process(&mut l, &mut r);
        }
        (e, built)
    };
    let mut all = Vec::with_capacity(64);
    let zero = private();
    all.push(play(48_000.0));
    println!("the first: {} KB, built in {:.1} ms", private() - zero, all[0].1);
    for fs in [48_000.0, 96_000.0] {
        let before = private();
        all.extend((0..20).map(|_| play(fs)));
        println!("each further one at {fs} Hz: {} KB, built in {:.1} ms", (private() - before) / 20, all[all.len() - 1].1);
    }
}

/// Renders the editor for the README.
/// `cargo test --release --lib screenshots -- --ignored`
#[test]
#[ignore = "writes PNGs for a visual check"]
fn screenshots() {
    std::fs::create_dir_all("docs").unwrap();
    let params = Arc::new(SecondBrassParams::new());
    for (file, name) in [("screenshot", "Sunday on the Route"), ("screenshot-club", "Backbeat at the Leaf"), ("screenshot-bridge", "Under the Overpass"), ("screenshot-studio", "Straight to Tape")] {
        load(&params, name);
        pose(&params, &TUTTI, [5.0, 7.0, 3.0, 0.0, 12.0, 5.0]);
        shoot(&format!("docs/{file}.png"), &params, ui::WINDOW_W, ui::WINDOW_H);
    }
}

/// `cargo test --release --lib screenshot_sizes -- --ignored`, then look at
/// every picture in target/sizes.
#[test]
#[ignore = "writes PNGs for a visual check"]
fn screenshot_sizes() {
    std::fs::create_dir_all("target/sizes").unwrap();
    let params = Arc::new(SecondBrassParams::new());
    let bands = ["Sunday on the Route", "Straight to Tape", "Backbeat at the Leaf", "Long Tones", "Under the Overpass"];
    for (i, (name, w, h)) in [
        ("default", ui::WINDOW_W, ui::WINDOW_H),
        ("small", 480, 380),
        ("laptop", 960, 560),
        ("narrow-tall", 600, 1000),
        ("square", 900, 900),
        ("panel", 1400, 420),
        ("hd", 1920, 1080),
        ("ipad-landscape", 1180, 820),
        ("ipad-portrait", 820, 1180),
        ("phone-portrait", 480, 900),
        ("phone-landscape", 852, 393),
        ("huge", 2800, 1900),
    ]
    .into_iter()
    .enumerate()
    {
        load(&params, bands[i % 5]);
        pose(&params, if i % 3 == 2 { &[] } else { &TUTTI }, if i % 3 == 1 { [0.0, 9.0, 0.0, 0.0, 0.0, 14.0] } else { [5.0, 0.0, 3.0, 0.0, 14.0, 6.0] });
        shoot(&format!("target/sizes/{name}.png"), &params, w, h);
    }
    crate::ui::tests::OPEN.store(true, Ordering::Relaxed);
    for (name, w, h) in [("list", ui::WINDOW_W, ui::WINDOW_H), ("list-small", 480, 380), ("list-tall", 600, 1000)] {
        shoot(&format!("target/sizes/{name}.png"), &params, w, h);
    }
    crate::ui::tests::OPEN.store(false, Ordering::Relaxed);
}

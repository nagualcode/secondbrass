//! Offline renderer for listening tests and analysis.
//!
//! secondbrass-render <out.wav> <preset file | default> <file.mid | events> [key=value …]
//!
//! Events are written as `seconds:key:duration:velocity[@channel]` or
//! `seconds:cc<number>:value[@channel]`, `seconds:bend:value[@channel]`,
//! separated by commas. Besides the controls of a preset there are `rate`,
//! `secs`, `chunk` and `stems=1` (each section into a file of its own).
//!
//! secondbrass-render tune     every horn plays every note at four
//!                             strengths; writes src/dsp/tuning_table.rs
//! secondbrass-render bench    how many times faster than real time
//! secondbrass-render keys     the names of the controls and their defaults

use secondbrass::denormals::NoDenormals;
use secondbrass::dsp::engine::Engine;
use secondbrass::dsp::horn::{Breath, FINE, LANES, Pack};
use secondbrass::dsp::mouth::{Horn, Mouth, hz};
use secondbrass::dsp::player::{Live, Style};
use secondbrass::dsp::sax::Sax;
use secondbrass::dsp::tuning::{FIRST, FIRST_TENOR, STRENGTHS};
use secondbrass::params::{KEYS, SecondBrassParams, Values};

#[derive(Clone, Copy, Debug)]
enum E {
    On(u8, f32, u8),
    Off(u8, u8),
    Cc(u8, f32),
    Bend(f32, u8),
}

type Score = Vec<(f64, E)>;
/// Something that plays notes (key, strength) and says where to aim.
type Aims<'a> = dyn Fn(&[(f32, f32)]) -> Vec<Option<f32>> + 'a;

fn events(text: &str) -> Score {
    let mut e = Score::new();
    for w in text.split(',').filter(|w| !w.is_empty()) {
        let (w, chan) = w.split_once('@').map_or((w, 0), |(w, c)| (w, c.parse::<u8>().expect("channel") - 1));
        let q: Vec<&str> = w.split(':').collect();
        let num = |i: usize| q[i].parse::<f64>().unwrap_or_else(|_| panic!("number expected: {w}"));
        let t = num(0);
        if let Some(cc) = q[1].strip_prefix("cc") {
            e.push((t, E::Cc(cc.parse().expect("controller"), num(2) as f32)));
        } else if q[1] == "bend" {
            e.push((t, E::Bend(num(2) as f32, chan)));
        } else {
            let key = num(1) as u8;
            e.push((t, E::On(key, num(3) as f32, chan)));
            e.push((t + num(2), E::Off(key, chan)));
        }
    }
    e
}

/// A standard MIDI file: notes, controllers, bends, tempo.
fn midi_file(path: &str) -> Score {
    let b = std::fs::read(path).expect("midi file");
    let be = |i: usize, n: usize| b[i..i + n].iter().fold(0usize, |a, x| a << 8 | usize::from(*x));
    assert!(&b[..4] == b"MThd", "not a midi file");
    let division = be(12, 2) as f64;
    let mut raw: Vec<(usize, usize, E)> = Vec::new();
    let mut tempo: Vec<(usize, f64)> = vec![(0, 0.5)];
    let mut at = 8 + be(4, 4);
    let mut order = 0;
    while at + 8 <= b.len() {
        let end = at + 8 + be(at + 4, 4);
        let mut i = at + 8;
        let (mut tick, mut status) = (0usize, 0u8);
        let long = |i: &mut usize| {
            let mut v = 0usize;
            loop {
                let x = b[*i];
                *i += 1;
                v = v << 7 | usize::from(x & 127);
                if x < 128 {
                    return v;
                }
            }
        };
        while i < end {
            tick += long(&mut i);
            if b[i] >= 128 {
                status = b[i];
                i += 1;
            }
            let chan = status & 15;
            order += 1;
            match status & 0xF0 {
                0x80 | 0x90 => {
                    let (k, v) = (b[i], b[i + 1]);
                    i += 2;
                    raw.push((tick, order, if status & 0xF0 == 0x90 && v > 0 { E::On(k, f32::from(v) / 127.0, chan) } else { E::Off(k, chan) }));
                }
                0xB0 => {
                    raw.push((tick, order, E::Cc(b[i], f32::from(b[i + 1]) / 127.0)));
                    i += 2;
                }
                0xE0 => {
                    raw.push((tick, order, E::Bend((f32::from(b[i]) + 128.0 * f32::from(b[i + 1]) - 8192.0) / 8192.0, chan)));
                    i += 2;
                }
                0xA0 => i += 2,
                0xC0 | 0xD0 => i += 1,
                _ if status == 0xFF => {
                    let kind = b[i];
                    i += 1;
                    let n = long(&mut i);
                    if kind == 0x51 {
                        tempo.push((tick, be(i, 3) as f64 * 1e-6));
                    }
                    i += n;
                }
                _ => {
                    let n = long(&mut i);
                    i += n;
                }
            }
        }
        at = end;
    }
    tempo.sort_by_key(|x| x.0);
    raw.sort_by_key(|x| (x.0, matches!(x.2, E::On(..)), x.1));
    let secs = |tick: usize| {
        let (mut t, mut last, mut beat) = (0.0, 0, 0.5);
        for &(at, b) in tempo.iter().take_while(|x| x.0 <= tick) {
            t += (at - last) as f64 / division * beat;
            (last, beat) = (at, b);
        }
        t + (tick - last) as f64 / division * beat
    };
    raw.into_iter().map(|(t, _, e)| (secs(t), e)).collect()
}

fn play(v: &Values, score: &Score, fs: f64, secs: f64, chunk: usize) -> ([Vec<f32>; 2], f64) {
    let _ftz = NoDenormals::new();
    let mut e = Engine::new(fs);
    e.set(&v.settings());
    let n = (secs * fs) as usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    let start = std::time::Instant::now();
    let (mut t, mut k) = (0, 0);
    while t < n {
        while k < score.len() && (score[k].0 * fs) as usize <= t {
            match score[k].1 {
                E::On(key, v, c) => e.note_on(key, v, c),
                E::Off(key, c) => e.note_off(key, c),
                E::Cc(cc, v) => e.control(cc, v),
                E::Bend(b, c) => e.band.set_bend(c, b),
            }
            k += 1;
        }
        let end = score.get(k).map_or(n, |x| ((x.0 * fs) as usize).min(n)).max(t + 1).min(t + chunk);
        e.process(&mut l[t..end], &mut r[t..end]);
        t = end;
    }
    let took = start.elapsed().as_secs_f64();
    ([l, r], took)
}

fn write(path: &str, fs: f64, [l, r]: &[Vec<f32>; 2]) {
    let spec = hound::WavSpec { channels: 2, sample_rate: fs as u32, bits_per_sample: 32, sample_format: hound::SampleFormat::Float };
    let mut w = hound::WavWriter::create(path, spec).expect("wav");
    for (a, b) in l.iter().zip(r) {
        w.write_sample(*a).expect("write");
        w.write_sample(*b).expect("write");
    }
    w.finalize().expect("write");
}

fn levels([l, r]: &[Vec<f32>; 2]) -> String {
    let peak = l.iter().chain(r).fold(0.0f32, |m, s| m.max(s.abs()));
    let rms = (l.iter().chain(r).map(|s| f64::from(*s).powi(2)).sum::<f64>() / (2 * l.len()) as f64).sqrt();
    format!("peak {:.1} dBFS, rms {:.1} dBFS", 20.0 * f64::from(peak).log10(), 20.0 * rms.log10())
}

// ---------------------------------------------------------------------------

const RATE: f64 = 96_000.0;

/// The resonance four players must aim at to be in tune, against the pitch,
/// or nothing where the note does not speak.
fn aims(h: Horn, notes: &[(f32, f32)]) -> Vec<Option<f32>> {
    let m = Mouth::of(h);
    let other = Mouth::of(Horn::Trumpet).spec;
    // One sousaphone to a pack.
    let per = if h == Horn::Sousaphone { 1 } else { LANES };
    let mut out = Vec::new();
    for four in notes.chunks(per) {
        let mut specs = [other; LANES];
        specs[..four.len()].fill(m.spec);
        let mut p = Pack::new(specs, RATE, 77);
        let mut b = [Breath::default(); LANES];
        let mut ear = [-50.0f32; LANES];
        let mut off = [999.0f32; LANES];
        let low = four.iter().map(|n| hz(n.0)).fold(9e9, f32::min);
        let turns = ((0.5 + 40.0 / f64::from(low)) * RATE / FINE as f64) as usize;
        let mut buf = [[0.0; FINE]; LANES];
        for i in 0..turns {
            let t = (i * FINE) as f32 / RATE as f32;
            for (l, (key, d)) in four.iter().enumerate() {
                let f = hz(*key);
                let n = m.resonance(*key);
                let aim = f * 2f32.powf(ear[l] / 1200.0);
                b[l] = m.breath(f, *d);
                b[l].pressure *= 1.0 - (-t / 0.004).exp();
                b[l].extra = m.tube_at(n, aim);
                if i == 0 {
                    p.place(l, b[l].extra);
                    p.start(l, &m.attack(f, &m.breath(f, *d), 0.5), false);
                }
            }
            p.run(&b, &mut buf);
            for (l, (key, _)) in four.iter().enumerate() {
                let f = hz(*key);
                if t < 0.03 {
                    p.buzz[l].forget();
                    continue;
                }
                let least = (0.030 * f).ceil().max(3.0);
                if let Some(now) = p.buzz[l].take(least as u32, RATE as f32) {
                    let far = 1200.0 * (now / f).log2();
                    // Slow notes waver a little however long one waits.
                    off[l] = if i < turns / 2 { far } else { 0.7 * off[l] + 0.3 * far };
                    if far.abs() < 250.0 {
                        ear[l] = (ear[l] - far * (least / f / 0.09).min(0.45)).clamp(-300.0, 250.0);
                    }
                }
            }
        }
        for l in 0..four.len() {
            out.push((off[l].abs() < 9.0).then(|| 2f32.powf(ear[l] / 1200.0)));
        }
    }
    out
}

fn aims_tenor(notes: &[(f32, f32)]) -> Vec<Option<f32>> {
    let style = Style { loose: 0.0, scoop: 0.0, vibrato: 0.0, air: 0.0, ..Style::default() };
    notes
        .iter()
        .map(|&(key, d)| {
            let mut s = Sax::new(RATE / 2.0, 3);
            s.steady = Some(d);
            s.player.play(key, 0.8, false, 0.0, 0.0, true);
            let mut buf = [0.0; FINE];
            for _ in 0..(0.6 * RATE / FINE as f64) as usize {
                s.run(&style, &Live::default(), &mut buf);
            }
            (s.heard.abs() < 4.0).then(|| 2f32.powf(s.ear().1 / 1200.0))
        })
        .collect()
}

fn tune() {
    const N: usize = STRENGTHS.len();
    let _ftz = NoDenormals::new();
    let table = |name: &str, first: i32, count: usize, f: &Aims<'_>| {
        let notes: Vec<(f32, f32)> = (0..count).flat_map(|k| STRENGTHS.map(|d| ((first + k as i32) as f32, d))).collect();
        let mut got = f(&notes);
        // Nobody needs a semitone more or less for the same note a step
        // softer: that one has been heard on another resonance.
        for i in (0..got.len()).filter(|i| i % N + 1 < N) {
            if let (Some(a), Some(b)) = (got[i], got[i + 1])
                && (1200.0 * (a / b).log2()).abs() > 100.0
            {
                got[i] = None;
            }
        }
        let bad: Vec<String> = notes.iter().zip(&got).filter(|x| x.1.is_none()).map(|((k, d), _)| format!("{k}/{d}")).collect();
        println!("{name}: {} of {} notes do not settle {}", bad.len(), notes.len(), bad.join(" "));
        // Borrow from the next strength, or the next key, that did.
        let heard = got.clone();
        for i in 0..got.len() {
            if got[i].is_none() {
                let near = (0..got.len()).filter(|j| heard[*j].is_some()).min_by_key(|&j| 3 * (i / N).abs_diff(j / N) + (i % N).abs_diff(j % N));
                got[i] = near.and_then(|j| heard[j]).or(Some(0.97));
            }
        }
        got.chunks(N).map(|r| format!("    [{}],\n", r.iter().map(|x| format!("{:.5}", x.expect("filled"))).collect::<Vec<_>>().join(", "))).collect::<String>()
    };
    let horns = [(Horn::Trumpet, 42), (Horn::Trombone, 46), (Horn::Sousaphone, 41)].map(|(h, n)| table(&format!("{h:?}"), FIRST[h as usize], n, &|x| aims(h, x)));
    let tenor = table("Tenor", FIRST_TENOR, 39, &aims_tenor);
    let text = format!(
        "// Written by `secondbrass-render tune`: every horn has played every note at\n// {N} strengths and listened. Do not edit.\n#[rustfmt::skip]\npub static TABLE: [&[[f32; {N}]]; 3] = [\n{}];\n#[rustfmt::skip]\npub static TENOR: &[[f32; {N}]] = &[\n{tenor}];\n",
        horns.map(|h| format!("    &[\n{}    ],\n", h.replace("    [", "        ["))).concat()
    );
    std::fs::write("src/dsp/tuning_table.rs", text).expect("run it from the root of the repository");
}

/// Everybody at once, for as long as it takes to be sure.
fn bench() {
    let full = SecondBrassParams::new().values();
    let secs = 20.0;
    // Out in the street there are fewer of them, but there is a street.
    let mut v = full;
    for (k, x) in [("trumpets", 2.0), ("trombones", 2.0), ("place", 2.0), ("far", 0.3)] {
        v.set(k, x);
    }
    let mut tutti = String::new();
    for i in 0..(secs / 0.5) as usize {
        let t = i as f64 * 0.5;
        for k in [58, 62, 65, 70, 74] {
            tutti += &format!("{t}:{}:0.45:0.9,", k + i % 3);
        }
        tutti += &format!("{t}:{}:0.4:0.9,{t}:24:0.1:0.9,{}:26:0.1:0.8,{}:27:0.1:0.7,", 34 + i % 5, t + 0.25, t + 0.12);
    }
    let one: Score = events(&format!("0:70:{secs}:0.8"));
    let mut tutti = events(&tutti);
    tutti.sort_by(|a, b| a.0.total_cmp(&b.0));
    let least = |v: &Values, s: &Score, fs: f64| (0..5).map(|_| play(v, s, fs, secs, 128).1).fold(f64::MAX, f64::min);
    for (name, v, s) in [("everybody", &full, &tutti), ("two, two and one", &v, &tutti), ("one note, held", &v, &one), ("silence", &v, &Score::new())] {
        for fs in [48_000.0, 96_000.0] {
            println!("{name:18} {fs:5.0} Hz: {:7.1} times real time", secs / least(v, s, fs));
        }
    }
    // One at a time, without the street: what each costs of a core.
    let with = |sets: &[(&str, f64)]| {
        let mut v = v;
        sets.iter().for_each(|(k, x)| assert!(v.set(k, *x), "{k}"));
        v
    };
    let line = |keys: &[u8]| {
        // (Drums stay on their keys.)
        let by = if keys.len() > 1 || keys[0] == 39 { 1 } else { 3 };
        let mut s: Score = (0..(secs / 0.5) as usize).flat_map(|i| keys.iter().enumerate().flat_map(move |(j, k)| events(&format!("{}:{}:0.4:0.9", i as f64 * 0.5 + 0.125 * j as f64, k + i as u8 % by)))).collect();
        s.sort_by(|a, b| a.0.total_cmp(&b.0));
        s
    };
    let mut costs = Vec::new();
    for (name, role, keys) in [("trumpets", 2.0, &[70u8][..]), ("trombones", 3.0, &[58]), ("tenor", 4.0, &[62]), ("sousaphone", 5.0, &[34]), ("drums", 6.0, &[36, 38, 51, 38]), ("claps", 6.0, &[39])] {
        costs.push((name, least(&with(&[("role", role), ("room", 0.0)]), &line(keys), 48_000.0)));
    }
    costs.push(("the street", least(&with(&[("role", 6.0)]), &line(&[36, 38, 51, 38]), 48_000.0) - costs[4].1));
    println!("{}", costs.iter().map(|(n, t)| format!("{n} {:.2} %", 100.0 * t / secs)).collect::<Vec<_>>().join(", "));
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(String::as_str) {
        Some("tune") => return tune(),
        Some("bench") => return bench(),
        Some("keys") => {
            let v = SecondBrassParams::new().values();
            KEYS.iter().zip(v.0).for_each(|(k, v)| println!("{k} = {v}"));
            return;
        }
        _ => {}
    }
    let (opts, pos): (Vec<String>, Vec<String>) = a.into_iter().partition(|s| s.contains('=') && !s.contains('/'));
    let [out, preset, score] = &pos[..] else { panic!("secondbrass-render <out.wav> <preset|default> <file.mid|events> [key=value …]") };
    let mut v = if preset == "default" { SecondBrassParams::new().values() } else { Values::from_preset(&std::fs::read_to_string(preset).expect("preset file")).expect("preset") };
    let mut score = if score.ends_with(".mid") { midi_file(score) } else { events(score) };
    score.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut secs = score.iter().map(|e| e.0).fold(0.0, f64::max) + 2.5;
    let (mut fs, mut chunk, mut stems) = (48_000.0, 128usize, false);
    for o in &opts {
        let (k, x) = o.split_once('=').expect("=");
        let x: f64 = x.parse().expect("number");
        match k {
            "secs" => secs = x,
            "rate" => fs = x,
            "chunk" => chunk = x as usize,
            "stems" => stems = x > 0.0,
            _ => assert!(v.set(k, x), "unknown control {k}"),
        }
    }
    let (sound, took) = play(&v, &score, fs, secs, chunk.max(1));
    eprintln!("{out}: {secs:.1} s in {took:.2} s ({:.1} times real time), {}", secs / took, levels(&sound));
    write(out, fs, &sound);
    if stems {
        const FADERS: [&str; 8] = ["lv_trumpets", "lv_trombones", "lv_tenor", "lv_sousaphone", "lv_snare", "lv_drum", "lv_cymbal", "lv_claps"];
        for keep in FADERS {
            let mut v = v;
            FADERS.iter().filter(|k| **k != keep).for_each(|k| {
                v.set(k, -200.0);
            });
            v.set("glue", 0.0);
            let (sound, _) = play(&v, &score, fs, secs, chunk.max(1));
            let path = out.replace(".wav", &format!("-{}.wav", &keep[3..]));
            eprintln!("{path}: {}", levels(&sound));
            write(&path, fs, &sound);
        }
    }
}

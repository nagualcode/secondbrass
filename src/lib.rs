//! Second Brass: a New Orleans brass band, modelled from the lips out. The
//! DSP lives in [`dsp`], one file per physical stage; this file maps
//! parameters and MIDI.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]

pub mod denormals;
pub mod dsp;
pub mod params;
pub mod presets;
pub mod ui;

use dsp::engine::Engine;
use params::{SecondBrassParams, UiShared, raise_f32, store_f32};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use truce::prelude::*;
use truce_core::bus::{BusLayout, ChannelConfig};
use truce_egui::EguiEditor;

const MAX_CHUNK: usize = 512;

pub struct SecondBrassState {
    engine: Option<Engine>,
    left: Vec<f32>,
    right: Vec<f32>,
    last_epoch: u32,
    /// Some hosts open with every controller at zero: a breath controller or
    /// pedal that has never said anything else is one nobody has touched.
    breath: bool,
    tail: u32,
}

impl Default for SecondBrassState {
    fn default() -> Self {
        Self { engine: None, left: vec![0.0; MAX_CHUNK], right: vec![0.0; MAX_CHUNK], last_epoch: 0, breath: false, tail: 0 }
    }
}

pub struct SecondBrass;

fn unit32(v: u32) -> f32 {
    (f64::from(v) / f64::from(u32::MAX)) as f32
}

fn bend32(v: u32) -> f32 {
    ((f64::from(v) - 2_147_483_648.0) / 2_147_483_648.0) as f32
}

impl SecondBrass {
    fn event(state: &mut SecondBrassState, body: &EventBody) {
        let e = state.engine.as_mut().expect("engine");
        match *body {
            EventBody::NoteOn { note, velocity, channel, .. } if velocity > 0 => e.note_on(note, f32::from(velocity) / 127.0, channel),
            EventBody::NoteOn2 { note, velocity, channel, .. } => e.note_on(note, (f32::from(velocity) / 65535.0).max(0.008), channel),
            EventBody::NoteOn { note, channel, .. } | EventBody::NoteOff { note, channel, .. } | EventBody::NoteOff2 { note, channel, .. } => e.note_off(note, channel),
            EventBody::PitchBend { channel, value, .. } => e.band.set_bend(channel, (f32::from(value) - 8192.0) / 8192.0),
            EventBody::PitchBend2 { channel, value, .. } => e.band.set_bend(channel, bend32(value)),
            EventBody::PerNotePitchBend { note, value, .. } => e.band.set_key_bend(note, 48.0 * bend32(value)),
            EventBody::ChannelPressure { channel, pressure, .. } => e.band.set_pressure(channel, f32::from(pressure) / 127.0),
            EventBody::ChannelPressure2 { channel, pressure, .. } => e.band.set_pressure(channel, unit32(pressure)),
            EventBody::Aftertouch { note, pressure, .. } => e.band.set_key_pressure(note, f32::from(pressure) / 127.0),
            EventBody::PolyPressure2 { note, pressure, .. } => e.band.set_key_pressure(note, unit32(pressure)),
            EventBody::ControlChange { cc, value, .. } => Self::controller(state, cc, f32::from(value) / 127.0),
            EventBody::ControlChange2 { cc, value, .. } => Self::controller(state, cc, unit32(value)),
            _ => {}
        }
    }

    fn controller(state: &mut SecondBrassState, cc: u8, v: f32) {
        match cc {
            2 | 11 if v == 0.0 && !state.breath => return,
            2 | 11 => state.breath = true,
            121 => state.breath = false,
            _ => {}
        }
        state.engine.as_mut().expect("engine").control(cc, v);
    }

    fn publish(engine: &mut Engine, ui: &UiShared) {
        let s = engine.show();
        for (a, v) in ui.horns.iter().zip(s.horns) {
            raise_f32(a, v);
        }
        for (a, v) in ui.notes.iter().zip(s.notes) {
            store_f32(a, v);
        }
        for (a, v) in ui.drums.iter().zip(s.drums) {
            raise_f32(a, v);
        }
    }
}

impl PluginLogic for SecondBrass {
    type Params = SecondBrassParams;
    type DspState = SecondBrassState;

    fn bus_layouts() -> Vec<BusLayout> {
        vec![BusLayout::new().with_output("Main", ChannelConfig::Stereo)]
    }

    fn reset(state: &mut Self::DspState, params: &Self::Params, config: &AudioConfig) {
        let rebuild = state.engine.as_ref().is_none_or(|e| (e.host_rate() - config.sample_rate).abs() > 0.5);
        if rebuild {
            state.engine = Some(Engine::new(config.sample_rate));
        } else if let Some(e) = state.engine.as_mut() {
            e.panic();
        }
        state.breath = false;
        state.last_epoch = params.ui.preset_epoch.load(Ordering::Relaxed);
        state.tail = (config.sample_rate * 4.0) as u32;
    }

    fn latency(state: &Self::DspState) -> u32 {
        state.engine.as_ref().map_or(0, Engine::latency)
    }

    fn tail(state: &Self::DspState) -> u32 {
        state.tail
    }

    fn process(state: &mut Self::DspState, params: &Self::Params, buffer: &mut AudioBuffer, events: &EventList, _context: &mut ProcessContext) -> ProcessStatus {
        let _ftz = denormals::NoDenormals::new();
        let n = buffer.num_samples();
        let Some(engine) = state.engine.as_mut() else { return ProcessStatus::Normal };
        if n == 0 {
            return ProcessStatus::Normal;
        }
        // Another preset is another band: the last one stops at once.
        let epoch = params.ui.preset_epoch.load(Ordering::Relaxed);
        if epoch != state.last_epoch {
            engine.panic();
            state.last_epoch = epoch;
        }
        engine.set(&params.values().settings());
        let n_out = buffer.num_output_channels();
        let mut ev = 0;
        let mut done = 0;
        while done < n {
            while let Some(e) = events.get(ev).filter(|e| e.sample_offset as usize <= done) {
                Self::event(state, &e.body);
                ev += 1;
            }
            let next = events.get(ev).map_or(n, |e| (e.sample_offset as usize).min(n));
            let end = next.max(done + 1).min(done + MAX_CHUNK).min(n);
            let len = end - done;
            let engine = state.engine.as_mut().expect("engine");
            engine.process(&mut state.left[..len], &mut state.right[..len]);
            if n_out >= 2 {
                buffer.output(0)[done..end].copy_from_slice(&state.left[..len]);
                buffer.output(1)[done..end].copy_from_slice(&state.right[..len]);
            } else if n_out == 1 {
                for (o, (l, r)) in buffer.output(0)[done..end].iter_mut().zip(state.left[..len].iter().zip(&state.right[..len])) {
                    *o = 0.5 * (l + r);
                }
            }
            done = end;
        }
        Self::publish(state.engine.as_mut().expect("engine"), &params.ui);
        ProcessStatus::Normal
    }

    fn editor(params: Arc<Self::Params>) -> Box<dyn Editor> {
        EguiEditor::with_ui(params.clone(), (ui::WINDOW_W, ui::WINDOW_H), ui::Window::new(params)).with_visuals(ui::visuals()).resizable(true).min_size((ui::MIN_W, ui::MIN_H)).max_size((ui::MAX_W, ui::MAX_H)).into_editor()
    }
}

truce::plugin! {
    logic: SecondBrass,
    params: SecondBrassParams,
}

// Makes the allocation gate real under `--features rt-paranoid`; expands to
// nothing in shipped builds.
truce::enable_rt_paranoid!();

#[cfg(test)]
mod tests;

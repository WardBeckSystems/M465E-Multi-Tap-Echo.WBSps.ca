// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M465E, the Multi-tap Echo: four echoes of the input, each at its own time, level and place, and the last fed back
//! through a damping filter so the echoes repeat and darken. For a promo, a music show's vocal, a stinger.
//!
//! The M465 Reverb Module family, E for echo (DSP (Digital Signal Processing) Modules Audit 2026-12-13, 2026|59, item
//! 3.3, XTM.WBSps.ca#140; user, 2026-12-13: "use WBS catalogue model numbers", "each deserves its own repo"). This
//! repository's DSP, wrapped as an insert by Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`) and run by the Audio
//! Tap's racks; the face stands in REVERB bucket 3 of the XTM (Ward-Beck XTM console) (EFFECTS ▸ REVERB).
//!
//! The signal:
//!
//! 1. The line: a delay line of 2 seconds per channel (stereo: one line of the two channels' mean, so a tap can be
//!    panned anywhere; any other count: one line per channel, the pans not used). It is written with the input plus
//!    FEEDBACK (0 … 95 percent) × the damped read of the longest tap that is on.
//! 2. The damping: a one-pole low pass in the feedback path, DAMP 500 hertz … 20 kilohertz (20 kilohertz: none), as the
//!    damped combs of the plate and spring reverbs (Ward-Beck-Plugin-Core `inserts/src/reverb.rs`). Each repeat is
//!    darker.
//! 3. The taps: TAP 1 … 4 each read the line at TIME (1 … 2000 milliseconds, to the sample), × LEVEL (−60 … 0
//!    decibels, or off), and on a stereo flow placed by PAN (−1 left … +1 right, equal power).
//! 4. TEMPO: with SYNC in, each TIME snaps to the nearest sixteenth note at BPM (Beats Per Minute) (40 … 240; the face
//!    takes it from the BPM module, the Tap's apps/bpm), at most 2 seconds.
//! 5. The output: (1 − MIX) × the input + MIX × the taps (MIX 0 … 100 percent).
//!
//! IN out: straight through; the line is cleared when it goes back in.

use serde_json::{json, Map, Value};

// The ranges of the controls (lowest, highest). Why: `set` checks each against them, and the face draws them.
/// The range of the time of a tap, milliseconds.
pub const TIME_MILLISECONDS: (f32, f32) = (1.0, 2000.0);
/// The range of the level of a tap, decibels.
pub const LEVEL_DECIBELS: (f32, f32) = (-60.0, 0.0);
/// The range of the place of a tap: −1 left, +1 right.
pub const PAN: (f32, f32) = (-1.0, 1.0);
/// The range of FEEDBACK, percent.
pub const FEEDBACK_PERCENT: (f32, f32) = (0.0, 95.0);
/// The range of DAMP, hertz: the low pass in the feedback; the top is no filter.
pub const DAMP_HERTZ: (f32, f32) = (500.0, 20000.0);
/// The range of MIX, percent: 0 dry, 100 wet.
pub const MIX_PERCENT: (f32, f32) = (0.0, 100.0);
/// The range of the tempo, beats a minute.
pub const BEATS_PER_MINUTE: (f32, f32) = (40.0, 240.0);
/// The taps. Why: four, as the audit's ECH-4.
pub const TAPS: usize = 4;
/// The longest line, seconds. Why: the top of TIME.
const LINE_SECONDS: f32 = 2.0;

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(key: &str, value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| format!("{key} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn number(key: &str, value: &Value, (lowest, highest): (f32, f32)) -> Result<f32, String> {
    let setting = value.as_f64().ok_or_else(|| format!("{key} must be a number"))? as f32;
    if !(lowest..=highest).contains(&setting) {
        return Err(format!("{key} must be {lowest} … {highest}"));
    }
    Ok(setting)
}

/// One tap's controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tap {
    /// plays
    pub on: bool,
    /// the time, milliseconds
    pub milliseconds: f32,
    /// the level, decibels
    pub decibels: f32,
    /// the place on a stereo flow: −1 left … +1 right
    pub pan: f32,
}

/// The M465E: its controls, the lines and the meters.
pub struct M465E {
    insert: bool,
    taps: [Tap; TAPS],
    feedback_percent: f32,
    damp_hertz: f32,
    mix_percent: f32,
    sync: bool,
    beats_per_minute: f32,
    /// what the lines are made for: rate, lines
    shape: (u32, usize),
    lines: Vec<Vec<f32>>,
    write_position: usize,
    /// the damping filter's state, per line
    damping_state: Vec<f32>,
    out_peak: f32,
}

impl Default for M465E {
    fn default() -> M465E {
        M465E::new()
    }
}

impl M465E {
    /// In; taps at 125 / 250 / 375 / 500 milliseconds (sixteenths at 120 BPM) at −3 / −6 / −9 / −12 decibels, panned
    /// left, right, left, right; FEEDBACK 30 percent, DAMP 6 kilohertz, MIX 35 percent, SYNC out at 120 BPM. Why: a
    /// usable echo at once.
    pub fn new() -> M465E {
        let tap = |milliseconds: f32, decibels: f32, pan: f32| Tap { on: true, milliseconds, decibels, pan };
        M465E {
            insert: true,
            taps: [tap(125.0, -3.0, -0.6), tap(250.0, -6.0, 0.6), tap(375.0, -9.0, -0.3), tap(500.0, -12.0, 0.3)],
            feedback_percent: 30.0,
            damp_hertz: 6000.0,
            mix_percent: 35.0,
            sync: false,
            beats_per_minute: 120.0,
            shape: (0, 0),
            lines: Vec::new(),
            write_position: 0,
            damping_state: Vec::new(),
            out_peak: 0.0,
        }
    }

    /// The time a tap plays at, milliseconds: TIME, or with SYNC its nearest sixteenth at BPM (at least one, at most
    /// 2 seconds).
    pub fn tap_milliseconds(&self, tap_index: usize) -> f32 {
        let milliseconds = self.taps[tap_index].milliseconds;
        if !self.sync {
            return milliseconds;
        }
        let sixteenth = 15000.0 / self.beats_per_minute;
        ((milliseconds / sixteenth).round().max(1.0) * sixteenth).min(LINE_SECONDS * 1000.0)
    }

    /// The tap that is fed back: the longest that is on. Why: the repeats come after every tap.
    fn fed_back(&self) -> Option<usize> {
        (0..TAPS)
            .filter(|&tap_index| self.taps[tap_index].on)
            .max_by(|&first, &second| self.tap_milliseconds(first).total_cmp(&self.tap_milliseconds(second)))
    }

    /// Makes the lines again for a new rate or channel count. Why: `process` does not allocate in the steady state.
    fn shape(&mut self, rate: u32, channel_count: usize) {
        let lines = if channel_count == 2 { 1 } else { channel_count };
        if (rate, lines) == self.shape {
            return;
        }
        self.shape = (rate, lines);
        let line_length = (LINE_SECONDS * rate as f32) as usize + 2;
        self.lines = vec![vec![0.0; line_length]; lines];
        self.damping_state = vec![0.0; lines];
        self.write_position = 0;
    }

    /// Echoes `channels` (planar, in place).
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if sample_rate == 0 || channels.is_empty() {
            return;
        }
        if !self.insert {
            self.shape = (0, 0);
            self.out_peak = 0.0;
            return;
        }
        self.shape(sample_rate, channels.len());
        let stereo = channels.len() == 2;
        let rate = sample_rate as f32;
        let line_length = self.lines[0].len();
        let delays: [usize; TAPS] = std::array::from_fn(|tap_index| {
            ((self.tap_milliseconds(tap_index) * rate / 1000.0).round() as usize).clamp(1, line_length - 1)
        });
        // the gains of each tap on the left and right (equal power), or the one gain (no pan)
        let gains: [(f32, f32, f32); TAPS] = std::array::from_fn(|tap_index| {
            let tap = self.taps[tap_index];
            let gain = if tap.on { 10f32.powf(tap.decibels / 20.0) } else { 0.0 };
            let angle = (tap.pan + 1.0) * std::f32::consts::FRAC_PI_4;
            (gain * angle.cos(), gain * angle.sin(), gain)
        });
        let fed_back_tap = self.fed_back();
        let feedback = self.feedback_percent / 100.0;
        // one pole: output += pole × (input − output), pole = 1 − e^(−2π × frequency / rate); DAMP at the top is no
        // filter
        let pole =
            if self.damp_hertz >= DAMP_HERTZ.1 { 1.0 } else { 1.0 - (-std::f32::consts::TAU * self.damp_hertz / rate).exp() };
        let (wet, dry) = (self.mix_percent / 100.0, 1.0 - self.mix_percent / 100.0);
        let frame_count = channels[0].len();
        let mut peak = 0.0f32;
        for frame_index in 0..frame_count {
            let write_position = self.write_position;
            let read = |line: &Vec<f32>, delay: usize| line[(write_position + line_length - delay) % line_length];
            if stereo {
                let line = &self.lines[0];
                let (mut left, mut right) = (0.0f32, 0.0f32);
                for tap_index in 0..TAPS {
                    let echo = read(line, delays[tap_index]);
                    left += gains[tap_index].0 * echo;
                    right += gains[tap_index].1 * echo;
                }
                let back = match fed_back_tap {
                    Some(tap_index) => {
                        self.damping_state[0] += pole * (read(line, delays[tap_index]) - self.damping_state[0]);
                        self.damping_state[0]
                    }
                    None => 0.0,
                };
                let input = 0.5 * (channels[0][frame_index] + channels[1][frame_index]);
                self.lines[0][write_position] = input + feedback * back;
                channels[0][frame_index] = dry * channels[0][frame_index] + wet * left;
                channels[1][frame_index] = dry * channels[1][frame_index] + wet * right;
                peak = peak.max(channels[0][frame_index].abs()).max(channels[1][frame_index].abs());
            } else {
                for (channel_index, channel) in channels.iter_mut().enumerate() {
                    let line = &self.lines[channel_index];
                    let mut echoes = 0.0f32;
                    for tap_index in 0..TAPS {
                        echoes += gains[tap_index].2 * read(line, delays[tap_index]);
                    }
                    let back = match fed_back_tap {
                        Some(tap_index) => {
                            self.damping_state[channel_index] +=
                                pole * (read(line, delays[tap_index]) - self.damping_state[channel_index]);
                            self.damping_state[channel_index]
                        }
                        None => 0.0,
                    };
                    let input = channel[frame_index];
                    self.lines[channel_index][write_position] = input + feedback * back;
                    channel[frame_index] = dry * input + wet * echoes;
                    peak = peak.max(channel[frame_index].abs());
                }
            }
            self.write_position = (write_position + 1) % line_length;
        }
        self.out_peak = peak;
    }

    /// The settings, as the insert grammar has them (wire names): tap1_on, tap1_ms, tap1_db, tap1_pan … tap4_*,
    /// feedback_pct, damp_hz, mix_pct, sync, bpm.
    pub fn settings(&self) -> Value {
        let mut settings = Map::new();
        settings.insert("insert".into(), json!(self.insert));
        for (tap_index, tap) in self.taps.iter().enumerate() {
            let tap_number = tap_index + 1;
            settings.insert(format!("tap{tap_number}_on"), json!(tap.on));
            settings.insert(format!("tap{tap_number}_ms"), json!(tap.milliseconds));
            settings.insert(format!("tap{tap_number}_db"), json!(tap.decibels));
            settings.insert(format!("tap{tap_number}_pan"), json!(tap.pan));
        }
        for (key, value) in [
            ("feedback_pct", self.feedback_percent),
            ("damp_hz", self.damp_hertz),
            ("mix_pct", self.mix_percent),
            ("bpm", self.beats_per_minute),
        ] {
            settings.insert(key.into(), json!(value));
        }
        settings.insert("sync".into(), json!(self.sync));
        Value::Object(settings)
    }

    /// Changes any of the settings, each checked; nothing changes if one is wrong.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let mut next = M465E { shape: (0, 0), ..M465E::new() };
        (next.insert, next.taps, next.feedback_percent, next.damp_hertz, next.mix_percent, next.sync, next.beats_per_minute) =
            (self.insert, self.taps, self.feedback_percent, self.damp_hertz, self.mix_percent, self.sync, self.beats_per_minute);
        for (key, value) in changes {
            if let Some(rest) = key.strip_prefix("tap") {
                let (tap_text, field) = rest.split_once('_').ok_or_else(|| format!("M465E has no setting '{key}'"))?;
                let tap_index = tap_text
                    .parse::<usize>()
                    .ok()
                    .filter(|tap_number| (1..=TAPS).contains(tap_number))
                    .ok_or_else(|| format!("M465E has taps 1 … {TAPS}, not '{key}'"))?
                    - 1;
                match field {
                    "on" => next.taps[tap_index].on = flag(key, value)?,
                    "ms" => next.taps[tap_index].milliseconds = number(key, value, TIME_MILLISECONDS)?,
                    "db" => next.taps[tap_index].decibels = number(key, value, LEVEL_DECIBELS)?,
                    "pan" => next.taps[tap_index].pan = number(key, value, PAN)?,
                    _ => return Err(format!("M465E has no setting '{key}'")),
                }
                continue;
            }
            match key.as_str() {
                "insert" => next.insert = flag(key, value)?,
                "feedback_pct" => next.feedback_percent = number(key, value, FEEDBACK_PERCENT)?,
                "damp_hz" => next.damp_hertz = number(key, value, DAMP_HERTZ)?,
                "mix_pct" => next.mix_percent = number(key, value, MIX_PERCENT)?,
                "sync" => next.sync = flag(key, value)?,
                "bpm" => next.beats_per_minute = number(key, value, BEATS_PER_MINUTE)?,
                _ => return Err(format!("M465E has no setting '{key}'")),
            }
        }
        (self.insert, self.taps, self.feedback_percent, self.damp_hertz, self.mix_percent, self.sync, self.beats_per_minute) =
            (next.insert, next.taps, next.feedback_percent, next.damp_hertz, next.mix_percent, next.sync, next.beats_per_minute);
        Ok(())
    }

    /// The meters: the times the taps play at (`tap1_play_ms` …, SYNC snapped), `peak` (the output), `lamp` (IN).
    pub fn meters(&self) -> Value {
        let mut meters = Map::new();
        for tap_index in 0..TAPS {
            meters.insert(format!("tap{}_play_ms", tap_index + 1), json!(self.tap_milliseconds(tap_index)));
        }
        meters.insert("peak".into(), json!(self.out_peak));
        meters.insert("lamp".into(), json!(self.insert));
        Value::Object(meters)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(echo: &mut M465E, changes: Value) {
        echo.set(changes.as_object().unwrap()).unwrap();
    }

    /// An impulse through `echo`, `seconds` long, `channel_count` channels, in 256-sample blocks.
    fn impulse(echo: &mut M465E, channel_count: usize, seconds: f32) -> Vec<Vec<f32>> {
        let sample_count = (48000.0 * seconds) as usize;
        let mut out: Vec<Vec<f32>> = (0..channel_count)
            .map(|_| (0..sample_count).map(|sample_index| if sample_index == 0 { 1.0 } else { 0.0 }).collect())
            .collect();
        let mut at = 0;
        while at < sample_count {
            let block_end = (at + 256).min(sample_count);
            let mut slices: Vec<&mut [f32]> = out.iter_mut().map(|channel| &mut channel[at..block_end]).collect();
            echo.process(48000, &mut slices);
            at = block_end;
        }
        out
    }

    #[test]
    fn impulse_taps_at_the_set_times_and_levels() {
        // The done-when of XTM.WBSps.ca#140 (1): an impulse, MIX 100 percent, no feedback: on a mono flow, exactly four
        // echoes, at 10 / 125 / 333 / 1000 milliseconds (480, 6000, 15984, 48000 samples), at −0 / −6 / −12 / −20
        // decibels; nothing else.
        let mut echo = M465E::new();
        set(&mut echo, json!({"mix_pct": 100.0, "feedback_pct": 0.0, "tap1_ms": 10.0, "tap1_db": 0.0, "tap2_ms": 125.0, "tap2_db": -6.0,
            "tap3_ms": 333.0, "tap3_db": -12.0, "tap4_ms": 1000.0, "tap4_db": -20.0}));
        let out = impulse(&mut echo, 1, 1.5);
        let wanted = [(480usize, 0.0f32), (6000, -6.0), (15984, -12.0), (48000, -20.0)];
        for (at, decibels) in wanted {
            assert!((out[0][at] - 10f32.powf(decibels / 20.0)).abs() < 1e-6, "{at}: {}", out[0][at]);
        }
        let others = out[0]
            .iter()
            .enumerate()
            .filter(|(sample_index, sample)| !wanted.iter().any(|echo_at| echo_at.0 == *sample_index) && sample.abs() > 1e-9)
            .count();
        assert_eq!(others, 0, "nothing but the four taps");
        // stereo: each tap placed by PAN, equal power (hard left: all left; centre: −3 decibels each side)
        let mut echo = M465E::new();
        set(&mut echo, json!({"mix_pct": 100.0, "feedback_pct": 0.0, "tap1_ms": 10.0, "tap1_db": 0.0, "tap1_pan": -1.0, "tap2_ms": 20.0, "tap2_db": 0.0, "tap2_pan": 0.0,
            "tap3_on": false, "tap4_on": false}));
        let out = impulse(&mut echo, 2, 0.1);
        assert!((out[0][480] - 1.0).abs() < 1e-6 && out[1][480].abs() < 1e-6, "TAP 1 hard left");
        assert!((out[0][960] - 0.70710677).abs() < 1e-6 && (out[1][960] - 0.70710677).abs() < 1e-6, "TAP 2 centre");
    }

    #[test]
    fn feedback_decays_as_set() {
        // The done-when (2): the longest tap fed back: TAP 4 at 100 milliseconds, FEEDBACK 50 percent, DAMP off: its
        // repeats at 200, 300, 400 milliseconds are 0.5, 0.25, 0.125 of it; at 80 percent: 0.8, 0.64 … And with DAMP
        // 2 kilohertz each repeat is softer than the undamped one, and smeared (the low pass).
        for feedback in [50.0f32, 80.0] {
            let mut echo = M465E::new();
            set(&mut echo, json!({"mix_pct": 100.0, "feedback_pct": feedback, "damp_hz": 20000.0, "tap1_on": false, "tap2_on": false, "tap3_on": false, "tap4_ms": 100.0, "tap4_db": 0.0}));
            let out = impulse(&mut echo, 1, 0.5);
            for repeat in 1..4 {
                let wanted = (feedback / 100.0).powi(repeat as i32);
                assert!(
                    (out[0][4800 * (repeat + 1)] - wanted).abs() < 1e-5,
                    "FEEDBACK {feedback}: repeat {repeat} {} want {wanted}",
                    out[0][4800 * (repeat + 1)]
                );
            }
        }
        let mut echo = M465E::new();
        set(&mut echo, json!({"mix_pct": 100.0, "feedback_pct": 50.0, "damp_hz": 2000.0, "tap1_on": false, "tap2_on": false, "tap3_on": false, "tap4_ms": 100.0, "tap4_db": 0.0}));
        let out = impulse(&mut echo, 1, 0.5);
        let energy = |start: usize| out[0][start..start + 4000].iter().map(|sample| sample * sample).sum::<f32>();
        assert!(out[0][9600] < 0.5 * 0.5 && energy(9600) < 0.25 && energy(14400) < energy(9600) * 0.3, "damped: darker and softer");
    }

    #[test]
    fn sync_snaps_to_sixteenths_and_mix_and_out() {
        let mut echo = M465E::new();
        set(&mut echo, json!({"sync": true, "bpm": 100.0, "tap1_ms": 140.0, "tap2_ms": 1.0, "tap4_ms": 2000.0}));
        // a sixteenth at 100 BPM is 150 milliseconds
        assert_eq!(echo.meters()["tap1_play_ms"], json!(150.0));
        assert_eq!(echo.meters()["tap2_play_ms"], json!(150.0), "at least one sixteenth");
        assert_eq!(echo.meters()["tap4_play_ms"], json!(1950.0), "the nearest under 2 s… 13 × 150");
        // MIX 0: the dry alone; IN out: untouched
        set(&mut echo, json!({"sync": false, "mix_pct": 0.0}));
        let out = impulse(&mut echo, 2, 0.6);
        assert_eq!(out[0][0], 1.0);
        assert!(out[0][1..].iter().all(|sample| *sample == 0.0));
        set(&mut echo, json!({"insert": false, "mix_pct": 100.0}));
        let out = impulse(&mut echo, 2, 0.6);
        assert_eq!(out[0][0], 1.0);
        assert!(out[0][1..].iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn settings_are_checked() {
        let mut echo = M465E::new();
        assert!(echo.set(json!({"tap5_ms": 10.0}).as_object().unwrap()).is_err());
        assert!(echo.set(json!({"tap1_ms": 3000.0}).as_object().unwrap()).is_err());
        assert!(echo.set(json!({"feedback_pct": 99.0}).as_object().unwrap()).is_err());
        assert!(echo.set(json!({"tap1_ms": 50.0, "nope": true}).as_object().unwrap()).is_err());
        assert_eq!(echo.settings()["tap1_ms"], json!(125.0), "a bad set changes nothing");
        set(&mut echo, json!({"tap3_pan": 0.5, "bpm": 90.0}));
        assert_eq!((echo.settings()["tap3_pan"].clone(), echo.settings()["bpm"].clone()), (json!(0.5), json!(90.0)));
    }
}

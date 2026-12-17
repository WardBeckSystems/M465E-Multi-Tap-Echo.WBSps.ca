// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M465E, the Multi-tap Echo: four echoes of the input, each at its own time, level and place, and the last fed back
//! through a damping filter so the echoes repeat and darken. For a promo, a music show's vocal, a stinger.
//!
//! The M465 Reverb Module family, E for echo (DSP Modules Audit 2026-12-13, 2026|59, item 3.3, XTM.WBSps.ca#140; user,
//! 2026-12-13: "use WBS catalogue model numbers", "each deserves its own repo"). This repo's DSP, wrapped as an insert
//! by Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`) and run by the Audio Tap's racks; the face stands in the
//! XTM's REVERB bucket 3 (EFFECTS ▸ REVERB).
//!
//! The signal:
//!
//! 1. The line: a delay line of 2 s per channel (stereo: one line of the two channels' mean, so a tap can be panned
//!    anywhere; any other count: one line per channel, the pans not used). It is written with the input plus
//!    FEEDBACK (0 … 95 %) × the damped read of the longest tap that is on.
//! 2. The damping: a one-pole low pass in the feedback path, DAMP 500 Hz … 20 kHz (20 kHz: none), as the damped combs
//!    of the plate and spring reverbs (Ward-Beck-Plugin-Core `inserts/src/reverb.rs`). Each repeat is darker.
//! 3. The taps: TAP 1 … 4 each read the line at TIME (1 … 2000 ms, to the sample), × LEVEL (−60 … 0 dB, or off), and on
//!    a stereo flow placed by PAN (−1 left … +1 right, equal power).
//! 4. TEMPO: with SYNC in, each TIME snaps to the nearest sixteenth note at BPM (40 … 240; the face takes it from the
//!    BPM module, the Tap's apps/bpm), at most 2 s.
//! 5. The output: (1 − MIX) × the input + MIX × the taps (MIX 0 … 100 %).
//!
//! IN out: straight through; the line is cleared when it goes back in.

use serde_json::{json, Map, Value};

// The ranges of the controls (lowest, highest). Why: `set` checks each against them, and the face draws them.
/// The range of the time of a tap, ms.
pub const TIME_MS: (f32, f32) = (1.0, 2000.0);
/// The range of the level of a tap, dB.
pub const LEVEL_DB: (f32, f32) = (-60.0, 0.0);
/// The range of the place of a tap: −1 left, +1 right.
pub const PAN: (f32, f32) = (-1.0, 1.0);
/// The range of FEEDBACK, %.
pub const FEEDBACK_PCT: (f32, f32) = (0.0, 95.0);
/// The range of DAMP, Hz: the low pass in the feedback; the top is no filter.
pub const DAMP_HZ: (f32, f32) = (500.0, 20000.0);
/// The range of MIX, %: 0 dry, 100 wet.
pub const MIX_PCT: (f32, f32) = (0.0, 100.0);
/// The range of BPM, beats a minute.
pub const BPM: (f32, f32) = (40.0, 240.0);
/// The taps. Why: four, as the audit's ECH-4.
pub const TAPS: usize = 4;
/// The longest line, s. Why: TIME's top.
const LINE_S: f32 = 2.0;

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(k: &str, v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| format!("{k} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn num(k: &str, v: &Value, (lo, hi): (f32, f32)) -> Result<f32, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))? as f32;
    if !(lo..=hi).contains(&x) {
        return Err(format!("{k} must be {lo} … {hi}"));
    }
    Ok(x)
}

/// One tap's controls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tap {
    /// plays
    pub on: bool,
    /// the time, ms
    pub ms: f32,
    /// the level, dB
    pub db: f32,
    /// the place on a stereo flow: −1 left … +1 right
    pub pan: f32,
}

/// The M465E: its controls, the lines and the meters.
pub struct M465E {
    insert: bool,
    taps: [Tap; TAPS],
    feedback_pct: f32,
    damp_hz: f32,
    mix_pct: f32,
    sync: bool,
    bpm: f32,
    /// what the lines are made for: rate, lines
    shape: (u32, usize),
    lines: Vec<Vec<f32>>,
    w: usize,
    /// the damping filter's state, per line
    lp: Vec<f32>,
    out_peak: f32,
}

impl Default for M465E {
    fn default() -> M465E {
        M465E::new()
    }
}

impl M465E {
    /// In; taps at 125 / 250 / 375 / 500 ms (sixteenths at 120 BPM) at −3 / −6 / −9 / −12 dB, panned left,
    /// right, left, right; FEEDBACK 30 %, DAMP 6 kHz, MIX 35 %, SYNC out at 120 BPM. Why: a usable echo at once.
    pub fn new() -> M465E {
        let t = |ms: f32, db: f32, pan: f32| Tap { on: true, ms, db, pan };
        M465E {
            insert: true,
            taps: [t(125.0, -3.0, -0.6), t(250.0, -6.0, 0.6), t(375.0, -9.0, -0.3), t(500.0, -12.0, 0.3)],
            feedback_pct: 30.0,
            damp_hz: 6000.0,
            mix_pct: 35.0,
            sync: false,
            bpm: 120.0,
            shape: (0, 0),
            lines: Vec::new(),
            w: 0,
            lp: Vec::new(),
            out_peak: 0.0,
        }
    }

    /// The time a tap plays at, ms: TIME, or with SYNC its nearest sixteenth at BPM (at least one, at most 2 s).
    pub fn tap_ms(&self, k: usize) -> f32 {
        let ms = self.taps[k].ms;
        if !self.sync {
            return ms;
        }
        let six = 15000.0 / self.bpm;
        ((ms / six).round().max(1.0) * six).min(LINE_S * 1000.0)
    }

    /// The tap that is fed back: the longest that is on. Why: the repeats come after every tap.
    fn fed_back(&self) -> Option<usize> {
        (0..TAPS).filter(|&k| self.taps[k].on).max_by(|&a, &b| self.tap_ms(a).total_cmp(&self.tap_ms(b)))
    }

    /// Makes the lines again for a new rate or channel count. Why: `process` does not allocate in the steady state.
    fn shape(&mut self, rate: u32, chans: usize) {
        let lines = if chans == 2 { 1 } else { chans };
        if (rate, lines) == self.shape {
            return;
        }
        self.shape = (rate, lines);
        let len = (LINE_S * rate as f32) as usize + 2;
        self.lines = vec![vec![0.0; len]; lines];
        self.lp = vec![0.0; lines];
        self.w = 0;
    }

    /// Echoes `chans` (planar, in place).
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if sample_rate == 0 || chans.is_empty() {
            return;
        }
        if !self.insert {
            self.shape = (0, 0);
            self.out_peak = 0.0;
            return;
        }
        self.shape(sample_rate, chans.len());
        let stereo = chans.len() == 2;
        let fs = sample_rate as f32;
        let len = self.lines[0].len();
        let d: [usize; TAPS] = std::array::from_fn(|k| ((self.tap_ms(k) * fs / 1000.0).round() as usize).clamp(1, len - 1));
        // the gains of each tap on the left and right (equal power), or the one gain (no pan)
        let gains: [(f32, f32, f32); TAPS] = std::array::from_fn(|k| {
            let t = self.taps[k];
            let g = if t.on { 10f32.powf(t.db / 20.0) } else { 0.0 };
            let a = (t.pan + 1.0) * std::f32::consts::FRAC_PI_4;
            (g * a.cos(), g * a.sin(), g)
        });
        let fb_tap = self.fed_back();
        let fb = self.feedback_pct / 100.0;
        // one pole: y += c (x − y), c = 1 − e^(−2π f / fs); DAMP at the top is no filter
        let c = if self.damp_hz >= DAMP_HZ.1 { 1.0 } else { 1.0 - (-std::f32::consts::TAU * self.damp_hz / fs).exp() };
        let (wet, dry) = (self.mix_pct / 100.0, 1.0 - self.mix_pct / 100.0);
        let n = chans[0].len();
        let mut peak = 0.0f32;
        for i in 0..n {
            let r = |line: &Vec<f32>, dd: usize| line[(self.w + len - dd) % len];
            if stereo {
                let line = &self.lines[0];
                let (mut l, mut rr) = (0.0f32, 0.0f32);
                for k in 0..TAPS {
                    let x = r(line, d[k]);
                    l += gains[k].0 * x;
                    rr += gains[k].1 * x;
                }
                let back = match fb_tap {
                    Some(k) => {
                        self.lp[0] += c * (r(line, d[k]) - self.lp[0]);
                        self.lp[0]
                    }
                    None => 0.0,
                };
                let x = 0.5 * (chans[0][i] + chans[1][i]);
                self.lines[0][self.w] = x + fb * back;
                chans[0][i] = dry * chans[0][i] + wet * l;
                chans[1][i] = dry * chans[1][i] + wet * rr;
                peak = peak.max(chans[0][i].abs()).max(chans[1][i].abs());
            } else {
                for (ch, c_buf) in chans.iter_mut().enumerate() {
                    let line = &self.lines[ch];
                    let mut y = 0.0f32;
                    for k in 0..TAPS {
                        y += gains[k].2 * r(line, d[k]);
                    }
                    let back = match fb_tap {
                        Some(k) => {
                            self.lp[ch] += c * (r(line, d[k]) - self.lp[ch]);
                            self.lp[ch]
                        }
                        None => 0.0,
                    };
                    let x = c_buf[i];
                    self.lines[ch][self.w] = x + fb * back;
                    c_buf[i] = dry * x + wet * y;
                    peak = peak.max(c_buf[i].abs());
                }
            }
            self.w = (self.w + 1) % len;
        }
        self.out_peak = peak;
    }

    /// The settings, as the insert grammar has them: tap1_on, tap1_ms, tap1_db, tap1_pan … tap4_*, feedback_pct,
    /// damp_hz, mix_pct, sync, bpm.
    pub fn settings(&self) -> Value {
        let mut m = Map::new();
        m.insert("insert".into(), json!(self.insert));
        for (k, t) in self.taps.iter().enumerate() {
            let n = k + 1;
            m.insert(format!("tap{n}_on"), json!(t.on));
            m.insert(format!("tap{n}_ms"), json!(t.ms));
            m.insert(format!("tap{n}_db"), json!(t.db));
            m.insert(format!("tap{n}_pan"), json!(t.pan));
        }
        for (k, v) in [("feedback_pct", self.feedback_pct), ("damp_hz", self.damp_hz), ("mix_pct", self.mix_pct), ("bpm", self.bpm)] {
            m.insert(k.into(), json!(v));
        }
        m.insert("sync".into(), json!(self.sync));
        Value::Object(m)
    }

    /// Changes any of the settings, each checked; nothing changes if one is wrong.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let mut n = M465E { shape: (0, 0), ..M465E::new() };
        (n.insert, n.taps, n.feedback_pct, n.damp_hz, n.mix_pct, n.sync, n.bpm) = (self.insert, self.taps, self.feedback_pct, self.damp_hz, self.mix_pct, self.sync, self.bpm);
        for (k, v) in c {
            if let Some(rest) = k.strip_prefix("tap") {
                let (idx, field) = rest.split_once('_').ok_or_else(|| format!("M465E has no setting '{k}'"))?;
                let t = idx.parse::<usize>().ok().filter(|t| (1..=TAPS).contains(t)).ok_or_else(|| format!("M465E has taps 1 … {TAPS}, not '{k}'"))? - 1;
                match field {
                    "on" => n.taps[t].on = flag(k, v)?,
                    "ms" => n.taps[t].ms = num(k, v, TIME_MS)?,
                    "db" => n.taps[t].db = num(k, v, LEVEL_DB)?,
                    "pan" => n.taps[t].pan = num(k, v, PAN)?,
                    _ => return Err(format!("M465E has no setting '{k}'")),
                }
                continue;
            }
            match k.as_str() {
                "insert" => n.insert = flag(k, v)?,
                "feedback_pct" => n.feedback_pct = num(k, v, FEEDBACK_PCT)?,
                "damp_hz" => n.damp_hz = num(k, v, DAMP_HZ)?,
                "mix_pct" => n.mix_pct = num(k, v, MIX_PCT)?,
                "sync" => n.sync = flag(k, v)?,
                "bpm" => n.bpm = num(k, v, BPM)?,
                _ => return Err(format!("M465E has no setting '{k}'")),
            }
        }
        (self.insert, self.taps, self.feedback_pct, self.damp_hz, self.mix_pct, self.sync, self.bpm) = (n.insert, n.taps, n.feedback_pct, n.damp_hz, n.mix_pct, n.sync, n.bpm);
        Ok(())
    }

    /// The meters: the times the taps play at (`tap1_play_ms` …, SYNC snapped), `peak` (the output), `lamp` (IN).
    pub fn meters(&self) -> Value {
        let mut m = Map::new();
        for k in 0..TAPS {
            m.insert(format!("tap{}_play_ms", k + 1), json!(self.tap_ms(k)));
        }
        m.insert("peak".into(), json!(self.out_peak));
        m.insert("lamp".into(), json!(self.insert));
        Value::Object(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(m: &mut M465E, v: Value) {
        m.set(v.as_object().unwrap()).unwrap();
    }

    /// An impulse through `m`, `secs` long, `chans` channels, in 256-sample blocks.
    fn impulse(m: &mut M465E, chans: usize, secs: f32) -> Vec<Vec<f32>> {
        let n = (48000.0 * secs) as usize;
        let mut out: Vec<Vec<f32>> = (0..chans).map(|_| (0..n).map(|i| if i == 0 { 1.0 } else { 0.0 }).collect()).collect();
        let mut at = 0;
        while at < n {
            let e = (at + 256).min(n);
            let mut sl: Vec<&mut [f32]> = out.iter_mut().map(|c| &mut c[at..e]).collect();
            m.process(48000, &mut sl);
            at = e;
        }
        out
    }

    #[test]
    fn impulse_taps_at_the_set_times_and_levels() {
        // The done-when of XTM.WBSps.ca#140 (1): an impulse, MIX 100 %, no feedback: on a mono flow, exactly four
        // echoes, at 10 / 125 / 333 / 1000 ms (480, 6000, 15984, 48000 samples), at −0 / −6 / −12 / −20 dB; nothing else.
        let mut m = M465E::new();
        set(&mut m, json!({"mix_pct": 100.0, "feedback_pct": 0.0, "tap1_ms": 10.0, "tap1_db": 0.0, "tap2_ms": 125.0, "tap2_db": -6.0,
            "tap3_ms": 333.0, "tap3_db": -12.0, "tap4_ms": 1000.0, "tap4_db": -20.0}));
        let out = impulse(&mut m, 1, 1.5);
        let want = [(480usize, 0.0f32), (6000, -6.0), (15984, -12.0), (48000, -20.0)];
        for (at, db) in want {
            assert!((out[0][at] - 10f32.powf(db / 20.0)).abs() < 1e-6, "{at}: {}", out[0][at]);
        }
        let others = out[0].iter().enumerate().filter(|(i, v)| !want.iter().any(|w| w.0 == *i) && v.abs() > 1e-9).count();
        assert_eq!(others, 0, "nothing but the four taps");
        // stereo: each tap placed by PAN, equal power (hard left: all left; centre: −3 dB each side)
        let mut m = M465E::new();
        set(&mut m, json!({"mix_pct": 100.0, "feedback_pct": 0.0, "tap1_ms": 10.0, "tap1_db": 0.0, "tap1_pan": -1.0, "tap2_ms": 20.0, "tap2_db": 0.0, "tap2_pan": 0.0,
            "tap3_on": false, "tap4_on": false}));
        let out = impulse(&mut m, 2, 0.1);
        assert!((out[0][480] - 1.0).abs() < 1e-6 && out[1][480].abs() < 1e-6, "TAP 1 hard left");
        assert!((out[0][960] - 0.70710677).abs() < 1e-6 && (out[1][960] - 0.70710677).abs() < 1e-6, "TAP 2 centre");
    }

    #[test]
    fn feedback_decays_as_set() {
        // The done-when (2): the longest tap fed back: TAP 4 at 100 ms, FEEDBACK 50 %, DAMP off: its repeats at 200,
        // 300, 400 ms are 0.5, 0.25, 0.125 of it; at 80 %: 0.8, 0.64 … And with DAMP 2 kHz each repeat is softer than
        // the undamped one, and smeared (the low pass).
        for fb in [50.0f32, 80.0] {
            let mut m = M465E::new();
            set(&mut m, json!({"mix_pct": 100.0, "feedback_pct": fb, "damp_hz": 20000.0, "tap1_on": false, "tap2_on": false, "tap3_on": false, "tap4_ms": 100.0, "tap4_db": 0.0}));
            let out = impulse(&mut m, 1, 0.5);
            for k in 1..4 {
                let want = (fb / 100.0).powi(k as i32);
                assert!((out[0][4800 * (k + 1)] - want).abs() < 1e-5, "FEEDBACK {fb}: repeat {k} {} want {want}", out[0][4800 * (k + 1)]);
            }
        }
        let mut m = M465E::new();
        set(&mut m, json!({"mix_pct": 100.0, "feedback_pct": 50.0, "damp_hz": 2000.0, "tap1_on": false, "tap2_on": false, "tap3_on": false, "tap4_ms": 100.0, "tap4_db": 0.0}));
        let out = impulse(&mut m, 1, 0.5);
        let energy = |a: usize| out[0][a..a + 4000].iter().map(|v| v * v).sum::<f32>();
        assert!(out[0][9600] < 0.5 * 0.5 && energy(9600) < 0.25 && energy(14400) < energy(9600) * 0.3, "damped: darker and softer");
    }

    #[test]
    fn sync_snaps_to_sixteenths_and_mix_and_out() {
        let mut m = M465E::new();
        set(&mut m, json!({"sync": true, "bpm": 100.0, "tap1_ms": 140.0, "tap2_ms": 1.0, "tap4_ms": 2000.0}));
        // a sixteenth at 100 BPM is 150 ms
        assert_eq!(m.meters()["tap1_play_ms"], json!(150.0));
        assert_eq!(m.meters()["tap2_play_ms"], json!(150.0), "at least one sixteenth");
        assert_eq!(m.meters()["tap4_play_ms"], json!(1950.0), "the nearest under 2 s… 13 × 150");
        // MIX 0: the dry alone; IN out: untouched
        set(&mut m, json!({"sync": false, "mix_pct": 0.0}));
        let out = impulse(&mut m, 2, 0.6);
        assert_eq!(out[0][0], 1.0);
        assert!(out[0][1..].iter().all(|v| *v == 0.0));
        set(&mut m, json!({"insert": false, "mix_pct": 100.0}));
        let out = impulse(&mut m, 2, 0.6);
        assert_eq!(out[0][0], 1.0);
        assert!(out[0][1..].iter().all(|v| *v == 0.0));
    }

    #[test]
    fn settings_are_checked() {
        let mut m = M465E::new();
        assert!(m.set(json!({"tap5_ms": 10.0}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"tap1_ms": 3000.0}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"feedback_pct": 99.0}).as_object().unwrap()).is_err());
        assert!(m.set(json!({"tap1_ms": 50.0, "nope": true}).as_object().unwrap()).is_err());
        assert_eq!(m.settings()["tap1_ms"], json!(125.0), "a bad set changes nothing");
        set(&mut m, json!({"tap3_pan": 0.5, "bpm": 90.0}));
        assert_eq!((m.settings()["tap3_pan"].clone(), m.settings()["bpm"].clone()), (json!(0.5), json!(90.0)));
    }
}

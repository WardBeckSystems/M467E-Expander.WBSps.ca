// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M467E, the Expander: softens room noise between words without a gate's open and shut. Below THRESHOLD every decibel the
//! input falls becomes RATIO decibels at the output (1:2: 10 decibels under gives 20 decibels under), down to RANGE.
//!
//! The M467 Noise Gate family, E for expander (DSP (Digital Signal Processing) Modules Audit 2026-12-13, 2026|59, item 3.1, XTM.WBSps.ca#138;
//! user, 2026-12-13: "use WBS catalogue model numbers", "each deserves its own repository"). This repository's DSP, wrapped as an
//! insert by Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`) and run by the Audio Tap's racks; the face stands in
//! the XTM (Ward-Beck XTM console)'s LEVEL rack (DYNAMICS ▸ LEVEL), beside the limiters and levelers.
//!
//! The signal, per sample:
//!
//! 1. The detector: the peak of the channels (LINK in: the loudest channel; out: each its own), held at once and
//!    falling with RELEASE (10 … 2000 milliseconds, one pole), as the M467 gate's envelope. Why instant: an attack on the
//!    detector reads a sine's crest short, and under the knee every decibel short is RATIO − 1 decibel too much taken.
//! 2. The curve, in decibels: over THRESHOLD (−80 … 0 decibels relative to full scale) unity; under it, gain = (RATIO − 1) × (envelope − THRESHOLD), so the
//!    output falls RATIO decibels for each decibel the input falls; never below −RANGE (0 … 80 decibels). The M467's S-curve is a gate;
//!    this is a straight line of slope RATIO under the knee.
//! 3. The gain opens with ATTACK (0.1 … 50 milliseconds, one pole on the gain in decibels) and closes as the envelope falls; the same
//!    on the linked channels.
//!
//! IN out: straight through.

use serde_json::{json, Map, Value};

/// THRESHOLD, decibels relative to full scale: lowest and highest. Why: `set` checks each control against its range, and the face draws them.
pub const THRESHOLD_DECIBELS: (f32, f32) = (-80.0, 0.0);
/// RATIO: decibels out for each decibel in under THRESHOLD (1:1.5 … 1:4).
pub const RATIO: (f32, f32) = (1.5, 4.0);
/// RANGE, decibels: the most it takes.
pub const RANGE_DECIBELS: (f32, f32) = (0.0, 80.0);
/// ATTACK, milliseconds: how fast it opens.
pub const ATTACK_MILLISECONDS: (f32, f32) = (0.1, 50.0);
/// RELEASE, milliseconds: how fast it closes.
pub const RELEASE_MILLISECONDS: (f32, f32) = (10.0, 2000.0);
/// How fast the gain-reduction meter falls back, decibels a second. Why: a face that reads every 100 milliseconds must still see a dip.
const METER_FALL_DECIBELS_PER_SECOND: f32 = 40.0;

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(key: &str, value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| format!("{key} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn number(key: &str, value: &Value, (lowest, highest): (f32, f32)) -> Result<f32, String> {
    let number = value.as_f64().ok_or_else(|| format!("{key} must be a number"))? as f32;
    if !(lowest..=highest).contains(&number) {
        return Err(format!("{key} must be {lowest} … {highest}"));
    }
    Ok(number)
}

/// decibels of a linear value (−200 for silence). Why: the curve works in decibels.
fn decibels(linear: f32) -> f32 {
    if linear > 1e-10 { 20.0 * linear.log10() } else { -200.0 }
}

/// The one-pole coefficient for a time constant `milliseconds` at `rate`. Why: ATTACK and RELEASE.
fn pole(milliseconds: f32, rate: u32) -> f32 {
    (-1.0 / (milliseconds.max(0.01) * 1e-3 * rate as f32)).exp()
}

/// The M467E: its controls, the envelopes and the meters.
pub struct M467E {
    insert: bool,
    threshold_decibels: f32,
    ratio: f32,
    range_decibels: f32,
    attack_milliseconds: f32,
    release_milliseconds: f32,
    link: bool,
    /// one envelope and one gain (decibels) per channel (LINK: the first only)
    envelope: Vec<f32>,
    gain_decibels: Vec<f32>,
    /// the gain reduction now (decibels, ≥ 0), and the meter that holds it
    gain_reduction_decibels: f32,
    gain_reduction_meter: f32,
    envelope_decibels: f32,
}

impl Default for M467E {
    fn default() -> M467E {
        M467E::new()
    }
}

impl M467E {
    /// In, THRESHOLD −45 decibels relative to full scale, RATIO 1:2, RANGE 30 decibels, ATTACK 1 millisecond, RELEASE 150 milliseconds, LINK in. Why: a gentle start that
    /// takes room tone down 30 decibels at most and leaves speech alone.
    pub fn new() -> M467E {
        M467E { insert: true, threshold_decibels: -45.0, ratio: 2.0, range_decibels: 30.0, attack_milliseconds: 1.0, release_milliseconds: 150.0, link: true, envelope: Vec::new(), gain_decibels: Vec::new(), gain_reduction_decibels: 0.0, gain_reduction_meter: 0.0, envelope_decibels: -200.0 }
    }

    /// The gain in decibels (≤ 0) for an envelope of `envelope_decibels`. Why: the curve, exposed for the tests and the face's drawing.
    pub fn curve_decibels(&self, envelope_decibels: f32) -> f32 {
        if envelope_decibels >= self.threshold_decibels {
            0.0
        } else {
            ((self.ratio - 1.0) * (envelope_decibels - self.threshold_decibels)).max(-self.range_decibels)
        }
    }

    /// Expands `channels` (planar, in place). Why: the insert's process; it does not allocate once the channels are known.
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if sample_rate == 0 || channels.is_empty() {
            return;
        }
        let frame_count = channels[0].len();
        if !self.insert {
            self.gain_reduction_decibels = 0.0;
            self.gain_reduction_meter = (self.gain_reduction_meter - METER_FALL_DECIBELS_PER_SECOND * frame_count as f32 / sample_rate as f32).max(0.0);
            return;
        }
        if self.envelope.len() != channels.len() {
            self.envelope = vec![0.0; channels.len()];
            self.gain_decibels = vec![0.0; channels.len()];
        }
        let (attack_pole, release_pole) = (pole(self.attack_milliseconds, sample_rate), pole(self.release_milliseconds, sample_rate));
        let mut deepest = 0.0f32;
        let mut loudest = 0.0f32;
        for frame in 0..frame_count {
            let groups = if self.link { 1 } else { channels.len() };
            for group in 0..groups {
                let peak = if self.link { channels.iter().map(|channel| channel[frame].abs()).fold(0.0f32, f32::max) } else { channels[group][frame].abs() };
                let envelope = peak.max(release_pole * self.envelope[group] + (1.0 - release_pole) * peak);
                self.envelope[group] = envelope;
                let want = self.curve_decibels(decibels(envelope));
                let previous_gain = self.gain_decibels[group];
                let gain_decibels = if want > previous_gain { attack_pole * previous_gain + (1.0 - attack_pole) * want } else { want };
                self.gain_decibels[group] = gain_decibels;
                let gain = 10f32.powf(gain_decibels / 20.0);
                if self.link {
                    for channel in channels.iter_mut() {
                        channel[frame] *= gain;
                    }
                } else {
                    channels[group][frame] *= gain;
                }
                deepest = deepest.max(-gain_decibels);
                loudest = loudest.max(envelope);
            }
        }
        self.gain_reduction_decibels = deepest;
        self.envelope_decibels = decibels(loudest);
        self.gain_reduction_meter = deepest.max(self.gain_reduction_meter - METER_FALL_DECIBELS_PER_SECOND * frame_count as f32 / sample_rate as f32);
    }

    /// The settings, as the insert grammar has them.
    pub fn settings(&self) -> Value {
        json!({"insert": self.insert, "thld_db": self.threshold_decibels, "ratio": self.ratio, "range_db": self.range_decibels, "attack_ms": self.attack_milliseconds, "release_ms": self.release_milliseconds, "link": self.link})
    }

    /// Changes any of the settings, each checked; nothing changes if one is wrong.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let (mut insert, mut threshold, mut ratio, mut range, mut attack, mut release, mut link) = (self.insert, self.threshold_decibels, self.ratio, self.range_decibels, self.attack_milliseconds, self.release_milliseconds, self.link);
        for (key, value) in changes {
            match key.as_str() {
                "insert" => insert = flag(key, value)?,
                "thld_db" => threshold = number(key, value, THRESHOLD_DECIBELS)?,
                "ratio" => ratio = number(key, value, RATIO)?,
                "range_db" => range = number(key, value, RANGE_DECIBELS)?,
                "attack_ms" => attack = number(key, value, ATTACK_MILLISECONDS)?,
                "release_ms" => release = number(key, value, RELEASE_MILLISECONDS)?,
                "link" => link = flag(key, value)?,
                _ => return Err(format!("M467E has no setting '{key}'")),
            }
        }
        (self.insert, self.threshold_decibels, self.ratio, self.range_decibels, self.attack_milliseconds, self.release_milliseconds, self.link) = (insert, threshold, ratio, range, attack, release, link);
        Ok(())
    }

    /// Gives each meter of `meters` by name, as a number (a flag 0 or 1; no reading: NaN, not a number), without
    /// building JSON (JavaScript Object Notation).
    ///
    /// Why: a plugin reads the meters on its audio thread, which must not allocate (WBSps.ca-Site-building-tools#43).
    pub fn read_meters(&self, visit: &mut dyn FnMut(&'static str, f32)) {
        visit("gr_db", self.gain_reduction_meter);
        visit("env_db", self.envelope_decibels.max(-120.0));
        visit("open", f32::from(u8::from(self.gain_reduction_decibels < 1.0)));
        visit("lamp", f32::from(u8::from(self.insert)));
    }

    /// The meters: `"gr_db"` (held, falling 40 decibels a second), `"env_db"` (the detector), `open` (less than 1 decibel taken: the lamp).
    pub fn meters(&self) -> Value {
        json!({"gr_db": self.gain_reduction_meter, "env_db": self.envelope_decibels.max(-120.0), "open": self.gain_reduction_decibels < 1.0, "lamp": self.insert})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sine of `amplitude` peak at 1 kilohertz, `seconds` long, through `expander` in 256-sample blocks; gives the output.
    fn run(expander: &mut M467E, amplitude: f32, seconds: f32, channel_count: usize) -> Vec<Vec<f32>> {
        let sample_count = (48000.0 * seconds) as usize;
        let mut out: Vec<Vec<f32>> = (0..channel_count).map(|_| (0..sample_count).map(|sample_index| amplitude * (std::f32::consts::TAU * 1000.0 * sample_index as f32 / 48000.0).sin()).collect()).collect();
        let mut at = 0;
        while at < sample_count {
            let end = (at + 256).min(sample_count);
            let mut blocks: Vec<&mut [f32]> = out.iter_mut().map(|channel| &mut channel[at..end]).collect();
            expander.process(48000, &mut blocks);
            at = end;
        }
        out
    }

    fn peak_decibels(samples: &[f32]) -> f32 {
        decibels(samples.iter().fold(0.0f32, |peak, sample| peak.max(sample.abs())))
    }

    #[test]
    fn ten_decibels_under_at_one_to_two_gives_twenty_under() {
        // The done-when of XTM.WBSps.ca#138: THRESHOLD −40 decibels relative to full scale, RATIO 1:2. A tone 10 decibels under (−50 decibels relative to full scale peak) leaves
        // at −60: 20 decibels under the threshold (to 0.1 decibels).
        // At 1:1.5, −55; at 1:4, 10 decibels under gives 40 decibels under (RANGE 80).
        for (ratio, wanted) in [(2.0, -60.0), (1.5, -55.0), (4.0, -80.0)] {
            let mut expander = M467E::new();
            expander.set(json!({"thld_db": -40.0, "ratio": ratio, "range_db": 80.0}).as_object().unwrap()).unwrap();
            // three seconds: the gain reduction meter falls back (40 decibels a second) from the start, when the envelope rose from silence
            let out = run(&mut expander, 10f32.powf(-50.0 / 20.0), 3.0, 2);
            let got = peak_decibels(&out[0][96000..]);
            assert!((got - wanted).abs() < 0.1, "1:{ratio}: {got:.2} dBFS, want {wanted}");
            let gain_reduction = expander.meters()["gr_db"].as_f64().unwrap() as f32;
            assert!((gain_reduction - (-50.0 - wanted)).abs() < 0.3, "GR {gain_reduction}");
        }
    }

    #[test]
    fn over_the_threshold_is_untouched_and_range_holds() {
        let mut expander = M467E::new();
        expander.set(json!({"thld_db": -40.0, "ratio": 4.0, "range_db": 12.0}).as_object().unwrap()).unwrap();
        let out = run(&mut expander, 10f32.powf(-20.0 / 20.0), 0.5, 1);
        assert!((peak_decibels(&out[0][12000..]) + 20.0).abs() < 0.01, "over THRESHOLD: unity");
        assert_eq!(expander.meters()["open"], json!(true));
        let out = run(&mut expander, 10f32.powf(-60.0 / 20.0), 1.0, 1);
        assert!((peak_decibels(&out[0][24000..]) + 72.0).abs() < 0.2, "RANGE 12: at most 12 dB taken");
        assert_eq!(expander.meters()["open"], json!(false));
    }

    #[test]
    fn curve_is_a_straight_line_of_slope_ratio() {
        let mut expander = M467E::new();
        expander.set(json!({"thld_db": -30.0, "ratio": 3.0, "range_db": 80.0}).as_object().unwrap()).unwrap();
        assert_eq!(expander.curve_decibels(-20.0), 0.0);
        assert_eq!(expander.curve_decibels(-30.0), 0.0);
        assert!((expander.curve_decibels(-35.0) + 10.0).abs() < 1e-4);
        assert!((expander.curve_decibels(-50.0) + 40.0).abs() < 1e-4);
        assert_eq!(expander.curve_decibels(-100.0), -80.0);
    }

    #[test]
    fn out_and_unlinked() {
        let mut expander = M467E::new();
        expander.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        let out = run(&mut expander, 0.001, 0.2, 1);
        assert!((peak_decibels(&out[0]) + 60.0).abs() < 0.01, "IN out: straight through");
        // LINK out: a loud left does not hold a quiet right open.
        let mut expander = M467E::new();
        expander.set(json!({"link": false, "thld_db": -40.0, "ratio": 2.0}).as_object().unwrap()).unwrap();
        let sample_count = 48000;
        let mut left: Vec<f32> = (0..sample_count).map(|sample_index| 0.5 * (std::f32::consts::TAU * 1000.0 * sample_index as f32 / 48000.0).sin()).collect();
        let mut right: Vec<f32> = left.iter().map(|sample| sample * 10f32.powf(-50.0 / 20.0) / 0.5).collect();
        expander.process(48000, &mut [&mut left, &mut right]);
        assert!((peak_decibels(&left[24000..]) - decibels(0.5)).abs() < 0.01);
        assert!((peak_decibels(&right[24000..]) + 60.0).abs() < 0.3, "the right expanded on its own");
    }

    #[test]
    fn settings_are_checked() {
        let mut expander = M467E::new();
        assert!(expander.set(json!({"ratio": 8.0}).as_object().unwrap()).is_err());
        assert!(expander.set(json!({"thld_db": -30.0, "nope": 1}).as_object().unwrap()).is_err());
        assert_eq!(expander.settings()["thld_db"], json!(-45.0), "a bad set changes nothing");
        expander.set(json!({"attack_ms": 5.0, "release_ms": 500.0}).as_object().unwrap()).unwrap();
        assert_eq!((expander.settings()["attack_ms"].as_f64(), expander.settings()["release_ms"].as_f64()), (Some(5.0), Some(500.0)));
    }

    /// `read_meters` gives the same names and values as `meters`, before any audio and after a second of it.
    #[test]
    fn read_meters_gives_what_meters_gives() {
        let mut module = M467E::new();
        for round in 0..2 {
            if round == 1 {
                let mut left: Vec<f32> = (0..48_000).map(|sample_index| (sample_index as f32 * 0.13).sin() * 0.5).collect();
                let mut right = left.clone();
                for (left_block, right_block) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
                    module.process(48_000, &mut [left_block, right_block]);
                }
            }
            let expected = module.meters();
            let mut count = 0;
            module.read_meters(&mut |name, value| {
                count += 1;
                let wanted = match &expected[name] {
                    serde_json::Value::Bool(flag) => f32::from(u8::from(*flag)),
                    serde_json::Value::Null => f32::NAN,
                    number => number.as_f64().expect("a meter is a number or a flag") as f32,
                };
                assert!(value == wanted || (value.is_nan() && wanted.is_nan()), "{name}: {value} is not {wanted}");
            });
            assert_eq!(Some(count), expected.as_object().map(|meters| meters.len()));
        }
    }
}

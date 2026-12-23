// SPDX-License-Identifier: GPL-2.0-or-later
use crate::captures::SAMPLE_RATE;
use crate::signal::decibels;
use ebur128::{EbuR128, Mode};
use std::error::Error;

pub struct Levels {
    pub lufs: f64,
    pub peak_db: f64,
}

impl Levels {
    pub fn measure(samples: &[f32]) -> Result<Self, Box<dyn Error>> {
        if samples.iter().any(|x| !x.is_finite()) {
            return Err("Non-finite audio".into());
        }
        let mut meter = EbuR128::new(2, SAMPLE_RATE, Mode::I | Mode::TRUE_PEAK)?;
        meter.add_frames_f32(samples)?;
        let lufs = meter.loudness_global()?;
        let peak_db = decibels(meter.true_peak(0)?.max(meter.true_peak(1)?));
        if !lufs.is_finite() || lufs < -65. {
            return Err("Insufficient signal for a listening test".into());
        }
        Ok(Self { lufs, peak_db })
    }
}

pub struct Take {
    pub raw: Levels,
    pub matched: Levels,
    pub gain_db: f64,
    pub samples: Vec<f32>,
}

// A single post-render gain preserves the pedal curve and drive.
// Lower both targets if either peak needs more headroom.
pub fn match_group(group: impl IntoIterator<Item = Vec<f32>>) -> Result<Vec<Take>, Box<dyn Error>> {
    let group: Vec<_> = group.into_iter().collect();
    let levels = group
        .iter()
        .map(|samples| Levels::measure(samples))
        .collect::<Result<Vec<_>, _>>()?;
    let target = levels.iter().fold(-23.0_f64, |limit, item| {
        limit.min(item.lufs - item.peak_db - 2.)
    });
    let adjust = |mut samples: Vec<f32>, raw: Levels| -> Result<Take, Box<dyn Error>> {
        let gain_db = target - raw.lufs;
        let gain = 10_f64.powf(gain_db / 20.) as f32;
        for x in &mut samples {
            *x *= gain;
        }
        let matched = Levels::measure(&samples)?;
        if matched.peak_db > -1.99 || (matched.lufs - target).abs() > 0.05 {
            return Err("Loudness or peak outside listening tolerance".into());
        }
        Ok(Take {
            raw,
            matched,
            gain_db,
            samples,
        })
    };
    group
        .into_iter()
        .zip(levels)
        .map(|(samples, raw)| adjust(samples, raw))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equalizes_levels_and_leaves_headroom_for_transients() {
        let mut source: Vec<_> = (0..48000)
            .flat_map(|i| [(i as f32 * 0.04).sin() * 0.018; 2])
            .collect();
        source[8000] = 0.96;
        let quiet = source.iter().map(|x| x * 0.1).collect();
        let takes = match_group([source, quiet]).unwrap();
        let (a, b) = (&takes[0], &takes[1]);
        assert!(a.matched.lufs < -23.);
        assert!((a.matched.lufs - b.matched.lufs).abs() < 0.1);
        assert!((b.gain_db - a.gain_db - 20.).abs() < 0.1);
        assert!(Levels::measure(&[0.; 96000]).is_err());
    }
}

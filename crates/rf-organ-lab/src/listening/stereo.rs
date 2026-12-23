// SPDX-License-Identifier: GPL-2.0-or-later
use crate::{
    captures::SAMPLE_RATE,
    signal::{decibels, welch_power},
};
const RATE: usize = SAMPLE_RATE as usize;

pub struct Image {
    pub correlation: f64,
    pub mono_db: f64,
    pub peak_dbfs: f64,
    pub bands_db: [f64; 3],
}

// Use identical windows for all three spectra. Compare mono power
// to mean channel power in each band, independent of absolute gain.
fn band_changes(left: &[f64], right: &[f64]) -> [f64; 3] {
    const SIZE: usize = 4096;
    let mono: Vec<_> = left.iter().zip(right).map(|(l, r)| (l + r) * 0.5).collect();
    let [l, r, m] = [left, right, &mono].map(|x| welch_power(x, SIZE));
    [(40, 800), (800, 2400), (2400, 10000)].map(|(low, high)| {
        let bins = (low * SIZE).div_ceil(RATE)..(high * SIZE).div_ceil(RATE);
        let power = |signal: &[f64]| signal[bins.clone()].iter().sum::<f64>();
        decibels((2. * power(&m) / (power(&l) + power(&r))).sqrt())
    })
}

pub fn measure(frames: impl Iterator<Item = [f32; 2]>) -> Image {
    let mut left = Vec::new();
    let mut right = Vec::new();
    let (mut ll, mut rr, mut lr, mut peak) = (0., 0., 0., 0_f64);
    for frame in frames {
        let [l, r] = frame.map(f64::from);
        left.push(l);
        right.push(r);
        ll += l * l;
        rr += r * r;
        lr += l * r;
        peak = peak.max(l.abs()).max(r.abs());
    }
    let correlation = lr / (ll * rr).sqrt();
    let mono_power = (ll + rr + 2. * lr) * 0.25;
    let stereo_power = (ll + rr) * 0.5;
    let loss = decibels((mono_power / stereo_power).sqrt());
    assert!(correlation.is_finite() && loss.is_finite() && peak > 0.);
    Image {
        correlation,
        mono_db: loss,
        peak_dbfs: decibels(peak),
        bands_db: band_changes(&left, &right),
    }
}

// SPDX-License-Identifier: GPL-2.0-or-later
//! Compare the host-rate amplifier to a separately band-limited 192 kHz
//! render of the same musical input. Only the amplifier changes rate.
use super::SAMPLE_RATE;
use crate::signal::{decibels, rms, spectral_amplitude};
use rf_organ_dsp::{LeslieAmp, OrganEngine, Registration};
use std::f64::consts::{PI, TAU};
use std::fmt::Write;

const RATE: usize = SAMPLE_RATE as usize;
const FACTOR: usize = 4;
const HIGH: usize = RATE * FACTOR;
const HALF: usize = 128;

// Offline zero-phase low pass for the reference. Leave a guard band
// below 24 kHz and discard both edges of the convolution.
fn reference_filter() -> Vec<f64> {
    let bandwidth = 22_000. / HIGH as f64;
    let mut taps: Vec<f64> = (0..=2 * HALF)
        .map(|i| {
            let x = i as f64 - HALF as f64;
            let window =
                0.42 + 0.5 * (PI * x / HALF as f64).cos() + 0.08 * (TAU * x / HALF as f64).cos();
            if i == HALF {
                2. * bandwidth
            } else {
                window * (TAU * x * bandwidth).sin() / (PI * x)
            }
        })
        .collect();
    let gain = taps.iter().sum::<f64>();
    taps.iter_mut().for_each(|t| *t /= gain);
    taps
}

fn downsample(samples: &[f32], taps: &[f64]) -> Vec<f32> {
    samples
        .windows(taps.len())
        .step_by(FACTOR)
        .map(|window| {
            window
                .iter()
                .zip(taps)
                .map(|(&x, &h)| f64::from(x) * h)
                .sum::<f64>() as f32
        })
        .collect()
}

const CHORDS: [(&str, [u8; 9], &[u8]); 2] = [
    ("upper", [0, 0, 0, 0, 0, 8, 8, 8, 8], &[76, 80, 83]),
    ("dense", [8; 9], &[41, 48, 53, 57, 60, 63, 67, 74]),
];

pub(super) fn stereo_inputs() -> [(&'static str, Vec<f32>); 2] {
    let taps = reference_filter();
    CHORDS.map(|(name, bars, notes)| {
        (
            name,
            downsample(&chord(bars, notes, 2 * HIGH + 2 * HALF), &taps),
        )
    })
}

fn chord(drawbars: [u8; 9], notes: &[u8], frames: usize) -> Vec<f32> {
    let mut organ = OrganEngine::new(HIGH as f32).unwrap();
    for (bus, value) in drawbars.into_iter().enumerate() {
        assert!(organ.set_drawbar(Registration::AdjustB, bus, value));
    }
    assert!(organ.set_transformer(0.38, 0.32));
    assert!(organ.set_console(0.32, 0., 0.));
    assert!(organ.set_output_level(1.));
    for &note in notes {
        assert!(organ.note_on(note, 0.8));
    }
    (0..frames).map(|_| organ.next_sample()[0]).collect()
}

fn compare(input: &[f32], drive: f32) -> f64 {
    let mut reference = LeslieAmp::new(HIGH as f32);
    let mut host = LeslieAmp::new(RATE as f32);
    assert_eq!(reference.latency_frames(), 0);
    assert!(reference.set_drive(drive) && host.set_drive(drive));
    let taps = reference_filter();
    let high: Vec<_> = input.iter().map(|&x| reference.process(x)).collect();
    let target = downsample(&high, &taps);
    let measured: Vec<_> = downsample(input, &taps)
        .into_iter()
        .map(|x| host.process(x))
        .collect();
    // The dry and processed streams have identical offline filter
    // offsets. Only the real-time converter contributes extra latency.
    let range = RATE / 8..3 * RATE / 8;
    let delayed = host.latency_frames();
    let expected: Vec<_> = range.clone().map(|i| f64::from(target[i])).collect();
    let residual: Vec<_> = range
        .map(|i| f64::from(measured[i + delayed] - target[i]))
        .collect();
    assert!(rms(&expected) > 1e-5);
    decibels(rms(&residual) / rms(&expected))
}

fn spur(drive: f32) -> f64 {
    let mut amp = LeslieAmp::new(RATE as f32);
    assert!(amp.set_drive(drive));
    let signal: Vec<_> = (0..RATE)
        .map(|i| {
            f64::from(amp.process((0.2 * (TAU * 5500. * i as f64 / RATE as f64).sin()) as f32))
        })
        .skip(RATE / 2)
        .collect();
    let level = |hz| spectral_amplitude(&signal, hz, RATE as f64);
    decibels(level(9500.) / level(5500.))
}

pub(super) fn report() -> String {
    let mut csv = String::from("scene,drive,metric,relative_db\n");
    for drive in [0.5, 1.] {
        writeln!(csv, "5500hz,{drive},spur_9500_dbc,{:.3}", spur(drive)).unwrap();
    }
    for (name, bars, notes) in CHORDS {
        let input = chord(bars, notes, HIGH / 2);
        for drive in [0.5, 1.] {
            writeln!(
                csv,
                "{name},{drive},residual_vs_192k_db,{:.3}",
                compare(&input, drive)
            )
            .unwrap();
        }
    }
    csv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_drawbars_and_overdrive_stay_close_to_the_high_rate_reference() {
        assert!(spur(1.) < -70.);
        let input = chord([0, 0, 0, 0, 0, 8, 8, 8, 8], &[76, 80, 83], HIGH / 2);
        let error = compare(&input, 1.);
        assert!(error < -38., "residual {error} dB");
    }
}

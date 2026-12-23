// SPDX-License-Identifier: GPL-2.0-or-later
//! Measure the complete A-to-G proxy, including the output transformer.
//! The bench alone converts volts to engine units. A physical reference
//! at the output cannot identify the gains of individual triodes.
use super::RATE;
use crate::signal::{decibels, spectral_amplitude};
use rf_organ_dsp::{ConsoleElectronics, MatchingTransformer};
use std::f64::consts::TAU;
use std::fmt::Write;

// Michalzik Fig. 174. Rounded ratios read from a graph, except the cursor.
// Interior values provide cross-checks on the same trace only.
const ENDPOINTS: [(f64, f64, f64, &str); 11] = [
    (20., -10.5, -6.5, "fit"),
    (30., -6.0, -8., "check"),
    (50., -3.0, -11., "fit"),
    (80., -1.5, -15.5, "check"),
    (100., -1.0, -18., "fit"),
    (200., 0.0, -27., "fit"),
    (500., 0.25, -37., "check"),
    (1016.05, 0.0, -39.432, "fit"),
    (2000., -0.5, -39., "check"),
    (5000., -1.25, -37., "check"),
    (10000., -3.0, -33., "fit"),
];

fn inject(rate: usize, hz: f64, peak: f64, position: f32) -> Vec<f64> {
    let mut preamp = ConsoleElectronics::new(rate as f32);
    let mut t3 = MatchingTransformer::new(rate as f32);
    assert!(t3.set(0.38, 0.32));
    preamp.reset(position);
    let mut samples = Vec::with_capacity(rate / 4);
    for frame in 0..rate / 2 {
        let input = peak * (TAU * hz * frame as f64 / rate as f64).sin();
        let y = t3.process(preamp.process(input as f32, position));
        if frame >= rate / 4 {
            samples.push(f64::from(y));
        }
    }
    samples
}

fn gain(rate: usize, hz: f64, peak: f64, position: f32) -> f64 {
    let output = inject(rate, hz, peak, position);
    decibels(spectral_amplitude(&output, hz, rate as f64) / peak)
}

fn distortion(peak: f64) -> f64 {
    let output = inject(RATE, 1000., peak, 1.0);
    let harmonic = |n| spectral_amplitude(&output, 1000. * f64::from(n), RATE as f64);
    (2..=20).map(|n| harmonic(n).powi(2)).sum::<f64>().sqrt() / harmonic(1)
}

// Solve for a level convention at one operating point, with fixed drive.
// This is not evidence for a measured digital full scale.
fn reference_peak() -> f64 {
    let mut low = 0.001;
    let mut high = 0.25;
    for _ in 0..18 {
        let middle = (high + low) * 0.5;
        if distortion(middle) < 0.01 {
            low = middle;
        } else {
            high = middle;
        }
    }
    (high + low) * 0.5
}

pub(super) fn reports() -> (String, String) {
    let anchor = reference_peak();
    let mut levels = String::from("input_mv_rms,engine_peak,relative_gain_db,thd_h2_h20_percent\n");
    let reference = gain(RATE, 1000., anchor, 1.0);
    for mv in [5., 10., 20., 40., 50., 80.] {
        let peak = anchor * mv / 40.;
        let relative = gain(RATE, 1000., peak, 1.0) - reference;
        writeln!(
            levels,
            "{mv},{peak:.7},{relative:.4},{:.5}",
            distortion(peak) * 100.
        )
        .unwrap();
    }
    let mut pedal = String::from(
        "hz,role,position,relative_to_toe_db,heel_reference_db,heel_error_db,toe_relative_to_1khz_db,toe_reference_db,toe_error_db\n",
    );
    let input = anchor * 50. / 40.;
    let toe_reference = gain(RATE, 1000., input, 1.);
    for (hz, open, target, role) in ENDPOINTS {
        let toe = gain(RATE, hz, input, 1.);
        for position in [0., 0.125, 0.25, 0.5, 0.75, 1.] {
            let delta = gain(RATE, hz, input, position) - toe;
            let comparison = if position == 0. {
                format!("{target},{:.4}", delta - target)
            } else {
                String::from(",")
            };
            writeln!(
                pedal,
                "{hz},{role},{position},{delta:.4},{comparison},{:.4},{open},{:.4}",
                toe - toe_reference,
                toe - toe_reference - open
            )
            .unwrap();
        }
    }
    (levels, pedal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nominal_anchor_and_pedal_travel_follow_the_published_endpoints() {
        let anchor = reference_peak();
        assert!((distortion(anchor) - 0.01).abs() < 0.00001);
        for (hz, open, target, _) in ENDPOINTS {
            let mut last = f64::NEG_INFINITY;
            let peak = anchor * 50. / 40.;
            let toe = gain(RATE, hz, peak, 1.);
            let shape = toe - gain(RATE, 1000., peak, 1.);
            assert!(
                (shape - open).abs() < 1.0,
                "{hz} Hz open, {shape} vs {open}"
            );
            for index in 0..=16 {
                let level = gain(RATE, hz, peak, index as f32 / 16.) - toe;
                assert!(level > last, "{hz} Hz, step {index}, {last} to {level}");
                if index == 0 {
                    assert!((level - target).abs() < 1.6, "{hz} Hz, {level} vs {target}");
                }
                last = level;
            }
        }
        for rate in [32_000, 44_100, 48_000, 96_000, 192_000] {
            for hz in [50., 100., 1016.05, 5000.] {
                let range = |rate| gain(rate, hz, anchor, 0.) - gain(rate, hz, anchor, 1.);
                assert!((range(rate) - range(RATE)).abs() < 0.5, "{rate}, {hz}");
            }
        }
    }
}

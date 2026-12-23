// SPDX-License-Identifier: GPL-2.0-or-later
//! Fixed-angle and moving-cabinet probes. The close array is the
//! instrument default. The distant scene uses two front-facing pairs.
use super::{PHRASE_OUTPUT_LEVEL, SAMPLE_RATE};
use crate::{
    Scenario,
    listening::stereo::{Image, measure},
    render_phrase,
    signal::{decibels, spectral_amplitude},
};
use rf_organ_dsp::{
    LEVEL_SILENT_DB, MicrophoneArray, MicrophonePair, Rotary, RotaryMode, StopAngle,
};
use std::f64::consts::TAU;
use std::fmt::Write;

const RATE: usize = SAMPLE_RATE as usize;

fn front(spacing: f32) -> MicrophoneArray {
    let pair = MicrophonePair {
        distance_m: 1.2,
        spacing_m: spacing,
        at_the_sides: false,
        offset_m: 0.,
    };
    MicrophoneArray {
        horn: pair,
        drum: pair,
        pattern: 0.,
    }
}

fn settle(rotary: &mut Rotary, mode: RotaryMode) {
    rotary.set_mode(mode);
    for _ in 0..4 * RATE {
        rotary.process(0.);
    }
}

/// Hold the mouths still and isolate one pickup at a time. Measurements
/// include the crossover, cabinet geometry and microphone distance.
pub(super) fn directivity() -> String {
    let mut csv = String::from("source,target_degrees,horn_degrees,drum_degrees,hz,gain_db\n");
    let mut rotary = Rotary::new(SAMPLE_RATE as f32);
    assert!(rotary.set_mix(1.) && rotary.set_cabinet(0.) && rotary.set_drive(0.));
    assert!(rotary.set_microphones(front(0.)));
    let off = LEVEL_SILENT_DB;
    for degrees in [0, 90, 180, 270] {
        let angle = StopAngle::from_degrees(degrees as f32).unwrap();
        assert!(rotary.set_stop_angles(angle, angle));
        settle(&mut rotary, RotaryMode::Tremolo);
        settle(&mut rotary, RotaryMode::Brake);
        let d = rotary.diagnostics();
        assert_eq!((d.horn_speed_hz, d.drum_speed_hz), (0., 0.));
        for (source, [horn, drum, sub]) in [
            ("horn", [0., off, off]),
            ("drum", [off, 0., off]),
            ("spill", [off, off, 0.]),
        ] {
            assert!(rotary.set_levels(horn, drum, sub));
            for hz in [80., 250., 500., 800., 1200., 2400., 5000.] {
                let wave: Vec<_> = (0..RATE / 4)
                    .map(|i| {
                        let x = 0.005 * (TAU * hz * i as f64 / f64::from(SAMPLE_RATE)).sin();
                        f64::from(rotary.process(x as f32)[0])
                    })
                    .skip(RATE / 8)
                    .collect();
                let gain = decibels(spectral_amplitude(&wave, hz, f64::from(SAMPLE_RATE)) / 0.005);
                writeln!(
                    csv,
                    "{source},{degrees},{:.3},{:.3},{hz},{gain:.4}",
                    d.horn_angle_degrees, d.drum_angle_degrees
                )
                .unwrap();
            }
        }
    }
    csv
}

fn image(rotary: &mut Rotary, input: &[f32]) -> Image {
    measure(input.iter().map(|&x| rotary.process(x)))
}

pub(super) fn stereo() -> Result<String, Box<dyn std::error::Error>> {
    let mut csv = String::from(
        "registration,scene,mode,wet,correlation,mono_change_db,peak_dbfs,mono_40_800_db,mono_800_2400_db,mono_2400_10000_db\n",
    );
    let input: Vec<_> = render_phrase(Scenario::Direct)?
        .into_iter()
        .step_by(2)
        .map(|v| v / PHRASE_OUTPUT_LEVEL as f32)
        .collect();
    let [upper, dense] = super::bandwidth::stereo_inputs();
    for (registration, input) in [("888", input), upper, dense] {
        for (name, array) in [
            ("close", MicrophoneArray::default()),
            ("distant", front(0.3)),
        ] {
            for mode in [RotaryMode::Brake, RotaryMode::Chorale, RotaryMode::Tremolo] {
                for wet in [0.82, 1.] {
                    let mut rotary = Rotary::new(SAMPLE_RATE as f32);
                    assert!(rotary.set_microphones(array) && rotary.set_mix(wet));
                    settle(&mut rotary, mode);
                    let Image {
                        correlation,
                        mono_db: loss,
                        peak_dbfs: peak,
                        bands_db: [low, mid, high],
                    } = image(&mut rotary, &input);
                    writeln!(
                    csv,
                    "{registration},{name},{mode:?},{wet},{correlation:.4},{loss:.4},{peak:.4},{low:.4},{mid:.4},{high:.4}"
                )
                .unwrap();
                }
            }
        }
    }
    Ok(csv)
}

/// Follow the live mix transition at a fixed angle and level. A
/// 1 kHz tone completes one period per analysis window.
pub(super) fn switching() -> String {
    let mut csv = String::from("wet,time_ms,mode,gain_db,max_step_relative_to_peak\n");
    const PERIOD: usize = RATE / 1000;
    const AMPLITUDE: f32 = 0.05;
    for wet in [0.82, 1.] {
        let mut rotary = Rotary::new(SAMPLE_RATE as f32);
        assert!(rotary.set_mix(wet));
        let mut previous = 0.;
        for ms in -250..45 {
            let mode = if (0..20).contains(&ms) {
                RotaryMode::Brake
            } else {
                RotaryMode::Off
            };
            if matches!(ms, -250 | 0 | 20) {
                rotary.set_mode(mode);
            }
            let mut power = 0.;
            let mut largest = 0_f32;
            for i in 0..PERIOD {
                let tone = (TAU * i as f64 / PERIOD as f64).sin() as f32;
                let [l, r] = rotary.process(AMPLITUDE * tone).map(|x| x / AMPLITUDE);
                power += f64::from(l * l + r * r);
                let mono = 0.5 * (l + r);
                largest = largest.max((mono - previous).abs());
                previous = mono;
            }
            if ms >= -5 {
                let gain = decibels((power / PERIOD as f64).sqrt());
                writeln!(csv, "{wet},{ms},{mode:?},{gain:.4},{largest:.5}").unwrap();
            }
        }
    }
    csv
}

/// Reverse the command partway up the slower drum's ramp.
pub(super) fn reversal() -> String {
    let mut csv = String::from("time_ms,mode,horn_rpm,drum_rpm\n");
    let mut rotary = Rotary::new(SAMPLE_RATE as f32);
    settle(&mut rotary, RotaryMode::Chorale);
    for (ms, mode) in [
        (0, RotaryMode::Tremolo),
        (1300, RotaryMode::Chorale),
        (3500, RotaryMode::Brake),
    ] {
        rotary.set_mode(mode);
        let duration = match ms {
            0 => 1300,
            1300 => 2200,
            _ => 1800,
        };
        for time in 0..duration {
            if time % 10 == 0 {
                let d = rotary.diagnostics();
                writeln!(
                    csv,
                    "{},{mode:?},{:.3},{:.3}",
                    ms + time,
                    d.horn_speed_rpm,
                    d.drum_speed_rpm
                )
                .unwrap();
            }
            for _ in 0..RATE / 1000 {
                rotary.process(0.);
            }
        }
    }
    csv
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coincident_front_microphones_preserve_mono() {
        let mut rotary = Rotary::new(SAMPLE_RATE as f32);
        rotary.set_mode(RotaryMode::Tremolo);
        assert!(rotary.set_microphones(front(0.)) && rotary.set_cabinet(0.));
        let signal: Vec<_> = (0..RATE)
            .map(|i| (TAU * 440. * i as f64 / RATE as f64).sin() as f32 * 0.1)
            .collect();
        let result = image(&mut rotary, &signal);
        assert!(result.bands_db.iter().all(|v| v.abs() < 1e-6));
        assert!((result.correlation - 1.).abs() < 1e-6 && result.mono_db.abs() < 1e-6);
    }
}

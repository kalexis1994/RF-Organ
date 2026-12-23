// SPDX-License-Identifier: GPL-2.0-or-later
//! Differential tests for the realism audit. No audio device or external input required.
//! Run with cargo run --release -p rf-organ-lab --example realism_audit
use rf_organ_dsp::{LeslieAmp, OrganEngine, OrganPart, Registration, ScannerMode, ScannerVibrato};
use std::f64::consts::TAU;

const RATE: usize = 48_000;
const MIDDLE_C: u8 = 60;

fn organ() -> OrganEngine {
    let mut engine = OrganEngine::new(RATE as f32).unwrap();
    assert!(engine.set_leakage(0.2));
    assert!(engine.set_transformer(0.38, 0.32));
    engine
}

fn render(engine: &mut OrganEngine, frames: usize) -> Vec<f64> {
    (0..frames)
        .map(|_| f64::from(engine.next_sample()[0]))
        .collect()
}

fn rms(samples: &[f64]) -> f64 {
    (samples.iter().map(|x| x * x).sum::<f64>() / samples.len() as f64).sqrt()
}

fn db(amplitude: f64) -> f64 {
    20.0 * amplitude.log10()
}

fn peak(samples: &[f64]) -> f64 {
    samples
        .iter()
        .map(|sample| sample.abs())
        .fold(0.0, f64::max)
}

fn report_difference(label: &str, reference: &[f64], test: &[f64]) {
    assert_eq!(reference.len(), test.len());
    let residual: Vec<_> = reference.iter().zip(test).map(|(a, b)| a - b).collect();
    println!(
        "{label}: reference_peak={:.2} dBFS test_peak={:.2} dBFS residual_rms={:.2} dB relative",
        db(peak(reference)),
        db(peak(test)),
        db(rms(&residual) / rms(reference))
    );
}

// A muted drawbar bank leaves only a new percussion attack audible.
// Both runs use the same generator time and the same number of MIDI events.
fn percussion_after_cut(repeated_key: bool, full_reset: bool) -> Vec<f64> {
    let mut engine = organ();
    for bus in 0..9 {
        assert!(engine.set_drawbar(Registration::AdjustB, bus, 0));
    }
    engine.set_percussion_enabled(true);
    assert!(engine.note_on(if repeated_key { MIDDLE_C } else { MIDDLE_C + 1 }, 0.8));
    render(&mut engine, RATE / 4);
    if full_reset {
        engine.reset();
    } else {
        engine.all_notes_off_part(OrganPart::Upper);
    }
    render(&mut engine, RATE);
    assert!(engine.note_on(MIDDLE_C, 0.8));
    render(&mut engine, RATE / 10)
}

// A released chord and an interrupted chord should leave the same silent
// manual after reset. Compare only the settled note, with identical phase.
fn note_after_chord(interrupted: bool, leakage: f32) -> Vec<f64> {
    let mut engine = organ();
    assert!(engine.set_leakage(leakage));
    for note in 48..56 {
        assert!(engine.note_on(note, 0.8));
    }
    render(&mut engine, RATE / 8);
    if !interrupted {
        for note in 48..56 {
            assert!(engine.note_off(note, 0.5));
        }
    }
    engine.reset();
    assert!(engine.note_on(MIDDLE_C, 0.8));
    render(&mut engine, RATE / 4);
    render(&mut engine, RATE / 4)
}

fn attack(click: f32, bounce: f32) -> Vec<f64> {
    let mut engine = organ();
    assert!(engine.set_contact_bounce(bounce));
    assert!(engine.set_key_click(click));
    assert!(engine.note_on(MIDDLE_C, 0.8));
    render(&mut engine, RATE / 40)
}

fn scanner_return(bypass: bool) -> Vec<f64> {
    let mut scanner = ScannerVibrato::new(RATE as f32);
    scanner.set_mode(ScannerMode::Chorus3);
    for frame in 0..RATE / 10 {
        scanner.process((0.1 * (TAU * 440.0 * frame as f64 / RATE as f64).sin()) as f32);
    }
    if bypass {
        scanner.set_mode(ScannerMode::Off);
    }
    for _ in 0..RATE {
        scanner.process(0.0);
    }
    scanner.set_mode(ScannerMode::Chorus3);
    (0..RATE / 100)
        .map(|_| f64::from(scanner.process(0.0)))
        .collect()
}

// Coherent tones. At 48 kHz the seventh harmonic of 5500 Hz folds onto
// 9500 Hz. At 96 kHz that bin is not the seventh harmonic.
fn alias_probe(rate: usize, drive: f32) {
    let mut amp = LeslieAmp::new(rate as f32);
    assert!(amp.set_drive(drive));
    let mut bins = [(5500.0, 0.0, 0.0), (9500.0, 0.0, 0.0)];
    for frame in 0..rate {
        let angle = TAU * frame as f64 / rate as f64;
        let out = f64::from(amp.process((0.2 * (5500.0 * angle).sin()) as f32));
        if frame >= rate / 2 {
            for (frequency, re, im) in &mut bins {
                let (sin, cos) = (*frequency * angle).sin_cos();
                *re += cos * out;
                *im += sin * out;
            }
        }
    }
    let [fundamental, alias] = bins.map(|(_, re, im)| re.hypot(im));
    println!(
        "amp rate={rate} drive={drive} 9500_Hz={:.2} dBc",
        db(alias / fundamental)
    );
}

// Both manuals can key the same wheel. Compare the resulting signal with
// the aligned sum of the two isolated signals, with and without saturation.
fn shared_wheel(upper: bool, lower: bool, clean: bool) -> Vec<f64> {
    let mut engine = organ();
    assert!(engine.set_leakage(0.0));
    if clean {
        assert!(engine.set_console(0.0, 0.0, 0.0));
        assert!(engine.set_transformer(0.0, 0.0));
    }
    for bus in 0..9 {
        assert!(engine.set_manual_drawbar(
            OrganPart::Upper,
            Registration::AdjustB,
            bus,
            if bus == 2 { 8 } else { 0 }
        ));
        assert!(engine.set_manual_drawbar(
            OrganPart::Lower,
            Registration::AdjustB,
            bus,
            if bus == 3 { 8 } else { 0 }
        ));
    }
    if upper {
        assert!(engine.note_on_part(OrganPart::Upper, 60, 0.8));
    }
    if lower {
        assert!(engine.note_on_part(OrganPart::Lower, 48, 0.8));
    }
    render(&mut engine, RATE / 4);
    render(&mut engine, RATE / 4)
}

fn wheel_load_probe(clean: bool) {
    let upper = shared_wheel(true, false, clean);
    let lower = shared_wheel(false, true, clean);
    let both = shared_wheel(true, true, clean);
    let sum: Vec<_> = upper.iter().zip(lower).map(|(a, b)| a + b).collect();
    println!(
        "shared wheel clean={clean} simultaneous vs summed={:.5} dB",
        db(rms(&both) / rms(&sum))
    );
}

// A sudden V/C change must preserve capacitor voltages and inductor currents.
// Report the largest transient in either direction across several switch phases.
fn scanner_switch(from: ScannerMode, to: ScannerMode) {
    let mut maximum = 0.0_f64;
    for phase in 0..24 {
        let mut scanner = ScannerVibrato::new(RATE as f32);
        scanner.set_mode(from);
        let transition = RATE / 10 + phase * 290;
        for frame in 0..transition + RATE / 100 {
            if frame == transition {
                scanner.set_mode(to);
            }
            let signal = 0.1 * (TAU * 440.0 * frame as f64 / RATE as f64).sin();
            let output = f64::from(scanner.process(signal as f32));
            if frame >= transition {
                maximum = maximum.max(output.abs());
            }
        }
    }
    println!(
        "scanner {from:?} to {to:?} max first 10 ms relative to input peak={:.2} dB",
        db(maximum / 0.1)
    );
}

fn main() {
    wheel_load_probe(true);
    wheel_load_probe(false);
    for from in [ScannerMode::Vibrato3, ScannerMode::Chorus3] {
        for to in [ScannerMode::Vibrato3, ScannerMode::Chorus3] {
            scanner_switch(from, to);
        }
    }
    for reset in [false, true] {
        report_difference(
            &format!("percussion reset={reset} different vs same key"),
            &percussion_after_cut(false, reset),
            &percussion_after_cut(true, reset),
        );
    }
    for leakage in [0.0, 0.2] {
        report_difference(
            &format!("eight notes released vs cut leakage={leakage}"),
            &note_after_chord(false, leakage),
            &note_after_chord(true, leakage),
        );
    }
    for bounce in [0.0, 0.45] {
        report_difference(
            &format!("attack click 1 vs 0 bounce={bounce}"),
            &attack(1.0, bounce),
            &attack(0.0, bounce),
        );
    }
    for bypass in [false, true] {
        println!(
            "scanner bypass={bypass} return_peak={:.2} dBFS",
            db(peak(&scanner_return(bypass)))
        );
    }
    for rate in [48_000, 96_000] {
        for drive in [0.5, 1.0] {
            alias_probe(rate, drive);
        }
    }
}

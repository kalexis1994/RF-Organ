// SPDX-License-Identifier: GPL-2.0-or-later

use crate::vibrato_line::VibratoLine;

/// Six positions of the console vibrato/chorus selector plus bypass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ScannerMode {
    #[default]
    Off = 0,
    Vibrato1 = 1,
    Vibrato2 = 2,
    Vibrato3 = 3,
    Chorus1 = 4,
    Chorus2 = 5,
    Chorus3 = 6,
}

impl ScannerMode {
    pub const fn from_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::Off),
            1 => Some(Self::Vibrato1),
            2 => Some(Self::Vibrato2),
            3 => Some(Self::Vibrato3),
            4 => Some(Self::Chorus1),
            5 => Some(Self::Chorus2),
            6 => Some(Self::Chorus3),
            _ => None,
        }
    }

    fn gains(self) -> [f32; 7] {
        let mut gains = [0.0; 7];
        gains[self as usize] = 1.0;
        gains
    }
}

/// Switch between taps over two nominal one-way trips through the LC
/// line. This bounded software transition lets a cold ladder fill before
/// it reaches full gain. It is not a measured mechanical switch time.
struct SwitchFade<const N: usize> {
    target: [f32; N],
    gains: [f32; N],
    origin: [f32; N],
    frames: u32,
    remaining: u32,
    started: bool,
}

impl<const N: usize> SwitchFade<N> {
    fn new(sample_rate: f32, initial: [f32; N]) -> Self {
        let frames = (sample_rate * crate::vibrato_line::SWITCH_SECONDS as f32) as u32;
        Self {
            target: initial,
            gains: initial,
            origin: initial,
            frames: frames.max(1),
            remaining: 0,
            started: false,
        }
    }

    fn select(&mut self, target: [f32; N]) {
        if self.target == target {
            return;
        }
        self.target = target;
        if !self.started {
            self.gains = target;
            return;
        }
        self.origin = self.gains;
        self.remaining = self.frames;
    }

    fn advance(&mut self) -> &[f32; N] {
        self.started = true;
        if self.remaining > 0 {
            self.remaining -= 1;
            let target = self.target;
            if self.remaining == 0 {
                self.gains = target;
            } else {
                let old = self.remaining as f32 / self.frames as f32;
                for ((gain, origin), end) in self.gains.iter_mut().zip(self.origin).zip(target) {
                    *gain = origin * old + end * (1.0 - old);
                }
            }
        }
        &self.gains
    }

    fn reset(&mut self) {
        self.gains = self.target;
        self.remaining = 0;
        self.started = false;
    }
}

/// The console vibrato/chorus: an LC ladder scanned by a rotating capacitive
/// pickup. See `vibrato_line` for the circuit itself.
pub struct ScannerVibrato {
    mode: ScannerMode,
    bloom: f32,
    line: VibratoLine,
    selector: SwitchFade<7>,
    manual_sends: SwitchFade<2>,
}

impl ScannerVibrato {
    pub fn new(sample_rate: f32) -> Self {
        Self::with_model(sample_rate, &crate::model::Model::BASELINE)
    }

    pub fn with_model(sample_rate: f32, model: &crate::model::Model) -> Self {
        Self {
            mode: ScannerMode::Off,
            bloom: 0.0,
            line: VibratoLine::with_rotor(sample_rate, model[crate::model::Knob::ScannerRotorHz]),
            selector: SwitchFade::new(sample_rate, ScannerMode::Off.gains()),
            manual_sends: SwitchFade::new(sample_rate, [1.0, 0.0]),
        }
    }

    pub fn set_mode(&mut self, mode: ScannerMode) {
        self.mode = mode;
        let mut gains = mode.gains();
        // Give the matching vibrato pickup a share of the chorus return.
        // Both topologies see the same input and mechanical scanner phase.
        if mode as usize >= ScannerMode::Chorus1 as usize {
            let depth = mode as usize - ScannerMode::Chorus1 as usize;
            gains[mode as usize] = 1.0 - self.bloom;
            gains[ScannerMode::Vibrato1 as usize + depth] = self.bloom;
        }
        self.selector.select(gains);
    }

    pub(crate) fn set_bloom(&mut self, amount: f32) {
        self.bloom = amount;
        self.set_mode(self.mode);
    }

    pub(crate) fn select_manuals(&mut self, upper: bool, lower: bool) {
        self.manual_sends
            .select([f32::from(upper), f32::from(lower)]);
    }

    /// The lower manual and pedalboard already share T1. Move each
    /// transformer between the direct bus and the shared scanner input.
    pub(crate) fn process_manuals(&mut self, upper: f32, lower_pedal: f32) -> f32 {
        let &[upper_send, lower_send] = self.manual_sends.advance();
        let direct = (1.0 - upper_send) * upper + (1.0 - lower_send) * lower_pedal;
        direct + self.process(upper_send * upper + lower_send * lower_pedal)
    }

    pub fn process(&mut self, input: f32) -> f32 {
        self.line.process(input, self.selector.advance())
    }

    pub fn reset(&mut self) {
        self.selector.reset();
        self.manual_sends.reset();
        self.line.reset();
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;

    #[test]
    fn full_bloom_matches_the_corresponding_vibrato_pickup() {
        for (chorus, vibrato) in [
            (ScannerMode::Chorus1, ScannerMode::Vibrato1),
            (ScannerMode::Chorus2, ScannerMode::Vibrato2),
            (ScannerMode::Chorus3, ScannerMode::Vibrato3),
        ] {
            let mut bloom = ScannerVibrato::new(48_000.);
            let mut reference = ScannerVibrato::new(48_000.);
            bloom.set_bloom(1.);
            bloom.set_mode(chorus);
            reference.set_mode(vibrato);
            for i in 0..4096 {
                let input = (i as f32 * 0.13).sin();
                assert_eq!(bloom.process(input), reference.process(input));
            }
        }
    }

    #[test]
    fn bypass_is_exact_while_the_scanner_keeps_turning() {
        let mut scanner = ScannerVibrato::new(48_000.0);
        let start = scanner.line.phase();
        for index in 0..128 {
            let input = index as f32 / 128.0;
            assert_eq!(scanner.process(input), input);
        }
        assert!(scanner.line.phase() > start);
    }

    #[test]
    fn manual_tablets_transfer_a_held_note_without_restarting_the_fade() {
        let mut scanner = ScannerVibrato::new(48_000.0);
        scanner.select_manuals(false, true);
        assert_eq!(scanner.process_manuals(0.25, 0.5), 0.75);
        for _ in 0..scanner.manual_sends.frames {
            scanner.select_manuals(true, false);
            assert!((scanner.process_manuals(0.25, 0.5) - 0.75).abs() < 1.0e-6);
        }
        assert_eq!(scanner.manual_sends.gains, [1.0, 0.0]);
        scanner.reset();
        scanner.select_manuals(false, false);
        scanner.set_mode(ScannerMode::Vibrato3);
        assert_eq!(scanner.process_manuals(0.25, 0.5), 0.75);
    }

    #[test]
    fn no_previous_note_returns_after_bypass() {
        for index in 1..=6 {
            let mode = ScannerMode::from_index(index).unwrap();
            let mut scanner = ScannerVibrato::new(48_000.0);
            scanner.set_mode(mode);
            for _ in 0..1000 {
                scanner.process(0.25);
            }
            scanner.set_mode(ScannerMode::Off);
            for _ in 0..4800 {
                scanner.process(0.0);
            }
            scanner.set_mode(mode);
            for _ in 0..512 {
                assert_eq!(scanner.process(0.0), 0.0);
            }
        }
    }

    #[test]
    fn rapid_changes_keep_the_gain_budget_and_settle_to_exact_bypass() {
        for rate in [32_000.0, 44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let mut scanner = ScannerVibrato::new(rate);
            for frame in 0..8192 {
                if frame % 17 == 0 {
                    scanner
                        .set_mode(ScannerMode::from_index(((frame / 17) * 3 % 7) as u8).unwrap());
                }
                let input = (core::f32::consts::TAU * 440.0 * frame as f32 / rate).sin();
                let output = scanner.process(input);
                assert!(
                    output.abs() < 2.0,
                    "{rate} Hz, sample {frame}, peak {output}"
                );
                let sum: f32 = scanner.selector.gains.iter().sum();
                assert!((sum - 1.0).abs() < 1.0e-5);
            }
            scanner.set_mode(ScannerMode::Off);
            for _ in 0..scanner.selector.frames {
                scanner.set_mode(ScannerMode::Off);
                scanner.process(0.5);
            }
            assert_eq!(scanner.process(0.25), 0.25);
        }
    }

    #[test]
    fn switching_ladders_at_different_phases_avoids_transient_gain_spikes() {
        for from in [ScannerMode::Vibrato3, ScannerMode::Chorus3] {
            for phase in 0..24 {
                let mut scanner = ScannerVibrato::new(48_000.0);
                scanner.set_mode(from);
                let change = 4800 + phase * 290;
                for frame in 0..change + 480 {
                    if frame == change {
                        scanner.set_mode(if from == ScannerMode::Vibrato3 {
                            ScannerMode::Chorus3
                        } else {
                            ScannerMode::Vibrato3
                        });
                    }
                    let input = (core::f32::consts::TAU * 440.0 * frame as f32 / 48_000.0).sin();
                    let output = scanner.process(input);
                    if frame >= change {
                        assert!(output.abs() < 1.5, "{from:?} phase {phase}, peak {output}");
                    }
                }
            }
        }
    }

    /// The unscanned voltage survives even when the pickup reaches the far end.
    #[test]
    fn chorus_and_vibrato_differ_beyond_a_gain() {
        let mut vibrato = ScannerVibrato::new(48_000.0);
        let mut chorus = ScannerVibrato::new(48_000.0);
        vibrato.set_mode(ScannerMode::Vibrato3);
        chorus.set_mode(ScannerMode::Chorus3);
        let mut vibrato_energy = 0.0;
        let mut chorus_energy = 0.0;
        let mut difference = 0.0;
        for index in 0..4_096 {
            let input = if index == 0 { 1.0 } else { 0.0 };
            let left = vibrato.process(input);
            let right = chorus.process(input);
            vibrato_energy += left * left;
            chorus_energy += right * right;
            difference += (left - right).abs();
        }
        assert!(vibrato_energy > 0.0 && chorus_energy > 0.0);
        assert!(difference > 0.1);
        // The two impulse responses are not scalar multiples of each other.
        let ratio = (chorus_energy / vibrato_energy).sqrt();
        let mut shape_difference = 0.0;
        let mut vibrato = ScannerVibrato::new(48_000.0);
        let mut chorus = ScannerVibrato::new(48_000.0);
        vibrato.set_mode(ScannerMode::Vibrato3);
        chorus.set_mode(ScannerMode::Chorus3);
        for index in 0..4_096 {
            let input = if index == 0 { 1.0 } else { 0.0 };
            shape_difference += (chorus.process(input) - ratio * vibrato.process(input)).abs();
        }
        assert!(shape_difference > 0.05, "{shape_difference}");
    }

    /// Wider depth settings reach further down the ladder, so they delay more.
    #[test]
    fn depth_settings_order_their_delay() {
        let centroid = |mode| {
            let mut scanner = ScannerVibrato::new(48_000.0);
            scanner.set_mode(mode);
            let mut weighted = 0.0;
            let mut energy = 0.0;
            for index in 0..2_048 {
                let input = if index == 0 { 1.0 } else { 0.0 };
                let sample = scanner.process(input);
                let power = sample * sample;
                weighted += power * index as f32;
                energy += power;
            }
            weighted / energy
        };
        let narrow = centroid(ScannerMode::Vibrato1);
        let wide = centroid(ScannerMode::Vibrato3);
        assert!(wide > narrow, "narrow={narrow} wide={wide}");
    }
}

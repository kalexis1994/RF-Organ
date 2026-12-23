// SPDX-License-Identifier: GPL-2.0-or-later
#![no_std]

//! Real-time RF-Organ engine.
//!
//! The implementation is intentionally allocation-free. The current constants
//! establish a physically informed baseline and remain subject to measurement.

mod amp_resampler;
mod contact;
mod electronics;
mod leslie_amp;
mod manual;
mod model;
mod pedal;
mod percussion;
mod preset;
pub mod provenance;
mod rotary;
mod scanner;
mod taper;
mod tonewheel;
mod transformer;
mod vibrato_line;

pub use electronics::{
    ConsoleElectronics, ConsoleElectronicsDiagnostics, ConsoleStage, STAGE_CHARACTER_DEFAULT,
    STAGE_CHARACTER_RANGE,
};
pub use manual::{
    DRAWBAR_COUNT, DRAWBAR_LEVELS, DRAWBAR_SET_COUNT, LEAKAGE_BOOST_DEFAULT, MANUAL_FIRST_NOTE,
    MANUAL_KEY_COUNT, Registration, compartment_companions, drawbar_wheel,
};
pub use pedal::{PEDAL_DRAWBAR_COUNT, PEDAL_FIRST_NOTE, PEDAL_KEY_COUNT};
pub use percussion::{PercussionDecay, PercussionHarmonic, PercussionVolume};
pub use preset::{
    LOWER_PRESET_NAMES, LOWER_PRESETS, PRESET_COUNT, UPPER_PRESET_NAMES, UPPER_PRESETS,
};
pub use rotary::{
    DRUM_MIC_SPACING_DEFAULT_M, DRUM_RADIUS_DEFAULT_M, DRUM_RADIUS_RANGE_M,
    HORN_MIC_DISTANCE_DEFAULT_M, HORN_MIC_SIDES_DEFAULT, HORN_RADIUS_DEFAULT_M,
    HORN_RADIUS_RANGE_M, LEVEL_RANGE_DB, LEVEL_SILENT_DB, MIC_DISTANCE_DEFAULT_M,
    MIC_DISTANCE_RANGE_M, MIC_OFFSET_MAX_M, MIC_PATTERN_DEFAULT, MIC_SPACING_DEFAULT_M,
    MIC_SPACING_MAX_M, MainsFrequency, MicrophoneArray, MicrophonePair, MicrophoneType, Rotary,
    RotaryDiagnostics, RotaryGeometry, RotaryMode, RotaryPlacement, SUB_LEVEL_DEFAULT_DB,
    StopAngle,
};
pub use scanner::{ScannerMode, ScannerVibrato};
pub use taper::{KEY_TAPER, TAPER};
pub use tonewheel::{TONEWHEEL_COUNT, gear_frequency, gear_teeth};
pub use transformer::{
    ASYMMETRY_DEFAULT as TRANSFORMER_ASYMMETRY_DEFAULT, MatchingTransformer,
    TransformerDiagnostics, TransformerUnit,
};
pub use vibrato_line::{CUTOFF_HZ as SCANNER_LINE_CUTOFF_HZ, ROTOR_HZ as SCANNER_ROTOR_HZ};

pub use leslie_amp::{AMP_DRIVE_DEFAULT, LeslieAmp};
pub use model::{Knob, Model};

use manual::Manual;
use pedal::Pedalboard;
use percussion::Percussion;
use tonewheel::TonewheelBank;

pub const SAMPLE_RATE_MIN: f32 = 32_000.0;
pub const SAMPLE_RATE_MAX: f32 = 192_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelError(pub &'static str);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrganPart {
    Upper,
    Lower,
    Pedal,
}

/// One physical organ. Tonewheels are shared; MIDI notes only operate the
/// manual contacts. The two matching-transformer paths follow the AO-28
/// console wiring: upper on T2, and lower plus pedals on T1.
pub struct OrganEngine {
    tonewheels: TonewheelBank,
    upper: Manual,
    lower: Manual,
    pedals: Pedalboard,
    upper_transformer: MatchingTransformer,
    lower_pedal_transformer: MatchingTransformer,
    electronics: ConsoleElectronics,
    output_transformer: MatchingTransformer,
    scanner: ScannerVibrato,
    percussion: Percussion,
    /// A press is waiting for its first contact to discharge the supply.
    percussion_armed: bool,
    rotary: Rotary,
    transformer_character: (f32, f32),
    transformer_trims: [(f32, f32); 3],
    output_level: f32,
    expression: f32,
    leakage: f32,
    leakage_ceiling: f32,
}

impl OrganEngine {
    pub fn new(sample_rate: f32) -> Result<Self, ModelError> {
        Self::with_model(sample_rate, &Model::BASELINE)
    }

    /// An engine built from a model other than the shipped one. The plugin
    /// never does this; the laboratory does, to find out what each of the
    /// unmeasured constants is worth.
    pub fn with_model(sample_rate: f32, model: &Model) -> Result<Self, ModelError> {
        if !sample_rate.is_finite() || !(SAMPLE_RATE_MIN..=SAMPLE_RATE_MAX).contains(&sample_rate) {
            return Err(ModelError(
                "sample rate must be finite and between 32 and 192 kHz",
            ));
        }
        Ok(Self {
            tonewheels: TonewheelBank::with_model(sample_rate, model),
            // The panel is "divided into two sets of nine bars, each
            // connected to a separate matching transformer", so each manual
            // gets its own half of it.
            upper: Manual::with_model(sample_rate, &preset::UPPER_PRESETS, model),
            lower: Manual::with_model(sample_rate, &preset::LOWER_PRESETS, model),
            pedals: Pedalboard::with_model(sample_rate, model),
            upper_transformer: MatchingTransformer::with_model(sample_rate, model),
            lower_pedal_transformer: MatchingTransformer::with_model(sample_rate, model),
            electronics: ConsoleElectronics::with_model(sample_rate, model),
            output_transformer: MatchingTransformer::with_model(sample_rate, model),
            scanner: ScannerVibrato::with_model(sample_rate, model),
            percussion: Percussion::with_model(sample_rate, model),
            percussion_armed: false,
            rotary: Rotary::with_model(sample_rate, model),
            transformer_character: (0.35, 0.25),
            transformer_trims: [(0.0, 0.0); 3],
            output_level: 0.72,
            expression: 1.0,
            leakage: 0.025,
            leakage_ceiling: model[Knob::LeakageCeiling],
        })
    }

    pub fn note_on(&mut self, note: u8, velocity: f32) -> bool {
        self.note_on_part(OrganPart::Upper, note, velocity)
    }

    pub fn note_on_part(&mut self, part: OrganPart, note: u8, velocity: f32) -> bool {
        if part == OrganPart::Lower {
            return self.lower.note_on(note, velocity);
        }
        if part == OrganPart::Pedal {
            return self.pedals.note_on(note, velocity);
        }
        let first_key = !self.upper.has_held_keys();
        if !self.upper.note_on(note, velocity) {
            return false;
        }
        self.percussion_armed |= first_key;
        true
    }

    pub fn note_off(&mut self, note: u8, velocity: f32) -> bool {
        self.note_off_part(OrganPart::Upper, note, velocity)
    }

    pub fn note_off_part(&mut self, part: OrganPart, note: u8, velocity: f32) -> bool {
        if part == OrganPart::Lower {
            return self.lower.note_off(note, velocity);
        }
        if part == OrganPart::Pedal {
            return self.pedals.note_off(note, velocity);
        }
        let accepted = self.upper.note_off(note, velocity);
        if !self.upper.has_held_keys() {
            self.percussion_armed = false;
        }
        accepted
    }

    pub fn all_notes_off(&mut self) {
        self.all_notes_off_part(OrganPart::Upper);
        self.all_notes_off_part(OrganPart::Lower);
        self.all_notes_off_part(OrganPart::Pedal);
    }

    pub fn all_notes_off_part(&mut self, part: OrganPart) {
        match part {
            OrganPart::Upper => {
                self.upper.reset();
                self.percussion_armed = false;
            }
            OrganPart::Lower => self.lower.reset(),
            OrganPart::Pedal => self.pedals.reset(),
        }
    }

    pub fn set_drawbar(&mut self, key: Registration, index: usize, position: u8) -> bool {
        self.upper.set_drawbar(key, index, position)
    }

    pub fn drawbar(&self, key: Registration, index: usize) -> Option<u8> {
        self.upper.drawbar(key, index)
    }

    /// Moves one drawbar of one adjust key's group.
    ///
    /// The pedals have no adjust keys - the service manual gives them two
    /// drawbars and no reverse-colour keys of their own on this console - so
    /// the key names which group only on the manuals.
    pub fn set_manual_drawbar(
        &mut self,
        part: OrganPart,
        key: Registration,
        index: usize,
        position: u8,
    ) -> bool {
        match part {
            OrganPart::Upper => self.upper.set_drawbar(key, index, position),
            OrganPart::Lower => self.lower.set_drawbar(key, index, position),
            OrganPart::Pedal => self.pedals.set_drawbar(index, position),
        }
    }

    /// Presses one of the twelve reverse-colour keys at the left of a manual.
    /// The pedals have none, so they ignore it.
    pub fn set_manual_registration(&mut self, part: OrganPart, key: Registration) -> bool {
        match part {
            OrganPart::Upper => self.upper.set_registration(key),
            OrganPart::Lower => self.lower.set_registration(key),
            OrganPart::Pedal => return false,
        }
        true
    }

    pub fn manual_registration(&self, part: OrganPart) -> Option<Registration> {
        match part {
            OrganPart::Upper => Some(self.upper.registration()),
            OrganPart::Lower => Some(self.lower.registration()),
            OrganPart::Pedal => None,
        }
    }

    pub fn manual_drawbar(&self, part: OrganPart, key: Registration, index: usize) -> Option<u8> {
        match part {
            OrganPart::Upper => self.upper.drawbar(key, index),
            OrganPart::Lower => self.lower.drawbar(key, index),
            OrganPart::Pedal => self.pedals.drawbar(index),
        }
    }

    pub fn set_output_level(&mut self, value: f32) -> bool {
        if !value.is_finite() || !(0.0..=1.5).contains(&value) {
            return false;
        }
        self.output_level = value;
        true
    }

    pub fn set_expression(&mut self, value: f32) -> bool {
        if !unit(value) {
            return false;
        }
        self.expression = value;
        true
    }

    /// Where the expression pedal was last set, before the swell network's
    /// own slew.
    pub const fn expression(&self) -> f32 {
        self.expression
    }

    pub fn set_contact_spread(&mut self, value: f32) -> bool {
        self.upper.set_contact_spread(value)
            && self.lower.set_contact_spread(value)
            && self.pedals.set_contact_spread(value)
    }

    pub fn set_contact_bounce(&mut self, value: f32) -> bool {
        self.upper.set_contact_bounce(value)
            && self.lower.set_contact_bounce(value)
            && self.pedals.set_contact_bounce(value)
    }

    /// Depth of the once-per-revolution level change of an off-centre wheel.
    pub fn set_eccentricity(&mut self, depth: f32) -> bool {
        self.tonewheels.set_eccentricity(depth)
    }

    /// How fast the leakage grows as more keys go down, on both manuals.
    /// Scales the three preamplifier stage asymmetries together. See
    /// `crates/rf-organ-dsp/src/electronics.rs` for why it is one control.
    pub fn set_console_stage_character(&mut self, character: f32) -> bool {
        self.electronics.set_stage_character(character)
    }

    /// Moves one preamplifier stage off the shared character. Only a bench
    /// that injected at that stage can say what belongs here.
    pub fn set_console_stage_trim(&mut self, stage: ConsoleStage, trim: f32) -> bool {
        self.electronics.set_stage_trim(stage, trim)
    }

    /// How much of Hammond's documented contact delay to add to every press.
    /// How lopsided the three transformers' cores are, together.
    pub fn set_transformer_asymmetry(&mut self, amount: f32) -> bool {
        self.lower_pedal_transformer.set_asymmetry(amount)
            && self.upper_transformer.set_asymmetry(amount)
            && self.output_transformer.set_asymmetry(amount)
    }

    /// How abruptly the contacts arrive, which is the click and the attack
    /// together.
    pub fn set_key_click(&mut self, amount: f32) -> bool {
        self.upper.set_key_click(amount)
            && self.lower.set_key_click(amount)
            && self.pedals.set_key_click(amount)
    }

    pub fn set_contact_delay(&mut self, amount: f32) -> bool {
        self.upper.set_contact_delay(amount) && self.lower.set_contact_delay(amount)
    }

    pub fn set_leakage_boost(&mut self, rate: f32) -> bool {
        self.upper.set_leakage_boost(rate) && self.lower.set_leakage_boost(rate)
    }

    pub fn set_drive_wobble(&mut self, depth: f32) -> bool {
        self.tonewheels.set_drive_wobble(depth)
    }

    /// Where the drive is now, as a fraction of its nominal speed. This is the
    /// shaft's own state, so a tool can hold what it measures in the audio
    /// against what the mechanism says it should be.
    pub const fn drive_deviation(&self) -> f32 {
        self.tonewheels.drive_deviation()
    }

    pub const fn eccentricity(&self) -> f32 {
        self.tonewheels.eccentricity()
    }

    /// Output level of one generator wheel, one-based terminal `index + 1`.
    pub fn set_wheel_level(&mut self, index: usize, level: f32) -> bool {
        self.tonewheels.set_level(index, level)
    }

    pub fn wheel_level(&self, index: usize) -> Option<f32> {
        self.tonewheels.level(index)
    }

    pub fn set_leakage(&mut self, value: f32) -> bool {
        if !unit(value) {
            return false;
        }
        self.leakage = value * self.leakage_ceiling;
        true
    }

    /// Sets the shared musical character of the three transformers. Each unit
    /// keeps its own calibration trim on top of this value.
    pub fn set_transformer(&mut self, drive: f32, hysteresis: f32) -> bool {
        if !unit(drive) || !unit(hysteresis) {
            return false;
        }
        self.transformer_character = (drive, hysteresis);
        for which in TransformerUnit::ALL {
            self.calibrate(which);
        }
        true
    }

    /// Offsets one transformer from the shared character. Trims are bipolar
    /// and the resulting coefficients are clamped to the model range, so a
    /// measurement of T1, T2 or T3 can be applied without moving the others.
    pub fn set_transformer_trim(
        &mut self,
        which: TransformerUnit,
        drive: f32,
        hysteresis: f32,
    ) -> bool {
        if !bipolar(drive) || !bipolar(hysteresis) {
            return false;
        }
        self.transformer_trims[which.index()] = (drive, hysteresis);
        self.calibrate(which);
        true
    }

    pub const fn transformer_trim(&self, which: TransformerUnit) -> (f32, f32) {
        self.transformer_trims[which.index()]
    }

    pub const fn transformer_diagnostics(&self, which: TransformerUnit) -> TransformerDiagnostics {
        match which {
            TransformerUnit::T1 => self.lower_pedal_transformer.diagnostics(),
            TransformerUnit::T2 => self.upper_transformer.diagnostics(),
            TransformerUnit::T3 => self.output_transformer.diagnostics(),
        }
    }

    fn calibrate(&mut self, which: TransformerUnit) {
        let (character_drive, character_hysteresis) = self.transformer_character;
        let (drive_trim, hysteresis_trim) = self.transformer_trims[which.index()];
        let drive = (character_drive + drive_trim).clamp(0.0, 1.0);
        let hysteresis = (character_hysteresis + hysteresis_trim).clamp(0.0, 1.0);
        let transformer = match which {
            TransformerUnit::T1 => &mut self.lower_pedal_transformer,
            TransformerUnit::T2 => &mut self.upper_transformer,
            TransformerUnit::T3 => &mut self.output_transformer,
        };
        let applied = transformer.set(drive, hysteresis);
        debug_assert!(applied);
    }

    pub fn set_console(&mut self, drive: f32, bass: f32, tone: f32) -> bool {
        self.electronics.set(drive, bass, tone)
    }

    pub fn set_expression_character(&mut self, value: f32) -> bool {
        self.electronics.set_expression_character(value)
    }

    pub fn set_scanner_mode(&mut self, mode: ScannerMode) {
        self.scanner.set_mode(mode);
    }

    pub fn set_scanner_manuals(&mut self, upper: bool, lower: bool) {
        self.scanner.select_manuals(upper, lower);
    }

    pub fn set_percussion_enabled(&mut self, enabled: bool) {
        self.percussion.set_enabled(enabled);
    }

    pub fn set_percussion_harmonic(&mut self, harmonic: PercussionHarmonic) {
        self.percussion.set_harmonic(harmonic);
    }

    pub fn set_percussion_volume(&mut self, volume: PercussionVolume) {
        self.percussion.set_volume(volume);
    }

    pub fn set_percussion_decay(&mut self, decay: PercussionDecay) {
        self.percussion.set_decay(decay);
    }

    pub fn set_rotary_mode(&mut self, mode: RotaryMode) {
        self.rotary.set_mode(mode);
    }

    pub const fn rotary_mode(&self) -> RotaryMode {
        self.rotary.mode()
    }

    pub fn set_rotary_mix(&mut self, value: f32) -> bool {
        self.rotary.set_mix(value)
    }

    pub fn set_rotary_acceleration(&mut self, value: f32) -> bool {
        self.rotary.set_acceleration(value)
    }

    pub fn set_rotary_cabinet(&mut self, reflections: f32) -> bool {
        self.rotary.set_cabinet(reflections)
    }

    /// The three microphone volumes, in decibels.
    pub fn set_rotary_levels(&mut self, horn_db: f32, drum_db: f32, sub_db: f32) -> bool {
        self.rotary.set_levels(horn_db, drum_db, sub_db)
    }

    pub fn set_rotary_microphones(&mut self, array: MicrophoneArray) -> bool {
        self.rotary.set_microphones(array)
    }

    pub fn set_rotary_rotor_radii(&mut self, horn_m: f32, drum_m: f32) -> bool {
        self.rotary.set_rotor_radii(horn_m, drum_m)
    }

    pub fn set_rotary_stop_angles(&mut self, horn: StopAngle, drum: StopAngle) -> bool {
        self.rotary.set_stop_angles(horn, drum)
    }

    /// The supply the installation runs from. It reaches two machines, and
    /// does a different documented thing to each: the cabinet's motors turn
    /// in proportion to it, while the console's run motor turns at whichever
    /// synchronous speed its market's armature gives, geared back to concert
    /// pitch either way.
    pub fn set_mains(&mut self, mains: MainsFrequency) {
        self.rotary.set_mains(mains);
        self.tonewheels
            .set_shaft_rpm_for_fifty(mains == MainsFrequency::Fifty);
    }

    /// Which capsule the horn's pair is, and which the drum's.
    pub fn set_rotary_microphone_types(&mut self, horn: MicrophoneType, drum: MicrophoneType) {
        self.rotary.set_microphone_types(horn, drum);
    }

    pub fn set_rotary_microphone_type(&mut self, capsule: MicrophoneType) {
        self.rotary.set_microphone_type(capsule);
    }

    pub fn next_sample(&mut self) -> [f32; 2] {
        self.tonewheels.tick();
        self.upper.tick_contacts();
        // Hammond's own description: the percussion decay "begins at the #1
        // contact". A key pressed slowly touches that contact early and opens
        // the harmonic bus late, so what is left to hear by then is the end of
        // the decay, or nothing.
        // "Percussion is available only on the upper manual and only when
        // the 'B' preset key is depressed." It borrows its harmonic from that
        // key's drawbars, so under any other key there is nothing to borrow.
        if self.upper.took_first_contact()
            && self.percussion_armed
            && self.upper.registration() == Registration::AdjustB
        {
            self.percussion_armed = false;
            self.percussion.trigger();
        }
        self.lower.tick_contacts();
        self.pedals.tick_contacts();
        let wheels = self.tonewheels.samples();
        // The percussion is in circuit only under the B adjust key, so
        // everything it does to the drawbars is too. Hammond describes the
        // effect as "borrowing the second or third harmonic signal from the
        // corresponding manual drawbar ... and returning part of the signal
        // to the same drawbar": the cancelled 1' and the level the drawbars
        // lose are that borrowing, and the borrowing runs through the same
        // key. The manual states the availability and not this consequence of
        // it, so the tie is an inference from the circuit it describes.
        let percussion_in_circuit =
            self.percussion.enabled() && self.upper.registration() == Registration::AdjustB;
        let upper = self
            .upper
            .sample(wheels, self.leakage, percussion_in_circuit)
            * if percussion_in_circuit {
                self.percussion.drawbar_attenuation()
            } else {
                1.0
            };
        let lower = self.lower.sample(wheels, self.leakage, false);
        let pedals = self.pedals.sample(wheels);
        let percussion_bus = match self.percussion.harmonic() {
            PercussionHarmonic::Second => 3,
            PercussionHarmonic::Third => 4,
        };
        let percussion = self.percussion.process(
            if percussion_in_circuit {
                self.upper.harmonic_sample(wheels, percussion_bus)
            } else {
                0.0
            },
            self.upper.has_held_keys(),
        );
        let console = self.route_ao28_inputs(upper, lower, pedals, percussion);
        let console = self.electronics.process(console, self.expression);
        // The cabinet's amplifier is driven by what the console sends it, so
        // the host's output level, which is no part of the instrument, comes
        // after it.
        let organ = self.output_transformer.process(console);
        self.rotary
            .process(organ)
            .map(|side| side * self.output_level)
    }

    /// How hard the console drives the rotary cabinet's amplifier, from
    /// clean at zero to well into clipping at one.
    pub fn set_rotary_drive(&mut self, value: f32) -> bool {
        self.rotary.set_drive(value)
    }

    /// Optional extensions to the scanner return and rotary signal path.
    pub fn set_rotary_character(&mut self, motion: f32, bloom: f32, ensemble: f32) -> bool {
        if ![motion, bloom, ensemble]
            .iter()
            .all(|v| (0.0..=1.0).contains(v))
        {
            return false;
        }
        self.scanner.set_bloom(bloom);
        self.rotary.set_character(motion, ensemble);
        true
    }

    /// Routes the generator buses into the AO-28 input channels. T2 receives
    /// the upper manual, T1 receives the combined lower/pedal bus, and the
    /// percussion amplifier joins the signal at V4A after the scanner return.
    fn route_ao28_inputs(&mut self, upper: f32, lower: f32, pedals: f32, percussion: f32) -> f32 {
        let upper = self.upper_transformer.process(upper);
        let lower_pedal = self.lower_pedal_transformer.process(lower + pedals);
        self.scanner.process_manuals(upper, lower_pedal) + percussion
    }

    /// Clears keyed and downstream state without rephasing the continuously
    /// rotating generator.
    pub fn reset(&mut self) {
        self.all_notes_off();
        self.upper_transformer.reset();
        self.lower_pedal_transformer.reset();
        self.electronics.reset(1.0);
        self.output_transformer.reset();
        self.scanner.reset();
        self.percussion.reset();
        self.rotary.reset();
        self.expression = 1.0;
    }
}

fn unit(value: f32) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

fn bipolar(value: f32) -> bool {
    value.is_finite() && (-1.0..=1.0).contains(&value)
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;

    #[test]
    fn key_click_shapes_bouncing_attacks_and_releases_without_changing_sustain() {
        for (part, note) in [
            (OrganPart::Upper, 60),
            (OrganPart::Lower, 60),
            (OrganPart::Pedal, 24),
        ] {
            for rate in [32_000.0, 48_000.0, 192_000.0] {
                for velocity in [0.1, 0.8, 1.0] {
                    let mut soft = OrganEngine::new(rate).unwrap();
                    let mut hard = OrganEngine::new(rate).unwrap();
                    assert!(soft.set_key_click(0.0));
                    assert!(hard.set_key_click(1.0));
                    for organ in [&mut soft, &mut hard] {
                        assert!(organ.set_contact_bounce(0.45));
                        assert!(organ.set_transformer(0.0, 0.0));
                        assert!(organ.set_console(0.0, 0.0, 0.0));
                        assert!(organ.note_on_part(part, note, velocity));
                    }
                    let mut peak_delta = 0.0_f32;
                    for _ in 0..(rate * 0.025) as usize {
                        peak_delta =
                            peak_delta.max((soft.next_sample()[0] - hard.next_sample()[0]).abs());
                    }
                    assert!(peak_delta > 1.0e-4, "{part:?} {rate} {velocity}");
                    for _ in 0..(rate * 0.2) as usize {
                        soft.next_sample();
                        hard.next_sample();
                    }
                    for _ in 0..512 {
                        assert!((soft.next_sample()[0] - hard.next_sample()[0]).abs() < 1.0e-5);
                    }
                    for organ in [&mut soft, &mut hard] {
                        assert!(organ.note_off_part(part, note, velocity));
                    }
                    let mut release_delta = 0.0_f32;
                    for _ in 0..(rate * 0.025) as usize {
                        release_delta = release_delta
                            .max((soft.next_sample()[0] - hard.next_sample()[0]).abs());
                    }
                    assert!(release_delta > 1.0e-4, "{part:?} {rate} {velocity}");
                }
            }
        }
    }

    /// Hammond: "The Percussion 'decay' begins at the #1 contact and is
    /// released at a specified contact. If you press a key very slowly, you
    /// may hear the Percussion tone but only the end of the decay or no
    /// sound."
    ///
    /// What is checked here is the mechanism and not the amount. The supply is
    /// discharged by whichever contact touches first, so a gentler press -
    /// which spreads the nine contacts further apart - has to start its
    /// percussion earlier relative to the tone it is heard through. How much
    /// is then lost depends on how far apart a slow press really spreads them,
    /// which is a provisional model of its own; the laboratory reports what it
    /// currently comes to.
    #[test]
    fn the_percussion_starts_at_a_contact_and_not_at_a_decision() {
        let onset = |velocity: f32| {
            let mut engine = OrganEngine::new(48_000.0).expect("engine");
            for drawbar in 0..DRAWBAR_COUNT {
                assert!(engine.set_manual_drawbar(
                    OrganPart::Upper,
                    Registration::AdjustB,
                    drawbar,
                    0
                ));
            }
            assert!(engine.set_leakage(0.0));
            assert!(engine.set_contact_spread(1.0));
            assert!(engine.set_contact_bounce(0.0));
            engine.set_percussion_enabled(true);
            engine.set_percussion_volume(PercussionVolume::Normal);
            engine.set_percussion_decay(PercussionDecay::Slow);
            assert!(engine.note_on_part(OrganPart::Upper, 60, velocity));
            let mut first = None;
            for frame in 0..24_000 {
                let [left, _] = engine.next_sample();
                if first.is_none() && left.abs() > 1.0e-5 {
                    first = Some(frame);
                }
            }
            first.expect("the percussion sounded")
        };
        let brisk = onset(1.0);
        let gentle = onset(0.05);
        // A gentler press takes longer to touch anything at all.
        assert!(
            gentle > brisk,
            "a gentle press sounded as soon as a brisk one: {gentle} against {brisk}"
        );
        // And what it loses is the time between its own contacts, which at the
        // widest this model spreads them is eight milliseconds.
        assert!(
            gentle - brisk < 48 * 10,
            "the press took {} samples longer than a brisk one",
            gentle - brisk
        );
    }

    #[test]
    fn silence_does_not_stop_the_generator() {
        let mut engine = OrganEngine::new(48_000.0).expect("valid engine");
        let before = engine.tonewheels.samples()[12];
        for _ in 0..64 {
            assert_eq!(engine.next_sample(), [0.0, 0.0]);
        }
        assert_ne!(before, engine.tonewheels.samples()[12]);
    }

    #[test]
    fn a_key_operates_nine_shared_wheels() {
        let mut engine = OrganEngine::new(48_000.0).expect("valid engine");
        assert!(engine.note_on(60, 0.8));
        let mut energy = 0.0;
        for _ in 0..4096 {
            let [left, right] = engine.next_sample();
            energy += left * left + right * right;
        }
        assert!(energy > 0.01);
    }

    #[test]
    fn rotary_is_inside_the_instrument_path() {
        let mut engine = OrganEngine::new(48_000.0).expect("valid engine");
        assert!(engine.note_on(60, 1.0));
        engine.set_rotary_mode(RotaryMode::Tremolo);
        assert!(engine.set_rotary_mix(1.0));
        let mut stereo_difference = 0.0;
        for _ in 0..24_000 {
            let [left, right] = engine.next_sample();
            stereo_difference += (left - right).abs();
        }
        assert!(stereo_difference > 0.1);
    }

    #[test]
    fn percussion_sounds_with_the_drawbars_closed() {
        let mut engine = OrganEngine::new(48_000.0).expect("valid engine");
        for drawbar in 0..DRAWBAR_COUNT {
            assert!(engine.set_drawbar(Registration::AdjustB, drawbar, 0));
        }
        engine.set_percussion_enabled(true);
        engine.set_percussion_harmonic(PercussionHarmonic::Third);
        assert!(engine.note_on(60, 1.0));
        let mut energy = 0.0;
        for _ in 0..4096 {
            let [left, right] = engine.next_sample();
            energy += left * left + right * right;
        }
        assert!(energy > 0.001);
    }

    #[test]
    fn lower_manual_and_pedals_share_the_generator() {
        let mut engine = OrganEngine::new(48_000.0).expect("valid engine");
        for drawbar in 0..DRAWBAR_COUNT {
            assert!(engine.set_manual_drawbar(OrganPart::Upper, Registration::AdjustB, drawbar, 0));
        }
        assert!(engine.note_on_part(OrganPart::Lower, 60, 0.8));
        assert!(engine.note_on_part(OrganPart::Pedal, 24, 1.0));
        let mut energy = 0.0;
        for _ in 0..4096 {
            let [left, right] = engine.next_sample();
            energy += left * left + right * right;
        }
        assert!(energy > 0.01);
    }

    #[test]
    fn percussion_joins_after_the_scanner_return() {
        let mut scanned = OrganEngine::new(48_000.0).expect("valid engine");
        let mut silent = OrganEngine::new(48_000.0).expect("valid engine");
        for engine in [&mut scanned, &mut silent] {
            // A transformer drive high enough that anything passing through
            // T1 or T2 would come out visibly compressed.
            assert!(engine.set_transformer(0.9, 0.8));
            engine.set_scanner_mode(ScannerMode::Vibrato3);
            engine.set_scanner_manuals(true, true);
        }

        // Whatever the matching transformers and the vibrato line do with the
        // manuals, the percussion channel reaches the V4A sum untouched: two
        // identical consoles that differ only in percussion differ by exactly
        // that much.
        let with_percussion = scanned.route_ao28_inputs(0.5, 0.4, 0.3, 0.25);
        let without_percussion = silent.route_ao28_inputs(0.5, 0.4, 0.3, 0.0);
        assert!((with_percussion - without_percussion - 0.25).abs() < 1.0e-6);
    }

    #[test]
    fn lower_and_pedal_share_t1_before_the_vibrato_switch() {
        let mut lower = OrganEngine::new(48_000.0).expect("valid engine");
        let mut pedal = OrganEngine::new(48_000.0).expect("valid engine");
        assert!(lower.set_transformer(0.8, 0.7));
        assert!(pedal.set_transformer(0.8, 0.7));
        lower.set_scanner_manuals(false, false);
        pedal.set_scanner_manuals(false, false);

        let from_lower = lower.route_ao28_inputs(0.0, 0.4, 0.0, 0.0);
        let from_pedal = pedal.route_ao28_inputs(0.0, 0.0, 0.4, 0.0);
        assert_eq!(from_lower, from_pedal);
    }

    #[test]
    fn upper_t2_and_lower_t1_have_independent_magnetic_states() {
        let mut combined = OrganEngine::new(48_000.0).expect("valid engine");
        let mut upper = OrganEngine::new(48_000.0).expect("valid engine");
        let mut lower = OrganEngine::new(48_000.0).expect("valid engine");
        for engine in [&mut combined, &mut upper, &mut lower] {
            assert!(engine.set_transformer(0.9, 0.8));
            engine.set_scanner_manuals(false, false);
        }

        let both = combined.route_ao28_inputs(0.4, 0.4, 0.0, 0.0);
        let separate = upper.route_ao28_inputs(0.4, 0.0, 0.0, 0.0)
            + lower.route_ao28_inputs(0.0, 0.4, 0.0, 0.0);
        assert_eq!(both, separate);
    }

    #[test]
    fn transformer_trims_offset_one_unit_at_a_time() {
        let mut engine = OrganEngine::new(48_000.0).expect("valid engine");
        assert!(engine.set_transformer(0.4, 0.3));
        for which in TransformerUnit::ALL {
            let diagnostics = engine.transformer_diagnostics(which);
            assert_eq!(diagnostics.drive, 0.4, "{}", which.label());
            assert_eq!(diagnostics.hysteresis, 0.3, "{}", which.label());
        }

        assert!(engine.set_transformer_trim(TransformerUnit::T3, 0.25, -0.1));
        assert_eq!(
            engine.transformer_diagnostics(TransformerUnit::T3).drive,
            0.65
        );
        assert!(
            (engine
                .transformer_diagnostics(TransformerUnit::T3)
                .hysteresis
                - 0.2)
                .abs()
                < 1.0e-6
        );
        assert_eq!(
            engine.transformer_diagnostics(TransformerUnit::T1).drive,
            0.4
        );
        assert_eq!(
            engine.transformer_diagnostics(TransformerUnit::T2).drive,
            0.4
        );
        assert_eq!(engine.transformer_trim(TransformerUnit::T3), (0.25, -0.1));
    }

    #[test]
    fn transformer_trims_follow_the_character_control_and_stay_in_range() {
        let mut engine = OrganEngine::new(48_000.0).expect("valid engine");
        assert!(engine.set_transformer_trim(TransformerUnit::T1, -0.5, 1.0));
        assert!(engine.set_transformer(0.2, 0.5));
        let t1 = engine.transformer_diagnostics(TransformerUnit::T1);
        assert_eq!(t1.drive, 0.0);
        assert_eq!(t1.hysteresis, 1.0);
        assert_eq!(
            engine.transformer_diagnostics(TransformerUnit::T2).drive,
            0.2
        );
        assert!(!engine.set_transformer_trim(TransformerUnit::T1, 1.5, 0.0));
        assert!(!engine.set_transformer_trim(TransformerUnit::T1, 0.0, f32::NAN));
        assert_eq!(engine.transformer_trim(TransformerUnit::T1), (-0.5, 1.0));
    }

    #[test]
    fn an_output_transformer_trim_changes_only_the_output_stage() {
        let mut shared = OrganEngine::new(48_000.0).expect("valid engine");
        let mut trimmed = OrganEngine::new(48_000.0).expect("valid engine");
        for engine in [&mut shared, &mut trimmed] {
            assert!(engine.set_transformer(0.4, 0.3));
            engine.set_scanner_manuals(false, false);
            assert!(engine.note_on(72, 1.0));
        }
        assert!(trimmed.set_transformer_trim(TransformerUnit::T3, 0.4, 0.0));

        let mut difference = 0.0;
        for _ in 0..4096 {
            let [left, _] = shared.next_sample();
            let [trimmed_left, _] = trimmed.next_sample();
            difference += (left - trimmed_left).abs();
        }
        assert!(difference > 0.01);
        assert_eq!(
            shared.transformer_diagnostics(TransformerUnit::T2).drive,
            trimmed.transformer_diagnostics(TransformerUnit::T2).drive
        );
    }

    #[test]
    fn t3_receives_the_summed_console_output() {
        let mut engine = OrganEngine::new(48_000.0).expect("valid engine");
        assert!(engine.note_on(60, 1.0));
        for _ in 0..4096 {
            engine.next_sample();
        }
        assert!(engine.output_transformer.diagnostics().magnetization.abs() > 1.0e-6);
        engine.reset();
        assert_eq!(engine.output_transformer.diagnostics().magnetization, 0.0);
    }
}

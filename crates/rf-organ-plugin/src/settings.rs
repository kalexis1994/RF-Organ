// SPDX-License-Identifier: GPL-2.0-or-later
use rf_organ_dsp::{
    AMP_DRIVE_DEFAULT, ConsoleStage, DRAWBAR_COUNT, DRUM_MIC_SPACING_DEFAULT_M,
    DRUM_RADIUS_DEFAULT_M, DRUM_RADIUS_RANGE_M, HORN_MIC_DISTANCE_DEFAULT_M,
    HORN_MIC_SIDES_DEFAULT, HORN_RADIUS_DEFAULT_M, HORN_RADIUS_RANGE_M, LEAKAGE_BOOST_DEFAULT,
    LEVEL_RANGE_DB, LEVEL_SILENT_DB, MIC_DISTANCE_DEFAULT_M, MIC_DISTANCE_RANGE_M,
    MIC_OFFSET_MAX_M, MIC_PATTERN_DEFAULT, MIC_SPACING_DEFAULT_M, MIC_SPACING_MAX_M,
    MainsFrequency, MicrophoneArray, MicrophonePair, MicrophoneType, OrganEngine, OrganPart,
    PEDAL_DRAWBAR_COUNT, PercussionDecay, PercussionHarmonic, PercussionVolume, Registration,
    RotaryMode, STAGE_CHARACTER_DEFAULT, STAGE_CHARACTER_RANGE, SUB_LEVEL_DEFAULT_DB, ScannerMode,
    StopAngle, TRANSFORMER_ASYMMETRY_DEFAULT, TransformerUnit,
};

use crate::{pedal::SustainPedal, player_sessions};

pub const PARAMETER_COUNT: usize = 101;
/// Per-stage offsets from the shared console character, ordered V4A, V4B, V3B.
pub const CONSOLE_STAGE_TRIM_FIRST: u32 = 69;
/// Bipolar per-transformer calibration trims, ordered T1, T2, T3.
pub const TRANSFORMER_TRIM_FIRST: u32 = 45;
pub const DRAWBAR_FIRST: u32 = 2;
pub const DRAWBAR_LAST: u32 = DRAWBAR_FIRST + DRAWBAR_COUNT as u32 - 1;
pub const LOWER_DRAWBAR_FIRST: u32 = 24;
pub const LOWER_DRAWBAR_LAST: u32 = LOWER_DRAWBAR_FIRST + DRAWBAR_COUNT as u32 - 1;
pub const PEDAL_DRAWBAR_FIRST: u32 = 33;
/// The A# adjust key's group, which the service manual calls the left hand
/// group of the pair. It arrives after everything already recorded, so the
/// indices the B group has keep their meaning.
pub const ADJUST_A_DRAWBAR_FIRST: u32 = 75;
pub const ADJUST_A_DRAWBAR_LAST: u32 = ADJUST_A_DRAWBAR_FIRST + DRAWBAR_COUNT as u32 - 1;
pub const LOWER_ADJUST_A_DRAWBAR_FIRST: u32 = 84;
pub const LOWER_ADJUST_A_DRAWBAR_LAST: u32 =
    LOWER_ADJUST_A_DRAWBAR_FIRST + DRAWBAR_COUNT as u32 - 1;
pub const REGISTRATION: u32 = 93;
pub const LOWER_REGISTRATION: u32 = 94;
/// How hard the console drives the rotary cabinet's amplifier.
pub const ROTARY_DRIVE: u32 = 95;
/// The drum's pair's capsule; parameter 59 is the horn's.
pub const DRUM_MICROPHONE_TYPE: u32 = 96;
/// What the sustain pedal does to the cabinet's speed.
pub const SUSTAIN_PEDAL: u32 = 97;
const WALL_MOTION: u32 = 98;
const SCANNER_BLOOM: u32 = 99;
const ENSEMBLE_MIX: u32 = 100;
pub const PEDAL_DRAWBAR_LAST: u32 = PEDAL_DRAWBAR_FIRST + PEDAL_DRAWBAR_COUNT as u32 - 1;
pub const ROTARY_MODE: u32 = 16;
pub const SCANNER_MODE: u32 = 19;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub output_level: f64,
    pub expression: f64,
    /// The B adjust key's group, and the key a B-3 is played on: the
    /// percussion is "available only on the upper manual and only when the
    /// 'B' preset key is depressed".
    pub drawbars_b: [u8; DRAWBAR_COUNT],
    /// The A# adjust key's group, which is the left hand one of the pair.
    pub drawbars_a: [u8; DRAWBAR_COUNT],
    /// Which reverse-colour key is locked down on this manual.
    pub registration: Registration,
    pub contact_spread: f64,
    pub contact_bounce: f64,
    /// Hammond's documented per-contact delay, as a fraction of its published
    /// 725.6 ms ceiling.
    pub contact_delay: f64,
    /// How abruptly the contacts arrive, which is the click and the attack
    /// together, as Hammond's own control has them.
    pub key_click: f64,
    pub leakage: f64,
    /// How far the resiliently coupled drive is allowed to stray from its
    /// nominal speed.
    pub drive_wobble: f64,
    /// How fast the leakage grows as more keys go down.
    pub leakage_boost: f64,
    /// How lopsided the preamplifier's three stages are, together, and how
    /// each of them sits against that.
    pub console_stage_character: f64,
    pub console_stage_trims: [f64; 3],
    pub transformer_drive: f64,
    pub transformer_hysteresis: f64,
    /// How lopsided the transformer cores are, which is what gives them a
    /// second-order product at all.
    pub transformer_asymmetry: f64,
    pub rotary_mode: RotaryMode,
    pub rotary_mix: f64,
    pub rotary_acceleration: f64,
    pub scanner_mode: ScannerMode,
    pub percussion_enabled: bool,
    pub percussion_harmonic: PercussionHarmonic,
    pub percussion_volume: PercussionVolume,
    pub percussion_decay: PercussionDecay,
    pub lower_drawbars_b: [u8; DRAWBAR_COUNT],
    pub lower_drawbars_a: [u8; DRAWBAR_COUNT],
    pub lower_registration: Registration,
    pub pedal_drawbars: [u8; PEDAL_DRAWBAR_COUNT],
    pub upper_scanner: bool,
    pub lower_scanner: bool,
    pub console_drive: f64,
    pub console_bass: f64,
    pub console_treble: f64,
    pub expression_character: f64,
    /// Microphone placement in metres, as a tape measure would give it.
    pub rotary_horn_mic_distance: f64,
    pub rotary_horn_mic_spacing: f64,
    pub rotary_horn_mic_offset: f64,
    /// Hammond's "Side": the pair goes beyond the cabinet's flanks instead of
    /// standing in front of it.
    pub rotary_horn_mic_sides: bool,
    pub rotary_drum_mic_distance: f64,
    pub rotary_drum_mic_spacing: f64,
    pub rotary_drum_mic_offset: f64,
    pub rotary_drum_mic_sides: bool,
    /// Omnidirectional at zero, cardioid at a half, figure of eight at one.
    pub rotary_mic_pattern: f64,
    /// The radius each rotor's mouth turns at, in metres. Undocumented, so it
    /// is a control; see `THIRD_PARTY_NOTICES.md`.
    pub rotary_horn_radius: f64,
    pub rotary_drum_radius: f64,
    /// Where each rotor comes to rest, in degrees, with one step past the end
    /// of the circle standing for a random angle, as Hammond encodes it.
    pub rotary_horn_stop_angle: f64,
    pub rotary_drum_stop_angle: f64,
    /// The supply the cabinet's motors run from, which is what its rated
    /// speeds are rated against.
    pub rotary_mains: MainsFrequency,
    /// The woofer's own unmodulated bass, in decibels, and which capsule the
    /// pair is.
    pub rotary_sub_level: f64,
    pub rotary_microphone_type: MicrophoneType,
    pub rotary_reflections: f64,
    /// The horn's and the drum's microphone volumes, in decibels.
    pub rotary_horn_level: f64,
    pub rotary_drum_level: f64,
    pub transformer_trims: [[f64; 2]; 3],
    pub wall_motion: f64,
    pub scanner_bloom: f64,
    pub ensemble_mix: f64,
    /// How hard the console drives the cabinet's amplifier: at the middle an
    /// 888 chord at full expression reaches the edge of breakup.
    pub rotary_drive: f64,
    /// The drum's pair's capsule; `rotary_microphone_type` is the horn's.
    pub rotary_drum_microphone_type: MicrophoneType,
    /// What the sustain pedal does: the console has no sustain, so it is
    /// the cabinet's speed switch.
    pub sustain_pedal: SustainPedal,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            output_level: 0.72,
            expression: 1.0,
            drawbars_b: [8, 8, 8, 0, 0, 0, 0, 0, 0],
            drawbars_a: [8, 8, 8, 0, 0, 0, 0, 0, 0],
            registration: Registration::AdjustB,
            contact_spread: 0.55,
            contact_bounce: 0.45,
            contact_delay: 0.0,
            key_click: 1.0,
            leakage: 0.2,
            drive_wobble: 1.0,
            leakage_boost: LEAKAGE_BOOST_DEFAULT as f64,
            console_stage_character: STAGE_CHARACTER_DEFAULT as f64,
            console_stage_trims: [0.0; 3],
            transformer_drive: 0.38,
            transformer_hysteresis: 0.32,
            transformer_asymmetry: TRANSFORMER_ASYMMETRY_DEFAULT as f64,
            rotary_mode: RotaryMode::Off,
            rotary_mix: 0.82,
            rotary_acceleration: 0.5,
            scanner_mode: ScannerMode::Off,
            percussion_enabled: false,
            percussion_harmonic: PercussionHarmonic::Third,
            percussion_volume: PercussionVolume::Normal,
            percussion_decay: PercussionDecay::Fast,
            lower_drawbars_b: [8, 8, 8, 0, 0, 0, 0, 0, 0],
            lower_drawbars_a: [8, 8, 8, 0, 0, 0, 0, 0, 0],
            lower_registration: Registration::AdjustB,
            pedal_drawbars: [8, 0],
            upper_scanner: true,
            lower_scanner: false,
            console_drive: 0.32,
            console_bass: 0.0,
            console_treble: 0.0,
            expression_character: 0.55,
            rotary_horn_mic_distance: HORN_MIC_DISTANCE_DEFAULT_M as f64,
            rotary_horn_mic_spacing: MIC_SPACING_DEFAULT_M as f64,
            rotary_horn_mic_offset: 0.0,
            rotary_horn_mic_sides: HORN_MIC_SIDES_DEFAULT,
            rotary_drum_mic_distance: MIC_DISTANCE_DEFAULT_M as f64,
            rotary_drum_mic_spacing: DRUM_MIC_SPACING_DEFAULT_M as f64,
            rotary_drum_mic_offset: 0.0,
            rotary_drum_mic_sides: false,
            rotary_mic_pattern: MIC_PATTERN_DEFAULT as f64,
            rotary_horn_radius: HORN_RADIUS_DEFAULT_M as f64,
            rotary_drum_radius: DRUM_RADIUS_DEFAULT_M as f64,
            rotary_horn_stop_angle: 0.0,
            rotary_drum_stop_angle: 0.0,
            rotary_mains: MainsFrequency::Sixty,
            rotary_sub_level: SUB_LEVEL_DEFAULT_DB as f64,
            rotary_microphone_type: MicrophoneType::Condenser,
            rotary_reflections: 0.22,
            rotary_horn_level: 0.0,
            rotary_drum_level: 0.0,
            transformer_trims: [[0.0; 2]; 3],
            wall_motion: 0.0,
            scanner_bloom: 0.0,
            ensemble_mix: 0.0,
            rotary_drive: AMP_DRIVE_DEFAULT as f64,
            rotary_drum_microphone_type: MicrophoneType::Dynamic,
            sustain_pedal: SustainPedal::Alternate,
        }
    }
}

impl Settings {
    pub fn valid(self) -> bool {
        finite_range(self.output_level, 0.0, 1.5)
            && unit(self.expression)
            && self.drawbars_b.iter().all(|position| *position <= 8)
            && self.drawbars_a.iter().all(|position| *position <= 8)
            && self.lower_drawbars_b.iter().all(|position| *position <= 8)
            && self.lower_drawbars_a.iter().all(|position| *position <= 8)
            && self.pedal_drawbars.iter().all(|position| *position <= 8)
            && unit(self.contact_spread)
            && unit(self.contact_bounce)
            && unit(self.contact_delay)
            && unit(self.key_click)
            && unit(self.leakage)
            && unit(self.drive_wobble)
            && unit(self.leakage_boost)
            && finite_range(
                self.console_stage_character,
                f64::from(STAGE_CHARACTER_RANGE.0),
                f64::from(STAGE_CHARACTER_RANGE.1),
            )
            && self.console_stage_trims.iter().all(|trim| bipolar(*trim))
            && unit(self.transformer_drive)
            && unit(self.transformer_hysteresis)
            && unit(self.transformer_asymmetry)
            && unit(self.rotary_mix)
            && unit(self.rotary_acceleration)
            && unit(self.console_drive)
            && bipolar(self.console_bass)
            && bipolar(self.console_treble)
            && unit(self.expression_character)
            && placement(
                self.rotary_horn_mic_distance,
                self.rotary_horn_mic_spacing,
                self.rotary_horn_mic_offset,
            )
            && placement(
                self.rotary_drum_mic_distance,
                self.rotary_drum_mic_spacing,
                self.rotary_drum_mic_offset,
            )
            && unit(self.rotary_mic_pattern)
            && finite_range(
                self.rotary_horn_radius,
                HORN_RADIUS_RANGE_M.0 as f64,
                HORN_RADIUS_RANGE_M.1 as f64,
            )
            && finite_range(
                self.rotary_drum_radius,
                DRUM_RADIUS_RANGE_M.0 as f64,
                DRUM_RADIUS_RANGE_M.1 as f64,
            )
            && finite_range(self.rotary_horn_stop_angle, 0.0, 360.0)
            && finite_range(self.rotary_drum_stop_angle, 0.0, 360.0)
            && level(self.rotary_sub_level)
            && unit(self.rotary_reflections)
            && unit(self.wall_motion)
            && unit(self.scanner_bloom)
            && unit(self.ensemble_mix)
            && unit(self.rotary_drive)
            && level(self.rotary_horn_level)
            && level(self.rotary_drum_level)
            && self
                .transformer_trims
                .iter()
                .flatten()
                .all(|trim| bipolar(*trim))
    }

    pub fn parameter(self, index: u32) -> Option<f64> {
        Some(match index {
            0 => self.output_level,
            1 => self.expression,
            DRAWBAR_FIRST..=DRAWBAR_LAST => {
                f64::from(self.drawbars_b[(index - DRAWBAR_FIRST) as usize])
            }
            11 => self.contact_spread,
            12 => self.contact_bounce,
            13 => self.leakage,
            14 => self.transformer_drive,
            15 => self.transformer_hysteresis,
            ROTARY_MODE => f64::from(self.rotary_mode as u8),
            17 => self.rotary_mix,
            18 => self.rotary_acceleration,
            SCANNER_MODE => f64::from(self.scanner_mode as u8),
            20 => {
                if self.percussion_enabled {
                    1.0
                } else {
                    0.0
                }
            }
            21 => f64::from(self.percussion_harmonic as u8),
            22 => f64::from(self.percussion_volume as u8),
            23 => f64::from(self.percussion_decay as u8),
            LOWER_DRAWBAR_FIRST..=LOWER_DRAWBAR_LAST => {
                f64::from(self.lower_drawbars_b[(index - LOWER_DRAWBAR_FIRST) as usize])
            }
            PEDAL_DRAWBAR_FIRST..=PEDAL_DRAWBAR_LAST => {
                f64::from(self.pedal_drawbars[(index - PEDAL_DRAWBAR_FIRST) as usize])
            }
            35 => bool_value(self.upper_scanner),
            36 => bool_value(self.lower_scanner),
            37 => self.console_drive,
            38 => self.console_bass,
            39 => self.console_treble,
            40 => self.expression_character,
            41 => self.rotary_horn_mic_distance,
            42 => self.rotary_horn_mic_spacing,
            43 => self.rotary_reflections,
            44 => self.rotary_horn_level,
            45..=50 => {
                let trim = (index - TRANSFORMER_TRIM_FIRST) as usize;
                self.transformer_trims[trim / 2][trim % 2]
            }
            51 => self.rotary_horn_mic_offset,
            61 => self.rotary_drum_mic_distance,
            62 => self.rotary_drum_mic_spacing,
            63 => self.rotary_drum_mic_offset,
            64 => bool_value(self.rotary_horn_mic_sides),
            65 => bool_value(self.rotary_drum_mic_sides),
            66 => self.drive_wobble,
            67 => self.leakage_boost,
            68 => self.console_stage_character,
            69..=71 => self.console_stage_trims[(index - CONSOLE_STAGE_TRIM_FIRST) as usize],
            72 => self.contact_delay,
            73 => self.transformer_asymmetry,
            74 => self.key_click,
            ADJUST_A_DRAWBAR_FIRST..=ADJUST_A_DRAWBAR_LAST => {
                f64::from(self.drawbars_a[(index - ADJUST_A_DRAWBAR_FIRST) as usize])
            }
            LOWER_ADJUST_A_DRAWBAR_FIRST..=LOWER_ADJUST_A_DRAWBAR_LAST => {
                f64::from(self.lower_drawbars_a[(index - LOWER_ADJUST_A_DRAWBAR_FIRST) as usize])
            }
            REGISTRATION => f64::from(self.registration.index()),
            LOWER_REGISTRATION => f64::from(self.lower_registration.index()),
            WALL_MOTION => self.wall_motion,
            SCANNER_BLOOM => self.scanner_bloom,
            ENSEMBLE_MIX => self.ensemble_mix,
            ROTARY_DRIVE => self.rotary_drive,
            DRUM_MICROPHONE_TYPE => f64::from(self.rotary_drum_microphone_type as u8),
            SUSTAIN_PEDAL => f64::from(self.sustain_pedal as u8),
            52 => self.rotary_mic_pattern,
            53 => self.rotary_horn_radius,
            54 => self.rotary_drum_radius,
            55 => self.rotary_horn_stop_angle,
            56 => self.rotary_drum_stop_angle,
            57 => f64::from(self.rotary_mains as u8),
            58 => self.rotary_sub_level,
            60 => self.rotary_drum_level,
            59 => f64::from(self.rotary_microphone_type as u8),
            _ => return None,
        })
    }

    pub fn with_parameter(mut self, index: u32, value: f64) -> Option<Self> {
        if !value.is_finite() {
            return None;
        }
        match index {
            0 => self.output_level = value,
            1 => self.expression = value,
            DRAWBAR_FIRST..=DRAWBAR_LAST
                if value.fract() == 0.0 && (0.0..=8.0).contains(&value) =>
            {
                self.drawbars_b[(index - DRAWBAR_FIRST) as usize] = value as u8;
            }
            11 => self.contact_spread = value,
            12 => self.contact_bounce = value,
            13 => self.leakage = value,
            14 => self.transformer_drive = value,
            15 => self.transformer_hysteresis = value,
            ROTARY_MODE if value.fract() == 0.0 => {
                self.rotary_mode = RotaryMode::from_index(value as u8)?;
            }
            17 => self.rotary_mix = value,
            18 => self.rotary_acceleration = value,
            SCANNER_MODE if value.fract() == 0.0 => {
                self.scanner_mode = ScannerMode::from_index(value as u8)?;
            }
            20 if value == 0.0 || value == 1.0 => self.percussion_enabled = value == 1.0,
            21 if value.fract() == 0.0 => {
                self.percussion_harmonic = PercussionHarmonic::from_index(value as u8)?;
            }
            22 if value.fract() == 0.0 => {
                self.percussion_volume = PercussionVolume::from_index(value as u8)?;
            }
            23 if value.fract() == 0.0 => {
                self.percussion_decay = PercussionDecay::from_index(value as u8)?;
            }
            LOWER_DRAWBAR_FIRST..=LOWER_DRAWBAR_LAST
                if value.fract() == 0.0 && (0.0..=8.0).contains(&value) =>
            {
                self.lower_drawbars_b[(index - LOWER_DRAWBAR_FIRST) as usize] = value as u8;
            }
            PEDAL_DRAWBAR_FIRST..=PEDAL_DRAWBAR_LAST
                if value.fract() == 0.0 && (0.0..=8.0).contains(&value) =>
            {
                self.pedal_drawbars[(index - PEDAL_DRAWBAR_FIRST) as usize] = value as u8;
            }
            35 if value == 0.0 || value == 1.0 => self.upper_scanner = value == 1.0,
            36 if value == 0.0 || value == 1.0 => self.lower_scanner = value == 1.0,
            37 => self.console_drive = value,
            38 => self.console_bass = value,
            39 => self.console_treble = value,
            40 => self.expression_character = value,
            41 => self.rotary_horn_mic_distance = value,
            42 => self.rotary_horn_mic_spacing = value,
            43 => self.rotary_reflections = value,
            WALL_MOTION => self.wall_motion = value,
            SCANNER_BLOOM => self.scanner_bloom = value,
            ENSEMBLE_MIX => self.ensemble_mix = value,
            ROTARY_DRIVE => self.rotary_drive = value,
            DRUM_MICROPHONE_TYPE if value.fract() == 0.0 => {
                self.rotary_drum_microphone_type = MicrophoneType::from_index(value as u8)?;
            }
            SUSTAIN_PEDAL if value.fract() == 0.0 => {
                self.sustain_pedal = SustainPedal::from_index(value as u8)?;
            }
            44 => self.rotary_horn_level = value,
            45..=50 => {
                let trim = (index - TRANSFORMER_TRIM_FIRST) as usize;
                self.transformer_trims[trim / 2][trim % 2] = value;
            }
            51 => self.rotary_horn_mic_offset = value,
            61 => self.rotary_drum_mic_distance = value,
            62 => self.rotary_drum_mic_spacing = value,
            63 => self.rotary_drum_mic_offset = value,
            64 if value == 0.0 || value == 1.0 => self.rotary_horn_mic_sides = value == 1.0,
            65 if value == 0.0 || value == 1.0 => self.rotary_drum_mic_sides = value == 1.0,
            66 => self.drive_wobble = value,
            67 => self.leakage_boost = value,
            68 => self.console_stage_character = value,
            69..=71 => {
                self.console_stage_trims[(index - CONSOLE_STAGE_TRIM_FIRST) as usize] = value;
            }
            72 => self.contact_delay = value,
            73 => self.transformer_asymmetry = value,
            74 => self.key_click = value,
            ADJUST_A_DRAWBAR_FIRST..=ADJUST_A_DRAWBAR_LAST
                if value.fract() == 0.0 && (0.0..=8.0).contains(&value) =>
            {
                self.drawbars_a[(index - ADJUST_A_DRAWBAR_FIRST) as usize] = value as u8;
            }
            LOWER_ADJUST_A_DRAWBAR_FIRST..=LOWER_ADJUST_A_DRAWBAR_LAST
                if value.fract() == 0.0 && (0.0..=8.0).contains(&value) =>
            {
                self.lower_drawbars_a[(index - LOWER_ADJUST_A_DRAWBAR_FIRST) as usize] =
                    value as u8;
            }
            REGISTRATION if value.fract() == 0.0 => {
                self.registration = Registration::from_index(value as u8)?;
            }
            LOWER_REGISTRATION if value.fract() == 0.0 => {
                self.lower_registration = Registration::from_index(value as u8)?;
            }
            52 => self.rotary_mic_pattern = value,
            53 => self.rotary_horn_radius = value,
            54 => self.rotary_drum_radius = value,
            55 => self.rotary_horn_stop_angle = value,
            56 => self.rotary_drum_stop_angle = value,
            57 if value.fract() == 0.0 => {
                self.rotary_mains = MainsFrequency::from_index(value as u8)?;
            }
            58 => self.rotary_sub_level = value,
            60 => self.rotary_drum_level = value,
            59 if value.fract() == 0.0 => {
                self.rotary_microphone_type = MicrophoneType::from_index(value as u8)?;
            }
            _ => return None,
        }
        self.valid().then_some(self)
    }

    /// Puts every setting on the engine, as a program or a restored state
    /// does.
    pub fn apply(self, engine: &mut OrganEngine) {
        debug_assert!(self.valid());
        for group in Group::ALL {
            self.apply_group(group, engine);
        }
    }

    /// Puts on the engine only what one parameter reaches.
    ///
    /// A player moving one drawbar has not asked for the rest of the console
    /// to be set again. Re-applying everything put the expression and the
    /// cabinet speed back to what the parameters said, so a pedal held on
    /// CC 11 or a speed thrown on CC 1 was undone by the next control anyone
    /// touched.
    pub fn apply_parameter(self, index: u32, engine: &mut OrganEngine) {
        debug_assert!(self.valid());
        if let Some(group) = Group::of(index) {
            self.apply_group(group, engine);
        }
    }

    fn apply_group(self, group: Group, engine: &mut OrganEngine) {
        match group {
            Group::OutputLevel => {
                let _ = engine.set_output_level(self.output_level as f32);
            }
            Group::Expression => {
                let _ = engine.set_expression(self.expression as f32);
            }
            Group::ManualDrawbars => {
                for (part, groups) in [
                    (OrganPart::Upper, [self.drawbars_a, self.drawbars_b]),
                    (
                        OrganPart::Lower,
                        [self.lower_drawbars_a, self.lower_drawbars_b],
                    ),
                ] {
                    for (key, group) in [Registration::AdjustA, Registration::AdjustB]
                        .into_iter()
                        .zip(groups)
                    {
                        for (index, position) in group.into_iter().enumerate() {
                            let _ = engine.set_manual_drawbar(part, key, index, position);
                        }
                    }
                }
            }
            Group::Registrations => {
                let _ = engine.set_manual_registration(OrganPart::Upper, self.registration);
                let _ = engine.set_manual_registration(OrganPart::Lower, self.lower_registration);
            }
            Group::PedalDrawbars => {
                for (index, position) in self.pedal_drawbars.into_iter().enumerate() {
                    let _ = engine.set_manual_drawbar(
                        OrganPart::Pedal,
                        Registration::AdjustB,
                        index,
                        position,
                    );
                }
            }
            Group::ContactSpread => {
                let _ = engine.set_contact_spread(self.contact_spread as f32);
            }
            Group::ContactBounce => {
                let _ = engine.set_contact_bounce(self.contact_bounce as f32);
            }
            Group::ContactDelay => {
                let _ = engine.set_contact_delay(self.contact_delay as f32);
            }
            Group::KeyClick => {
                let _ = engine.set_key_click(self.key_click as f32);
            }
            Group::Leakage => {
                let _ = engine.set_leakage(self.leakage as f32);
            }
            Group::DriveWobble => {
                let _ = engine.set_drive_wobble(self.drive_wobble as f32);
            }
            Group::LeakageBoost => {
                let _ = engine.set_leakage_boost(self.leakage_boost as f32);
            }
            Group::ConsoleStages => {
                let _ = engine.set_console_stage_character(self.console_stage_character as f32);
                for (stage, trim) in ConsoleStage::ALL.into_iter().zip(self.console_stage_trims) {
                    let _ = engine.set_console_stage_trim(stage, trim as f32);
                }
            }
            Group::Transformers => {
                let _ = engine.set_transformer(
                    self.transformer_drive as f32,
                    self.transformer_hysteresis as f32,
                );
                let _ = engine.set_transformer_asymmetry(self.transformer_asymmetry as f32);
                for (unit, [drive, hysteresis]) in
                    TransformerUnit::ALL.into_iter().zip(self.transformer_trims)
                {
                    let _ = engine.set_transformer_trim(unit, drive as f32, hysteresis as f32);
                }
            }
            Group::Console => {
                let _ = engine.set_console(
                    self.console_drive as f32,
                    self.console_bass as f32,
                    self.console_treble as f32,
                );
            }
            Group::ExpressionCharacter => {
                let _ = engine.set_expression_character(self.expression_character as f32);
            }
            Group::RotaryMode => engine.set_rotary_mode(self.rotary_mode),
            Group::RotaryMix => {
                let _ = engine.set_rotary_mix(self.rotary_mix as f32);
            }
            Group::RotaryAcceleration => {
                let _ = engine.set_rotary_acceleration(self.rotary_acceleration as f32);
            }
            Group::RotaryCabinet => {
                let _ = engine.set_rotary_cabinet(self.rotary_reflections as f32);
            }
            Group::RotaryLevels => {
                let _ = engine.set_rotary_levels(
                    self.rotary_horn_level as f32,
                    self.rotary_drum_level as f32,
                    self.rotary_sub_level as f32,
                );
            }
            Group::RotaryMicrophones => {
                let _ = engine.set_rotary_microphones(MicrophoneArray {
                    horn: MicrophonePair {
                        distance_m: self.rotary_horn_mic_distance as f32,
                        spacing_m: self.rotary_horn_mic_spacing as f32,
                        offset_m: self.rotary_horn_mic_offset as f32,
                        at_the_sides: self.rotary_horn_mic_sides,
                    },
                    drum: MicrophonePair {
                        distance_m: self.rotary_drum_mic_distance as f32,
                        spacing_m: self.rotary_drum_mic_spacing as f32,
                        offset_m: self.rotary_drum_mic_offset as f32,
                        at_the_sides: self.rotary_drum_mic_sides,
                    },
                    pattern: self.rotary_mic_pattern as f32,
                });
            }
            Group::RotaryRadii => {
                let _ = engine.set_rotary_rotor_radii(
                    self.rotary_horn_radius as f32,
                    self.rotary_drum_radius as f32,
                );
            }
            Group::RotaryStopAngles => {
                if let (Some(horn), Some(drum)) = (
                    StopAngle::from_degrees(self.rotary_horn_stop_angle as f32),
                    StopAngle::from_degrees(self.rotary_drum_stop_angle as f32),
                ) {
                    let _ = engine.set_rotary_stop_angles(horn, drum);
                }
            }
            Group::Mains => engine.set_mains(self.rotary_mains),
            Group::MicrophoneType => {
                engine.set_rotary_microphone_types(
                    self.rotary_microphone_type,
                    self.rotary_drum_microphone_type,
                );
            }
            Group::Scanner => {
                engine.set_scanner_mode(self.scanner_mode);
                engine.set_scanner_manuals(self.upper_scanner, self.lower_scanner);
            }
            Group::Character => {
                let _ = engine.set_rotary_character(
                    self.wall_motion as f32,
                    self.scanner_bloom as f32,
                    self.ensemble_mix as f32,
                );
            }
            Group::RotaryDrive => {
                let _ = engine.set_rotary_drive(self.rotary_drive as f32);
            }
            // The processor reads the pedal; the engine never sees it.
            Group::SustainPedal => {}
            Group::Percussion => {
                engine.set_percussion_enabled(self.percussion_enabled);
                engine.set_percussion_harmonic(self.percussion_harmonic);
                engine.set_percussion_volume(self.percussion_volume);
                engine.set_percussion_decay(self.percussion_decay);
            }
        }
    }
}

/// What one call on the engine sets. Some parameters reach the engine
/// together - the three console controls are one call - so a change to one
/// of them puts the whole group on again, and the rest of the console is left
/// alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    OutputLevel,
    Expression,
    ManualDrawbars,
    Registrations,
    PedalDrawbars,
    ContactSpread,
    ContactBounce,
    ContactDelay,
    KeyClick,
    Leakage,
    DriveWobble,
    LeakageBoost,
    ConsoleStages,
    Transformers,
    Console,
    ExpressionCharacter,
    RotaryMode,
    RotaryMix,
    RotaryAcceleration,
    RotaryCabinet,
    RotaryLevels,
    RotaryMicrophones,
    RotaryRadii,
    RotaryStopAngles,
    Mains,
    MicrophoneType,
    Scanner,
    Percussion,
    RotaryDrive,
    Character,
    SustainPedal,
}

impl Group {
    /// In the order a whole program is put on the engine.
    const ALL: [Self; 31] = [
        Self::OutputLevel,
        Self::Expression,
        Self::ManualDrawbars,
        Self::Registrations,
        Self::PedalDrawbars,
        Self::ContactSpread,
        Self::ContactBounce,
        Self::ContactDelay,
        Self::KeyClick,
        Self::Leakage,
        Self::DriveWobble,
        Self::LeakageBoost,
        Self::ConsoleStages,
        Self::Transformers,
        Self::Console,
        Self::ExpressionCharacter,
        Self::RotaryMode,
        Self::RotaryMix,
        Self::RotaryAcceleration,
        Self::RotaryCabinet,
        Self::RotaryLevels,
        Self::RotaryMicrophones,
        Self::RotaryRadii,
        Self::RotaryStopAngles,
        Self::Mains,
        Self::MicrophoneType,
        Self::Scanner,
        Self::Percussion,
        Self::RotaryDrive,
        Self::Character,
        Self::SustainPedal,
    ];

    const fn of(index: u32) -> Option<Self> {
        Some(match index {
            0 => Self::OutputLevel,
            1 => Self::Expression,
            DRAWBAR_FIRST..=DRAWBAR_LAST
            | LOWER_DRAWBAR_FIRST..=LOWER_DRAWBAR_LAST
            | ADJUST_A_DRAWBAR_FIRST..=ADJUST_A_DRAWBAR_LAST
            | LOWER_ADJUST_A_DRAWBAR_FIRST..=LOWER_ADJUST_A_DRAWBAR_LAST => Self::ManualDrawbars,
            REGISTRATION | LOWER_REGISTRATION => Self::Registrations,
            PEDAL_DRAWBAR_FIRST..=PEDAL_DRAWBAR_LAST => Self::PedalDrawbars,
            11 => Self::ContactSpread,
            12 => Self::ContactBounce,
            72 => Self::ContactDelay,
            74 => Self::KeyClick,
            13 => Self::Leakage,
            66 => Self::DriveWobble,
            67 => Self::LeakageBoost,
            68..=71 => Self::ConsoleStages,
            14 | 15 | 45..=50 | 73 => Self::Transformers,
            37..=39 => Self::Console,
            40 => Self::ExpressionCharacter,
            ROTARY_MODE => Self::RotaryMode,
            17 => Self::RotaryMix,
            18 => Self::RotaryAcceleration,
            43 => Self::RotaryCabinet,
            44 | 58 | 60 => Self::RotaryLevels,
            41 | 42 | 51 | 52 | 61..=65 => Self::RotaryMicrophones,
            53 | 54 => Self::RotaryRadii,
            55 | 56 => Self::RotaryStopAngles,
            57 => Self::Mains,
            59 | DRUM_MICROPHONE_TYPE => Self::MicrophoneType,
            SCANNER_MODE | 35 | 36 => Self::Scanner,
            20..=23 => Self::Percussion,
            ROTARY_DRIVE => Self::RotaryDrive,
            WALL_MOTION | SCANNER_BLOOM | ENSEMBLE_MIX => Self::Character,
            SUSTAIN_PEDAL => Self::SustainPedal,
            _ => return None,
        })
    }
}

/// The programs the plugin ships with, in the order the catalogue lists them.
///
/// The console's own setups come first: a
/// registration with the percussion, vibrato, cabinet and drive that show
/// what the instrument does. Then two banks of ways of playing it, jazz and
/// blues, then gospel and rock, whose registrations are the ones players
/// commonly quote for those styles rather than figures from a document; what
/// surrounds each one is this plugin's arrangement. Next are the tone
/// colours, and their registrations are not invented: they are quoted digit
/// for digit from the published table of drawbar registration patterns for
/// the four families a pipe organ is built from, in the 2-4-3 notation that
/// table uses. The stop names are the pipe organ's own and are centuries
/// older than any tonewheel instrument; the provenance of the figures is in
/// THIRD_PARTY_NOTICES.md, which is where this project keeps trademarks.
///
/// Player Sessions adds four performance registrations. Rotary Space
/// uses one registration throughout so only microphone and reflection
/// settings change when the player switches between scenes.
pub fn presets() -> [(&'static str, &'static str, &'static str, Settings); 42] {
    let [center, front, sides, room, twin_room] = crate::rotary_scenes();
    let straight = Settings::default();
    let third_percussion = |volume| Settings {
        percussion_enabled: true,
        percussion_harmonic: PercussionHarmonic::Third,
        percussion_volume: volume,
        percussion_decay: PercussionDecay::Fast,
        ..straight
    };
    let [
        central_organic,
        central_bloom,
        central_velvet,
        central_ensemble,
        central_fusion,
        central_velvet_ensemble,
        twin_organic,
        twin_bloom,
        twin_velvet,
        twin_ensemble,
        twin_fusion,
        twin_velvet_ensemble,
    ] = crate::character_scenes().map(crate::RotaryScene::program);
    [
        // Console.
        (
            "straight-888",
            "Straight 888",
            "Upper manual, 888 registration and stationary direct output.",
            straight,
        ),
        (
            "chorale-888",
            "Chorale 888",
            "888 registration with C3 scanner chorus through the integrated slow rotary cabinet.",
            Settings {
                rotary_mode: RotaryMode::Chorale,
                scanner_mode: ScannerMode::Chorus3,
                upper_scanner: true,
                rotary_horn_mic_distance: 0.9,
                rotary_horn_mic_spacing: 0.24,
                rotary_horn_mic_sides: false,
                ..straight
            },
        ),
        (
            "percussion-switch",
            "Percussion Switch",
            "The 1' drawbar left out so the percussion tablet swaps the registration.",
            Settings {
                drawbars_b: [8, 8, 8, 0, 0, 0, 0, 0, 8],
                rotary_mode: RotaryMode::Chorale,
                ..third_percussion(PercussionVolume::Normal)
            },
        ),
        (
            "two-registrations",
            "Two Registrations",
            "A flute on the A# adjust key and a full registration on B, to change with a key.",
            Settings {
                drawbars_a: [0, 0, 8, 0, 0, 0, 0, 0, 0],
                drawbars_b: [8, 8, 8, 8, 0, 0, 0, 0, 0],
                lower_drawbars_a: [0, 0, 6, 0, 0, 0, 0, 0, 0],
                lower_drawbars_b: [8, 6, 8, 0, 0, 0, 0, 0, 0],
                rotary_mode: RotaryMode::Chorale,
                ..straight
            },
        ),
        (
            "pedal-bass",
            "Pedal Bass",
            "Pedal clavier forward with a quiet lower manual, for left-hand and feet.",
            Settings {
                drawbars_b: [0, 0, 0, 0, 0, 0, 0, 0, 0],
                lower_drawbars_b: [8, 4, 6, 0, 0, 0, 0, 0, 0],
                pedal_drawbars: [8, 6],
                rotary_mode: RotaryMode::Off,
                leakage: 0.14,
                ..straight
            },
        ),
        // Jazz and blues.
        (
            "jazz-trio",
            "Jazz Trio",
            "88 8000 000 with soft, fast third percussion and no scanner, over a left-hand bass of 80 8000 000 on the lower manual; cabinet slow.",
            Settings {
                lower_drawbars_b: [8, 0, 8, 0, 0, 0, 0, 0, 0],
                pedal_drawbars: [8, 0],
                rotary_mode: RotaryMode::Chorale,
                ..third_percussion(PercussionVolume::Soft)
            },
        ),
        (
            "jazz-comp",
            "Jazz Comp",
            "Hollow comping registration with third-harmonic percussion and slow rotary motion.",
            Settings {
                drawbars_b: [8, 0, 8, 0, 0, 0, 0, 0, 0],
                rotary_mode: RotaryMode::Chorale,
                rotary_horn_mic_distance: 0.5,
                rotary_horn_mic_spacing: 0.28,
                rotary_horn_mic_sides: false,
                ..third_percussion(PercussionVolume::Normal)
            },
        ),
        (
            "lower-comp",
            "Lower Comp",
            "Third percussion on 88 8000 000 for the right hand over soft chords of 00 7600 000 on the lower manual, pedals off for a bass player.",
            Settings {
                lower_drawbars_b: [0, 0, 7, 6, 0, 0, 0, 0, 0],
                pedal_drawbars: [0, 0],
                rotary_mode: RotaryMode::Chorale,
                ..third_percussion(PercussionVolume::Soft)
            },
        ),
        (
            "tremolo-jazz",
            "Tremolo Jazz",
            "The trio registration, 88 8000 000, with normal third percussion, more drive and the cabinet at speed for a climax.",
            Settings {
                rotary_mode: RotaryMode::Tremolo,
                transformer_drive: 0.52,
                console_drive: 0.44,
                rotary_horn_mic_distance: 0.25,
                rotary_horn_mic_spacing: 0.38,
                rotary_horn_mic_sides: false,
                rotary_reflections: 0.16,
                rotary_drum_level: -1.1,
                ..third_percussion(PercussionVolume::Normal)
            },
        ),
        (
            "ballad-chorus",
            "Ballad Chorus",
            "Soft flutes, 00 8600 000, through the C3 chorus with the cabinet stationary, for ballads.",
            Settings {
                drawbars_b: [0, 0, 8, 6, 0, 0, 0, 0, 0],
                lower_drawbars_b: [0, 0, 6, 4, 0, 0, 0, 0, 0],
                scanner_mode: ScannerMode::Chorus3,
                upper_scanner: true,
                lower_scanner: true,
                rotary_mode: RotaryMode::Off,
                output_level: 0.8,
                ..straight
            },
        ),
        (
            "blues-shuffle",
            "Blues Shuffle",
            "88 8800 000 through the C3 chorus with a slow cabinet ready to speed up and a little drive.",
            Settings {
                drawbars_b: [8, 8, 8, 8, 0, 0, 0, 0, 0],
                lower_drawbars_b: [0, 0, 8, 8, 0, 0, 0, 0, 0],
                pedal_drawbars: [8, 4],
                scanner_mode: ScannerMode::Chorus3,
                upper_scanner: true,
                rotary_mode: RotaryMode::Chorale,
                transformer_drive: 0.48,
                console_drive: 0.42,
                ..straight
            },
        ),
        (
            "gritty-blues",
            "Gritty Blues",
            "88 8000 008 with no scanner and the cabinet amplifier pushed into breakup.",
            Settings {
                drawbars_b: [8, 8, 8, 0, 0, 0, 0, 0, 8],
                pedal_drawbars: [8, 4],
                rotary_mode: RotaryMode::Chorale,
                transformer_drive: 0.55,
                console_drive: 0.55,
                rotary_drive: 0.8,
                ..straight
            },
        ),
        // Gospel and rock.
        (
            "gospel-full",
            "Gospel Full",
            "88 8888 000 on both manuals through the C3 chorus, transformer drive and slow rotary motion.",
            Settings {
                drawbars_b: [8, 8, 8, 8, 8, 8, 0, 0, 0],
                rotary_mode: RotaryMode::Chorale,
                transformer_drive: 0.62,
                console_drive: 0.48,
                console_bass: 0.18,
                console_treble: -0.08,
                leakage: 0.28,
                scanner_mode: ScannerMode::Chorus3,
                lower_drawbars_b: [8, 8, 8, 8, 0, 0, 0, 0, 0],
                pedal_drawbars: [8, 8],
                upper_scanner: true,
                lower_scanner: true,
                rotary_horn_mic_distance: 0.45,
                rotary_horn_mic_spacing: 0.32,
                rotary_horn_mic_sides: false,
                rotary_reflections: 0.3,
                rotary_horn_level: -0.7,
                ..straight
            },
        ),
        (
            "full-shout",
            "Full Shout",
            "Every drawbar out on both manuals with fast rotary motion and console drive.",
            Settings {
                drawbars_b: [8, 8, 8, 8, 8, 8, 8, 8, 8],
                lower_drawbars_b: [8, 8, 8, 0, 0, 0, 0, 0, 0],
                pedal_drawbars: [8, 8],
                rotary_mode: RotaryMode::Tremolo,
                transformer_drive: 0.66,
                console_drive: 0.52,
                rotary_horn_mic_distance: 0.22,
                rotary_horn_mic_spacing: 0.36,
                rotary_horn_mic_sides: false,
                rotary_reflections: 0.26,
                ..straight
            },
        ),
        (
            "rock-ballad",
            "Rock Ballad",
            "68 8600 000 through the C3 chorus with a slow cabinet, the sustained organ under a rock ballad.",
            Settings {
                drawbars_b: [6, 8, 8, 6, 0, 0, 0, 0, 0],
                scanner_mode: ScannerMode::Chorus3,
                upper_scanner: true,
                rotary_mode: RotaryMode::Chorale,
                transformer_drive: 0.45,
                ..straight
            },
        ),
        // Tone colours.
        (
            "tibia-8",
            "Tibia 8'",
            "The theatre flute, 00 7030 000 in the 2-4-3 notation, on a stationary cabinet.",
            Settings {
                drawbars_b: [0, 0, 7, 0, 3, 0, 0, 0, 0],
                rotary_mode: RotaryMode::Off,
                output_level: 0.78,
                ..straight
            },
        ),
        (
            "flute-chorus-16",
            "Chorus of Flutes 16'",
            "A flute chorus drawn from the 16', 80 8605 002, with slow cabinet motion.",
            Settings {
                drawbars_b: [8, 0, 8, 6, 0, 5, 0, 0, 2],
                lower_drawbars_b: [8, 0, 6, 4, 0, 0, 0, 0, 0],
                pedal_drawbars: [8, 4],
                rotary_mode: RotaryMode::Chorale,
                rotary_horn_mic_distance: 0.8,
                rotary_horn_mic_sides: false,
                ..straight
            },
        ),
        (
            "open-diapason",
            "Open Diapason 8'",
            "The church voice, 01 8866 430, with the cabinet stationary.",
            Settings {
                drawbars_b: [0, 1, 8, 8, 6, 6, 4, 3, 0],
                lower_drawbars_b: [0, 0, 8, 8, 7, 4, 2, 1, 0],
                pedal_drawbars: [8, 6],
                rotary_mode: RotaryMode::Off,
                console_drive: 0.22,
                ..straight
            },
        ),
        (
            "clarinet-8",
            "Clarinet 8'",
            "The hollow odd-harmonic reed, 00 6070 540.",
            Settings {
                drawbars_b: [0, 0, 6, 0, 7, 0, 5, 4, 0],
                rotary_mode: RotaryMode::Off,
                scanner_mode: ScannerMode::Vibrato2,
                upper_scanner: true,
                ..straight
            },
        ),
        (
            "salicional-8",
            "Salicional 8'",
            "A quiet string, 00 2453 321, through V3 vibrato.",
            Settings {
                drawbars_b: [0, 0, 2, 4, 5, 3, 3, 2, 1],
                rotary_mode: RotaryMode::Off,
                scanner_mode: ScannerMode::Vibrato3,
                upper_scanner: true,
                output_level: 0.82,
                ..straight
            },
        ),
        (
            "vox-humana",
            "Vox Humana 8'",
            "00 4720 123, which is a voice only once the vibrato is in.",
            Settings {
                drawbars_b: [0, 0, 4, 7, 2, 0, 1, 2, 3],
                rotary_mode: RotaryMode::Chorale,
                scanner_mode: ScannerMode::Vibrato3,
                upper_scanner: true,
                output_level: 0.8,
                ..straight
            },
        ),
        // Player Sessions.
        (
            "club-oak",
            "Club Oak",
            "Soft third percussion, a close slow cabinet and a dry edge for short jazz lines.",
            player_sessions::club_oak(),
        ),
        (
            "sunday-lift",
            "Sunday Lift",
            "Upper C3 chorus, open high drawbars and a full cabinet for gospel swells.",
            player_sessions::sunday_lift(),
        ),
        (
            "night-glass",
            "Night Glass",
            "Soft key attacks and C2 chorus on both manuals with a distant slow cabinet.",
            player_sessions::night_glass(),
        ),
        (
            "iron-stack",
            "Iron Stack",
            "A pushed fast cabinet with the top drawbar out and less bass for rock chords.",
            player_sessions::iron_stack(),
        ),
        // Rotary Space.
        center.program(),
        front.program(),
        sides.program(),
        room.program(),
        twin_room.program(),
        // Character Central and Character Twin.
        central_organic,
        central_bloom,
        central_velvet,
        central_ensemble,
        central_fusion,
        twin_organic,
        twin_bloom,
        twin_velvet,
        twin_ensemble,
        twin_fusion,
        // Append the pair so saved program indices from dev.7 remain stable.
        central_velvet_ensemble,
        twin_velvet_ensemble,
    ]
}

/// One of the three microphone volumes: decibels from unity down to silence.
fn level(value: f64) -> bool {
    finite_range(
        value,
        f64::from(LEVEL_SILENT_DB),
        f64::from(LEVEL_RANGE_DB.1),
    )
}

/// One pair of microphones, inside the ranges Hammond publishes for it.
fn placement(distance: f64, spacing: f64, offset: f64) -> bool {
    finite_range(
        distance,
        f64::from(MIC_DISTANCE_RANGE_M.0),
        f64::from(MIC_DISTANCE_RANGE_M.1),
    ) && finite_range(spacing, 0.0, f64::from(MIC_SPACING_MAX_M))
        && finite_range(
            offset,
            -f64::from(MIC_OFFSET_MAX_M),
            f64::from(MIC_OFFSET_MAX_M),
        )
}

fn unit(value: f64) -> bool {
    finite_range(value, 0.0, 1.0)
}

fn finite_range(value: f64, minimum: f64, maximum: f64) -> bool {
    value.is_finite() && (minimum..=maximum).contains(&value)
}

fn bipolar(value: f64) -> bool {
    finite_range(value, -1.0, 1.0)
}

fn bool_value(value: bool) -> f64 {
    if value { 1.0 } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The engine's presets and the catalogue the host reads are two lists of
    /// the same thing, so they have to say the same thing.
    #[test]
    fn the_catalogue_lists_every_preset_the_engine_has() {
        let catalogue = include_str!("../../../package/metadata/presets.json");
        for (id, name, description, _) in presets() {
            assert!(
                catalogue.contains(&format!("\"id\": \"{id}\"")),
                "{id} is missing from the catalogue"
            );
            assert!(
                catalogue.contains(name),
                "{name} is missing from the catalogue"
            );
            assert!(
                catalogue.contains(description),
                "{id} has a different description in the catalogue"
            );
        }
        assert_eq!(catalogue.matches("\"bank\": ").count(), presets().len());
        // The catalogue lists them in the engine's order, bank by bank, so
        // the host shows them the way this file arranges them.
        let mut cursor = 0;
        for (id, ..) in presets() {
            let at = catalogue[cursor..]
                .find(&format!("\"id\": \"{id}\""))
                .unwrap_or_else(|| panic!("{id} is out of order in the catalogue"));
            cursor += at + 1;
        }
    }

    /// A program that makes no sound is the one failure a catalogue of them
    /// can have and still pass every other check: the parameters are in
    /// range, the names are in the manifest, and pressing a key gives
    /// nothing. Each one is played on all three parts, because some are meant
    /// to be quiet on a manual and carried by the pedals.
    /// THIRD_PARTY_NOTICES.md promises that the marks it names are not used
    /// as the name of this product, of any of its modules, of any of its
    /// controls or of any of its presets. That promise lived only in a
    /// document, and the first catalogue written after it was added put one
    /// of those marks into six shipped preset descriptions - so it is a test
    /// now, over everything the package carries to a host.
    ///
    /// Saying which published instrument a model came from is what the
    /// notices are for, and they are not packaged. What a player reads in the
    /// plugin should say what a control does.
    #[test]
    fn nothing_the_package_ships_carries_a_trademark() {
        const MARKS: [&str; 4] = ["Hammond", "Leslie", "Suzuki", "B-3"];
        let shipped = [
            (
                "presets.json",
                include_str!("../../../package/metadata/presets.json"),
            ),
            (
                "parameters.json",
                include_str!("../../../package/metadata/parameters.json"),
            ),
            (
                "runtime.json",
                include_str!("../../../package/metadata/runtime.json"),
            ),
            ("play.html", include_str!("../../../package/web/play.html")),
            ("style.css", include_str!("../../../package/web/style.css")),
            (
                "rackforge-plugin.toml",
                include_str!("../../../package/rackforge-plugin.toml"),
            ),
        ];
        for (name, text) in shipped {
            for mark in MARKS {
                assert!(
                    !text.contains(mark),
                    "{name} ships the {mark} mark, which the notices promise it does not"
                );
            }
        }
        // And the promise itself is still on the page that makes it. The
        // words are matched with the wrapping taken out, so re-flowing a
        // paragraph does not read as breaking a promise.
        let notices = include_str!("../../../THIRD_PARTY_NOTICES.md")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(notices.contains("not used as the name of this product"));
        assert!(notices.contains("of any of its controls or of any of its presets"));
    }

    #[test]
    fn every_program_makes_a_sound() {
        // An engine holds a contact per key per spring and does not fit on a
        // test thread's own stack.
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(|| {
                for (id, _, _, settings) in presets() {
                    let mut engine = OrganEngine::new(48_000.0).expect("engine");
                    settings.apply(&mut engine);
                    assert!(engine.note_on_part(OrganPart::Upper, 60, 1.0));
                    assert!(engine.note_on_part(OrganPart::Lower, 55, 1.0));
                    assert!(engine.note_on_part(OrganPart::Pedal, 36, 1.0));
                    let mut peak = 0.0_f32;
                    for _ in 0..4_800 {
                        let frame = engine.next_sample();
                        peak = peak.max(frame[0].abs()).max(frame[1].abs());
                    }
                    assert!(peak > 1.0e-3, "{id} made no sound: peak {peak}");
                    assert!(peak.is_finite(), "{id} came out unbounded");
                }
            })
            .expect("thread")
            .join()
            .expect("the programs all sound");
    }

    #[test]
    fn every_parameter_reaches_the_engine_through_a_group() {
        for index in 0..PARAMETER_COUNT as u32 {
            assert!(Group::of(index).is_some(), "parameter {index} has no group");
        }
        assert_eq!(Group::of(PARAMETER_COUNT as u32), None);
    }

    /// Setting one parameter has to leave the engine exactly where setting
    /// all of them would have, or a program loaded and a control moved would
    /// sound different from the same values arrived at the other way.
    #[test]
    fn one_parameter_lands_where_the_whole_program_would() {
        const CANDIDATES: [f64; 11] = [0.0, 1.0, 0.5, 0.25, 0.15, 2.0, 3.0, -0.5, -6.0, 90.0, 8.0];
        const FRAMES: usize = 960;
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(|| {
                let (_, _, _, base) = presets()
                    .into_iter()
                    .find(|preset| preset.0 == "gospel-full")
                    .expect("program");
                for index in 0..PARAMETER_COUNT as u32 {
                    let changed = CANDIDATES
                        .into_iter()
                        .filter_map(|value| base.with_parameter(index, value))
                        .find(|changed| *changed != base)
                        .unwrap_or_else(|| panic!("no other value for parameter {index}"));
                    let render = |apply: &dyn Fn(&mut OrganEngine)| {
                        let mut engine = OrganEngine::new(48_000.0).expect("engine");
                        base.apply(&mut engine);
                        assert!(engine.note_on_part(OrganPart::Upper, 60, 1.0));
                        assert!(engine.note_on_part(OrganPart::Pedal, 36, 1.0));
                        let mut frames = Vec::with_capacity(2 * FRAMES);
                        for _ in 0..FRAMES {
                            frames.push(engine.next_sample());
                        }
                        apply(&mut engine);
                        for _ in 0..FRAMES {
                            frames.push(engine.next_sample());
                        }
                        frames
                    };
                    let whole = render(&|engine| changed.apply(engine));
                    let one = render(&|engine| changed.apply_parameter(index, engine));
                    assert!(
                        whole == one,
                        "parameter {index} lands somewhere else on its own"
                    );
                }
            })
            .expect("thread")
            .join()
            .expect("every parameter lands where the program would");
    }

    #[test]
    fn presets_are_valid_and_round_trip_parameters() {
        for (id, _, _, settings) in presets() {
            assert!(settings.valid(), "{id}");
            for index in 0..PARAMETER_COUNT as u32 {
                let value = settings.parameter(index).expect("parameter exists");
                assert_eq!(settings.with_parameter(index, value), Some(settings));
            }
        }
    }
}

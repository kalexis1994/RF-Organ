// SPDX-License-Identifier: GPL-2.0-or-later

use core::f32::consts::TAU;

use crate::model::{Knob, Model};

pub(crate) const EXPRESSION_SECTION_CAPACITANCE_PF: f32 = 60.0;
pub(crate) const EXPRESSION_GRID_RESISTANCE_OHM: f32 = 15_000_000.0;
pub(crate) const EXPRESSION_LOW_HZ: f32 =
    1.0 / (TAU * EXPRESSION_GRID_RESISTANCE_OHM * EXPRESSION_SECTION_CAPACITANCE_PF * 1.0e-12);
// Endpoint fit to the heel/toe ratio of B-3 #74763, Fig. 174.
// Gains are slopes per unit of expression character. At the factory
// setting (0.55) they give 0.525, 0.00858 and 0.02695 at the three
// asymptotes. None of these is an individual component measurement.
pub(crate) const HEEL_POLE_HZ: f32 = 54.0;
pub(crate) const HEEL_BASS_GAIN: f32 = 0.955;
pub(crate) const HEEL_MID_GAIN: f32 = 0.0156;
pub(crate) const HEEL_TREBLE_GAIN: f32 = 0.049;
pub(crate) const EXPRESSION_HIGH_HZ: f32 = 8_300.0;
/// How much of the pedal's attenuation the low and the high band are spared
/// at full expression character, against the middle band's. Provisional: the
/// transfer between the moving and fixed plates is a calibration target.
pub(crate) const EXPRESSION_LOW_SHARE: f32 = 0.72;
pub(crate) const EXPRESSION_HIGH_SHARE: f32 = 0.48;
/// How long the swell takes to follow the pedal, as a one-pole time constant.
/// Provisional: it stands for the pedal's mechanical travel.
pub(crate) const EXPRESSION_SLEW_S: f32 = 0.008;
pub(crate) const TONE_CONTROL_HZ: f32 = 200.0;
/// Corner of the bass trim's shelf. Provisional.
pub(crate) const BASS_SHELF_HZ: f32 = 310.0;
/// How asymmetric each single-ended stage is. The stages differ in operating
/// point, so they differ here; all three values are provisional and the
/// laboratory reports the harmonic structure they produce.
///
/// They are scaled together by a character, the same arrangement the matching
/// transformers use: what a bench can measure from outside the preamplifier is
/// how asymmetric the chain is, not how the three stages divide it between
/// them. Telling them apart needs an injection at each stage, and until there
/// is one the ratios between these three stay where they are and only their
/// common size moves.
pub(crate) const V4A_ASYMMETRY: f32 = 0.45;
pub(crate) const V4B_ASYMMETRY: f32 = 0.30;
pub(crate) const V3B_ASYMMETRY: f32 = 0.22;
/// How the drive control divides between the three stages. Provisional, for
/// the same reason the asymmetries are: from outside the preamplifier only the
/// chain is visible.
pub(crate) const V4A_DRIVE_SHARE: f32 = 0.45;
pub(crate) const V4B_DRIVE_SHARE: f32 = 0.35;
pub(crate) const V3B_DRIVE_SHARE: f32 = 0.20;
/// How hard a stage's drive pushes the signal into its curve, and the make-up
/// gain that keeps a driven stage near its clean level. Provisional.
pub(crate) const STAGE_DRIVE_GAIN: f32 = 7.0;
pub(crate) const STAGE_MAKEUP: f32 = 3.2;
/// Corner at which the coupling capacitors after V3B take off the bias the
/// asymmetric stages leave. Provisional: the capacitor values are not
/// legible in the available scan.
pub(crate) const DC_BLOCK_HZ: f32 = 18.0;
// Additional A-to-G roll-off at full swell. These poles approximate
// the measured chain as a whole. Their placement after V3B is provisional.
pub(crate) const CONSOLE_RUMBLE_HZ: f32 = 45.0;
pub(crate) const CONSOLE_ROLLOFF_HZ: f32 = 12_500.0;
/// A small direct branch keeps a nonzero response at Nyquist. The
/// treble beyond the last organ partial is poorly constrained by Fig. 174.
pub(crate) const CONSOLE_TREBLE_LIMIT: f32 = 0.10;
/// The range that character may take, with one meaning the values above.
pub const STAGE_CHARACTER_RANGE: (f32, f32) = (0.0, 3.0);
pub const STAGE_CHARACTER_DEFAULT: f32 = 1.0;

/// One of the preamplifier's three single-ended stages.
///
/// They are named here so that a bench can be asked about one of them at a
/// time. A probe at a stage's grid and another at its plate sees that stage
/// alone, which is the only way to learn how the three divide the chain's
/// asymmetry between them; a tone into the input and a reading at the output
/// passes through all three and comes out once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ConsoleStage {
    V4A = 0,
    V4B = 1,
    V3B = 2,
}

impl ConsoleStage {
    pub const ALL: [Self; 3] = [Self::V4A, Self::V4B, Self::V3B];

    pub const fn from_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::V4A),
            1 => Some(Self::V4B),
            2 => Some(Self::V3B),
            _ => None,
        }
    }

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::V4A => "v4a",
            Self::V4B => "v4b",
            Self::V3B => "v3b",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConsoleElectronicsDiagnostics {
    pub expression: f32,
    pub section_capacitance_pf: f32,
    pub low_corner_hz: f32,
    pub tone_control: f32,
    pub tone_corner_hz: f32,
}

/// Reduced console preamplifier and swell-pedal model. The topology is kept
/// separate from the generator and rotary cabinet so measured coefficients can
/// replace these provisional values without changing the instrument contract.
pub struct ConsoleElectronics {
    sample_rate: f32,
    drive: f32,
    stage_character: f32,
    /// Per-stage offsets from that shared character, in the order of
    /// [`ConsoleStage::ALL`]. Zero leaves a stage where the character puts it.
    stage_trims: [f32; 3],
    bass_trim: f32,
    tone_control: f32,
    expression_character: f32,
    expression_state: f32,
    swell: SwellNetwork,
    bass_state: f32,
    tone_state: f32,
    rumble: TrapezoidalPole,
    rolloff: TrapezoidalPole,
    treble_limit: f32,
    dc_input: f32,
    dc_output: f32,
    asymmetries: [f32; 3],
    drive_shares: [f32; 3],
    stage_drive_gain: f32,
    stage_makeup: f32,
    expression_low_share: f32,
    expression_high_share: f32,
    expression_slew_s: f32,
    bass_shelf_hz: f32,
    dc_block_hz: f32,
}

impl ConsoleElectronics {
    pub fn new(sample_rate: f32) -> Self {
        Self::with_model(sample_rate, &Model::BASELINE)
    }

    pub fn with_model(sample_rate: f32, model: &Model) -> Self {
        Self {
            sample_rate,
            drive: 0.32,
            stage_character: STAGE_CHARACTER_DEFAULT,
            stage_trims: [0.0; 3],
            bass_trim: 0.0,
            tone_control: 0.0,
            expression_character: 0.55,
            expression_state: 1.0,
            swell: SwellNetwork::new(sample_rate, model),
            bass_state: 0.0,
            tone_state: 0.0,
            rumble: TrapezoidalPole::new(model[Knob::ConsoleRumbleHz], sample_rate),
            rolloff: TrapezoidalPole::new(model[Knob::ConsoleRolloffHz], sample_rate),
            treble_limit: model[Knob::ConsoleTrebleLimit],
            dc_input: 0.0,
            dc_output: 0.0,
            asymmetries: [
                model[Knob::V4aAsymmetry],
                model[Knob::V4bAsymmetry],
                model[Knob::V3bAsymmetry],
            ],
            drive_shares: [
                model[Knob::V4aDriveShare],
                model[Knob::V4bDriveShare],
                model[Knob::V3bDriveShare],
            ],
            stage_drive_gain: model[Knob::StageDriveGain],
            stage_makeup: model[Knob::StageMakeup],
            expression_low_share: model[Knob::ExpressionLowShare],
            expression_high_share: model[Knob::ExpressionHighShare],
            expression_slew_s: model[Knob::ExpressionSlewS],
            bass_shelf_hz: model[Knob::BassShelfHz],
            dc_block_hz: model[Knob::DcBlockHz],
        }
    }

    /// Scales all three stage asymmetries together. One is the provisional
    /// set the model ships with; the laboratory's console fit reports what a
    /// reference recording asks for instead.
    pub fn set_stage_character(&mut self, character: f32) -> bool {
        let (low, high) = STAGE_CHARACTER_RANGE;
        if !character.is_finite() || !(low..=high).contains(&character) {
            return false;
        }
        self.stage_character = character;
        true
    }

    pub const fn stage_character(&self) -> f32 {
        self.stage_character
    }

    /// Moves one stage off the shared character. A bench that has injected at
    /// that stage alone can say what it should be; without one, the three
    /// stay where they are.
    pub fn set_stage_trim(&mut self, stage: ConsoleStage, trim: f32) -> bool {
        if !trim.is_finite() || !(-1.0..=1.0).contains(&trim) {
            return false;
        }
        self.stage_trims[stage.index()] = trim;
        true
    }

    pub const fn stage_trim(&self, stage: ConsoleStage) -> f32 {
        self.stage_trims[stage.index()]
    }

    /// How lopsided one stage is as it currently stands.
    fn stage_asymmetry(&self, stage: ConsoleStage) -> f32 {
        self.asymmetries[stage.index()]
            * self.stage_character
            * trim_gain(self.stage_trims[stage.index()])
    }

    /// One stage on its own, as a probe at its grid and another at its plate
    /// would see it. Nothing before or after it is in the way, which is what
    /// makes the reading about that stage and not about the chain.
    pub fn stage_sample(&self, stage: ConsoleStage, input: f32) -> f32 {
        tube_stage(
            input,
            self.drive * self.drive_shares[stage.index()],
            self.stage_asymmetry(stage),
            (self.stage_drive_gain, self.stage_makeup),
        )
    }

    pub fn set(&mut self, drive: f32, bass: f32, tone: f32) -> bool {
        if !unit(drive) || !bipolar(bass) || !bipolar(tone) {
            return false;
        }
        self.drive = drive;
        self.bass_trim = bass;
        self.tone_control = tone;
        true
    }

    pub fn set_expression_character(&mut self, value: f32) -> bool {
        if !unit(value) {
            return false;
        }
        self.expression_character = value;
        true
    }

    pub fn process(&mut self, input: f32, expression: f32) -> f32 {
        let expression_rate = 1.0 / (self.expression_slew_s * self.sample_rate).max(1.0);
        self.expression_state += expression_rate * (expression - self.expression_state);

        let bass_coefficient = one_pole(self.bass_shelf_hz, self.sample_rate);
        self.bass_state += bass_coefficient * (input - self.bass_state);
        let bass_gain = trim_gain(self.bass_trim);
        let equalized = input + (bass_gain - 1.0) * self.bass_state;

        // V4A drives the passive swell network. Keeping this stage before the
        // pedal lets expression alter how strongly V4B and the output stage
        // are driven, instead of applying a final digital volume multiplier.
        let pre_expression = self.stage_sample(ConsoleStage::V4A, equalized);

        let position = self.expression_state;
        let compensation = self.expression_character * position * (1.0 - position);
        let mid = position - compensation;
        let expressed = self.swell.process(
            pre_expression,
            self.expression_character,
            mid + self.expression_low_share * compensation,
            mid,
            mid + self.expression_high_share * compensation,
        );

        // V4B follows the passive expression network. The AO-28 tone control
        // then applies a broad shelf above roughly 200 Hz before V3B. The
        // original control only cut; the RackForge calibration parameter also
        // permits the documented modern +9 dB extension around its neutral.
        let post_expression = self.stage_sample(ConsoleStage::V4B, expressed);
        let tone_coefficient = one_pole(TONE_CONTROL_HZ, self.sample_rate);
        self.tone_state += tone_coefficient * (post_expression - self.tone_state);
        let tone_high = post_expression - self.tone_state;
        let toned = post_expression + (tone_gain(self.tone_control) - 1.0) * tone_high;

        // V3B/12BH7 is the final active stage before output transformer T3.
        let amplified = self.stage_sample(ConsoleStage::V3B, toned);

        // Coupling capacitors remove the small asymmetric-stage bias.
        let dc_coefficient = 1.0 - one_pole(self.dc_block_hz, self.sample_rate);
        let high_pass = dc_coefficient * (self.dc_output + amplified - self.dc_input);
        self.dc_input = amplified;
        self.dc_output = high_pass;

        let coupled = high_pass - self.rumble.process(high_pass);
        let rolled = self.rolloff.process(coupled);
        rolled + self.treble_limit * (coupled - rolled)
    }

    pub fn diagnostics(&self) -> ConsoleElectronicsDiagnostics {
        ConsoleElectronicsDiagnostics {
            expression: self.expression_state,
            section_capacitance_pf: EXPRESSION_SECTION_CAPACITANCE_PF,
            low_corner_hz: EXPRESSION_LOW_HZ,
            tone_control: self.tone_control,
            tone_corner_hz: TONE_CONTROL_HZ,
        }
    }

    pub fn reset(&mut self, expression: f32) {
        self.expression_state = expression;
        self.swell.reset();
        self.bass_state = 0.0;
        self.tone_state = 0.0;
        self.rumble.state = 0.0;
        self.rolloff.state = 0.0;
        self.dc_input = 0.0;
        self.dc_output = 0.0;
    }
}

/// Two low shelves and a high shelf. The two low sections split the
/// gain equally. Their integrators see the unscaled input, so moving
/// the pedal never reinterprets a stored sample at a new input gain.
struct SwellNetwork {
    low: [TrapezoidalPole; 2],
    high: TrapezoidalPole,
    heel: [f32; 3],
}

impl SwellNetwork {
    fn new(rate: f32, model: &Model) -> Self {
        Self {
            low: [TrapezoidalPole::new(model[Knob::HeelPoleHz], rate); 2],
            high: TrapezoidalPole::new(model[Knob::ExpressionHighHz], rate),
            heel: [
                model[Knob::HeelBassGain],
                model[Knob::HeelMidGain],
                model[Knob::HeelTrebleGain],
            ],
        }
    }

    fn process(&mut self, input: f32, character: f32, bass: f32, mid: f32, treble: f32) -> f32 {
        // Preserve unity at the toe and a linear, fully muting pedal
        // when character is zero. Intermediate travel is provisional.
        let gain = |open: f32, floor: f32| open + (1.0 - open) * character * floor;
        let bass = gain(bass, self.heel[0]);
        let mid = gain(mid, self.heel[1]);
        let treble = gain(treble, self.heel[2]);

        let first = self.low[0].process(input);
        let second = self.low[1].process(first);
        // Expand (sqrt(mid) + (sqrt(bass) - sqrt(mid)) * L)^2.
        let cross = crate::leslie_amp::sqrt(bass * mid);
        let shaped = mid * input + (cross - mid) * 2.0 * (first - second) + (bass - mid) * second;
        let top = shaped - self.high.process(shaped);
        if mid == 0.0 {
            return 0.0;
        }
        shaped + top * ((treble - mid) / mid)
    }

    fn reset(&mut self) {
        for pole in &mut self.low {
            pole.state = 0.0;
        }
        self.high.state = 0.0;
    }
}

#[derive(Clone, Copy)]
struct TrapezoidalPole {
    coefficient: f32,
    state: f32,
}

impl TrapezoidalPole {
    fn new(hz: f32, rate: f32) -> Self {
        let step = 0.5 * TAU * hz / rate;
        Self {
            coefficient: step / (1.0 + step),
            state: 0.0,
        }
    }

    fn process(&mut self, input: f32) -> f32 {
        let delta = (input - self.state) * self.coefficient;
        let output = self.state + delta;
        self.state = output + delta;
        output
    }
}

/// One single-ended triode stage. A triode's plate current follows roughly a
/// three-halves power of its grid voltage, so the transfer curve is not
/// symmetric: one half of the waveform compresses harder than the other, and
/// the distortion that results is dominated by the second harmonic rather
/// than the third. That is the character the AO-28's single-ended stages
/// contribute, and it is why a symmetric soft clipper is the wrong shape for
/// them. `asymmetry` is how much harder the positive half compresses, and is
/// provisional per stage.
fn tube_stage(input: f32, drive: f32, asymmetry: f32, (gain, makeup): (f32, f32)) -> f32 {
    let driven = input * (1.0 + gain * drive);
    // Two shapes in series, and the order matters for which harmonic leads.
    // The symmetric part is a cubic soft clip, whose lowest distortion term is
    // third order and therefore grows with the square of level. The asymmetric
    // part is a rational curve whose expansion is x - a x^2 + a^2 x^3: second
    // order to first power of level, third order to the square of it. That is
    // the single-ended triode relationship, where the third harmonic sits
    // roughly as far below the second as the second is below the fundamental,
    // and it is what makes a console sound like one stage rather than like a
    // clipper.
    // Unit slope at the origin, so the stage neither gains nor loses level
    // until it is actually being driven.
    let clipped = if driven >= 1.0 {
        2.0 / 3.0
    } else if driven <= -1.0 {
        -2.0 / 3.0
    } else {
        driven - driven * driven * driven / 3.0
    };
    let saturated = clipped / (1.0 + asymmetry * clipped);
    let makeup = 1.0 / (1.0 + makeup * drive);
    (input * (1.0 - drive) + saturated * drive) * makeup
}

fn one_pole(frequency: f32, sample_rate: f32) -> f32 {
    let normalized = TAU * frequency / sample_rate;
    normalized / (1.0 + normalized)
}

fn trim_gain(value: f32) -> f32 {
    if value >= 0.0 {
        1.0 + 3.0 * value
    } else {
        1.0 / (1.0 - 3.0 * value)
    }
}

fn tone_gain(value: f32) -> f32 {
    // [3/3] Pade approximation of exp(ln(10) * dB / 20). This keeps the
    // control linear in decibels without requiring libm in the no_std engine.
    let exponent = 1.036_163_3 * value;
    let square = exponent * exponent;
    let cube = square * exponent;
    (120.0 + 60.0 * exponent + 12.0 * square + cube)
        / (120.0 - 60.0 * exponent + 12.0 * square - cube)
}

fn unit(value: f32) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

fn bipolar(value: f32) -> bool {
    value.is_finite() && (-1.0..=1.0).contains(&value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_character_still_reaches_silence_after_the_physical_slew() {
        let mut electronics = ConsoleElectronics::new(48_000.0);
        assert!(electronics.set_expression_character(0.0));
        let mut maximum: f32 = 0.0;
        for index in 0..48_000 {
            let input = if index & 1 == 0 { 0.5 } else { -0.5 };
            let output = electronics.process(input, 0.0);
            if index > 47_000 {
                maximum = maximum.max(output.abs());
            }
        }
        assert!(maximum < 1.0e-6);
    }

    #[test]
    fn console_controls_reject_non_physical_ranges() {
        let mut electronics = ConsoleElectronics::new(48_000.0);
        assert!(electronics.set(0.5, -1.0, 1.0));
        assert!(!electronics.set(1.1, 0.0, 0.0));
        assert!(!electronics.set(0.5, -1.1, 0.0));
        assert!(!electronics.set_expression_character(f32::NAN));
    }

    #[test]
    fn documented_expression_section_sets_the_low_corner() {
        let mut electronics = ConsoleElectronics::new(48_000.0);
        electronics.reset(0.0);
        let heel = electronics.diagnostics();
        electronics.reset(1.0);
        let toe = electronics.diagnostics();
        assert_eq!(heel.section_capacitance_pf, 60.0);
        assert_eq!(toe.section_capacitance_pf, 60.0);
        assert_eq!(heel.low_corner_hz, toe.low_corner_hz);
        assert!((170.0..180.0).contains(&heel.low_corner_hz));
    }

    #[test]
    fn tone_control_spans_nine_decibels_at_high_frequency() {
        assert!((20.0 * tone_gain(-1.0).log10() + 9.0).abs() < 0.001);
        assert!((20.0 * tone_gain(1.0).log10() - 9.0).abs() < 0.001);
        let electronics = ConsoleElectronics::new(48_000.0);
        assert_eq!(electronics.diagnostics().tone_corner_hz, 200.0);
    }
}

// SPDX-License-Identifier: GPL-2.0-or-later
//! Live switches share one cabinet. A momentary press overrides its output
//! without changing the program or freezing the pedal's underlying selection.
use super::{DRAWBAR_SOURCE, Processor, ROTARY_MODE, RfOrganProcessor, RotaryMode};

pub(super) const ROTARY_ENABLED: u32 = DRAWBAR_SOURCE + 1;
pub(super) const ROTARY_BRAKE: u32 = ROTARY_ENABLED + 1;
pub(super) const ROTARY_FAST_HOLD: u32 = ROTARY_BRAKE + 1;

#[derive(Default)]
pub(super) struct RotarySwitches {
    last_fast: bool,
    pub fast_held: bool,
}

impl RotarySwitches {
    pub fn new(mode: RotaryMode) -> Self {
        Self {
            last_fast: mode == RotaryMode::Tremolo,
            fast_held: false,
        }
    }

    pub fn remember(&mut self, mode: RotaryMode) {
        match mode {
            RotaryMode::Chorale => self.last_fast = false,
            RotaryMode::Tremolo => self.last_fast = true,
            RotaryMode::Off | RotaryMode::Brake => {}
        }
    }

    pub fn resume_speed(&self) -> RotaryMode {
        if self.last_fast {
            RotaryMode::Tremolo
        } else {
            RotaryMode::Chorale
        }
    }
}

impl RfOrganProcessor {
    pub(super) fn sounding_rotary_mode(&self) -> RotaryMode {
        if self.rotary_switches.fast_held {
            RotaryMode::Tremolo
        } else {
            self.rotary_engaged
        }
    }

    pub(super) fn refresh_rotary_mode(&mut self) {
        let mode = self.sounding_rotary_mode();
        if let Some(engine) = &mut self.engine {
            engine.set_rotary_mode(mode);
        }
    }

    pub(super) fn set_rotary_switch(&mut self, index: u32, value: f64) -> bool {
        if !matches!(value, 0.0 | 1.0) {
            return false;
        }
        let on = value == 1.0;
        let current = self.sounding_rotary_mode();
        let next = match index {
            ROTARY_FAST_HOLD => {
                self.rotary_switches.fast_held = on;
                self.refresh_rotary_mode();
                return true;
            }
            ROTARY_ENABLED if on == (current != RotaryMode::Off) => return true,
            ROTARY_BRAKE if on == (current == RotaryMode::Brake) => return true,
            ROTARY_ENABLED if !on => RotaryMode::Off,
            ROTARY_BRAKE if on => RotaryMode::Brake,
            ROTARY_ENABLED | ROTARY_BRAKE => self.rotary_switches.resume_speed(),
            _ => return false,
        };
        self.set_parameter(ROTARY_MODE, f64::from(next as u8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(organ: &RfOrganProcessor, mode: RotaryMode) {
        assert_eq!(organ.engine.as_ref().unwrap().rotary_mode(), mode);
        assert_eq!(
            organ.get_parameter(ROTARY_MODE),
            Some(f64::from(mode as u8))
        );
        assert_eq!(
            organ.get_parameter(ROTARY_ENABLED),
            Some(f64::from(mode != RotaryMode::Off))
        );
        assert_eq!(
            organ.get_parameter(ROTARY_BRAKE),
            Some(f64::from(mode == RotaryMode::Brake))
        );
    }

    #[test]
    fn power_and_brake_remember_the_last_moving_speed() {
        let mut organ = RfOrganProcessor::default();
        assert!(organ.prepare(48000., 64, 0, 2));
        for mode in [RotaryMode::Chorale, RotaryMode::Tremolo] {
            assert!(organ.set_parameter(ROTARY_MODE, f64::from(mode as u8)));
            for (switch, value, expected) in [
                (ROTARY_BRAKE, 1., RotaryMode::Brake),
                (ROTARY_BRAKE, 0., mode),
                (ROTARY_ENABLED, 0., RotaryMode::Off),
                (ROTARY_ENABLED, 1., mode),
            ] {
                assert!(organ.set_parameter(switch, value));
                check(&organ, expected);
            }
        }
    }

    #[test]
    fn fast_hold_is_reversible_and_never_written_to_program_state() {
        let mut organ = RfOrganProcessor::default();
        assert!(organ.prepare(48000., 64, 0, 2));
        for mode in [
            RotaryMode::Off,
            RotaryMode::Brake,
            RotaryMode::Chorale,
            RotaryMode::Tremolo,
        ] {
            assert!(organ.set_parameter(ROTARY_MODE, f64::from(mode as u8)));
            assert!(organ.set_parameter(ROTARY_FAST_HOLD, 1.));
            check(&organ, RotaryMode::Tremolo);
            assert_eq!(organ.program_settings().rotary_mode, mode);
            assert!(organ.set_parameter(ROTARY_FAST_HOLD, 0.));
            check(&organ, mode);
        }
        assert!(!organ.set_parameter(ROTARY_FAST_HOLD, 0.5));
    }

    #[test]
    fn pedal_updates_the_return_speed_and_direct_changes_cancel_the_hold() {
        let mut organ = RfOrganProcessor::default();
        assert!(organ.load_preset("chorale-888"));
        assert!(organ.prepare(48000., 64, 0, 2));
        assert!(organ.set_parameter(ROTARY_FAST_HOLD, 1.));
        organ.sustain_pedal(true);
        organ.sustain_pedal(false);
        assert!(organ.set_parameter(ROTARY_FAST_HOLD, 0.));
        check(&organ, RotaryMode::Tremolo);
        assert!(organ.set_parameter(ROTARY_FAST_HOLD, 1.));
        organ.sustain_pedal(true);
        organ.sustain_pedal(false);
        check(&organ, RotaryMode::Tremolo);
        assert!(organ.set_parameter(ROTARY_FAST_HOLD, 0.));
        check(&organ, RotaryMode::Chorale);
        assert!(organ.set_parameter(ROTARY_FAST_HOLD, 1.));
        assert!(organ.set_parameter(ROTARY_ENABLED, 0.));
        assert!(organ.set_parameter(ROTARY_FAST_HOLD, 0.));
        check(&organ, RotaryMode::Off);
    }
}

// SPDX-License-Identifier: GPL-2.0-or-later
//! The physical bank temporarily owns Upper B. Keep only the displaced
//! registration, so editing other controls during Live remains possible.
use super::{Registration, RfOrganProcessor, Settings, settings};

pub(super) const DRAWBAR_SOURCE: u32 = settings::PARAMETER_COUNT as u32;

#[derive(Clone, Copy)]
pub(super) struct PresetDrawbars {
    stops: [u8; 9],
    key: Registration,
}

impl RfOrganProcessor {
    pub(super) fn program_settings(&self) -> Settings {
        let mut program = self.settings;
        if let Some(bank) = self.preset_drawbars {
            program.drawbars_b = bank.stops;
            program.registration = bank.key;
        }
        program
    }

    pub(super) fn select_drawbar_source(&mut self, choice: f64) -> bool {
        match choice {
            0.0 => {
                self.settings = self.program_settings();
                self.preset_drawbars = None;
            }
            1.0 => {
                self.preset_drawbars.get_or_insert(PresetDrawbars {
                    stops: self.settings.drawbars_b,
                    key: self.settings.registration,
                });
                self.settings.registration = Registration::AdjustB;
            }
            // Sync is a command. The captured positions become editable
            // preset values, without writing to the host's program library.
            2.0 => {
                self.preset_drawbars = None;
                self.settings.registration = Registration::AdjustB;
            }
            _ => return false,
        }
        if let Some(engine) = &mut self.engine {
            self.settings
                .apply_parameter(settings::DRAWBAR_FIRST, engine);
            self.settings
                .apply_parameter(settings::REGISTRATION, engine);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Processor, STATE_BYTES};

    #[test]
    fn live_is_reversible_and_never_serializes_the_physical_override() {
        let mut organ = RfOrganProcessor::default();
        assert!(organ.prepare(48000., 64, 0, 2));
        assert!(organ.set_parameter(settings::REGISTRATION, 1.));
        let original = organ.settings;
        assert!(organ.set_parameter(DRAWBAR_SOURCE, 1.));
        for index in 0..9 {
            assert!(organ.set_parameter(settings::DRAWBAR_FIRST + index, f64::from(8 - index)));
        }
        assert!(organ.set_parameter(DRAWBAR_SOURCE, 1.));
        assert_eq!(organ.settings.drawbars_b, [8, 7, 6, 5, 4, 3, 2, 1, 0]);
        assert_eq!(organ.settings.registration, Registration::AdjustB);
        assert!(organ.set_parameter(settings::ROTARY_DRIVE, 0.81));
        let mut bytes = [0; STATE_BYTES];
        assert_eq!(organ.save_state(&mut bytes), Some(STATE_BYTES));
        let mut restored = RfOrganProcessor::default();
        assert!(restored.load_state(&bytes));
        assert_eq!(restored.get_parameter(DRAWBAR_SOURCE), Some(0.));
        assert!(organ.set_parameter(DRAWBAR_SOURCE, 0.));
        assert_eq!(organ.settings, restored.settings);
        assert_eq!(
            organ.settings,
            original
                .with_parameter(settings::ROTARY_DRIVE, 0.81)
                .unwrap()
        );
    }

    #[test]
    fn sync_commits_only_the_edit_and_a_new_program_drops_the_override() {
        let mut organ = RfOrganProcessor::default();
        assert!(organ.load_preset("gospel-full"));
        let program = organ.settings;
        assert!(organ.set_parameter(DRAWBAR_SOURCE, 1.));
        assert!(organ.set_parameter(settings::DRAWBAR_FIRST, 3.));
        assert!(!organ.set_parameter(DRAWBAR_SOURCE, 1.5));
        assert!(organ.set_parameter(DRAWBAR_SOURCE, 2.));
        assert_eq!(organ.get_parameter(DRAWBAR_SOURCE), Some(0.));
        assert_eq!(organ.program_settings().drawbars_b[0], 3);
        assert!(organ.set_parameter(DRAWBAR_SOURCE, 1.));
        assert!(organ.load_preset("gospel-full"));
        assert_eq!(organ.settings, program);
        assert_eq!(organ.get_parameter(DRAWBAR_SOURCE), Some(0.));
    }
}

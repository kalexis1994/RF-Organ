// SPDX-License-Identifier: GPL-2.0-or-later
//! All scenes share the same registration, rotary speed, radii and amplifier.
use crate::Settings;
use rf_organ_dsp::{RotaryMode, ScannerMode};

pub struct RotaryScene {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub settings: Settings,
}

impl RotaryScene {
    /// Audition a laboratory scene through the same path as a factory preset.
    pub fn load_into(&self, processor: &mut crate::RfOrganProcessor) -> bool {
        processor.apply_settings(self.settings)
    }

    pub(crate) fn program(self) -> (&'static str, &'static str, &'static str, Settings) {
        (self.id, self.name, self.description, self.settings)
    }
}

pub fn rotary_scenes() -> [RotaryScene; 5] {
    let reference = Settings {
        rotary_mode: RotaryMode::Chorale,
        scanner_mode: ScannerMode::Chorus3,
        ..Settings::default()
    };
    let front = Settings {
        rotary_drum_mic_spacing: 0.32,
        ..reference
    };
    let sides = Settings {
        rotary_drum_mic_sides: true,
        ..reference
    };
    let room = Settings {
        rotary_horn_mic_sides: false,
        rotary_horn_mic_distance: 0.46,
        rotary_horn_mic_spacing: 0.4,
        rotary_reflections: 0.62,
        ..front
    };
    [
        RotaryScene {
            id: "studio-center",
            name: "Studio Center",
            description: "Reference cabinet with the horn in stereo and the drum microphones together.",
            settings: reference,
        },
        RotaryScene {
            id: "open-drum",
            name: "Open Drum",
            description: "Side horn pickup and a front drum pair spaced 32 cm apart.",
            settings: front,
        },
        RotaryScene {
            id: "twin-sides",
            name: "Twin Sides",
            description: "Opposing microphones at the sides of both rotors for a wider sweep.",
            settings: sides,
        },
        RotaryScene {
            id: "room-arc",
            name: "Room Arc",
            description: "Two front pairs with stronger early reflections and a softer stereo sweep.",
            settings: room,
        },
        RotaryScene {
            id: "twin-room",
            name: "Twin Room",
            description: "Side microphones on both rotors with the stronger early reflections of Room Arc.",
            settings: Settings {
                rotary_reflections: room.rotary_reflections,
                ..sides
            },
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twin_room_only_changes_the_reflections_of_twin_sides() {
        let [_, _, sides, room, combined] = rotary_scenes();
        assert_eq!(combined.id, "twin-room");
        assert_ne!(
            room.settings.rotary_reflections,
            sides.settings.rotary_reflections
        );
        assert_eq!(
            combined.settings,
            Settings {
                rotary_reflections: room.settings.rotary_reflections,
                ..sides.settings
            }
        );
    }
}

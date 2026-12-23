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
    pub(crate) fn program(self) -> (&'static str, &'static str, &'static str, Settings) {
        (self.id, self.name, self.description, self.settings)
    }
}

pub fn rotary_scenes() -> [RotaryScene; 4] {
    let reference = Settings {
        rotary_mode: RotaryMode::Chorale,
        scanner_mode: ScannerMode::Chorus3,
        ..Settings::default()
    };
    let front = Settings {
        rotary_drum_mic_spacing: 0.32,
        ..reference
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
            settings: Settings {
                rotary_drum_mic_sides: true,
                ..reference
            },
        },
        RotaryScene {
            id: "room-arc",
            name: "Room Arc",
            description: "Two front pairs with stronger early reflections and a softer stereo sweep.",
            settings: Settings {
                rotary_horn_mic_sides: false,
                rotary_horn_mic_distance: 0.46,
                rotary_horn_mic_spacing: 0.4,
                rotary_reflections: 0.62,
                ..front
            },
        },
    ]
}

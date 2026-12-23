// SPDX-License-Identifier: GPL-2.0-or-later
//! Performance registrations. Each one preserves the normal speed pedal,
//! leaves Adjust A available and sets its final trim after the cabinet.
use crate::Settings;
use rf_organ_dsp::{PercussionVolume, RotaryMode, ScannerMode};

pub(super) fn club_oak() -> Settings {
    Settings {
        lower_drawbars_b: [8, 0, 7, 0, 0, 0, 0, 0, 0],
        percussion_enabled: true,
        percussion_volume: PercussionVolume::Soft,
        key_click: 0.76,
        contact_bounce: 0.33,
        leakage: 0.13,
        console_bass: -0.09,
        rotary_mode: RotaryMode::Chorale,
        rotary_drive: 0.36,
        rotary_mix: 0.65,
        rotary_reflections: 0.10,
        rotary_horn_mic_sides: false,
        rotary_horn_mic_distance: 0.42,
        rotary_horn_mic_spacing: 0.27,
        output_level: 1.06,
        ..Settings::default()
    }
}

pub(super) fn sunday_lift() -> Settings {
    Settings {
        drawbars_b: [8, 8, 8, 6, 7, 6, 4, 0, 4],
        lower_drawbars_b: [8, 0, 8, 6, 0, 0, 0, 0, 0],
        pedal_drawbars: [8, 6],
        scanner_mode: ScannerMode::Chorus3,
        console_drive: 0.43,
        console_bass: -0.12,
        transformer_drive: 0.50,
        key_click: 0.83,
        rotary_mode: RotaryMode::Chorale,
        rotary_mix: 1.0,
        rotary_drive: 0.56,
        rotary_reflections: 0.27,
        rotary_drum_level: -2.2,
        output_level: 0.87,
        ..Settings::default()
    }
}

pub(super) fn night_glass() -> Settings {
    Settings {
        drawbars_b: [0, 0, 8, 5, 0, 2, 0, 0, 0],
        lower_drawbars_b: [0, 0, 7, 3, 0, 0, 0, 0, 0],
        scanner_mode: ScannerMode::Chorus2,
        lower_scanner: true,
        key_click: 0.35,
        contact_bounce: 0.20,
        leakage: 0.09,
        rotary_mode: RotaryMode::Chorale,
        rotary_horn_mic_sides: false,
        rotary_horn_mic_distance: 0.76,
        rotary_drum_mic_distance: 0.68,
        rotary_horn_mic_spacing: 0.40,
        rotary_drive: 0.28,
        rotary_mix: 0.58,
        rotary_reflections: 0.31,
        output_level: 1.12,
        ..Settings::default()
    }
}

pub(super) fn iron_stack() -> Settings {
    Settings {
        drawbars_b: [8, 8, 8, 8, 0, 0, 0, 0, 8],
        lower_drawbars_b: [8, 0, 8, 8, 0, 0, 0, 0, 0],
        console_bass: -0.17,
        console_treble: 0.22,
        console_drive: 0.53,
        transformer_drive: 0.58,
        rotary_mode: RotaryMode::Tremolo,
        rotary_mix: 0.92,
        rotary_drive: 0.82,
        rotary_drum_level: -3.0,
        rotary_reflections: 0.12,
        output_level: 1.43,
        ..Settings::default()
    }
}

// SPDX-License-Identifier: GPL-2.0-or-later
//! Paired stage-seven programs. Voicings are experimental, not measured.
use crate::{RotaryScene, Settings, rotary_scenes};

pub fn character_scenes() -> [RotaryScene; 12] {
    let [central, _, twin, _, _] = rotary_scenes();
    let [organic, bloom, velvet, ensemble, fusion, velvet_ensemble] = voicings(central.settings);
    let [
        wide_organic,
        wide_bloom,
        wide_velvet,
        wide_ensemble,
        wide_fusion,
        wide_velvet_ensemble,
    ] = voicings(twin.settings);
    [
        RotaryScene {
            id: "central-organic",
            name: "Central Organic",
            description: "A moving first reflection from each rotor at the opposite wall.",
            settings: organic,
        },
        RotaryScene {
            id: "central-bloom",
            name: "Central Bloom",
            description: "A stronger vibrato pickup in the scanner chorus return.",
            settings: bloom,
        },
        RotaryScene {
            id: "central-velvet",
            name: "Central Velvet",
            description: "More cabinet drive for a grainier attack at full expression.",
            settings: velvet,
        },
        RotaryScene {
            id: "central-ensemble",
            name: "Central Ensemble",
            description: "Three pitch-modulated voices feeding the rotary amplifier.",
            settings: ensemble,
        },
        RotaryScene {
            id: "central-fusion",
            name: "Central Fusion",
            description: "Moving reflections, scanner bloom, cabinet drive and a lighter ensemble.",
            settings: fusion,
        },
        RotaryScene {
            id: "central-velvet-ensemble",
            name: "Central Velvet Ensemble",
            description: "Three pitch-modulated voices through the higher cabinet drive of Velvet.",
            settings: velvet_ensemble,
        },
        RotaryScene {
            id: "twin-organic",
            name: "Twin Organic",
            description: "A moving first reflection from each rotor at the opposite wall.",
            settings: wide_organic,
        },
        RotaryScene {
            id: "twin-bloom",
            name: "Twin Bloom",
            description: "A stronger vibrato pickup in the scanner chorus return.",
            settings: wide_bloom,
        },
        RotaryScene {
            id: "twin-velvet",
            name: "Twin Velvet",
            description: "More cabinet drive for a grainier attack at full expression.",
            settings: wide_velvet,
        },
        RotaryScene {
            id: "twin-ensemble",
            name: "Twin Ensemble",
            description: "Three pitch-modulated voices feeding the rotary amplifier.",
            settings: wide_ensemble,
        },
        RotaryScene {
            id: "twin-fusion",
            name: "Twin Fusion",
            description: "Moving reflections, scanner bloom, cabinet drive and a lighter ensemble.",
            settings: wide_fusion,
        },
        RotaryScene {
            id: "twin-velvet-ensemble",
            name: "Twin Velvet Ensemble",
            description: "Three pitch-modulated voices through the higher cabinet drive of Velvet.",
            settings: wide_velvet_ensemble,
        },
    ]
}

// Post-cabinet trims average the loudness difference from each reference
// over the three lab passages and both perspectives. See ROTARY_CHARACTER.md.
fn voicings(reference: Settings) -> [Settings; 6] {
    let velvet = Settings {
        rotary_drive: 0.74,
        output_level: 0.99,
        ..reference
    };
    let ensemble = Settings {
        ensemble_mix: 0.39,
        output_level: 1.03,
        ..reference
    };
    [
        Settings {
            wall_motion: 0.96,
            output_level: 0.76,
            ..reference
        },
        Settings {
            scanner_bloom: 0.42,
            ..reference
        },
        velvet,
        ensemble,
        Settings {
            wall_motion: 0.68,
            output_level: 1.04,
            scanner_bloom: 0.24,
            rotary_drive: 0.66,
            ensemble_mix: 0.26,
            ..reference
        },
        Settings {
            rotary_drive: velvet.rotary_drive,
            output_level: 1.17,
            ..ensemble
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn velvet_ensemble_combines_the_original_send_and_drive_before_output_trim() {
        let scenes = character_scenes();
        for [_, _, velvet, ensemble, _, combined] in scenes.as_chunks::<6>().0 {
            assert_eq!(
                combined.settings,
                Settings {
                    rotary_drive: velvet.settings.rotary_drive,
                    output_level: 1.17,
                    ..ensemble.settings
                }
            );
        }
    }

    #[test]
    fn each_pair_preserves_the_reference_and_only_changes_the_intended_controls() {
        let [central, _, twin, _, _] = rotary_scenes();
        let scenes = character_scenes();
        for (bank, reference) in scenes.as_chunks::<6>().0.iter().zip([central, twin]) {
            let base = reference.settings;
            for (index, scene) in bank.iter().enumerate() {
                let s = scene.settings;
                assert_eq!(s.wall_motion > 0., matches!(index, 0 | 4));
                assert_eq!(s.scanner_bloom > 0., matches!(index, 1 | 4));
                assert_eq!(
                    s.rotary_drive > base.rotary_drive,
                    matches!(index, 2 | 4 | 5)
                );
                assert_eq!(s.ensemble_mix > 0., matches!(index, 3..=5));
                assert_eq!(
                    Settings {
                        wall_motion: 0.,
                        scanner_bloom: 0.,
                        ensemble_mix: 0.,
                        output_level: base.output_level,
                        rotary_drive: base.rotary_drive,
                        ..s
                    },
                    base
                );
            }
        }
        for i in 0..6 {
            let twin = scenes[i + 6].settings;
            assert_eq!(
                Settings {
                    rotary_drum_mic_sides: false,
                    ..twin
                },
                scenes[i].settings
            );
        }
    }
}

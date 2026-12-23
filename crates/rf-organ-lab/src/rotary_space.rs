// SPDX-License-Identifier: GPL-2.0-or-later
//! Microphone perspectives driven by the same processor and MIDI.

use crate::{
    captures::SAMPLE_RATE,
    listening::{
        encode_clip, levels::match_group, performance::Performance, render_with, stereo::measure,
    },
    wav::encode_f32,
};
use rf_organ_dsp::ScannerMode;
use rf_organ_plugin::{RotaryScene, SCANNER_MODE, rotary_scenes};
use serde_json::{Value, json};
use std::{error::Error, fmt::Write, fs, path::Path};

struct Passage {
    id: &'static str,
    name: &'static str,
    cue: &'static str,
    scanner: ScannerMode,
    score: Performance,
}

fn passages() -> [Passage; 3] {
    let slow = || {
        let mut music = Performance {
            events: vec![],
            frames: 6 * SAMPLE_RATE,
        };
        music.chord(65, 2190, &[76], 0, 90);
        music.chord(2430, 3200, &[55, 62, 65, 71, 76], 6, 90);
        music
    };
    let mut motion = Performance {
        events: vec![],
        frames: 10 * SAMPLE_RATE,
    };
    motion.chord(80, 9400, &[50, 57, 60, 65, 69], 6, 96);
    motion.control(1600, 1, 127);
    motion.control(5500, 1, 0);
    motion.events.sort_by_key(|event| event.frame);
    [
        Passage {
            id: "slow",
            name: "Slow",
            cue: "Listen for movement around the sustained note, then the centre of the chord.",
            scanner: ScannerMode::Off,
            score: slow(),
        },
        Passage {
            id: "chorus",
            name: "Slow + C3",
            cue: "The same notes with scanner chorus. Listen for the shimmer above the bass.",
            scanner: ScannerMode::Chorus3,
            score: slow(),
        },
        Passage {
            id: "ramp",
            name: "Speed change",
            cue: "C3 stays on. The rotors speed up at 1.6 s and slow down at 5.5 s.",
            scanner: ScannerMode::Chorus3,
            score: motion,
        },
    ]
}

fn render(scene: &RotaryScene, passage: &Passage) -> Result<Vec<f32>, Box<dyn Error>> {
    render_with(
        scene.id,
        &passage.score,
        &[(SCANNER_MODE, f64::from(passage.scanner as u8))],
        |processor| scene.load_into(processor),
    )
}

// Derive both blind tests from the same level-matched PCM. Filtering
// profiles and audio by the same indices keeps the reveal key aligned.
fn write_page(
    path: &Path,
    group: &[RotaryScene],
    passages: &[Value],
    ids: &[&str],
    paired: bool,
) -> Result<(), Box<dyn Error>> {
    let indices = ids
        .iter()
        .map(|id| {
            group
                .iter()
                .position(|scene| scene.id == *id)
                .ok_or("Unknown rotary scene")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let profiles: Vec<_> = indices
        .iter()
        .map(|&index| {
            let s = &group[index];
            json!({"id":s.id,"name":s.name,"description":s.description})
        })
        .collect();
    let audio: Vec<_> = passages
        .iter()
        .map(|passage| {
            let clips: Vec<_> = indices
                .iter()
                .map(|&index| &passage["clips"][index])
                .collect();
            json!({"id":passage["id"],"name":passage["name"],"cue":passage["cue"],"clips":clips})
        })
        .collect();
    let data = json!({"paired":paired,"version":env!("CARGO_PKG_VERSION"),"rate":SAMPLE_RATE,"profiles":profiles,"passages":audio});
    let title = if paired {
        "Rotary Character"
    } else {
        "Rotary Space"
    };
    let html = include_str!("rotary_space/listen.html")
        .replace("Rotary Space", title)
        .replace(
            "/* PLAYER_SCRIPT */",
            include_str!("rotary_space/listen.js"),
        )
        .replace(
            "/* SESSION_DATA */",
            &data.to_string().replace('<', "\\u003c"),
        );
    fs::write(path, html)?;
    Ok(())
}

fn render_collection(
    directory: &Path,
    group: &[RotaryScene],
    scores: [Passage; 3],
) -> Result<Vec<Value>, Box<dyn Error>> {
    let raw = directory.join("raw");
    fs::create_dir_all(&raw)?;
    let mut stats = String::from(
        "passage,scene,raw_lufs,raw_dbtp,gain_db,matched_lufs,matched_dbtp,correlation,mono_db,mono_40_800_db,mono_800_2400_db,mono_2400_10000_db\n",
    );
    let mut audio = Vec::new();
    for passage in scores {
        let tracks = group
            .iter()
            .map(|s| render(s, &passage))
            .collect::<Result<Vec<_>, _>>()?;
        for (scene, track) in group.iter().zip(&tracks) {
            fs::write(
                raw.join(format!("{}-{}.wav", passage.id, scene.id)),
                encode_f32(track, 2, SAMPLE_RATE)?,
            )?;
        }
        let mut clips = Vec::new();
        for (scene, take) in group.iter().zip(match_group(tracks)?) {
            let image = measure(take.samples.as_chunks::<2>().0.iter().copied());
            let [bass, middle, top] = image.bands_db;
            writeln!(
                stats,
                "{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.4},{:.4},{bass:.4},{middle:.4},{top:.4}",
                passage.id,
                scene.id,
                take.raw.lufs,
                take.raw.peak_db,
                take.gain_db,
                take.matched.lufs,
                take.matched.peak_db,
                image.correlation,
                image.mono_db
            )?;
            clips.push(encode_clip(&take.samples));
        }
        audio.push(json!({"id":passage.id,"name":passage.name,"cue":passage.cue,"clips":clips}));
    }
    fs::write(directory.join("spatial.csv"), stats)?;
    Ok(audio)
}

fn character_passages() -> [Passage; 3] {
    let [_, mut chorus, ramp] = passages();
    chorus.score.events.sort_by_key(|event| event.frame);
    let mut score = Performance {
        events: Vec::new(),
        frames: 6 * SAMPLE_RATE,
    };
    score.chord(85, 5500, &[50, 57, 60, 64, 69, 74], 5, 96);
    score.swell(0, 38, 127);
    score.swell(3300, 127, 38);
    score.events.sort_by_key(|event| event.frame);
    let swell = Passage {
        id: "swell",
        name: "Expression",
        cue: "Listen for grain as the pedal opens. Full expression from 1.6 to 3.3 seconds.",
        scanner: ScannerMode::Chorus3,
        score,
    };
    [swell, chorus, ramp]
}

pub fn run_character(directory: &Path) -> Result<(), Box<dyn Error>> {
    let [central, _, twin, _, _] = rotary_scenes();
    let mut variants = rf_organ_plugin::character_scenes().into_iter();
    let mut group = vec![central];
    let per_perspective = variants.len() / 2;
    group.extend(variants.by_ref().take(per_perspective));
    group.push(twin);
    group.extend(variants);
    let audio = render_collection(directory, &group, character_passages())?;
    let ids: Vec<_> = group.iter().map(|s| s.id).collect();
    write_page(&directory.join("listen.html"), &group, &audio, &ids, true)?;
    write_page(
        &directory.join("velvet-ensemble.html"),
        &group,
        &audio,
        &[
            "studio-center",
            "central-velvet",
            "central-ensemble",
            "central-velvet-ensemble",
            "twin-sides",
            "twin-velvet",
            "twin-ensemble",
            "twin-velvet-ensemble",
        ],
        true,
    )?;
    println!(
        "RF_ORGAN_CHARACTER path={} scenes={} passages={}",
        directory.display(),
        group.len(),
        audio.len()
    );
    Ok(())
}

pub fn run(directory: &Path) -> Result<(), Box<dyn Error>> {
    let group = rotary_scenes();
    let audio = render_collection(directory, &group, passages())?;
    let ids: Vec<_> = group.iter().map(|s| s.id).collect();
    write_page(&directory.join("listen.html"), &group, &audio, &ids, false)?;
    write_page(
        &directory.join("twin-room.html"),
        &group,
        &audio,
        &["twin-sides", "room-arc", "twin-room"],
        false,
    )?;
    println!(
        "RF_ORGAN_ROTARY_SPACE path={} scenes={} passages={}",
        directory.display(),
        group.len(),
        audio.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::listening::render as play_program;
    use rf_organ_plugin::PARAMETER_COUNT;

    #[test]
    fn scene_changes_preserve_the_performance() {
        let group = rotary_scenes();
        let catalog: serde_json::Value =
            serde_json::from_str(include_str!("../../../package/metadata/parameters.json"))
                .unwrap();
        let parameters = catalog["parameters"].as_array().unwrap();
        let first = group[0].settings;
        for scene in &group {
            for index in 0..PARAMETER_COUNT as u32 {
                if first.parameter(index) != scene.settings.parameter(index) {
                    let field = parameters.iter().find(|p| p["index"] == index).unwrap()["id"]
                        .as_str()
                        .unwrap();
                    assert!(
                        field.starts_with("rotary-horn-mic-")
                            || field.starts_with("rotary-drum-mic-")
                            || field == "rotary-reflections",
                        "unexpected difference in {field}"
                    );
                }
            }
        }
    }

    #[test]
    fn slow_chorus_uses_the_programs_as_shipped_and_preserves_mono_body() {
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(|| {
                let passage = &passages()[1];
                let mut tracks = Vec::new();
                for scene in rotary_scenes() {
                    let samples = render(&scene, passage).unwrap();
                    if matches!(scene.id, "studio-center" | "twin-sides") {
                        assert!(samples == play_program(scene.id, &passage.score).unwrap());
                    }
                    tracks.push(samples);
                }
                for scene in rf_organ_plugin::character_scenes()
                    .into_iter()
                    .filter(|scene| scene.id.ends_with("-velvet-ensemble"))
                {
                    assert!(
                        render(&scene, passage).unwrap()
                            == play_program(scene.id, &passage.score).unwrap()
                    );
                }
                let takes = match_group(tracks).unwrap();
                let images: Vec<_> = takes
                    .iter()
                    .map(|take| {
                        assert!((take.matched.lufs + 23.).abs() < 0.05);
                        let image = measure(take.samples.as_chunks::<2>().0.iter().copied());
                        assert!(image.mono_db > -1.0 && image.bands_db[0] > -1.0);
                        assert!(image.bands_db.iter().all(|n| n.is_finite()));
                        image
                    })
                    .collect();
                for alternate in &images[1..] {
                    assert!(alternate.correlation < images[0].correlation - 0.04);
                }
            })
            .unwrap()
            .join()
            .unwrap();
    }
}

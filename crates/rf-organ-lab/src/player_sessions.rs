// SPDX-License-Identifier: GPL-2.0-or-later
//! Compare the plugin's catalogued programs with identical MIDI performances.
use crate::listening::{
    encode_clip, levels,
    performance::{Performance, Style},
    recording, render,
};
use crate::{captures::SAMPLE_RATE, wav::encode_f32};
use rf_organ_plugin::presets;
use serde_json::{Value, json};
use std::{error::Error, fmt::Write, fs, path::Path};

const PAIRS: [(Style, &str, &str, &str); 4] = [
    (Style::Jazz, "Jazz", "jazz-trio", "club-oak"),
    (Style::Gospel, "Gospel", "gospel-full", "sunday-lift"),
    (Style::Legato, "Legato", "ballad-chorus", "night-glass"),
    (Style::Rock, "Rock", "full-shout", "iron-stack"),
];

fn comparison(
    directory: &Path,
    report: &mut String,
    style: &str,
    ids: [&str; 2],
    pass: &str,
    score: &Performance,
) -> Result<Value, Box<dyn Error>> {
    let pair = [render(ids[0], score)?, render(ids[1], score)?];
    for (id, raw) in ids.iter().zip(&pair) {
        fs::write(
            directory.join(format!("{pass}-{id}.wav")),
            encode_f32(raw, 2, SAMPLE_RATE)?,
        )?;
    }
    let mut clips = Vec::new();
    for (id, take) in ids.into_iter().zip(levels::match_group(pair)?) {
        let (_, name, _, _) = presets()
            .into_iter()
            .find(|p| p.0 == id)
            .ok_or("Unknown program")?;
        writeln!(
            report,
            "{pass},{id},{:.3},{:.3},{:.3},{:.3},{:.3}",
            take.raw.lufs, take.raw.peak_db, take.gain_db, take.matched.lufs, take.matched.peak_db
        )?;
        clips.push(json!({"id":id,"name":name,"pcm":encode_clip(&take.samples)}));
    }
    Ok(json!({"style":style,"pass":pass,"clips":clips}))
}

pub fn run(directory: &Path, midi: Option<&Path>) -> Result<(), Box<dyn Error>> {
    let recording = midi.map(recording::read).transpose()?;
    let raw = directory.join("raw");
    fs::create_dir_all(&raw)?;
    let mut report =
        String::from("pass,program,raw_lufs,raw_dbtp,gain_db,matched_lufs,matched_dbtp\n");
    let mut trials = Vec::new();
    for (style, label, original, new) in PAIRS {
        for (pass, second) in [("first", false), ("fresh", true)] {
            trials.push(comparison(
                &raw,
                &mut report,
                label,
                [original, new],
                pass,
                &Performance::score(style, second),
            )?);
        }
        if let Some(score) = &recording {
            trials.push(comparison(
                &raw,
                &mut report,
                label,
                [original, new],
                "recorded",
                score,
            )?);
        }
    }
    fs::write(directory.join("levels.csv"), report)?;
    let session = json!({"version":env!("CARGO_PKG_VERSION"),"rate":SAMPLE_RATE,"trials":trials});
    let page = include_str!("player_sessions/listen.html")
        .replace(
            "/* PLAYER_SCRIPT */",
            include_str!("player_sessions/listen.js"),
        )
        .replace(
            "/* SESSION_DATA */",
            &session.to_string().replace('<', "\\u003c"),
        );
    fs::write(directory.join("listen.html"), page)?;
    println!(
        "RF_ORGAN_PLAYER_SESSIONS path={} comparisons={}",
        directory.display(),
        trials.len()
    );
    Ok(())
}

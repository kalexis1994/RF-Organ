// SPDX-License-Identifier: GPL-2.0-or-later
//! Compare the plugin's catalogued programs with identical MIDI performances.
mod levels;
mod performance;
mod recording;

use crate::{captures::SAMPLE_RATE, wav::encode_f32};
use base64::{Engine, engine::general_purpose::STANDARD};
use performance::{Performance, Style};
use rackforge_plugin_sdk::{MidiEvent, Processor};
use rf_organ_plugin::{MAX_EVENTS, RfOrganProcessor, presets};
use serde_json::{Value, json};
use std::{error::Error, fmt::Write, fs, path::Path};

const BLOCK: u32 = 480;
const PAIRS: [(Style, &str, &str, &str); 4] = [
    (Style::Jazz, "Jazz", "jazz-trio", "club-oak"),
    (Style::Gospel, "Gospel", "gospel-full", "sunday-lift"),
    (Style::Legato, "Legato", "ballad-chorus", "night-glass"),
    (Style::Rock, "Rock", "full-shout", "iron-stack"),
];

fn render(id: &str, take: &Performance) -> Result<Vec<f32>, Box<dyn Error>> {
    let mut processor = RfOrganProcessor::default();
    if !processor.load_preset(id) || !processor.prepare(SAMPLE_RATE.into(), BLOCK, 0, 2) {
        return Err(format!("Could not prepare {id}").into());
    }
    // Start each performance with the cabinet already at its program speed.
    let mut warmup = [0.; BLOCK as usize * 2];
    for _ in 0..4 * SAMPLE_RATE / BLOCK {
        processor.process(&[], &mut warmup, &[], &[], BLOCK, 0, 2);
    }
    let mut samples = vec![0.; 2 * take.frames as usize];
    let mut events = take.events.iter().peekable();
    let mut batch = Vec::with_capacity(MAX_EVENTS);
    for (i, chunk) in samples.chunks_mut(2 * BLOCK as usize).enumerate() {
        let start = i as u32 * BLOCK;
        let frames = chunk.len() as u32 / 2;
        batch.clear();
        while let Some(e) = events.next_if(|e| e.frame < start + frames) {
            if batch.len() == MAX_EVENTS {
                return Err("Too many MIDI events in a single block".into());
            }
            batch.push(MidiEvent {
                frame: e.frame - start,
                data: e.data,
                length: 3,
            });
        }
        processor.process(&[], chunk, &batch, &[], frames, 0, 2);
    }
    if events.next().is_some() {
        return Err("Event outside render".into());
    }
    Ok(samples)
}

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
    for (id, take) in ids.into_iter().zip(levels::match_pair(pair)?) {
        let (_, name, _, _) = presets()
            .into_iter()
            .find(|p| p.0 == id)
            .ok_or("Unknown program")?;
        writeln!(
            report,
            "{pass},{id},{:.3},{:.3},{:.3},{:.3},{:.3}",
            take.raw.lufs, take.raw.peak_db, take.gain_db, take.matched.lufs, take.matched.peak_db
        )?;
        let pcm: Vec<u8> = take
            .samples
            .iter()
            .flat_map(|x| ((x * 32767.).round() as i16).to_le_bytes())
            .collect();
        clips.push(json!({"id":id,"name":name,"pcm":STANDARD.encode(pcm)}));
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

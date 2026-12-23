// SPDX-License-Identifier: GPL-2.0-or-later
//! Host-path rendering for blind comparisons.
pub mod levels;
pub mod performance;
pub mod recording;
pub mod stereo;

use crate::captures::SAMPLE_RATE;
use base64::{Engine, engine::general_purpose::STANDARD};
use performance::Performance;
use rackforge_plugin_sdk::{MidiEvent, Processor};
use rf_organ_plugin::{MAX_EVENTS, RfOrganProcessor};
use std::error::Error;

const BLOCK: u32 = 480;

pub fn encode_clip(samples: &[f32]) -> String {
    let pcm: Vec<u8> = samples
        .iter()
        .flat_map(|x| ((x * 32767.).round() as i16).to_le_bytes())
        .collect();
    STANDARD.encode(pcm)
}

pub fn render(id: &str, take: &Performance) -> Result<Vec<f32>, Box<dyn Error>> {
    render_with(id, take, &[], |processor| processor.load_preset(id))
}

pub fn render_with(
    id: &str,
    take: &Performance,
    overrides: &[(u32, f64)],
    load: impl FnOnce(&mut RfOrganProcessor) -> bool,
) -> Result<Vec<f32>, Box<dyn Error>> {
    let mut processor = RfOrganProcessor::default();
    if !load(&mut processor)
        || overrides
            .iter()
            .any(|&(index, value)| !processor.set_parameter(index, value))
        || !processor.prepare(SAMPLE_RATE.into(), BLOCK, 0, 2)
    {
        return Err(format!("Could not prepare {id}").into());
    }
    // Start each performance with the cabinet already at its program speed.
    let mut warmup = [0.; BLOCK as usize * 2];
    for _ in 0..4 * SAMPLE_RATE / BLOCK {
        processor.process(&[], &mut warmup, &[], &[], BLOCK, 0, 2);
    }
    let mut samples = vec![0.; 2 * take.frames as usize];
    // A chord can append its first note-off before a later note-on.
    // Stable ordering preserves the player's intent for simultaneous events.
    let mut timeline: Vec<_> = take.events.iter().collect();
    timeline.sort_by_key(|event| event.frame);
    let mut events = timeline.into_iter().peekable();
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

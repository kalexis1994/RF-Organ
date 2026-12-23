// SPDX-License-Identifier: GPL-2.0-or-later
//! An optional short performance exported from a keyboard session.
//! Only notes, expression and the rotary controls enter the comparison.
use super::performance::Performance;
use crate::captures::SAMPLE_RATE;
use midly::{Format, MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use rackforge_plugin_sdk::MidiEvent;
use std::{error::Error, fs, path::Path};

pub fn read(path: &Path) -> Result<Performance, Box<dyn Error>> {
    if fs::metadata(path)?.len() > 1024 * 1024 {
        return Err("Choose a short MIDI file under 1 MiB".into());
    }
    parse(&fs::read(path)?)
}

fn parse(bytes: &[u8]) -> Result<Performance, Box<dyn Error>> {
    let file = Smf::parse(bytes)?;
    let Timing::Metrical(ppqn) = file.header.timing else {
        return Err("Use metrical MIDI timing".into());
    };
    if ppqn.as_int() == 0 || file.header.format == Format::Sequential {
        return Err("Use a type 0 or type 1 MIDI performance with positive PPQN".into());
    }
    let mut timeline = Vec::new();
    for track in file.tracks {
        let mut tick = 0_u64;
        for e in track {
            tick += u64::from(e.delta.as_int());
            timeline.push((tick, e.kind));
        }
    }
    timeline.sort_by_key(|e| e.0);
    let (mut last, mut tempo, mut elapsed) = (0, 500_000_u32, 0_u128);
    let mut events = Vec::new();
    let mut has_note = false;
    for (tick, kind) in timeline {
        elapsed += u128::from(tick - last) * u128::from(tempo);
        last = tick;
        let (channel, message) = match kind {
            TrackEventKind::Meta(MetaMessage::Tempo(value)) => {
                tempo = value.as_int();
                if tempo == 0 {
                    return Err("Zero tempo".into());
                }
                continue;
            }
            TrackEventKind::Midi { channel, message } if channel.as_int() < 3 => {
                (channel.as_int(), message)
            }
            _ => continue,
        };
        let data = match message {
            MidiMessage::NoteOn { key, vel } => {
                has_note |= vel.as_int() != 0;
                [0x90 | channel, key.as_int(), vel.as_int()]
            }
            MidiMessage::NoteOff { key, vel } => [0x80 | channel, key.as_int(), vel.as_int()],
            MidiMessage::Controller { controller, value }
                if matches!(controller.as_int(), 1 | 4 | 11 | 64) =>
            {
                [0xb0 | channel, controller.as_int(), value.as_int()]
            }
            _ => continue,
        };
        let frame = elapsed * u128::from(SAMPLE_RATE) / (u128::from(ppqn.as_int()) * 1_000_000);
        if frame > u128::from(30 * SAMPLE_RATE) {
            return Err("Use a performance of at most 30 seconds".into());
        }
        events.push(MidiEvent {
            frame: frame as u32,
            data,
            length: 3,
        });
    }
    if !has_note {
        return Err("No notes on MIDI channels 1 to 3".into());
    }
    let frames = events.last().unwrap().frame + SAMPLE_RATE;
    Ok(Performance { events, frames })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_conductor_track_tempo_to_second_track() {
        let bytes = b"MThd\0\0\0\x06\0\x01\0\x02\0\x60MTrk\0\0\0\x0b\x60\xff\x51\x03\x0f\x42\x40\0\xff\x2f\0MTrk\0\0\0\x10\0\x91\x3c\x50\x60\xb0\x40\x7f\x60\x81\x3c\0\0\xff\x2f\0";
        let take = parse(bytes).unwrap();
        assert_eq!(take.events[0].data, [0x91, 60, 80]);
        assert_eq!(take.events[1].frame, 24000);
        assert_eq!(take.events[2].frame, 72000);
        assert!(parse(&bytes[..10]).is_err());
    }
}

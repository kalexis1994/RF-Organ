// SPDX-License-Identifier: GPL-2.0-or-later
//! Deterministic gestures in milliseconds. Each second take changes
//! the voicing and timing and is reserved for the listening test.
use crate::captures::SAMPLE_RATE;
use rackforge_plugin_sdk::MidiEvent;

pub struct Performance {
    pub events: Vec<MidiEvent>,
    pub frames: u32,
}

const MS: u32 = SAMPLE_RATE / 1000;

#[derive(Clone, Copy)]
pub enum Style {
    Jazz,
    Gospel,
    Legato,
    Rock,
}

impl Performance {
    pub fn chord(&mut self, at: u32, length: u32, notes: &[u8], spread: u32, velocity: u8) {
        for (index, &note) in notes.iter().enumerate() {
            let onset = at + index as u32 * spread;
            self.events.push(MidiEvent {
                frame: onset * MS,
                data: [0x90, note, velocity],
                length: 3,
            });
            self.events.push(MidiEvent {
                frame: (at + length) * MS,
                data: [0x80, note, 52],
                length: 3,
            });
        }
    }

    pub fn control(&mut self, at: u32, cc: u8, value: u8) {
        self.events.push(MidiEvent {
            frame: at * MS,
            data: [0xb0, cc, value],
            length: 3,
        });
    }

    pub(crate) fn swell(&mut self, at: u32, from: u8, to: u8) {
        for step in 0..=100 {
            let value = u32::from(from) * (100 - step) + u32::from(to) * step;
            self.control(at + step * 16, 11, (value / 100) as u8);
        }
    }

    pub fn score(style: Style, second: bool) -> Self {
        let mut take = Self {
            events: Vec::new(),
            frames: 6000 * MS,
        };
        match style {
            Style::Jazz => {
                let line = if second {
                    [69, 72, 76, 79, 78, 76, 72, 71, 67, 64, 62, 60]
                } else {
                    [60, 63, 65, 66, 67, 70, 72, 75, 74, 70, 67, 63]
                };
                for (i, note) in line.into_iter().enumerate() {
                    let beat = i as u32 / 2;
                    let swing = if second { 194 } else { 219 };
                    let at = 100 + beat * 340 + (i as u32 % 2) * swing;
                    let duration = if i % 2 == 0 { swing + 18 } else { 84 };
                    take.chord(at, duration, &[note], 0, if i % 2 == 0 { 97 } else { 66 });
                }
                let chords = if second {
                    [[53, 60, 64, 69], [55, 59, 65, 69], [52, 59, 62, 67]]
                } else {
                    [[55, 62, 65, 70], [56, 60, 65, 70], [51, 58, 62, 67]]
                };
                for (i, notes) in chords.iter().enumerate() {
                    take.chord(2350 + i as u32 * 905, [320, 560, 1240][i], notes, 5, 92);
                }
            }
            Style::Gospel => {
                let chords = if second {
                    [
                        [48, 55, 60, 64, 69, 74],
                        [50, 57, 60, 65, 69, 76],
                        [43, 55, 59, 65, 69, 74],
                    ]
                } else {
                    [
                        [46, 53, 58, 62, 65, 72],
                        [43, 50, 58, 62, 65, 69],
                        [41, 53, 57, 60, 65, 67],
                    ]
                };
                take.swell(0, 76, 124);
                take.chord(100, 1380, &chords[0], 14, 82);
                take.control(1290, 64, 127);
                take.control(1440, 64, 0);
                take.chord(1570, 1310, &chords[1], 6, 110);
                let start = if second { 55 } else { 50 };
                for i in 0..12 {
                    take.chord(2920 + i * 24, 105, &[start + i as u8], 0, 90);
                }
                take.chord(3250, 2220, &chords[2], 9, 112);
                take.swell(3660, 124, 84);
            }
            Style::Legato => {
                let chords = if second {
                    [[50, 57, 65], [53, 60, 67], [55, 62, 69], [52, 59, 67]]
                } else {
                    [[48, 55, 64], [52, 59, 67], [53, 60, 69], [50, 57, 65]]
                };
                take.swell(0, 58, 111);
                for (i, notes) in chords.iter().enumerate() {
                    take.chord(110 + i as u32 * 1300, 1400, notes, 22, 49);
                }
                take.swell(3650, 111, 56);
            }
            Style::Rock => {
                let roots = if second {
                    [45, 45, 48, 50, 48, 45, 43, 45]
                } else {
                    [40, 40, 43, 45, 47, 45, 43, 40]
                };
                for (i, root) in roots.into_iter().enumerate() {
                    take.chord(
                        100 + i as u32 * 620,
                        [315, 480, 270, 550, 480, 300, 280, 1000][i],
                        &[root, root + 7, root + 12, root + 19],
                        3,
                        119,
                    );
                }
                take.control(1500, 1, 0);
                take.control(3460, 1, 127);
            }
        }
        take.events.sort_by_key(|event| event.frame);
        take
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_have_distinct_takes_and_release_every_key() {
        for style in [Style::Jazz, Style::Gospel, Style::Legato, Style::Rock] {
            let takes = [false, true].map(|t| Performance::score(style, t));
            assert!(
                takes[0]
                    .events
                    .iter()
                    .map(|e| e.data)
                    .ne(takes[1].events.iter().map(|e| e.data))
            );
            for take in takes {
                let mut held = [false; 128];
                for e in take.events {
                    assert!(e.frame < take.frames);
                    let [status, key, _] = e.data;
                    if status == 0xb0 {
                        continue;
                    }
                    assert_ne!(held[key as usize], status == 0x90);
                    held[key as usize] = status == 0x90;
                }
                assert!(!held.contains(&true));
            }
        }
    }
}

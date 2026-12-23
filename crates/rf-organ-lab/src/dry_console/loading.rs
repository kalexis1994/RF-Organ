// SPDX-License-Identifier: GPL-2.0-or-later
//! Separate observed compression at the output from hypothetical loading
//! at the generator. Keep all probes phase aligned and with leakage off.
use super::RATE;
use crate::{
    analysis::clean_engine,
    signal::{decibels, rms},
    wheel_levels,
};
use rf_organ_dsp::{MANUAL_FIRST_NOTE, OrganPart, Registration, drawbar_wheel};
use std::fmt::Write;

fn chord(upper: &[u8], lower: &[u8], linear: bool) -> Result<Vec<f64>, String> {
    let mut organ = clean_engine()?;
    if !linear {
        assert!(organ.set_transformer(0.38, 0.32));
        assert!(organ.set_console(0.32, 0., 0.));
    }
    for (part, bus, notes) in [(OrganPart::Upper, 2, upper), (OrganPart::Lower, 3, lower)] {
        assert!(organ.set_manual_drawbar(part, Registration::AdjustB, bus, 8));
        for &note in notes {
            assert!(organ.note_on_part(part, note, 0.8));
        }
    }
    for _ in 0..RATE / 4 {
        organ.next_sample();
    }
    Ok((0..RATE / 4)
        .map(|_| f64::from(organ.next_sample()[0]))
        .collect())
}

fn compression(upper: &[u8], lower: &[u8], linear: bool) -> Result<f64, String> {
    let both = chord(upper, lower, linear)?;
    let mut aligned = chord(upper, &[], linear)?;
    for (sample, extra) in aligned.iter_mut().zip(chord(&[], lower, linear)?) {
        *sample += extra;
    }
    let reference = rms(&aligned);
    if reference < 1e-7 {
        return Err("Missing single-manual reference".into());
    }
    Ok(decibels(rms(&both) / reference))
}

pub(super) fn report() -> Result<String, String> {
    let wiring = wheel_levels::wiring()?;
    let impedance = wheel_levels::source_impedance()?;
    let mut out = String::from(
        "upper_8ft_midi,lower_4ft_midi,shared_wheels,linear_db,driven_db,two_wire_estimate_db\n",
    );
    for upper in [48, 60, 72] {
        for interval in [0, 7] {
            let lower = upper - 12 + interval;
            let key = |note: u8| usize::from(note - MANUAL_FIRST_NOTE);
            let a = drawbar_wheel(key(upper), 2).unwrap();
            let b = drawbar_wheel(key(lower), 3).unwrap();
            let estimate = if a == b {
                let wire = |note, bus| {
                    wiring
                        .iter()
                        .find(|w| w.key == key(note) && w.drawbar == bus && w.wheel == a)
                        .map(|w| w.ohms)
                        .ok_or("No matching resistance wire")
                };
                let r = wire(upper, 2)?;
                let s = wire(lower, 3)?;
                let z = impedance[a];
                // A unit source feeding just two parallel wires. Other
                // closed contacts and reactive impedances are unknown.
                let both = 1. / (z + r * s / (r + s));
                let separate = 1. / (z + r) + 1. / (z + s);
                decibels(both / separate)
            } else {
                0.
            };
            writeln!(
                out,
                "{upper},{lower},{},{:.6},{:.6},{estimate:.4}",
                usize::from(a == b),
                compression(&[upper], &[lower], true)?,
                compression(&[upper], &[lower], false)?
            )
            .unwrap();
        }
    }
    for n in [2, 4] {
        let upper = &[60, 64, 67, 71][..n];
        let lower = &[48, 52, 55, 59][..n];
        writeln!(
            out,
            "chord_{n},chord_{n},{n},{:.6},{:.6},",
            compression(upper, lower, true)?,
            compression(upper, lower, false)?
        )
        .unwrap();
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_and_distinct_wheels_have_phase_aligned_controls() {
        for lower in [48, 55] {
            assert!(compression(&[60], &[lower], true).unwrap().abs() < 0.001);
            assert!(compression(&[60], &[lower], false).unwrap() < 0.);
        }
    }
}

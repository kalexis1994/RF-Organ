// SPDX-License-Identifier: GPL-2.0-or-later
//! Isolate recovery from decay. Keep the measured strike at the same
//! absolute sample so that generator phase cannot masquerade as recharge.
use super::RATE;
use crate::{
    analysis::clean_engine,
    signal::{decibels, peak},
};
use rf_organ_dsp::{PercussionDecay, PercussionHarmonic};
use std::fmt::Write;

fn second_strike(
    note: u8,
    harmonic: PercussionHarmonic,
    decay: PercussionDecay,
    gap: usize,
) -> Result<f64, String> {
    let mut organ = clean_engine()?;
    organ.set_percussion_enabled(true);
    organ.set_percussion_harmonic(harmonic);
    organ.set_percussion_decay(decay);
    assert!(organ.note_on(note, 1.));
    let second = RATE * 3;
    for frame in 0..second {
        if frame == second - gap * RATE / 1000 {
            assert!(organ.note_off(note, 1.));
        }
        organ.next_sample();
    }
    if gap == 0 {
        assert!(organ.note_off(note, 1.));
    }
    assert!(organ.note_on(note, 1.));
    let samples = (0..RATE / 20)
        .map(|_| f64::from(organ.next_sample()[0]))
        .collect::<Vec<_>>();
    Ok(peak(&samples))
}

pub(super) fn report() -> Result<String, String> {
    let mut out = String::from("note,harmonic,decay,gap_ms,peak,relative_db\n");
    for (note, harmonic, decay) in [
        (60, PercussionHarmonic::Third, PercussionDecay::Fast),
        (67, PercussionHarmonic::Second, PercussionDecay::Slow),
    ] {
        let reference = second_strike(note, harmonic, decay, 1600)?;
        if reference < 1e-7 {
            return Err("No recovered percussion strike".into());
        }
        for gap in [0, 5, 10, 25, 50, 100, 200, 400, 800, 1600] {
            let level = if gap == 1600 {
                reference
            } else {
                second_strike(note, harmonic, decay, gap)?
            };
            writeln!(
                out,
                "{note},{harmonic:?},{decay:?},{gap},{level:.9},{:.4}",
                decibels(level / reference)
            )
            .unwrap();
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery_depends_on_the_gap_even_at_fixed_generator_phase() {
        let strike =
            |gap| second_strike(60, PercussionHarmonic::Third, PercussionDecay::Fast, gap).unwrap();
        let short = strike(25);
        let medium = strike(100);
        let long = strike(400);
        assert!(short > 0. && short < medium && medium < long);
    }
}

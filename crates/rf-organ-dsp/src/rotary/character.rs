// SPDX-License-Identifier: GPL-2.0-or-later
//! Optional moving first returns and a mono three-voice send into the cabinet.
use super::{CABINET_HALF_M, DelayLine, Placement, Rotor, TAU, microphone_path, small_rotation};

/// Centre delay in seconds, excursion in seconds, rate in Hz.
/// Provisional voicing for three non-unison pitch trajectories.
const VOICES: [(f32, f32, f32); 3] = [
    (0.010, 0.0021, 0.61),
    (0.014, 0.0015, 0.96),
    (0.018, 0.0009, 1.67),
];

struct Voice {
    centre: f32,
    excursion: f32,
    step: (f32, f32),
    sine: f32,
    cosine: f32,
}

impl Voice {
    fn new(rate: f32, (centre, excursion, hz): (f32, f32, f32)) -> Self {
        Self {
            centre: centre * rate,
            excursion: excursion * rate,
            step: small_rotation(TAU * hz / rate),
            sine: 0.0,
            cosine: 1.0,
        }
    }

    fn advance(&mut self) -> f32 {
        let (sin, cos) = self.step;
        let s = self.sine * cos + self.cosine * sin;
        let c = self.cosine * cos - self.sine * sin;
        // One inverse square root refinement keeps the oscillator on the unit circle.
        let normalize = 1.5 - 0.5 * (s * s + c * c);
        self.sine = s * normalize;
        self.cosine = c * normalize;
        self.centre + self.excursion * self.sine
    }
}

pub(super) struct Ensemble {
    voices: [Voice; 3],
    history: DelayLine,
}

impl Ensemble {
    pub(super) fn new(rate: f32) -> Self {
        Self {
            voices: VOICES.map(|v| Voice::new(rate, v)),
            history: DelayLine::new(),
        }
    }

    pub(super) fn clear(&mut self) {
        self.history.clear();
    }

    pub(super) fn process(&mut self, input: f32, mix: f32) -> f32 {
        // Warm the common history even in bypass so live changes start cleanly.
        self.history.push(input);
        let mut sum = 0.0;
        for voice in &mut self.voices {
            let delay = voice.advance();
            if mix > 0.0 {
                sum += self.history.read(delay);
            }
        }
        input + mix * (sum / self.voices.len() as f32 - input)
    }
}

/// Mirror each pickup across the opposite wall, assuming a square footprint.
/// The horn and drum rotate independently even when their stands coincide.
pub(super) fn mirror(place: Placement) -> Placement {
    let width = 2.0 * CABINET_HALF_M;
    if place.distance > 0.0 {
        Placement::new(-width - place.distance, place.lateral)
    } else {
        Placement::new(0.0, -width.copysign(place.lateral) - place.lateral)
    }
}

pub(super) struct WallReturn<'a> {
    pub rotor: &'a Rotor,
    pub radius: f32,
    pub delay: &'a DelayLine,
    pub samples_per_metre: f32,
    pub latency: f32,
    pub directivity: (f32, f32),
}

impl WallReturn<'_> {
    pub fn at(&self, image: Placement) -> f32 {
        let path = microphone_path(
            image,
            self.radius,
            self.rotor.sine,
            self.rotor.cosine,
            self.samples_per_metre,
            0.0,
        );
        let (away, facing) = self.directivity;
        self.delay.read(path.delay_samples - self.latency)
            * path.gain
            * (away + facing * path.facing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delay_sweeps_fit_the_history_and_clear_without_a_tail() {
        for rate in [crate::SAMPLE_RATE_MIN, 48_000.0, crate::SAMPLE_RATE_MAX] {
            let mut send = Ensemble::new(rate);
            for voice in &send.voices {
                assert!(voice.centre - voice.excursion > 1.0);
                assert!(voice.centre + voice.excursion < (super::super::DELAY_CAPACITY - 2) as f32);
            }
            for _ in 0..super::super::DELAY_CAPACITY {
                assert_eq!(send.process(0.75, 0.0), 0.75);
            }
            assert_eq!(send.process(0., 1.), 0.75);
            send.clear();
            for _ in 0..super::super::DELAY_CAPACITY {
                assert_eq!(send.process(0., 1.), 0.);
            }
        }
    }

    #[test]
    fn opposing_wall_images_reverse_the_direction_of_motion() {
        let stand = Placement::new(0., CABINET_HALF_M + 0.15);
        let image = mirror(stand);
        let radius = super::super::HORN_RADIUS_DEFAULT_M;
        let path = |place, sine| microphone_path(place, radius, sine, 0., 1., 0.).length;
        assert!(path(stand, 1.) < path(stand, -1.));
        assert!(path(image, 1.) > path(image, -1.));
    }
}

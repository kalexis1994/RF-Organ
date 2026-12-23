// SPDX-License-Identifier: GPL-2.0-or-later
//! Linear-phase interpolation and anti-alias filtering around the
//! nonlinear Leslie amplifier only. Both passes use the same kernel.

const HISTORY: usize = 12;
const CENTRE: usize = HISTORY / 2;

// sinc(x) * (0.42 + 0.5 cos(pi x/6) + 0.08 cos(pi x/3)) for
// x = i - 6 + phase. Normalize each row to unity DC. Phase zero
// is the single centre tap. The last quarter mirrors the first.
#[rustfmt::skip]
const PHASES: [[f32; HISTORY]; 3] = [
    [-6.072864e-05, 0.0020860056, -0.010327505, 0.033387776, -0.09049111, 0.2816103, 0.89388037, -0.15075976, 0.05548871, -0.01921291, 0.005025878, -0.0006270763],
    [-0.00036561632, 0.004698855, -0.020121561, 0.061115067, -0.16410838, 0.6187816, 0.6187816, -0.16410838, 0.061115067, -0.020121561, 0.004698855, -0.00036561632],
    [-0.0006270763, 0.005025878, -0.01921291, 0.05548871, -0.15075976, 0.89388037, 0.2816103, -0.09049111, 0.033387776, -0.010327505, 0.0020860056, -6.072864e-05],
];

#[derive(Default)]
struct History([f32; HISTORY]);

impl History {
    #[inline]
    fn push(&mut self, sample: f32) {
        self.0.copy_within(..HISTORY - 1, 1);
        self.0[0] = sample;
    }

    #[inline]
    fn project(&self, weights: &[f32; HISTORY]) -> f32 {
        self.0.iter().zip(weights).map(|(x, w)| x * w).sum()
    }
}

#[derive(Clone, Copy)]
pub(super) enum Rate {
    Native,
    Double,
    Quad,
}

impl Rate {
    pub(super) fn for_host(hz: f32) -> Self {
        if hz <= 48_000. {
            Self::Quad
        } else if hz <= 96_000. {
            Self::Double
        } else {
            Self::Native
        }
    }

    pub(super) const fn factor(self) -> usize {
        match self {
            Self::Native => 1,
            Self::Double => 2,
            Self::Quad => 4,
        }
    }
}

pub(super) struct AmpResampler {
    rate: Rate,
    input: History,
    output: [History; 4],
}

impl AmpResampler {
    pub(super) fn new(rate: Rate) -> Self {
        Self {
            rate,
            input: History::default(),
            output: Default::default(),
        }
    }

    pub(super) fn clear(&mut self) {
        *self = Self::new(self.rate);
    }

    pub(super) fn latency(&self) -> usize {
        match self.rate {
            Rate::Native => 0,
            _ => 2 * CENTRE,
        }
    }

    #[inline]
    pub(super) fn process(&mut self, x: f32, mut circuit: impl FnMut(f32) -> f32) -> f32 {
        if matches!(self.rate, Rate::Native) {
            return circuit(x);
        }
        self.input.push(x);
        self.output[0].push(circuit(self.input.0[CENTRE]));
        let mut sum = self.output[0].0[CENTRE];
        let factor = self.rate.factor();
        for phase in 1..factor {
            let quarter = phase * (4 / factor);
            // Nonzero synthesis phases use the preceding frame,
            // mirrored around the sample at which we decimate.
            sum += self.output[phase].project(&PHASES[3 - quarter]);
            let interpolated = self.input.project(&PHASES[quarter - 1]);
            self.output[phase].push(circuit(interpolated));
        }
        sum / factor as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impulse_has_the_reported_delay_and_unit_dc_gain() {
        for rate in [Rate::Native, Rate::Double, Rate::Quad] {
            let mut filter = AmpResampler::new(rate);
            let mut impulse = [0.; 32];
            for (i, y) in impulse.iter_mut().enumerate() {
                *y = filter.process(f32::from(i == 0), |v| v);
            }
            let centre = filter.latency();
            assert!((impulse.iter().sum::<f32>() - 1.).abs() < 1e-5);
            assert!(impulse[centre] > 0.85);
            for i in 0..centre {
                assert!((impulse[centre - i] - impulse[centre + i]).abs() < 1e-6);
            }
            filter.process(1., |x| x);
            filter.clear();
            for _ in 0..32 {
                assert_eq!(filter.process(0., |x| x), 0.);
            }
        }
    }
}

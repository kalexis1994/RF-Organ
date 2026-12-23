// SPDX-License-Identifier: GPL-2.0-or-later

//! Shared electrical edge response with independent spring models.

pub(crate) enum Bounce {
    Manual { restitution: f32 },
    Pedal,
}

#[derive(Clone, Copy)]
pub(crate) struct Contact {
    pub wheel: u8,
    /// What this contact's tapering wire lets through of its wheel.
    pub taper: f32,
    pub gate: f32,
    closed: bool,
    /// How much of the way the gate travels per sample once the contact is
    /// making. One is the abrupt arrival a console gives and anything less is
    /// the same contact closing more gently.
    rise: f32,
    target: bool,
    delay: u32,
    bounce_left: u32,
    period: u16,
    period_left: u16,
    noise: u32,
    /// How far this contact still travels between touches, as a share of
    /// its first bounce. See `crate::manual::BOUNCE_RESTITUTION`.
    bounce_travel: f32,
}

impl Contact {
    pub const EMPTY: Self = Self {
        wheel: 0,
        taper: 1.0,
        gate: 0.0,
        closed: false,
        rise: 1.0,
        target: false,
        delay: 0,
        bounce_left: 0,
        period: 1,
        period_left: 0,
        noise: 1,
        bounce_travel: 1.0,
    };

    pub fn schedule(
        &mut self,
        target: bool,
        delay: u32,
        bounce: u32,
        period: u16,
        seed: u32,
        rise: f32,
    ) {
        self.rise = rise;
        self.target = target;
        self.delay = delay;
        self.bounce_left = bounce;
        self.period = period.max(1);
        self.period_left = 0;
        self.noise = seed.max(1);
        self.bounce_travel = 1.0;
    }

    /// A contact with nothing left to do: no delay to count down, no bounce
    /// left, and its gate already where the key put it. Ticking it again
    /// cannot change anything, which is what lets the scan skip whole keys.
    pub fn settled(&self) -> bool {
        self.delay == 0 && self.bounce_left == 0 && self.gate == if self.target { 1.0 } else { 0.0 }
    }

    #[cfg(test)]
    pub fn rise(&self) -> f32 {
        self.rise
    }

    pub fn reset(&mut self) {
        *self = Self {
            wheel: self.wheel,
            taper: self.taper,
            ..Self::EMPTY
        };
    }

    /// The spring chooses an electrical destination. Every edge, including
    /// the last edge of a bounce, goes through the same click control.
    pub fn tick(&mut self, bounce: Bounce) -> bool {
        if self.delay > 0 {
            self.delay -= 1;
            return false;
        }
        if self.bounce_left > 0 {
            self.advance_bounce(bounce);
        }
        if self.bounce_left == 0 {
            self.closed = self.target;
        }
        let before = self.gate;
        self.gate = if self.closed {
            (before + self.rise).min(1.0)
        } else {
            (before - self.rise).max(0.0)
        };
        self.gate != before
    }

    fn advance_bounce(&mut self, bounce: Bounce) {
        self.bounce_left -= 1;
        if self.period_left > 0 {
            self.period_left -= 1;
            return;
        }
        self.period_left = self.period;
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        let travelling = match bounce {
            Bounce::Manual { restitution } => {
                let draw = (self.noise >> 8) as f32 / (1_u32 << 24) as f32;
                let travelling = draw < self.bounce_travel;
                self.bounce_travel *= restitution;
                travelling
            }
            Bounce::Pedal => self.noise & 3 != 0,
        };
        self.closed = self.target != travelling;
    }
}

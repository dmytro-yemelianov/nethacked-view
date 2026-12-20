//! A value that glides from one number to another in a fixed time.

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Glide {
    pub from: f32,
    pub to: f32,
    pub t: u32,
    pub dur: u32,
}

impl Glide {
    pub fn at(v: f32) -> Glide {
        Glide {
            from: v,
            to: v,
            t: 0,
            dur: 0,
        }
    }

    pub fn to(from: f32, to: f32, dur: u32) -> Glide {
        Glide {
            from,
            to,
            t: 0,
            dur,
        }
    }

    pub fn done(&self) -> bool {
        self.t >= self.dur
    }

    pub fn advance(&mut self, ms: u32) {
        self.t = (self.t + ms).min(self.dur);
    }

    /// The value now, eased at both ends.
    pub fn value(&self) -> f32 {
        if self.dur == 0 {
            return self.to;
        }
        let f = (self.t as f32 / self.dur as f32).clamp(0.0, 1.0);
        let e = f * f * (3.0 - 2.0 * f);
        self.from + (self.to - self.from) * e
    }
}

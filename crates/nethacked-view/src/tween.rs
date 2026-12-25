//! A value that glides from one number to another in a fixed time.
//!
//! A glide starts at the speed the value already has and comes to rest at
//! its end. From rest it is eased at both ends; one that takes over from
//! another goes on without a jerk.

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Glide {
    pub from: f32,
    pub to: f32,
    /// The way it would go in its whole time at the speed it starts with.
    run: f32,
    /// Microseconds: gone, and in all.
    t: u32,
    dur: u32,
}

impl Glide {
    pub fn at(v: f32) -> Glide {
        Glide {
            from: v,
            to: v,
            run: 0.0,
            t: 0,
            dur: 0,
        }
    }

    /// From rest, in `ms` milliseconds.
    pub fn to(from: f32, to: f32, ms: u32) -> Glide {
        Glide {
            from,
            to,
            run: 0.0,
            t: 0,
            dur: ms * 1000,
        }
    }

    /// From where the value is, at the speed it has, to `to`. It never goes
    /// past its end, nor back first.
    pub fn onward(&self, to: f32, ms: u32) -> Glide {
        let mut g = Glide::to(self.value(), to, ms);
        let way = g.to - g.from;
        let run = self.speed() * g.dur as f32;
        // Up to three times the way the curve stays between its ends.
        g.run = if way >= 0.0 {
            run.clamp(0.0, 3.0 * way)
        } else {
            run.clamp(3.0 * way, 0.0)
        };
        g
    }

    pub fn done(&self) -> bool {
        self.t >= self.dur
    }

    pub fn advance(&mut self, us: u32) {
        self.t = self.t.saturating_add(us).min(self.dur);
    }

    /// The same glide with its numbers `by` greater.
    pub fn shifted(self, by: f32) -> Glide {
        Glide {
            from: self.from + by,
            to: self.to + by,
            ..self
        }
    }

    pub fn value(&self) -> f32 {
        if self.done() {
            return self.to;
        }
        let f = self.t as f32 / self.dur as f32;
        let rest = 1.0 - f;
        self.from + (self.to - self.from) * f * f * (3.0 - 2.0 * f) + self.run * f * rest * rest
    }

    /// How far the end still is.
    pub fn left(&self) -> f32 {
        (self.to - self.value()).abs()
    }

    /// The speed now, in units a microsecond.
    fn speed(&self) -> f32 {
        if self.done() {
            return 0.0;
        }
        let f = self.t as f32 / self.dur as f32;
        let rest = 1.0 - f;
        let v = (self.to - self.from) * 6.0 * f * rest + self.run * rest * (1.0 - 3.0 * f);
        v / self.dur as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_glide_that_takes_over_keeps_the_speed() {
        for at in [20_000u32, 90_000, 150_000] {
            let mut a = Glide::to(0.0, 1.0, 180);
            a.advance(at);
            let mut b = a.onward(2.0, 180);
            assert_eq!(a.value(), b.value());
            let (x, dt) = (b.value(), 500);
            b.advance(dt);
            let before = a.speed();
            let after = (b.value() - x) / dt as f32;
            assert!((after - before).abs() < before * 0.05, "{before} {after}");
        }
    }

    #[test]
    fn it_goes_one_way_and_ends_where_it_should() {
        for (first, then) in [(1.0, 1.05), (1.0, 6.0), (1.0, -1.0), (-3.0, -3.2)] {
            let mut a = Glide::to(0.0, first, 100);
            a.advance(60_000);
            let mut b = a.onward(then, 100);
            let way = (then - b.from).signum();
            let mut last = b.value();
            while !b.done() {
                b.advance(1700);
                assert!((b.value() - last) * way >= -1e-5, "{first} {then}");
                last = b.value();
            }
            assert_eq!(b.value(), then);
        }
    }
}

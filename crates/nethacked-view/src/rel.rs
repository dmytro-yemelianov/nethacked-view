//! The step keys of a hero who faces a way.

/// A step key relative to the facing.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Rel {
    Forward,
    Back,
    Left,
    Right,
    ForwardLeft,
    ForwardRight,
    BackLeft,
    BackRight,
}

impl Rel {
    /// Eighths of a turn, clockwise, from the facing to the step.
    pub fn eighths(self) -> i32 {
        match self {
            Rel::Forward => 0,
            Rel::ForwardRight => 1,
            Rel::Right => 2,
            Rel::BackRight => 3,
            Rel::Back => 4,
            Rel::BackLeft => 5,
            Rel::Left => 6,
            Rel::ForwardLeft => 7,
        }
    }
}

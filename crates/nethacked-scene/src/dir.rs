//! The eight compass directions, in C's order.

use serde::{Deserialize, Serialize};

/// A compass direction on the map. North is up (y falls), east is right.
///
/// The order is C's `xdir`/`ydir` (decl.c:77-78): W, NW, N, NE, E, SE, S, SW.
/// The view turns its own facing; the game only ever hears a `Dir8`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dir8 {
    W,
    NW,
    N,
    NE,
    E,
    SE,
    S,
    SW,
}

impl Dir8 {
    /// All eight, in C's order.
    pub const ALL: [Dir8; 8] = [
        Dir8::W,
        Dir8::NW,
        Dir8::N,
        Dir8::NE,
        Dir8::E,
        Dir8::SE,
        Dir8::S,
        Dir8::SW,
    ];

    /// The index in C's tables.
    pub fn index(self) -> usize {
        self as usize
    }

    /// The step on the map: decl.c:77 `xdir`, decl.c:78 `ydir`.
    pub fn delta(self) -> (i32, i32) {
        const XDIR: [i32; 8] = [-1, -1, 0, 1, 1, 1, 0, -1];
        const YDIR: [i32; 8] = [0, -1, -1, -1, 0, 1, 1, 1];
        (XDIR[self.index()], YDIR[self.index()])
    }

    /// The direction of a step, if it is one of the eight.
    pub fn from_delta(dx: i32, dy: i32) -> Option<Dir8> {
        Dir8::ALL.into_iter().find(|d| d.delta() == (dx, dy))
    }

    /// The command key: cmd.c:3346 `sdir` "hykulnjb".
    pub fn key(self) -> char {
        b"hykulnjb"[self.index()] as char
    }

    /// Turned clockwise by `eighths` eighths of a turn (negative: counter-clockwise).
    pub fn turned(self, eighths: i32) -> Dir8 {
        // C's order runs clockwise (W, NW, N, ...), so a clockwise turn is +1.
        Dir8::ALL[(self.index() as i32 + eighths).rem_euclid(8) as usize]
    }

    /// The angle in radians, east 0, growing clockwise on screen (towards south).
    pub fn angle(self) -> f32 {
        let (dx, dy) = self.delta();
        (dy as f32).atan2(dx as f32)
    }
}

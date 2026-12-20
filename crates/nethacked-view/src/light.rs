//! Light per square: seen and lit, seen and dark, remembered, unknown.

use crate::palette::map;
use nethacked_scene::{Cell, Pos, Scene};

/// Reads a scene's knowledge as colour maps.
pub struct Lit<'a> {
    pub scene: &'a Scene,
    /// The hero cannot see: no square is in sight, all comes from memory.
    pub blind: bool,
    /// Under water: a fog closes in after one square.
    pub fog: bool,
}

impl<'a> Lit<'a> {
    pub fn new(scene: &'a Scene) -> Lit<'a> {
        Lit {
            scene,
            blind: scene.hero.blind,
            fog: scene.hero.underwater,
        }
    }

    fn map_for(&self, seen: bool, lit: bool, dist: f32) -> usize {
        let (base, mut level) = if seen && !self.blind {
            if lit {
                (map::LIGHT, 31.0 - dist * 1.2)
            } else {
                (map::LIGHT, 28.0 - dist * 7.0)
            }
        } else {
            (map::MEMORY, 20.0 - dist)
        };
        let (lo, hi) = if base == map::LIGHT && !lit {
            (2.0, 28.0)
        } else if base == map::LIGHT {
            (10.0, 31.0)
        } else {
            (8.0, 20.0)
        };
        level = level.clamp(lo, hi);
        if self.fog {
            level = (level - (dist - 1.0).max(0.0) * 9.0).max(0.0);
        }
        base + level as usize
    }

    /// The map for what stands on a square (its floor, ceiling, things).
    /// Unknown ground is black, except for things detected on it.
    pub fn cell_map(&self, c: &Cell, dist: f32) -> usize {
        if c.terrain.is_none() {
            return map::BLACK;
        }
        self.map_for(c.seen, c.lit, dist)
    }

    /// The map for things on a square that may be unknown: a detected thing
    /// is shown in a fixed middle light.
    pub fn thing_map(&self, p: Pos, dist: f32) -> usize {
        match self.scene.cell(p) {
            Some(c) if c.terrain.is_some() => self.cell_map(c, dist),
            _ => map::LIGHT + 18,
        }
    }

    /// The map for a wall's face: the wall's own sight, the light of the
    /// square the face looks into. North-south faces are a step darker.
    pub fn face_map(
        &self,
        wall: &Cell,
        from: Option<&Cell>,
        dist: f32,
        ns: bool,
        bright: bool,
    ) -> usize {
        if wall.terrain.is_none() {
            return map::BLACK;
        }
        let lit = from.map_or(wall.lit, |f| f.lit || wall.lit);
        let seen = wall.seen;
        let m = if bright && seen && !self.blind {
            map::LIGHT + 31
        } else {
            self.map_for(seen, lit, dist)
        };
        let step = if ns { 4 } else { 0 };
        let floor = if m >= map::MEMORY {
            map::MEMORY
        } else {
            map::LIGHT
        };
        floor + (m - floor).saturating_sub(step)
    }
}

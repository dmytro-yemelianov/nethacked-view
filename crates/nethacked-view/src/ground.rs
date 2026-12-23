//! The ground under and over one square: texture, decals, light.

use crate::palette::{map, KEY};
use crate::render::Frame;
use crate::stairs::{self, Hole};
use crate::texture::{hash, TexId, Texture};
use nethacked_scene::{Cell, Pos, Scene, Terrain, Trap};

pub struct Ground<'a> {
    pub pos: (i32, i32),
    cell: Option<&'a Cell>,
    floor: TexId,
    ceil: TexId,
    var: usize,
    glow: bool,
    decals: [Option<(TexId, u8)>; 2],
    /// The way down and the way up.
    holes: [Option<Hole>; 2],
}

fn floor_tex(t: Terrain, scene: &Scene) -> TexId {
    match t {
        Terrain::Corridor => TexId::Corridor,
        Terrain::Pool => TexId::Pool,
        Terrain::Ice => TexId::Ice,
        Terrain::Lava => TexId::Lava,
        Terrain::Drawbridge { open: true, .. } => TexId::Door,
        Terrain::Air => TexId::Sky,
        _ => TexId::Floor(scene.level.theme),
    }
}

fn ceil_tex(t: Terrain, scene: &Scene) -> TexId {
    match t {
        Terrain::Corridor => TexId::Rock,
        Terrain::Air => TexId::Sky,
        _ => TexId::Ceil(scene.level.theme),
    }
}

/// The decal of a trap and the ramp it is drawn in (255: keep the red).
pub fn trap_decal(t: Trap) -> Option<(TexId, u8)> {
    use Trap::*;
    Some(match t {
        Hole => (TexId::DecalHole, 255),
        TrapDoor => (TexId::DecalTrapDoor, 255),
        Pit => (TexId::DecalPit, 255),
        SpikedPit => (TexId::DecalPit, 2),
        Web | MagicPortal => return None,
        TeleportationTrap | LevelTeleporter | PolymorphTrap | MagicTrap | AntiMagicTrap => {
            (TexId::DecalTrap, 6)
        }
        SleepingGasTrap | RustTrap | SqueakyBoard | VibratingSquare => (TexId::DecalTrap, 7),
        FireTrap | LandMine => (TexId::DecalTrap, 8),
        _ => (TexId::DecalTrap, 255),
    })
}

impl<'a> Ground<'a> {
    pub fn empty() -> Ground<'a> {
        Ground {
            pos: (i32::MIN, 0),
            cell: None,
            floor: TexId::Corridor,
            ceil: TexId::Rock,
            var: 0,
            glow: false,
            decals: [None; 2],
            holes: [None, None],
        }
    }

    pub fn load(scene: &'a Scene, x: i32, y: i32) -> Ground<'a> {
        let mut g = Ground::empty();
        g.pos = (x, y);
        if x < 0 || y < 0 {
            return g;
        }
        let Some(cell) = scene.cell(Pos::new(x as u16, y as u16)) else {
            return g;
        };
        g.cell = Some(cell);
        let t = cell.terrain.unwrap_or(Terrain::Floor);
        g.floor = floor_tex(t, scene);
        g.ceil = ceil_tex(t, scene);
        g.var = (hash(x, y, 79) & 3) as usize;
        g.glow = t == Terrain::Lava;
        g.holes = [false, true].map(|ceil| stairs::hole(scene, (x, y), cell.feature, ceil));
        g.decals[0] = cell.trap.and_then(trap_decal);
        if cell.engraving {
            g.decals[1] = Some((TexId::DecalEngraving, 255));
        }
        g
    }

    /// Known ground that is a still texture and nothing more: the texture,
    /// and which of `Lit::maps_at` lights it.
    pub fn plain(&self, fr: &Frame<'a>, ceil: bool) -> Option<(&'a Texture, usize)> {
        let c = self.cell.filter(|c| c.terrain.is_some())?;
        let more = !ceil && (c.gas || self.decals.iter().any(Option::is_some));
        if more || self.glow || self.holes[ceil as usize].is_some() {
            return None;
        }
        let tex = fr
            .assets
            .tex_var(if ceil { self.ceil } else { self.floor }, self.var);
        let class = match (c.seen, c.lit) {
            (true, true) => 0,
            (true, false) => 1,
            _ => 2,
        };
        (!tex.cycle).then_some((tex, class))
    }

    /// The pixel at `(u, v)` of the square if a hole is there.
    pub fn hole(
        &self,
        fr: &Frame,
        ray: (f32, f32),
        at: (f32, f32),
        d: f32,
        ceil: bool,
    ) -> Option<u8> {
        let hole = self.holes[ceil as usize].as_ref()?;
        let cell = self.cell.filter(|c| c.terrain.is_some())?;
        hole.shade(fr, ray, at, d, ceil, fr.lit.cell_map(cell, d))
    }

    /// The final index of the pixel at texture (tu, tv), `d` away.
    pub fn shade(
        &self,
        fr: &Frame,
        tu: i32,
        tv: i32,
        d: f32,
        ceil: bool,
        px: (usize, usize),
    ) -> u8 {
        let Some(cell) = self.cell else { return 0 };
        if cell.terrain.is_none() {
            return 0;
        }
        let phase = fr.phase(120) & 15;
        let tex = fr
            .assets
            .tex_var(if ceil { self.ceil } else { self.floor }, self.var);
        let mut idx = tex.at_t(tu, tv, phase);
        if !ceil {
            for (id, ramp) in self.decals.iter().flatten() {
                let p = fr.assets.tex(*id).at(tu, tv);
                if p != KEY {
                    idx = if *ramp == 255 {
                        p
                    } else {
                        ramp * 16 + (p & 15)
                    };
                }
            }
        }
        let mut m = fr.lit.cell_map(cell, d);
        if self.glow && m < map::MEMORY {
            m = m.max(map::LIGHT + 24);
        }
        if !ceil && cell.gas && (px.0 + px.1 + fr.phase(90) as usize) & 1 == 0 {
            m = map::GAS;
        }
        fr.assets.maps[m][idx as usize]
    }
}

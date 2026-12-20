//! The types of a scene.

use serde::{Deserialize, Serialize};

use crate::effect::{Effect, Hud};
use crate::look::{Creature, Hero, Objects};

pub(crate) fn is_false(b: &bool) -> bool {
    !*b
}

/// A square of the map. NetHack's maps are 80 × 21 (global.h:382-383,
/// `COLNO`, `ROWNO`); column 0 is never part of the level.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(from = "[u16; 2]", into = "[u16; 2]")]
pub struct Pos {
    pub x: u16,
    pub y: u16,
}

impl Pos {
    pub fn new(x: u16, y: u16) -> Pos {
        Pos { x, y }
    }

    /// True when `other` is this square or one of its eight neighbours.
    pub fn touches(self, other: Pos) -> bool {
        (self.x as i32 - other.x as i32).abs() <= 1 && (self.y as i32 - other.y as i32).abs() <= 1
    }
}

impl From<[u16; 2]> for Pos {
    fn from([x, y]: [u16; 2]) -> Pos {
        Pos { x, y }
    }
}

impl From<Pos> for [u16; 2] {
    fn from(p: Pos) -> [u16; 2] {
        [p.x, p.y]
    }
}

/// What the hero knows at one moment. See the crate's documentation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    /// [`crate::CONTRACT`].
    pub contract: u32,
    /// Grows by at least one with every scene of a game. The view drops a
    /// scene whose `seq` is not above the last one it took.
    pub seq: u64,
    /// The game's turn counter (C `moves`). The view may show it and may
    /// seed an animation's phase with it; it never means anything else.
    pub turn: u64,
    pub level: Level,
    /// `level.width × level.height` squares, row by row: square (x, y) is
    /// `cells[y * width + x]`.
    pub cells: Vec<Cell>,
    pub hero: Hero,
    /// The creatures the hero knows of, at most one per square, the hero
    /// not among them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub creatures: Vec<Creature>,
    /// What played out since the last scene, in order. The view plays them,
    /// then shows the scene; the scene is the state after all of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub hud: Hud,
}

impl Scene {
    /// A scene of a level the hero knows nothing of yet, the hero at `at`.
    pub fn blank(level: Level, at: Pos) -> Scene {
        let n = level.width as usize * level.height as usize;
        Scene {
            contract: crate::CONTRACT,
            seq: 0,
            turn: 0,
            level,
            cells: vec![Cell::default(); n],
            hero: Hero::at(at),
            creatures: Vec::new(),
            effects: Vec::new(),
            hud: Hud::default(),
        }
    }

    pub fn in_bounds(&self, p: Pos) -> bool {
        p.x < self.level.width && p.y < self.level.height
    }

    /// The index of `p` in `cells`, if `p` is on the map.
    pub fn index(&self, p: Pos) -> Option<usize> {
        self.in_bounds(p)
            .then(|| p.y as usize * self.level.width as usize + p.x as usize)
    }

    pub fn cell(&self, p: Pos) -> Option<&Cell> {
        self.index(p).and_then(|i| self.cells.get(i))
    }

    pub fn cell_mut(&mut self, p: Pos) -> Option<&mut Cell> {
        let i = self.index(p)?;
        self.cells.get_mut(i)
    }

    pub fn creature_at(&self, p: Pos) -> Option<&Creature> {
        self.creatures.iter().find(|c| c.at == p && !c.ridden)
    }
}

/// The level the scene is on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Level {
    /// Opaque. The same value is the same level; a new value cuts every
    /// tween and every memory the view keeps of the last level.
    pub key: u64,
    pub width: u16,
    pub height: u16,
    pub theme: Theme,
}

/// The style of walls and floors. C draws walls from five sets
/// (display.h:515-519, `GLYPH_CMAP_MAIN_OFF` to `GLYPH_CMAP_SOKO_OFF`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Main,
    Mines,
    Gehennom,
    Knox,
    Sokoban,
}

/// One square, as the hero knows it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cell {
    /// The ground the hero last saw or felt here; `None` when never.
    /// (C keeps it in `lastseentyp` and the remembered glyph.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub terrain: Option<Terrain>,
    /// In the hero's sight now (C `cansee`). All else on a square out of
    /// sight is memory, however fresh.
    #[serde(skip_serializing_if = "is_false")]
    pub seen: bool,
    /// The hero knows the square is lit: `S_room` against `S_darkroom`,
    /// `S_litcorr` against `S_corr` (defsym.h:112-117).
    #[serde(skip_serializing_if = "is_false")]
    pub lit: bool,
    /// Furniture on the ground. Only on a `Floor` or `Corridor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feature: Option<Feature>,
    /// A trap the hero knows of. May sit on unknown ground (detected).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trap: Option<Trap>,
    /// The objects the hero knows of. May sit on unknown ground (detected).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objects: Option<Objects>,
    /// The hero knows of an engraving here (`S_engroom`, `S_engrcorr`).
    #[serde(skip_serializing_if = "is_false")]
    pub engraving: bool,
    /// A poison cloud the hero sees here (`S_poisoncloud`, defsym.h:204).
    #[serde(skip_serializing_if = "is_false")]
    pub gas: bool,
}

/// The axis a wall runs along. A door or a drawbridge sits in a wall:
/// C's "vertical" door (`S_vodoor`, `S_vcdoor`) is in a wall that runs
/// north to south.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    NorthSouth,
    EastWest,
}

/// The ground of a square. From C's map symbols, defsym.h:90-152; the
/// eleven wall shapes (`S_vwall` to `S_trwall`) are one `Wall`, since a
/// view in three dimensions finds a wall's faces from its neighbours.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Terrain {
    /// Solid rock the hero knows as such (`S_stone`).
    Rock,
    /// `S_vwall` to `S_trwall`.
    Wall,
    /// `S_ndoor`: a doorway with no door, or a broken one.
    Doorway,
    /// `S_vodoor`, `S_hodoor`, `S_vcdoor`, `S_hcdoor`.
    Door { open: bool, wall: Axis },
    /// `S_bars`. The hero sees through them.
    Bars,
    /// `S_tree`.
    Tree,
    /// `S_room`, `S_darkroom`, `S_engroom`.
    Floor,
    /// `S_corr`, `S_litcorr`, `S_engrcorr`.
    Corridor,
    /// `S_pool`: a pool or a moat.
    Pool,
    /// `S_ice`.
    Ice,
    /// `S_lava`.
    Lava,
    /// `S_lavawall`.
    LavaWall,
    /// `S_vodbridge`, `S_hodbridge` (open: the span is down) and
    /// `S_vcdbridge`, `S_hcdbridge` (raised).
    Drawbridge { open: bool, wall: Axis },
    /// `S_air`: the Plane of Air's open sky.
    Air,
    /// `S_cloud`.
    Cloud,
    /// `S_water`: the Plane of Water's wall of water.
    Water,
}

impl Terrain {
    /// C's vision blocks here: vision.c:153 `does_block` (obstructed
    /// ground, a tree, a closed door, a cloud, a wall of water or lava).
    /// A boulder blocks too, but it is an object, not ground.
    pub fn blocks_sight(self) -> bool {
        matches!(
            self,
            Terrain::Rock
                | Terrain::Wall
                | Terrain::Tree
                | Terrain::Door { open: false, .. }
                | Terrain::Drawbridge { open: false, .. }
                | Terrain::Cloud
                | Terrain::Water
                | Terrain::LavaWall
        )
    }

    /// Ground a feature may stand on.
    pub fn takes_feature(self) -> bool {
        matches!(self, Terrain::Floor | Terrain::Corridor)
    }
}

/// Furniture: defsym.h:120-137.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Feature {
    /// `S_upstair`, `S_dnstair`; `branch`: `S_brupstair`, `S_brdnstair`.
    Stairs {
        up: bool,
        branch: bool,
    },
    /// `S_upladder`, `S_dnladder`; `branch`: `S_brupladder`, `S_brdnladder`.
    Ladder {
        up: bool,
        branch: bool,
    },
    /// `S_altar`, one of five (display.h:346-352, `altar_to_glyph`).
    Altar {
        align: AltarAlign,
    },
    Grave,
    Throne,
    Sink,
    Fountain,
}

/// display.h:346-352 `enum altar_types`. `Other` is the high altar of the
/// Sanctum (`AM_SANCTUM`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AltarAlign {
    Unaligned,
    Chaotic,
    Neutral,
    Lawful,
    Other,
}

/// The traps the hero can know of: defsym.h:157-182, `S_arrow_trap` to
/// `S_trapped_chest`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trap {
    ArrowTrap,
    DartTrap,
    FallingRockTrap,
    SqueakyBoard,
    BearTrap,
    LandMine,
    RollingBoulderTrap,
    SleepingGasTrap,
    RustTrap,
    FireTrap,
    Pit,
    SpikedPit,
    Hole,
    TrapDoor,
    TeleportationTrap,
    LevelTeleporter,
    MagicPortal,
    Web,
    StatueTrap,
    MagicTrap,
    AntiMagicTrap,
    PolymorphTrap,
    VibratingSquare,
    TrappedDoor,
    TrappedChest,
}

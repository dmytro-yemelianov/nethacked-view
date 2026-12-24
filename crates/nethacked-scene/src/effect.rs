//! Effects and the words round the picture.

use serde::{Deserialize, Serialize};

use crate::look::Look;
use crate::scene::Pos;
use crate::status::{Burden, Condition, Hunger};

/// The kinds of ray: zap.c:45-52 (`ZT_MAGIC_MISSILE` to `ZT_ACID`). A
/// wand's, a spell's and a breath's ray of one kind look alike (C picks the
/// glyph by `type % 10`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ray {
    MagicMissile,
    Fire,
    Cold,
    Sleep,
    /// Death; a breath's is disintegration (zap.c:49).
    Death,
    Lightning,
    PoisonGas,
    Acid,
}

/// The kinds of explosion: display.h:316-322 (`EXPL_DARK` to `EXPL_FROSTY`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Blast {
    Dark,
    Noxious,
    Muddy,
    Wet,
    Magical,
    Fiery,
    Frosty,
}

/// Something that played out between two scenes. A path lists the squares
/// in the order the thing passed them; each is next to the one before, or
/// the same square again where a ray bounced.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Effect {
    /// A ray of a wand, a spell or a breath (`S_vbeam` to `S_rslant`).
    Beam { ray: Ray, path: Vec<Pos> },
    /// A thrown, fired or kicked object in flight, a boomerang too.
    Flight { look: Look, path: Vec<Pos> },
    /// An explosion over the 3 × 3 squares round `at` (explode.c:214
    /// `explmask[3][3]`).
    Explosion { blast: Blast, at: Pos },
    /// A wand of digging's beam (`S_digbeam`).
    Dig { path: Vec<Pos> },
    /// A camera's flash (`S_flashbeam`).
    Flash { path: Vec<Pos> },
    /// A resistance's sparkle on a square (`S_ss1` to `S_ss4`, `shieldeff`).
    Shield { at: Pos },
    /// A blow that landed on what stands on a square the hero sees, or on
    /// the hero. C draws nothing for it; the messages say it. It tells no
    /// more than they do: never how much it hurt.
    Strike {
        at: Pos,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        lethal: bool,
    },
    /// The hero's blow (uhitm.c `hitum`) with what is in a hand, or with the
    /// hand, at a square next to where they stood. That it hurt is an effect
    /// of its own, after it; alone it is a miss.
    Swing {
        at: Pos,
        /// The other hand's: the second weapon's, or the second punch.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        off: bool,
    },
    /// A creature's blow in melee (mhitu.c `mattacku`, mhitm.c `mattackm`)
    /// at the hero or at another creature, or at the square where it takes
    /// its target to be. That it hurt is an effect of its own, after it;
    /// alone it is a miss.
    Lunge {
        /// The `track` of the one who strikes, a creature of this scene.
        track: u32,
        at: Pos,
    },
    /// The hero's kick (dokick.c `dokick`) at a square next to where they
    /// stood, whatever it met there: a hero afloat recoils from it. What it sends flying and whom it hurts are effects of
    /// their own, after it.
    Kick {
        at: Pos,
        /// What the hero wears on the feet (C `uarmf`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        boots: Option<Look>,
    },
}

impl Effect {
    /// Every square the effect names.
    pub fn squares(&self) -> Vec<Pos> {
        match self {
            Effect::Beam { path, .. }
            | Effect::Flight { path, .. }
            | Effect::Dig { path }
            | Effect::Flash { path } => path.clone(),
            Effect::Explosion { at, .. }
            | Effect::Shield { at }
            | Effect::Strike { at, .. }
            | Effect::Swing { at, .. }
            | Effect::Lunge { at, .. }
            | Effect::Kick { at, .. } => vec![*at],
        }
    }
}

/// One row of the hero's inventory (C's inventory lines, invent.c; the
/// letter is `obj.h:71` `invlet`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvItem {
    /// The row's letter, as C words it ("a", "b", ...).
    pub letter: String,
    /// The row's words, as the game words them ("a +1 long sword (weapon
    /// in hand)").
    pub text: String,
    /// The row's look, for the picture beside the words.
    pub look: Look,
}

/// The words round the picture.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hud {
    /// The messages since the last scene, oldest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub messages: Vec<String>,
    /// The status lines, as the game words them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub status: Vec<String>,
    /// The numbers a view draws as bars and counters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vitals: Option<Vitals>,
    /// C `u.uhs`.
    #[serde(skip_serializing_if = "Hunger::is_plain")]
    pub hunger: Hunger,
    /// C `near_capacity()`.
    #[serde(skip_serializing_if = "Burden::is_plain")]
    pub burden: Burden,
    /// The conditions the player's status line shows (C `BL_CONDITION`:
    /// the player's options choose which), each once, in any order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<Condition>,
    /// The hero's inventory, in C's order (the letters' order).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub inventory: Vec<InvItem>,
}

/// The hero's numbers (C's status fields, botl.h `BL_HP` and the rest).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vitals {
    pub hp: i32,
    pub hp_max: i32,
    pub pw: i32,
    pub pw_max: i32,
    pub ac: i32,
    /// Experience level.
    pub xl: i32,
    /// The dungeon level's depth (C `depth()`).
    pub depth: i32,
    pub gold: i64,
}

//! Looks, creatures and the hero.

use serde::{Deserialize, Serialize};

use crate::item::ItemState;
use crate::scene::{is_false, Pos};

/// How a thing looks to the hero: a key into the view's art, and a symbol
/// to draw when the view has no art for the key.
///
/// The key's grammar (checked by [`Look::check_key`]):
///
/// - `mon:<name>`: a monster, by C's one name for the species, `pmnames[NEUTRAL]`
///   ("gnome leader"; never the gendered "gnome lord" or "gnome lady", which
///   `female` tells apart);
/// - `body:<name>`: that monster's corpse;
/// - `statue:<name>`: a statue of it;
/// - `obj:<class>:<appearance>`: an object of that class
///   (defsym.h:466-484, the class's basename in lower case: `weapon`,
///   `armor`, `ring`, `amulet`, `tool`, `food`, `potion`, `scroll`,
///   `spbook`, `wand`, `coin`, `gem`, `rock`, `ball`, `chain`, `venom`,
///   `illobj`) as the hero sees it: its description when it has one
///   ("ruby", "ELBIB YLOH"), else its name ("long sword"). A potion, a gem or
///   a spellbook not yet seen from near is C's generic object of its class,
///   by that object's description: `obj:potion:potion`,
///   `obj:spbook:spellbook` (objects.h:72-102). A corpse or a statue in the
///   pack or in a hand is `obj:food:corpse` or `obj:rock:statue`;
/// - `hero:<role>:<race>`: the hero's own portrait, by C's role and race
///   names in lower case ([`ROLES`], [`RACES`]). Only [`Hero::face`] uses it.
///
/// The names are listed: [`crate::known_keys`], [`Look::known`].
///
/// The key says what the hero sees, never what the thing is: two objects
/// that look alike in the game have the same key. A hallucinating hero's
/// looks come already hallucinated.
///
/// `female` picks the female picture of a monster or a statue: C draws
/// each species twice, male and female, for monsters, pets, detected
/// monsters, steeds and statues (display.h:499-511, :535-537), and once for
/// corpses (`GLYPH_BODY_OFF`, display.h:508). It picks the hero's female
/// portrait too. A view with one picture only
/// draws it for both.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Look {
    pub key: String,
    /// The fallback symbol.
    pub ch: char,
    /// The fallback colour, one of C's sixteen (`CLR_BLACK` 0 to `CLR_WHITE` 15).
    pub color: u8,
    /// The female picture; only on a `mon:`, `statue:` or `hero:` key.
    #[serde(default, skip_serializing_if = "is_false")]
    pub female: bool,
    /// What the hero knows of the object's state; only on an `obj:`, `body:`
    /// or `statue:` key.
    #[serde(default, skip_serializing_if = "ItemState::is_plain")]
    pub state: ItemState,
}

/// The object classes of a `obj:` key: defsym.h:466-484, in C's order.
pub const OBJECT_CLASSES: [&str; 17] = [
    "illobj", "weapon", "armor", "ring", "amulet", "tool", "food", "potion", "scroll", "spbook",
    "wand", "coin", "gem", "rock", "ball", "chain", "venom",
];

/// The roles of a `hero:` key: role.c `roles[]`, the male names in lower
/// case, in C's order. C has "Cavewoman" and "Priestess" for a woman; the
/// key keeps the one name and [`Look::female`] says the rest.
pub const ROLES: [&str; 13] = [
    "archeologist",
    "barbarian",
    "caveman",
    "healer",
    "knight",
    "monk",
    "priest",
    "rogue",
    "ranger",
    "samurai",
    "tourist",
    "valkyrie",
    "wizard",
];

/// The races of a `hero:` key: role.c `races[]`, in C's order.
pub const RACES: [&str; 5] = ["human", "elf", "dwarf", "gnome", "orc"];

/// The namespace of a [`Look`] key.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LookKind<'a> {
    Monster(&'a str),
    Body(&'a str),
    Statue(&'a str),
    Object { class: &'a str, appearance: &'a str },
    Hero { role: &'a str, race: &'a str },
}

impl Look {
    pub fn new(key: impl Into<String>, ch: char, color: u8) -> Look {
        Look {
            key: key.into(),
            ch,
            color,
            female: false,
            state: ItemState::default(),
        }
    }

    /// The same look, its female picture.
    pub fn female(mut self) -> Look {
        self.female = true;
        self
    }

    /// The same look in this state.
    pub fn with(mut self, state: ItemState) -> Look {
        self.state = state;
        self
    }

    /// The key, parsed; `None` when it breaks the grammar.
    pub fn kind(&self) -> Option<LookKind<'_>> {
        let (ns, rest) = self.key.split_once(':')?;
        let named = |s: &'_ str| !s.is_empty() && s.trim() == s;
        match ns {
            "mon" if named(rest) => Some(LookKind::Monster(rest)),
            "body" if named(rest) => Some(LookKind::Body(rest)),
            "statue" if named(rest) => Some(LookKind::Statue(rest)),
            "obj" => {
                let (class, appearance) = rest.split_once(':')?;
                (OBJECT_CLASSES.contains(&class) && named(appearance))
                    .then_some(LookKind::Object { class, appearance })
            }
            "hero" => {
                let (role, race) = rest.split_once(':')?;
                (ROLES.contains(&role) && RACES.contains(&race))
                    .then_some(LookKind::Hero { role, race })
            }
            _ => None,
        }
    }

    /// Why this look breaks the contract, if it does.
    pub fn check_key(&self) -> Option<String> {
        if self.kind().is_none() {
            return Some(format!("look key {:?} breaks the grammar", self.key));
        }
        if self.color > 15 {
            return Some(format!(
                "look {:?}: colour {} is not one of C's sixteen",
                self.key, self.color
            ));
        }
        if self.female
            && !matches!(
                self.kind(),
                Some(LookKind::Monster(_) | LookKind::Statue(_) | LookKind::Hero { .. })
            )
        {
            return Some(format!(
                "look {:?}: only a monster, a statue or the hero is female",
                self.key
            ));
        }
        let living = matches!(
            self.kind(),
            Some(LookKind::Monster(_) | LookKind::Hero { .. })
        );
        if living && !self.state.is_plain() {
            return Some(format!("look {:?}: only an object has a state", self.key));
        }
        if let Some(e) = self.state.check() {
            return Some(format!("look {:?}: {e}", self.key));
        }
        if self.ch.is_control() {
            return Some(format!(
                "look {:?}: fallback symbol is a control character",
                self.key
            ));
        }
        None
    }
}

/// The objects the hero knows of on a square.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Objects {
    /// The one on top: the one C shows.
    pub top: Look,
    /// More than one object lies here.
    #[serde(default, skip_serializing_if = "is_false")]
    pub pile: bool,
}

/// How the hero knows of a creature.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sense {
    /// Seen with the eyes.
    Seen,
    /// Sensed without sight: telepathy, detection, an amulet of ESP
    /// (C's `GLYPH_DETECT_OFF`).
    Detected,
    /// Only a warning of its danger, level 0 to 5 (sym.h:174, `WARNCOUNT` 6).
    Warning { level: u8 },
    /// The hero remembers an unseen creature here (C's `GLYPH_INVISIBLE`, "I").
    Unseen,
}

/// A creature the hero knows of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Creature {
    pub at: Pos,
    pub sense: Sense,
    /// Present when `Seen` or `Detected`, absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<Look>,
    /// The hero's pet (C's `GLYPH_PET_OFF`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub pet: bool,
    /// The hero's steed, on the hero's square (C's `GLYPH_RIDDEN_OFF`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub ridden: bool,
    /// The same `track` in two scenes in a row is the same creature, known
    /// in both. The game never gives a creature back a track once the hero
    /// lost it, so a track carries no knowledge the hero lacks. The view
    /// moves a creature smoothly only between two squares of one track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<u32>,
}

/// What the hero's hands hold and wear (decl.h:94-96, `uwep`, `uarms`,
/// `uswapwep`, `uarmg`). Rings (`uleft`, `uright`) and the light in hand
/// are not here yet; they wait for a later version.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hands {
    /// The weapon in the main hand (C `uwep`); `None` when empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub main: Option<Look>,
    /// A shield (C `uarms`), or the second weapon while two-weaponing
    /// (C `uswapwep`); `None` when empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off: Option<Look>,
    /// The gloves (C `uarmg`): they change the drawn hand itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gloves: Option<Look>,
}

/// The hero, as the view needs to know them. The hero's facing is the
/// view's own: the game has none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hero {
    pub at: Pos,
    /// Inside a creature (C `u.uswallow`): the view shows its inside and
    /// nothing of the map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engulfed: Option<Look>,
    /// Under water (C `Underwater`): the hero sees only the next squares.
    #[serde(default, skip_serializing_if = "is_false")]
    pub underwater: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub blind: bool,
    /// The looks in the scene are already hallucinated; this is for the
    /// view's own colour play only.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hallucinating: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub levitating: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub riding: bool,
    /// The game ended with the hero's death (C `done(how)` up to
    /// `GENOCIDED`). One saved by an amulet is not dead.
    #[serde(default, skip_serializing_if = "is_false")]
    pub dead: bool,
    /// The hands, when the hero holds or wears something on them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hands: Option<Hands>,
    /// The hero's own look, for a portrait: `hero:<role>:<race>` (C
    /// `gu.urole`, `gu.urace`, `flags.female`), or `mon:<name>` while the
    /// hero is polymorphed (C `Upolyd`). `None`: the view shows no face.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<Look>,
}

impl Hero {
    pub fn at(at: Pos) -> Hero {
        Hero {
            at,
            engulfed: None,
            underwater: false,
            blind: false,
            hallucinating: false,
            levitating: false,
            riding: false,
            dead: false,
            hands: None,
            face: None,
        }
    }
}

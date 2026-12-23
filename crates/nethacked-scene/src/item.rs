//! What the hero sees and knows of an object's state.

use serde::{Deserialize, Serialize};

use crate::scene::is_false;

/// The state of one object, or of the stack it stands for: what C's
/// `doname` (objnam.c:1231-1680) would tell the hero, as fields.
///
/// It says only what the hero knows. C keeps a "known" bit beside most of
/// these (`bknown`, `rknown`, `lknown`, `cknown`, `tknown`, `dknown`); while the bit
/// is off, the field keeps its default, and the view shows nothing. The
/// default is therefore "nothing to tell", never "it is not so". A
/// hallucinating hero's looks carry no state: it would tell the real thing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct ItemState {
    /// Burning: a lamp, a candle, a potion of oil (C `lamplit`).
    #[serde(skip_serializing_if = "is_false")]
    pub lit: bool,
    /// A candle that has burnt for a while ("partly used").
    #[serde(skip_serializing_if = "is_false")]
    pub used: bool,
    /// The candles on a candelabrum, 0 to 7 (C `spe`).
    #[serde(skip_serializing_if = "is_zero")]
    pub candles: u8,
    /// Damage: at most one of rusty, burnt and cracked (C `oeroded`), and
    /// one of corroded and rotted (C `oeroded2`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub wear: Vec<Wear>,
    /// Known to be safe from damage (C `rknown` and `oerodeproof`).
    #[serde(skip_serializing_if = "is_false")]
    pub proof: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub greased: bool,
    /// A weapon with poison on it (C `opoisoned`).
    #[serde(skip_serializing_if = "is_false")]
    pub poisoned: bool,
    /// A potion mixed with water (C `odiluted`).
    #[serde(skip_serializing_if = "is_false")]
    pub diluted: bool,
    /// Food or a corpse partly eaten (C `oeaten`).
    #[serde(skip_serializing_if = "is_false")]
    pub eaten: bool,
    /// Known to be blessed, uncursed or cursed (C `bknown`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buc: Option<Buc>,
    /// The lock of a chest or a large box (C `lknown`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<Lock>,
    /// The lid is up: the hero is looking into the box now. C has no such
    /// state; the game says it while it asks what to take out or put in.
    #[serde(skip_serializing_if = "is_false")]
    pub open: bool,
    /// A box known to have a trap (C `tknown` and `otrapped`).
    #[serde(skip_serializing_if = "is_false")]
    pub trapped: bool,
    /// A container known to hold nothing (C `cknown`).
    #[serde(skip_serializing_if = "is_false")]
    pub empty: bool,
    /// How many there are in the stack (C `quan`); `None` for one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// Where it stands with a shopkeeper.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shop: Option<Shop>,
}

/// One kind of damage and how far it went.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Wear {
    pub how: WearKind,
    /// 1, 2 ("very") or 3 ("thoroughly").
    pub level: u8,
}

/// The words of C's `add_erosion_words` (objnam.c:1143-1190).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WearKind {
    Rusty,
    Burnt,
    Cracked,
    Corroded,
    Rotted,
}

impl WearKind {
    /// Whether C keeps it in `oeroded2`.
    pub fn second(self) -> bool {
        matches!(self, WearKind::Corroded | WearKind::Rotted)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Buc {
    Blessed,
    Uncursed,
    Cursed,
}

/// A box's lock (C `olocked`, `obroken`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lock {
    Locked,
    Unlocked,
    /// Forced: it can never be locked again.
    Broken,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shop {
    /// The shop's, on its floor.
    ForSale,
    /// Carried by the hero and not paid for (C `unpaid`).
    Unpaid,
    /// On the shop's floor, but not the shop's (C `no_charge`).
    NoCharge,
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

impl ItemState {
    /// Nothing to tell.
    pub fn is_plain(&self) -> bool {
        *self == ItemState::default()
    }

    /// Why this state breaks the contract, if it does.
    pub(crate) fn check(&self) -> Option<String> {
        if self.wear.iter().any(|w| !(1..=3).contains(&w.level)) {
            return Some("wear is of level 1 to 3".into());
        }
        for second in [false, true] {
            if self
                .wear
                .iter()
                .filter(|w| w.how.second() == second)
                .count()
                > 1
            {
                return Some("two kinds of wear that exclude each other".into());
            }
        }
        if self.candles > 7 {
            return Some(format!("{} candles, over 7", self.candles));
        }
        if self.count.is_some_and(|n| n < 2) {
            return Some("a count is told from 2 on".into());
        }
        if self.open && self.lock == Some(Lock::Locked) {
            return Some("open and locked".into());
        }
        None
    }
}

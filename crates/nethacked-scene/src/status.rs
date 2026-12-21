//! The hero's hunger, burden and conditions: C's status words, as fields.

use serde::{Deserialize, Serialize};

/// Hunger: C's `hu_stat` (eat.c:70), in its order.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hunger {
    Satiated,
    #[default]
    NotHungry,
    Hungry,
    Weak,
    Fainting,
    Fainted,
    Starved,
}

impl Hunger {
    /// C's word for it; empty when the hero is not hungry.
    pub fn word(self) -> &'static str {
        match self {
            Hunger::Satiated => "Satiated",
            Hunger::NotHungry => "",
            Hunger::Hungry => "Hungry",
            Hunger::Weak => "Weak",
            Hunger::Fainting => "Fainting",
            Hunger::Fainted => "Fainted",
            Hunger::Starved => "Starved",
        }
    }

    pub(crate) fn is_plain(&self) -> bool {
        *self == Hunger::NotHungry
    }
}

/// The load: C's `enc_stat` (botl.c:11), in its order.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Burden {
    #[default]
    Unencumbered,
    Burdened,
    Stressed,
    Strained,
    Overtaxed,
    Overloaded,
}

impl Burden {
    /// C's word for it; empty when the hero carries little.
    pub fn word(self) -> &'static str {
        match self {
            Burden::Unencumbered => "",
            Burden::Burdened => "Burdened",
            Burden::Stressed => "Stressed",
            Burden::Strained => "Strained",
            Burden::Overtaxed => "Overtaxed",
            Burden::Overloaded => "Overloaded",
        }
    }

    pub(crate) fn is_plain(&self) -> bool {
        *self == Burden::Unencumbered
    }
}

/// A condition on C's status line: `enum blconditions` (botl.h), in its
/// order. The words and ranks are C's `conditions[]` (botl.c:781).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    Barehanded,
    Blind,
    Busy,
    Confused,
    Deaf,
    ElfIron,
    Flying,
    FoodPoisoned,
    GlowingHands,
    Grabbed,
    Hallucinating,
    Held,
    Icy,
    InLava,
    Levitating,
    Paralyzed,
    Riding,
    Sleeping,
    Slimed,
    Slippery,
    Stoning,
    Strangled,
    Stunned,
    Submerged,
    TerminallyIll,
    Tethered,
    Trapped,
    Unconscious,
    WoundedLegs,
    Holding,
}

impl Condition {
    /// Every condition, in C's order.
    pub const ALL: [Condition; 30] = [
        Condition::Barehanded,
        Condition::Blind,
        Condition::Busy,
        Condition::Confused,
        Condition::Deaf,
        Condition::ElfIron,
        Condition::Flying,
        Condition::FoodPoisoned,
        Condition::GlowingHands,
        Condition::Grabbed,
        Condition::Hallucinating,
        Condition::Held,
        Condition::Icy,
        Condition::InLava,
        Condition::Levitating,
        Condition::Paralyzed,
        Condition::Riding,
        Condition::Sleeping,
        Condition::Slimed,
        Condition::Slippery,
        Condition::Stoning,
        Condition::Strangled,
        Condition::Stunned,
        Condition::Submerged,
        Condition::TerminallyIll,
        Condition::Tethered,
        Condition::Trapped,
        Condition::Unconscious,
        Condition::WoundedLegs,
        Condition::Holding,
    ];

    /// C's ranking, the lower the more urgent, and its three words, from
    /// the longest to the shortest.
    fn row(self) -> (u8, [&'static str; 3]) {
        match self {
            Condition::Barehanded => (20, ["Bare", "Bar", "Bh"]),
            Condition::Blind => (10, ["Blind", "Blnd", "Bl"]),
            Condition::Busy => (20, ["Busy", "Bsy", "By"]),
            Condition::Confused => (10, ["Conf", "Cnf", "Cf"]),
            Condition::Deaf => (10, ["Deaf", "Def", "Df"]),
            Condition::ElfIron => (15, ["Iron", "Irn", "Fe"]),
            Condition::Flying => (10, ["Fly", "Fly", "Fl"]),
            Condition::FoodPoisoned => (6, ["FoodPois", "Fpois", "Poi"]),
            Condition::GlowingHands => (20, ["Glow", "Glo", "Gl"]),
            Condition::Grabbed => (2, ["Grab", "Grb", "Gr"]),
            Condition::Hallucinating => (10, ["Hallu", "Hal", "Hl"]),
            Condition::Held => (20, ["Held", "Hld", "Hd"]),
            Condition::Icy => (20, ["Icy", "Icy", "Ic"]),
            Condition::InLava => (8, ["InLava", "Lav", "La"]),
            Condition::Levitating => (10, ["Lev", "Lev", "Lv"]),
            Condition::Paralyzed => (20, ["Parlyz", "Para", "Par"]),
            Condition::Riding => (10, ["Ride", "Rid", "Rd"]),
            Condition::Sleeping => (20, ["Zzz", "Zzz", "Zz"]),
            Condition::Slimed => (6, ["Slime", "Slim", "Slm"]),
            Condition::Slippery => (20, ["Slip", "Slp", "Sl"]),
            Condition::Stoning => (6, ["Stone", "Ston", "Sto"]),
            Condition::Strangled => (4, ["Strngl", "Stngl", "Str"]),
            Condition::Stunned => (10, ["Stun", "Stun", "St"]),
            Condition::Submerged => (15, ["Submrg", "Subm", "Sm"]),
            Condition::TerminallyIll => (6, ["TermIll", "Ill", "Ill"]),
            Condition::Tethered => (20, ["Teth", "Tth", "Te"]),
            Condition::Trapped => (20, ["Trap", "Trp", "Tr"]),
            Condition::Unconscious => (20, ["Out", "Out", "KO"]),
            Condition::WoundedLegs => (20, ["WLegs", "Leg", "Lg"]),
            Condition::Holding => (20, ["UHold", "UHld", "UHd"]),
        }
    }

    /// C's ranking: the lower, the more urgent. At 8 and under the hero
    /// is about to die of it, or is held by what may kill them.
    pub fn rank(self) -> u8 {
        self.row().0
    }

    /// C's three words for it, from the longest to the shortest.
    pub fn words(self) -> [&'static str; 3] {
        self.row().1
    }
}

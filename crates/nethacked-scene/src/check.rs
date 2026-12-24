//! The rules a scene keeps. The view refuses a scene that breaks one; the
//! game side runs the same checks in its tests.

use std::collections::HashSet;

use crate::effect::Effect;
use crate::effect::InvItem;
use crate::look::{Creature, Hands, LookKind, Sense};
use crate::scene::{Pos, Scene};

impl Scene {
    /// Every rule this scene breaks, or `Ok` when it keeps them all.
    pub fn check(&self) -> Result<(), Vec<String>> {
        let mut bad = Vec::new();
        if self.contract != crate::CONTRACT {
            bad.push(format!(
                "contract {} is not {}",
                self.contract,
                crate::CONTRACT
            ));
        }
        let (w, h) = (self.level.width as usize, self.level.height as usize);
        if w == 0 || h == 0 {
            bad.push(format!("level is {w} × {h}"));
        }
        if self.cells.len() != w * h {
            bad.push(format!("{} cells for a {w} × {h} level", self.cells.len()));
            return Err(bad);
        }
        self.check_cells(&mut bad);
        if !self.in_bounds(self.hero.at) {
            bad.push(format!("hero at {:?} is off the map", self.hero.at));
        }
        if let Some(look) = &self.hero.engulfed {
            bad.extend(look.check_key().map(|e| format!("hero engulfed: {e}")));
        }
        if let Some(hands) = &self.hero.hands {
            self.check_hands(hands, &mut bad);
        }
        if let Some(face) = &self.hero.face {
            bad.extend(face.check_key().map(|e| format!("hero face: {e}")));
            let own = matches!(
                face.kind(),
                Some(LookKind::Hero { .. } | LookKind::Monster(_))
            );
            if !own {
                bad.push(format!(
                    "hero face: {:?} is neither a hero nor a monster",
                    face.key
                ));
            }
        }
        let mut told = HashSet::new();
        for c in &self.hud.conditions {
            if !told.insert(c) {
                bad.push(format!("condition {c:?} is told twice"));
            }
        }
        for (i, item) in self.hud.inventory.iter().enumerate() {
            self.check_inv_item(i, item, &mut bad);
        }
        self.check_creatures(&mut bad);
        for (i, e) in self.effects.iter().enumerate() {
            self.check_effect(i, e, &mut bad);
        }
        if bad.is_empty() {
            Ok(())
        } else {
            Err(bad)
        }
    }

    fn check_cells(&self, bad: &mut Vec<String>) {
        let w = self.level.width as usize;
        for (i, c) in self.cells.iter().enumerate() {
            let at = Pos::new((i % w) as u16, (i / w) as u16);
            match c.terrain {
                None => {
                    if c.seen {
                        bad.push(format!("{at:?}: seen, but its ground is unknown"));
                    }
                    if c.lit {
                        bad.push(format!("{at:?}: lit, but its ground is unknown"));
                    }
                    if c.feature.is_some() {
                        bad.push(format!("{at:?}: furniture on unknown ground"));
                    }
                    if c.engraving {
                        bad.push(format!("{at:?}: an engraving on unknown ground"));
                    }
                }
                Some(t) => {
                    if c.feature.is_some() && !t.takes_feature() {
                        bad.push(format!("{at:?}: furniture on {t:?}"));
                    }
                }
            }
            if let Some(o) = &c.objects {
                bad.extend(o.top.check_key().map(|e| format!("{at:?}: {e}")));
            }
        }
    }

    fn check_creatures(&self, bad: &mut Vec<String>) {
        let mut squares = HashSet::new();
        let mut tracks = HashSet::new();
        let mut ridden = 0;
        for c in &self.creatures {
            self.check_creature(c, bad);
            if c.ridden {
                ridden += 1;
            } else if !squares.insert(c.at) {
                bad.push(format!("{:?}: two creatures on one square", c.at));
            }
            if let Some(t) = c.track {
                if !tracks.insert(t) {
                    bad.push(format!("track {t} is on two creatures"));
                }
            }
        }
        if ridden > 1 {
            bad.push(format!("{ridden} steeds"));
        }
    }

    fn check_creature(&self, c: &Creature, bad: &mut Vec<String>) {
        let at = c.at;
        if !self.in_bounds(at) {
            bad.push(format!("creature at {at:?} is off the map"));
        }
        let wants_look = matches!(c.sense, Sense::Seen | Sense::Detected);
        match (&c.look, wants_look) {
            (None, true) => bad.push(format!("{at:?}: a {:?} creature with no look", c.sense)),
            (Some(_), false) => bad.push(format!("{at:?}: a {:?} creature with a look", c.sense)),
            (Some(look), true) => bad.extend(look.check_key().map(|e| format!("{at:?}: {e}"))),
            (None, false) => {}
        }
        if let Sense::Warning { level } = c.sense {
            if level > 5 {
                bad.push(format!("{at:?}: warning level {level} is over 5"));
            }
        }
        if c.ridden {
            if at != self.hero.at {
                bad.push(format!("{at:?}: a steed off the hero's square"));
            }
            if !self.hero.riding {
                bad.push(format!("{at:?}: a steed, but the hero is not riding"));
            }
            if c.sense != Sense::Seen {
                bad.push(format!("{at:?}: a steed the hero does not see"));
            }
        } else if at == self.hero.at {
            bad.push(format!("{at:?}: a creature on the hero's square"));
        }
    }

    fn check_hands(&self, hands: &Hands, bad: &mut Vec<String>) {
        for (what, look) in [
            ("main hand", &hands.main),
            ("off hand", &hands.off),
            ("gloves", &hands.gloves),
        ] {
            if let Some(look) = look {
                bad.extend(look.check_key().map(|e| format!("hero {what}: {e}")));
                if !matches!(look.kind(), Some(LookKind::Object { .. })) {
                    bad.push(format!("hero {what}: {:?} is not an object", look.key));
                }
            }
        }
    }

    fn check_inv_item(&self, i: usize, item: &InvItem, bad: &mut Vec<String>) {
        if item.letter.is_empty() || item.letter.chars().any(char::is_control) {
            bad.push(format!(
                "inventory {i}: letter {:?} is empty or control",
                item.letter
            ));
        }
        if item.text.is_empty() {
            bad.push(format!("inventory {i}: no words"));
        }
        bad.extend(item.look.check_key().map(|e| format!("inventory {i}: {e}")));
        if !matches!(item.look.kind(), Some(LookKind::Object { .. })) {
            bad.push(format!(
                "inventory {i}: {:?} is not an object",
                item.look.key
            ));
        }
    }

    fn check_effect(&self, i: usize, e: &Effect, bad: &mut Vec<String>) {
        let squares = e.squares();
        if squares.is_empty() {
            bad.push(format!("effect {i}: an empty path"));
        }
        for p in &squares {
            if !self.in_bounds(*p) {
                bad.push(format!("effect {i}: {p:?} is off the map"));
            }
        }
        if squares.windows(2).any(|w| !w[0].touches(w[1])) {
            bad.push(format!("effect {i}: the path jumps"));
        }
        if let Effect::Lunge { track, .. } = e {
            if !self.creatures.iter().any(|c| c.track == Some(*track)) {
                bad.push(format!("effect {i}: nobody here has track {track}"));
            }
        }
        if let Effect::Flight { look, .. }
        | Effect::Kick {
            boots: Some(look), ..
        } = e
        {
            bad.extend(look.check_key().map(|err| format!("effect {i}: {err}")));
        }
    }
}

/// The rules between two scenes of one game, `prev` taken before `next`.
/// Each scene must keep [`Scene::check`] besides.
pub fn check_pair(prev: &Scene, next: &Scene) -> Result<(), Vec<String>> {
    let mut bad = Vec::new();
    if next.seq <= prev.seq {
        bad.push(format!("seq {} does not follow {}", next.seq, prev.seq));
    }
    if next.turn < prev.turn {
        bad.push(format!("turn {} comes after turn {}", next.turn, prev.turn));
    }
    if next.level.key == prev.level.key
        && (next.level.width, next.level.height) != (prev.level.width, prev.level.height)
    {
        bad.push("one level, two sizes".to_string());
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad)
    }
}

//! The badges on the status strip: hunger, burden and the conditions, the
//! most urgent first. They are never cut for the sake of the status text.

use nethacked_scene::{Condition, Hud, Hunger};

/// How a badge is painted.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Mood {
    /// It kills, or is about to.
    Deadly,
    /// The body's own trouble: hunger and load.
    Body,
    Plain,
}

impl Mood {
    /// One of C's sixteen colours.
    pub(crate) fn color(self) -> usize {
        match self {
            Mood::Deadly => 9,
            Mood::Body => 11,
            Mood::Plain => 14,
        }
    }
}

/// C's conditions of this rank and under are deadly: held, strangled, ill,
/// turning to stone or slime, in lava.
const DEADLY: u8 = 8;

/// All badges with each condition's word of length `short` (0 the longest).
fn words(hud: &Hud, short: usize) -> Vec<(&'static str, Mood)> {
    let mut conds: Vec<Condition> = hud.conditions.clone();
    conds.sort_by_key(|c| (c.rank(), *c as u8));
    let deadly = conds.iter().filter(|c| c.rank() <= DEADLY).count();
    let word = |c: &Condition, mood| (c.words()[short], mood);
    let starving = !matches!(
        hud.hunger,
        Hunger::Satiated | Hunger::NotHungry | Hunger::Hungry
    );
    let hunger = if starving { Mood::Deadly } else { Mood::Body };
    let mut out: Vec<_> = conds[..deadly]
        .iter()
        .map(|c| word(c, Mood::Deadly))
        .collect();
    out.push((hud.hunger.word(), hunger));
    out.push((hud.burden.word(), Mood::Body));
    out.extend(conds[deadly..].iter().map(|c| word(c, Mood::Plain)));
    out.retain(|(w, _)| !w.is_empty());
    out
}

fn width(badges: &[(&str, Mood)]) -> usize {
    badges
        .iter()
        .map(|(w, _)| w.len() + 1)
        .sum::<usize>()
        .max(1)
        - 1
}

/// The badges that fit in `cols` characters, a space between two. C's
/// shorter words come first to the rescue; then the least urgent go, and
/// `+` says so.
pub(crate) fn fit(hud: &Hud, cols: usize) -> Vec<(&'static str, Mood)> {
    for short in 0..3 {
        let all = words(hud, short);
        if width(&all) <= cols {
            return all;
        }
    }
    let mut some = words(hud, 2);
    while !some.is_empty() && width(&some) + 2 > cols {
        some.pop();
    }
    if cols > 0 {
        some.push(("+", Mood::Plain));
    }
    some
}

/// The status line without the words at its end that the badges say.
pub(crate) fn without<'a>(line: &'a str, hud: &Hud) -> &'a str {
    let mut told: Vec<&str> = hud.conditions.iter().flat_map(|c| c.words()).collect();
    told.extend([hud.hunger.word(), hud.burden.word()]);
    let mut rest = line.trim_end();
    while let Some(last) = rest.rsplit(' ').next().filter(|w| !w.is_empty()) {
        if !told.contains(&last) {
            break;
        }
        rest = rest[..rest.len() - last.len()].trim_end();
    }
    rest
}

#[cfg(test)]
mod tests {
    use super::*;
    use nethacked_scene::Burden;

    fn hud(conditions: &[Condition]) -> Hud {
        Hud {
            hunger: Hunger::Hungry,
            burden: Burden::Burdened,
            conditions: conditions.to_vec(),
            ..Hud::default()
        }
    }

    fn said(hud: &Hud, cols: usize) -> String {
        let words: Vec<&str> = fit(hud, cols).iter().map(|b| b.0).collect();
        words.join(" ")
    }

    #[test]
    fn the_deadly_come_first_and_the_least_urgent_go() {
        let h = hud(&[Condition::Trapped, Condition::Confused, Condition::Stoning]);
        assert_eq!(said(&h, 40), "Stone Hungry Burdened Conf Trap");
        assert_eq!(said(&h, 30), "Ston Hungry Burdened Cnf Trp");
        assert_eq!(said(&h, 26), "Sto Hungry Burdened Cf Tr");
        assert_eq!(said(&h, 24), "Sto Hungry Burdened Cf +");
        assert_eq!(said(&h, 5), "Sto +");
        assert_eq!(said(&h, 0), "");
        assert_eq!(fit(&h, 40)[0].1, Mood::Deadly);
        assert_eq!(said(&Hud::default(), 40), "");
        for cols in 0..45 {
            assert!(said(&h, cols).len() <= cols, "{cols}");
        }
    }

    #[test]
    fn weakness_is_deadly_and_hunger_is_not() {
        let mut h = hud(&[]);
        assert_eq!(fit(&h, 40)[0], ("Hungry", Mood::Body));
        h.hunger = Hunger::Weak;
        assert_eq!(fit(&h, 40)[0], ("Weak", Mood::Deadly));
    }

    #[test]
    fn the_line_loses_only_what_the_badges_say() {
        let h = hud(&[Condition::Confused]);
        assert_eq!(without("T:12 Hungry Burdened Conf", &h), "T:12");
        assert_eq!(
            without("T:12 Hungry   Conf Blind", &h),
            "T:12 Hungry   Conf Blind"
        );
        assert_eq!(without("Conf", &h), "");
        assert_eq!(without("Agnes  T:12", &Hud::default()), "Agnes  T:12");
    }
}

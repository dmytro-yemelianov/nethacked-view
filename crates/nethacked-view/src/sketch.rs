//! A text notation for test scenes. It is a test tool, not part of the
//! contract: `parse` reads it into a [`Scene`].
//!
//! One directive per line; `#` starts a comment only at the start of a line
//! (the map uses `#` for walls). Blank lines are ignored outside the map.
//!
//! ```text
//! theme main|mines|gehennom|knox|sokoban     (default main)
//! key N        level key          seq N      turn N
//! map          the lines up to `end` are the map, one char per square
//! end
//! hero X Y     the hero, if the map has no `@`
//! mon X Y key ch color [seen|detected|unseen|warn N] [pet] [female] [track N]
//! obj X Y key ch color [pile]
//!              a key may carry its state: `obj:tool:chest;locked;trapped`
//! trap X Y name            name as in the contract, snake_case (pit, hole)
//! engraving X Y            gas X Y
//! beam ray x,y x,y ...     flight key ch color x,y ...   dig x,y ...
//! flash x,y ...            explosion blast X Y           shield X Y
//! strike X Y [lethal]
//! blind | underwater | hallu | lev | riding | dead | engulfed key ch color
//! vitals hp hp_max pw pw_max ac xl depth gold
//! message TEXT...          status TEXT...
//! hunger NAME   burden NAME   cond NAME...   (`hungry`, `burdened`, `confused`)
//! ```
//!
//! A `key` has `_` for a space (`mon:gnome_lord`). A colour is 0 to 15.
//!
//! The map legend (all squares known; seen unless said):
//!
//! ```text
//! ' ' unknown      # wall           X wall, remembered     R rock
//! . lit floor      , dark floor     m floor, remembered
//! c corridor       k corridor, remembered   o doorway
//! | door in a north-south wall, closed      [ the same, open
//! - door in an east-west wall, closed       = the same, open
//! * bars   T tree   ~ pool   L lava   I ice   W lava wall   w water
//! a air    u cloud  @ the hero (lit floor)
//! < > stairs up, down       h l ladder up, down      _ altar (neutral)
//! A altar (lawful)  C altar (chaotic)  { fountain  \ throne  S sink  G grave
//! ```

use nethacked_scene::*;

fn cell(terrain: Terrain, seen: bool, lit: bool) -> Cell {
    Cell {
        terrain: Some(terrain),
        seen,
        lit,
        ..Cell::default()
    }
}

fn feature(f: Feature) -> Cell {
    Cell {
        feature: Some(f),
        ..cell(Terrain::Floor, true, true)
    }
}

fn legend(c: char) -> Option<Cell> {
    use Axis::*;
    let door = |open, wall| cell(Terrain::Door { open, wall }, true, true);
    Some(match c {
        ' ' => Cell::default(),
        '#' => cell(Terrain::Wall, true, true),
        'X' => cell(Terrain::Wall, false, true),
        'R' => cell(Terrain::Rock, true, false),
        '.' | '@' => cell(Terrain::Floor, true, true),
        ',' => cell(Terrain::Floor, true, false),
        'm' => cell(Terrain::Floor, false, true),
        'c' => cell(Terrain::Corridor, true, false),
        'k' => cell(Terrain::Corridor, false, false),
        'o' => cell(Terrain::Doorway, true, true),
        '|' => door(false, NorthSouth),
        '[' => door(true, NorthSouth),
        '-' => door(false, EastWest),
        '=' => door(true, EastWest),
        '*' => cell(Terrain::Bars, true, true),
        'T' => cell(Terrain::Tree, true, true),
        '~' => cell(Terrain::Pool, true, true),
        'L' => cell(Terrain::Lava, true, true),
        'I' => cell(Terrain::Ice, true, true),
        'W' => cell(Terrain::LavaWall, true, true),
        'w' => cell(Terrain::Water, true, true),
        'a' => cell(Terrain::Air, true, true),
        'u' => cell(Terrain::Cloud, true, true),
        '<' => feature(Feature::Stairs {
            up: true,
            branch: false,
        }),
        '>' => feature(Feature::Stairs {
            up: false,
            branch: false,
        }),
        'h' => feature(Feature::Ladder {
            up: true,
            branch: false,
        }),
        'l' => feature(Feature::Ladder {
            up: false,
            branch: false,
        }),
        '_' => feature(Feature::Altar {
            align: AltarAlign::Neutral,
        }),
        'A' => feature(Feature::Altar {
            align: AltarAlign::Lawful,
        }),
        'C' => feature(Feature::Altar {
            align: AltarAlign::Chaotic,
        }),
        '{' => feature(Feature::Fountain),
        '\\' => feature(Feature::Throne),
        'S' => feature(Feature::Sink),
        'G' => feature(Feature::Grave),
        _ => return None,
    })
}

fn num<T: std::str::FromStr>(s: Option<&&str>, what: &str) -> Result<T, String> {
    s.ok_or_else(|| format!("missing {what}"))?
        .parse()
        .map_err(|_| format!("bad {what}"))
}

fn pos(w: &[&str], i: usize) -> Result<Pos, String> {
    Ok(Pos::new(num(w.get(i), "x")?, num(w.get(i + 1), "y")?))
}

fn path(w: &[&str]) -> Result<Vec<Pos>, String> {
    w.iter()
        .map(|p| {
            let (x, y) = p.split_once(',').ok_or("a path square is x,y")?;
            Ok(Pos::new(
                x.parse().map_err(|_| "bad x")?,
                y.parse().map_err(|_| "bad y")?,
            ))
        })
        .collect()
}

fn look(w: &[&str], i: usize) -> Result<Look, String> {
    let key = w.get(i).ok_or("missing key")?.replace('_', " ");
    let ch = w
        .get(i + 1)
        .and_then(|s| s.chars().next())
        .ok_or("missing ch")?;
    let mut words = key.split(';');
    let name = words.next().unwrap_or_default().to_string();
    let mut look = Look::new(name, ch, num(w.get(i + 2), "colour")?);
    for word in words {
        state(&mut look.state, word)?;
    }
    Ok(look)
}

/// One word of an object's state, written after its key: `obj:tool:chest;locked;trapped`,
/// `obj:weapon:dagger;rusty2;x3` (level 2, three of them), `...;candles7`.
fn state(st: &mut ItemState, word: &str) -> Result<(), String> {
    match word {
        "lit" => st.lit = true,
        "used" => st.used = true,
        "proof" => st.proof = true,
        "greased" => st.greased = true,
        "poisoned" => st.poisoned = true,
        "diluted" => st.diluted = true,
        "eaten" => st.eaten = true,
        "open" => st.open = true,
        "trapped" => st.trapped = true,
        "empty" => st.empty = true,
        _ => {
            if let Some(n) = word.strip_prefix("candles") {
                st.candles = num(Some(&n), "candles")?;
            } else if let Some(n) = word.strip_prefix('x') {
                st.count = Some(num(Some(&n), "count")?);
            } else if let Ok(buc) = name(Some(&word)) {
                st.buc = Some(buc);
            } else if let Ok(lock) = name(Some(&word)) {
                st.lock = Some(lock);
            } else if let Ok(shop) = name(Some(&word.replace(' ', "_").as_str())) {
                st.shop = Some(shop);
            } else {
                let how = word.trim_end_matches(|c: char| c.is_ascii_digit());
                let level = num(Some(&&word[how.len()..]), "level of wear")?;
                let how = name(Some(&how))?;
                st.wear.push(Wear { how, level });
            }
        }
    }
    Ok(())
}

fn name<T: serde::de::DeserializeOwned>(s: Option<&&str>) -> Result<T, String> {
    let s = s.ok_or("missing name")?;
    serde_json::from_str(&format!("\"{s}\"")).map_err(|_| format!("unknown name {s}"))
}

/// `inv <letter> <key> <ch> <colour> <words...>` — one row of the hero's
/// inventory. The words are the row's text, underscores read as spaces.
fn inv(sc: &mut Scene, w: &[&str]) -> Result<(), String> {
    let letter = w.get(1).ok_or("missing letter")?.to_string();
    let l = look(w, 2)?;
    let Some(first) = w.get(5) else {
        return Err("missing the row's words".into());
    };
    let mut text = first.to_string();
    for word in &w[6..] {
        text.push(' ');
        text.push_str(word);
    }
    sc.hud.inventory.push(InvItem {
        letter,
        text: text.replace('_', " "),
        look: l,
    });
    Ok(())
}

/// `hands main <key> <ch> <colour>` — the same for `off` and `gloves`.
/// Saying any of the three makes the scene know of the hands, so the view
/// draws them; the empty hand is simply absent. `hands bare` says only
/// that the hands are known: a bare hand, nothing held, no gloves.
fn hands(sc: &mut Scene, w: &[&str]) -> Result<(), String> {
    if w.get(1) == Some(&"bare") {
        sc.hero.hands.get_or_insert_with(Hands::default);
        return Ok(());
    }
    let which = match w.get(1) {
        Some(&"main") | Some(&"off") | Some(&"gloves") => w[1],
        other => {
            return Err(format!(
                "unknown hand {other:?}, want main, off, gloves or bare"
            ))
        }
    };
    let l = look(w, 2)?;
    let hands = sc.hero.hands.get_or_insert_with(Hands::default);
    *match which {
        "main" => &mut hands.main,
        "off" => &mut hands.off,
        _ => &mut hands.gloves,
    } = Some(l);
    Ok(())
}

/// `face <key> <ch> <colour> [female]` — the hero's own look, for the bar's
/// portrait: `hero:<role>:<race>`, or `mon:<name>` when polymorphed.
fn face(sc: &mut Scene, w: &[&str]) -> Result<(), String> {
    let l = look(w, 1)?;
    sc.hero.face = Some(match w.get(4) {
        None => l,
        Some(&"female") => l.female(),
        Some(other) => return Err(format!("unknown word {other}, want female")),
    });
    Ok(())
}

fn creature(sc: &mut Scene, w: &[&str]) -> Result<(), String> {
    let mut c = Creature {
        at: pos(w, 1)?,
        sense: Sense::Seen,
        look: Some(look(w, 3)?),
        pet: false,
        ridden: false,
        track: None,
    };
    let mut i = 6;
    while i < w.len() {
        match w[i] {
            "seen" => c.sense = Sense::Seen,
            "detected" => c.sense = Sense::Detected,
            "unseen" => c.sense = Sense::Unseen,
            "warn" => {
                i += 1;
                c.sense = Sense::Warning {
                    level: num(w.get(i), "level")?,
                };
            }
            "pet" => c.pet = true,
            "female" => c.look.as_mut().ok_or("no look")?.female = true,
            "track" => {
                i += 1;
                c.track = Some(num(w.get(i), "track")?);
            }
            other => return Err(format!("unknown mon word {other}")),
        }
        i += 1;
    }
    if matches!(c.sense, Sense::Warning { .. } | Sense::Unseen) {
        c.look = None;
    }
    sc.creatures.push(c);
    Ok(())
}

fn cell_at<'a>(sc: &'a mut Scene, w: &[&str], i: usize) -> Result<&'a mut Cell, String> {
    let p = pos(w, i)?;
    sc.cell_mut(p)
        .ok_or_else(|| format!("{p:?} is off the map"))
}

fn vitals(w: &[&str]) -> Result<Vitals, String> {
    let n = |i| num::<i32>(w.get(i), "vital");
    Ok(Vitals {
        hp: n(1)?,
        hp_max: n(2)?,
        pw: n(3)?,
        pw_max: n(4)?,
        ac: n(5)?,
        xl: n(6)?,
        depth: n(7)?,
        gold: num(w.get(8), "gold")?,
    })
}

fn directive(sc: &mut Scene, line: &str) -> Result<(), String> {
    let w: Vec<&str> = line.split_whitespace().collect();
    let Some(&head) = w.first() else {
        return Ok(());
    };
    match head {
        "theme" | "key" | "map" | "end" => {}
        "seq" => sc.seq = num(w.get(1), "seq")?,
        "turn" => sc.turn = num(w.get(1), "turn")?,
        "hero" => sc.hero.at = pos(&w, 1)?,
        "inv" => inv(sc, &w)?,
        "hands" => hands(sc, &w)?,
        "face" => face(sc, &w)?,
        "mon" => creature(sc, &w)?,
        "obj" => {
            let top = look(&w, 3)?;
            let pile = w.get(6) == Some(&"pile");
            cell_at(sc, &w, 1)?.objects = Some(Objects { top, pile });
        }
        "trap" => {
            let t = name(w.get(3))?;
            cell_at(sc, &w, 1)?.trap = Some(t);
        }
        "engraving" => cell_at(sc, &w, 1)?.engraving = true,
        "gas" => cell_at(sc, &w, 1)?.gas = true,
        "beam" => sc.effects.push(Effect::Beam {
            ray: name(w.get(1))?,
            path: path(&w[2..])?,
        }),
        "flight" => sc.effects.push(Effect::Flight {
            look: look(&w, 1)?,
            path: path(&w[4..])?,
        }),
        "dig" => sc.effects.push(Effect::Dig {
            path: path(&w[1..])?,
        }),
        "flash" => sc.effects.push(Effect::Flash {
            path: path(&w[1..])?,
        }),
        "explosion" => sc.effects.push(Effect::Explosion {
            blast: name(w.get(1))?,
            at: pos(&w, 2)?,
        }),
        "shield" => sc.effects.push(Effect::Shield { at: pos(&w, 1)? }),
        "strike" => sc.effects.push(Effect::Strike {
            at: pos(&w, 1)?,
            lethal: w.get(3) == Some(&"lethal"),
        }),
        "swing" => sc.effects.push(Effect::Swing {
            at: pos(&w, 1)?,
            off: w.get(3) == Some(&"off"),
        }),
        "lunge" => sc.effects.push(Effect::Lunge {
            track: num(w.get(1), "track")?,
            at: pos(&w, 2)?,
        }),
        "kick" => sc.effects.push(Effect::Kick {
            at: pos(&w, 1)?,
            boots: w.get(3).map(|_| look(&w, 3)).transpose()?,
        }),
        "blind" => sc.hero.blind = true,
        "underwater" => sc.hero.underwater = true,
        "hallu" => sc.hero.hallucinating = true,
        "lev" => sc.hero.levitating = true,
        "riding" => sc.hero.riding = true,
        "dead" => sc.hero.dead = true,
        "engulfed" => sc.hero.engulfed = Some(look(&w, 1)?),
        "vitals" => sc.hud.vitals = Some(vitals(&w)?),
        "hunger" => sc.hud.hunger = name(w.get(1))?,
        "burden" => sc.hud.burden = name(w.get(1))?,
        "cond" => {
            for c in &w[1..] {
                sc.hud.conditions.push(name(Some(c))?);
            }
        }
        "message" => sc.hud.messages.push(w[1..].join(" ")),
        "status" => sc.hud.status.push(w[1..].join(" ")),
        other => return Err(format!("unknown directive {other}")),
    }
    Ok(())
}

/// Reads a sketch into a scene.
pub fn parse(src: &str) -> Result<Scene, String> {
    let (mut rows, mut in_map) = (Vec::<&str>::new(), false);
    let (mut theme, mut key) = (Theme::Main, 1u64);
    let mut rest = Vec::new();
    for (n, line) in src.lines().enumerate() {
        if in_map {
            if line.trim() == "end" {
                in_map = false;
            } else {
                rows.push(line);
            }
            continue;
        }
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let w: Vec<&str> = t.split_whitespace().collect();
        match w[0] {
            "map" => in_map = true,
            "theme" => theme = name(w.get(1)).map_err(|e| format!("line {}: {e}", n + 1))?,
            "key" => key = num(w.get(1), "key").map_err(|e| format!("line {}: {e}", n + 1))?,
            _ => rest.push((n + 1, t)),
        }
    }
    let width = rows
        .iter()
        .map(|r| r.chars().count())
        .max()
        .ok_or("no map")?;
    let level = Level {
        key,
        width: width as u16,
        height: rows.len() as u16,
        theme,
    };
    let mut sc = Scene::blank(level, Pos::new(0, 0));
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let cl = legend(c).ok_or_else(|| format!("map char {c:?} is not in the legend"))?;
            sc.cells[y * width + x] = cl;
            if c == '@' {
                sc.hero.at = Pos::new(x as u16, y as u16);
            }
        }
    }
    sc.seq = 1;
    for (n, line) in rest {
        directive(&mut sc, line).map_err(|e| format!("line {n}: {e}"))?;
    }
    Ok(sc)
}

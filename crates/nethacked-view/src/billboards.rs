//! What the scene puts on billboards: things, creatures, furniture, traps.

use crate::acts::{self, Act, Gait, Posed};
use crate::assets::Assets;
use crate::dress::{dress, Dressed};
use crate::fall::{Falling, Lean, Way};
use crate::font;
use crate::ground::trap_decal;
use crate::manifest::Anchor;
use crate::motion::centre;
use crate::palette::{map, KEY};
use crate::render::Frame;
use crate::stairs;
use crate::texture::{TexId, Texture};
use nethacked_scene::{Cell, Feature, Look, LookKind, Pos, Sense, Trap};

#[derive(Copy, Clone)]
pub enum Src<'a> {
    Art(&'a Texture),
    /// The look's fallback symbol, in a palette index.
    Glyph(char, u8),
    /// A soft disc of one palette index.
    Disc(u8),
    /// All of one palette index.
    Flat(u8),
}

#[derive(Copy, Clone, Debug)]
pub enum Tint {
    /// Lit as the square `Pos` is.
    At(Pos),
    /// On the way to the square `Pos`, with this much of a lit square's light.
    Coming(Pos, f32),
    Fixed(usize),
    Bright,
}

#[derive(Copy, Clone)]
pub struct Sprite<'a> {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub float: f32,
    pub src: Src<'a>,
    /// The look whose state is painted over the picture.
    pub look: Option<&'a Look>,
    pub tint: Tint,
    /// What a creature does; a thing stands.
    pub act: (Act, Gait),
    /// Laid on its side.
    pub lying: bool,
    /// On its way down to its side.
    pub lean: Option<Lean>,
    /// Drawn through walls.
    pub nodepth: bool,
    pub dither: bool,
    /// How much of the picture is gone, 0 to 1, a point here and a point there.
    pub thin: f32,
    /// How much nearer than its own centre a column's depth may be and
    /// still let this sprite show: it stands inside a block (unknown ground,
    /// a wall) whose near face is in front of it.
    pub slack: f32,
    pub anchor: Anchor,
    pub clip_ceil: bool,
}

impl<'a> Sprite<'a> {
    fn new(x: f32, y: f32, size: f32, src: Src<'a>, tint: Tint) -> Sprite<'a> {
        Sprite {
            x,
            y,
            w: size,
            h: size,
            float: 0.0,
            src,
            look: None,
            tint,
            act: (Act::Stands(0), Gait::Walks),
            lying: false,
            lean: None,
            nodepth: false,
            dither: false,
            thin: 0.0,
            slack: 0.0,
            anchor: Anchor::BottomCenter,
            clip_ceil: false,
        }
    }

    /// The point of its picture at (`u`, `v`) of the box it is drawn in.
    pub fn point(&self, u: f32, v: f32) -> Option<(f32, f32)> {
        match self.lean {
            Some(l) => l.at(u, v),
            None if self.lying => Some((v, 1.0 - u)),
            None => Some((u, v)),
        }
    }

    /// The sprite's own pixels, ready to be read many times.
    pub fn texels(&self) -> Texels<'a> {
        let own = match self.src {
            Src::Art(Texture {
                world: Some(of), ..
            }) => Texels::World(Posed {
                of,
                act: self.act.0,
                gait: self.act.1,
            }),
            src => src.texels(),
        };
        match self.look {
            Some(look) => dress(own, look),
            None => own,
        }
    }
}

impl<'a> Src<'a> {
    fn texels(self) -> Texels<'a> {
        match self {
            Src::Art(t) => Texels::Art(t),
            Src::Disc(c) => Texels::Disc(c),
            Src::Flat(c) => Texels::Flat(c),
            Src::Glyph(ch, c) if !font::has_glyph(ch) => Texels::Diamond(c),
            Src::Glyph(ch, c) => Texels::Glyph(std::array::from_fn(|i| {
                let at = |k: usize| (k as f32 + 0.5) / 8.0;
                ink(font::sample(ch, at(i % 8), at(i / 8)), c)
            })),
        }
    }
}

/// The index of what a symbol shows: itself, its outline, or nothing.
fn ink(what: u8, color: u8) -> u8 {
    match what {
        1 => color,
        2 => 0,
        _ => KEY,
    }
}

pub enum Texels<'a> {
    Art(&'a Texture),
    /// A picture at the grid of the world, in what its creature does.
    World(Posed<'a>),
    Glyph([u8; 64]),
    /// A symbol with no glyph.
    Diamond(u8),
    Disc(u8),
    Flat(u8),
    /// Any of the others in an object's state.
    Dressed(Dressed<'a>),
}

/// A look's picture in its state, or its fallback symbol.
pub fn pictured<'a>(a: &'a Assets, look: &'a Look) -> Texels<'a> {
    let color = a.c16[look.color.min(15) as usize];
    let src = a.art_for(look).map_or(Src::Glyph(look.ch, color), Src::Art);
    dress(src.texels(), look)
}

impl Texels<'_> {
    /// The raw index at (u, v), or the key colour.
    pub fn at(&self, u: f32, v: f32) -> u8 {
        match self {
            Texels::Art(t) => t.at((u * 64.0) as i32, (v * 64.0) as i32),
            Texels::World(p) => p.at(u, v),
            Texels::Glyph(g) => {
                // A sprite's last column may round to its very edge.
                let (x, y) = ((u * 8.0) as usize, (v * 8.0) as usize);
                if x < 8 && y < 8 {
                    g[y * 8 + x]
                } else {
                    KEY
                }
            }
            Texels::Dressed(d) => d.at(u, v),
            Texels::Flat(c) => *c,
            Texels::Diamond(c) => ink(font::diamond(u, v), *c),
            Texels::Disc(c) => {
                let r = ((u - 0.5) * (u - 0.5) + (v - 0.5) * (v - 0.5)).sqrt() * 2.0;
                let halo = ((u * 64.0) as i32 + (v * 64.0) as i32) & 1 == 0;
                if r < 0.45 || (r < 1.0 && halo) {
                    *c
                } else {
                    KEY
                }
            }
        }
    }
}

/// How long a body lies, and how high.
const BODY: (f32, f32) = (0.7, 0.28);

fn tex<'a>(a: &'a Assets, id: TexId) -> Src<'a> {
    Src::Art(a.tex(id))
}

fn look_scale(a: &Assets, name: &str, default: f32) -> (f32, bool) {
    let key = format!("mon:{name}");
    match a.looks.get(&key) {
        Some(m) => {
            let s = m.size.map_or(default, |sz| a.scales.height(sz));
            (s, m.flies)
        }
        None => (default, false),
    }
}

fn look_sprite<'a>(a: &'a Assets, look: &'a Look, x: f32, y: f32, tint: Tint) -> Sprite<'a> {
    let color = a.c16[look.color.min(15) as usize];
    let loaded = a.art_for(look).map(Src::Art);
    let glyph = loaded.unwrap_or(Src::Glyph(look.ch, color));
    let meta = a.meta_for(look);
    let anchor = meta.map_or(Anchor::BottomCenter, |m| m.anchor);
    let mut s = match look.kind() {
        Some(LookKind::Monster(name)) => {
            let (sz, flies) = look_scale(a, name, 0.8);
            let scale = meta.and_then(|m| m.scale).unwrap_or(sz);
            let default_float = if flies {
                a.scales
                    .flier_float
                    .min((a.scales.ceiling - scale).max(0.0))
            } else {
                0.0
            };
            let mut sp = Sprite::new(x, y, scale, glyph, tint);
            sp.float = meta.and_then(|m| m.float).unwrap_or(default_float);
            sp
        }
        // A portrait never stands on the map; drawn like an unknown key.
        None | Some(LookKind::Hero { .. }) => {
            Sprite::new(x, y, meta.and_then(|m| m.scale).unwrap_or(0.8), glyph, tint)
        }
        Some(LookKind::Statue(name)) => {
            let (sz, _) = look_scale(a, name, 0.8);
            let scale = meta.and_then(|m| m.scale).unwrap_or(sz);
            let mut sp = Sprite::new(x, y, scale, glyph, Tint::Fixed(map::STONE));
            sp.float = meta.and_then(|m| m.float).unwrap_or(0.0);
            sp
        }
        Some(LookKind::Body(_)) => {
            let w = meta.and_then(|m| m.scale).unwrap_or(BODY.0);
            let mut sp = Sprite::new(x, y, w, glyph, Tint::Fixed(map::DARK));
            sp.h = BODY.1;
            sp.float = meta.and_then(|m| m.float).unwrap_or(0.0);
            sp.lying = true;
            sp
        }
        Some(LookKind::Object {
            appearance: "boulder",
            ..
        }) => {
            let src = loaded.unwrap_or_else(|| tex(a, TexId::Boulder));
            let scale = meta.and_then(|m| m.scale).unwrap_or(0.9);
            let mut sp = Sprite::new(x, y, scale, src, tint);
            sp.float = meta.and_then(|m| m.float).unwrap_or(0.0);
            sp
        }
        Some(LookKind::Object { .. }) => {
            let scale = meta.and_then(|m| m.scale).unwrap_or(0.35);
            let mut sp = Sprite::new(x, y, scale, glyph, tint);
            sp.float = meta.and_then(|m| m.float).unwrap_or(0.0);
            sp
        }
    };
    s.anchor = anchor;
    s.clip_ceil = true;
    if !look.state.is_plain() {
        s.look = Some(look);
        if look.state.lit {
            s.tint = Tint::Bright;
        }
    }
    s
}

fn furniture<'a>(a: &'a Assets, f: Feature, x: f32, y: f32, tint: Tint) -> Option<Sprite<'a>> {
    let (id, size) = match f {
        // These have a volume: stairs.rs.
        Feature::Stairs { .. } | Feature::Ladder { up: false, .. } => return None,
        Feature::Ladder { .. } => (TexId::Ladder, 1.0),
        Feature::Altar { align } => (TexId::Altar(align), 0.7),
        Feature::Grave => (TexId::Grave, 0.6),
        Feature::Throne => (TexId::Throne, 0.8),
        Feature::Sink => (TexId::Sink, 0.6),
        Feature::Fountain => (TexId::Fountain, 0.8),
    };
    Some(Sprite::new(x, y, size, tex(a, id), tint))
}

fn creature<'a>(fr: &Frame<'a>, i: usize, out: &mut Vec<Sprite<'a>>) {
    let a = fr.assets;
    let c = &fr.scene.creatures[i];
    if c.ridden {
        return;
    }
    let slack = own_block(fr, c.at);
    let from = out.len();
    let on = |c: &Cell| stairs::lift(c.feature);
    let (x, y, lift, tint) = match fr.cam.glide.iter().find(|g| g.index == i) {
        Some(g) => (g.x, g.y, g.lift, Tint::Coming(c.at, g.lit)),
        None => {
            let (x, y) = centre(c.at);
            (x, y, fr.scene.cell(c.at).map_or(0.0, on), Tint::At(c.at))
        }
    };
    match (c.sense, &c.look) {
        (Sense::Seen, Some(look)) => {
            let mut s = look_sprite(a, look, x, y, tint);
            let glide = fr.cam.glide.iter().find(|g| g.index == i);
            let told = fr.cam.acts.iter().find(|(who, _)| *who == i);
            let act = told.map_or_else(|| acts::unhurried(c, glide, fr.time), |t| t.1);
            let flies = look_scale(a, look.key.trim_start_matches("mon:"), 0.8).1;
            s.act = (act, acts::gait(look, flies));
            // its own picture of the blow, where there is one
            if let Some(t) = a.blow_of(look).filter(|_| act == Act::Strikes) {
                s.src = Src::Art(t);
                s.act.0 = Act::Stands(0);
            }
            out.push(s);
            if c.pet {
                let mut m = Sprite::new(x, y, 0.16, Src::Glyph('\u{2665}', a.c16[1]), Tint::Bright);
                m.float = 0.85;
                out.push(m);
            }
        }
        (Sense::Detected, Some(look)) => {
            let mut s = look_sprite(a, look, x, y, Tint::Fixed(map::SENSED));
            s.tint = Tint::Fixed(map::SENSED);
            s.nodepth = true;
            out.push(s);
        }
        (Sense::Warning { level }, _) => {
            const COL: [usize; 6] = [7, 12, 14, 11, 9, 1];
            let col = a.c16[COL[(level as usize).min(5)]];
            let pulse = 0.04 * (((fr.time / 90) & 3) as f32);
            let mut s = Sprite::new(x, y, 0.22 + pulse, Src::Disc(col), Tint::Bright);
            s.float = 0.35;
            // C shows a warning exactly where the hero cannot see the
            // monster (display.c:1039-1056): through walls, no depth test.
            s.nodepth = true;
            out.push(s);
        }
        (Sense::Unseen, _) => {
            let mut s = Sprite::new(
                x,
                y,
                0.7,
                Src::Glyph('I', a.c16[7]),
                Tint::Fixed(map::SENSED),
            );
            s.dither = true;
            out.push(s);
        }
        _ => {}
    }
    for sp in &mut out[from..] {
        sp.slack = slack;
        sp.float += lift;
    }
}

/// One who falls, on its way to lie as its body does.
fn fallen<'a>(fr: &Frame<'a>, f: &'a Falling) -> Sprite<'a> {
    let mut s = look_sprite(fr.assets, &f.look, f.x, f.y, Tint::At(f.at));
    s.anchor = Anchor::BottomCenter;
    let falls = s.float * (1.0 - f.down);
    match f.way {
        Way::Falls => {
            let lies = (s.h.min(BODY.0), s.h.min(BODY.1));
            let lean = Lean::new((s.w, s.h), lies, f.down);
            (s.w, s.h) = lean.size();
            s.lean = Some(lean);
            s.float = falls;
        }
        Way::Melts => {
            s.w *= 1.0 + 0.4 * f.down;
            s.h *= 1.0 - 0.86 * f.down;
            s.float = falls;
        }
        Way::Thins => s.float += 0.12 * f.down,
    }
    s.float += f.lift;
    s.thin = f.thin;
    s.slack = own_block(fr, f.at);
    s
}

/// Slack for sprites on `p`: a block (unknown ground or a sight blocker)
/// shows its near face in front of whatever stands inside it.
fn own_block(fr: &Frame, p: Pos) -> f32 {
    match fr.scene.cell(p).map(|c| c.terrain) {
        Some(None) => 0.75,
        Some(Some(t)) if t.blocks_sight() => 0.75,
        _ => 0.0,
    }
}

fn square<'a>(fr: &Frame<'a>, p: Pos, out: &mut Vec<Sprite<'a>>) {
    let a = fr.assets;
    let Some(c) = fr.scene.cell(p) else { return };
    let (x, y) = (p.x as f32 + 0.5, p.y as f32 + 0.5);
    let tint = Tint::At(p);
    let from = out.len();
    if let Some(f) = c.feature.filter(|_| c.terrain.is_some()) {
        out.extend(furniture(a, f, x, y, tint));
    }
    match c.trap {
        Some(Trap::Web) => out.push(Sprite::new(x, y, 1.0, tex(a, TexId::Web), tint)),
        Some(Trap::MagicPortal) => out.push(Sprite::new(x, y, 1.0, tex(a, TexId::Portal), tint)),
        _ => {}
    }
    let left = fr.cam.left.iter().find(|(at, _)| *at == p);
    if let Some(o) = left.map_or(&c.objects, |(_, o)| o) {
        let boulder = o.top.key.ends_with(":boulder");
        if o.pile && !boulder {
            out.push(look_sprite(a, &o.top, x + 0.2, y + 0.15, tint));
        }
        // A stack stands as two or three of its kind.
        let more = o.top.state.count.map_or(0, |n| n.min(3) as usize - 1);
        for (dx, dy) in [(-0.11, -0.06), (0.1, -0.12)].iter().take(more) {
            if !boulder {
                out.push(look_sprite(a, &o.top, x + dx, y + dy, tint));
            }
        }
        out.push(look_sprite(a, &o.top, x, y, tint));
    }
    // A trap detected on unknown ground has no floor to lie on: it stands as
    // a marker in the block.
    if let (None, Some((id, _))) = (c.terrain, c.trap.and_then(trap_decal)) {
        out.push(Sprite::new(x, y, 0.8, tex(a, id), tint));
    }
    let slack = own_block(fr, p);
    let unknown = c.terrain.is_none();
    let lift = stairs::lift(c.feature);
    for sp in &mut out[from..] {
        sp.slack = slack;
        sp.float += lift;
        // What is detected on unknown ground shows through: the unknown
        // squares in front of it are black blocks too.
        sp.nodepth |= unknown;
    }
}

/// All the billboards of a frame, not yet sorted.
pub fn gather<'a>(fr: &Frame<'a>) -> Vec<Sprite<'a>> {
    let mut out = Vec::new();
    let s = fr.scene;
    for y in 0..s.level.height {
        for x in 0..s.level.width {
            let p = Pos::new(x, y);
            if !fr.basis.may_show(x as f32 + 0.5, y as f32 + 0.5) {
                continue;
            }
            let Some(c) = s.cell(p) else { continue };
            let open = c.terrain.is_some_and(|t| !t.blocks_sight());
            if open || c.objects.is_some() || c.trap.is_some() {
                square(fr, p, &mut out);
            }
        }
    }
    for i in 0..s.creatures.len() {
        creature(fr, i, &mut out);
    }
    out.extend(fr.cam.falling.iter().map(|f| fallen(fr, f)));
    if let Some(f) = &fr.cam.flying {
        let mut sp = look_sprite(fr.assets, &f.look, f.x, f.y, Tint::Bright);
        match f.float {
            Some(float) => sp.float = float - sp.h / 2.0,
            None => sp.tint = Tint::At(Pos::new(f.x as u16, f.y as u16)),
        }
        out.push(sp);
    }
    for f in &fr.cam.fx {
        // A block at the eye would fill the picture.
        let (dx, dy) = (f.x - fr.basis.px, f.y - fr.basis.py);
        if dx * dx + dy * dy < 0.4 * 0.4 {
            continue;
        }
        let mut sp = Sprite::new(f.x, f.y, f.size, Src::Flat(f.color), Tint::Bright);
        sp.float = f.float - f.size / 2.0;
        out.push(sp);
    }
    out
}

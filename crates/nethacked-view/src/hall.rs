//! The hall of heroes: where a game begins. A stone hall with a portrait of
//! each hero on its long wall and a torch between two; the eye goes along the
//! wall to the hero the player looks at, and into the picture of the one
//! they take.
//!
//! The eye always looks straight at the wall, so what hangs on it is drawn as
//! upright squares and still keeps its place on the stone.

use crate::assets::Assets;
use crate::hud::Pen;
use crate::modal::picture;
use crate::palette::RAMP_SLATE;
use crate::render::{render, Camera, Canvas};
use crate::sketch;
use crate::trim;
use crate::view::View;
use nethacked_scene::{trig, Dir8, Look, Scene};

#[path = "hall_panel.rs"]
mod panel;
use panel::{fov, scale, unit};

/// One hero of the hall.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct HallHero {
    pub face: Option<Look>,
    /// The plate under the portrait.
    pub name: String,
    /// What hangs left and right of the portrait: a shield, a weapon.
    pub off: Option<Look>,
    pub main: Option<Look>,
    /// Who waits on the floor.
    pub pet: Option<Look>,
    /// The panel's lines about the hero.
    pub lines: Vec<String>,
}

/// What a game shows before it begins.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct Hall {
    pub title: String,
    pub heroes: Vec<HallHero>,
    /// The panel's last lines: keys, saved games.
    pub hints: Vec<String>,
}

/// From one portrait to the next, in squares.
const APART: f32 = 1.4;
/// The first portrait's place along the wall.
const FIRST: f32 = 5.0;
/// How far the eye is from the wall: before it, and in a picture.
const FAR: f32 = 2.0;
const NEAR: f32 = 0.55;
/// The way into a picture, and the dark a game comes out of, in microseconds.
const ENTER: u32 = 650_000;
pub(crate) const VEIL: u32 = 450_000;
/// A portrait's side in units when the eye is `FAR` from the wall.
const SIDE: i32 = 80;

/// A value that goes to its goal and stops there without a swing. A new goal
/// on the way bends the way; it never jerks.
#[derive(Copy, Clone, Debug, Default)]
struct Spring {
    at: f32,
    speed: f32,
}

impl Spring {
    fn go(&mut self, goal: f32, pull: f32, us: u32) {
        let mut left = us.min(1_000_000);
        while left > 0 {
            let step = left.min(1000);
            let dt = step as f32 / 1e6;
            self.speed += (pull * pull * (goal - self.at) - 2.0 * pull * self.speed) * dt;
            self.at += self.speed * dt;
            left -= step;
        }
        if (goal - self.at).abs() < 0.0005 && self.speed.abs() < 0.005 {
            (self.at, self.speed) = (goal, 0.0);
        }
    }

    fn still(&self) -> bool {
        self.speed == 0.0
    }
}

pub(crate) struct Open {
    hall: Hall,
    scene: Scene,
    chosen: usize,
    eye: Spring,
    pet: Spring,
    /// Time since the hero was taken.
    entered: Option<u32>,
}

/// The empty hall, long enough for `n` portraits.
fn stones(n: usize) -> Scene {
    let long = (2.0 * FIRST + n as f32 * APART) as usize + 1;
    let mut map = vec!["#".repeat(long)];
    map.extend((0..4).map(|_| format!("#{}#", ".".repeat(long - 2))));
    map.push("#".repeat(long));
    let text = format!("theme main\nmap\n{}\nend\n", map.join("\n"));
    let text = text.replacen('.', "@", 1);
    sketch::parse(&text).expect("the hall is a plain room")
}

impl Open {
    fn new(hall: Hall, chosen: usize) -> Open {
        let at = Spring {
            at: chosen as f32,
            speed: 0.0,
        };
        Open {
            scene: stones(hall.heroes.len()),
            hall,
            chosen,
            eye: at,
            pet: at,
            entered: None,
        }
    }

    pub(crate) fn advance(&mut self, us: u32) {
        self.eye.go(self.chosen as f32, 9.0, us);
        // The pet runs after the eye.
        self.pet.go(self.chosen as f32, 6.0, us);
        if let Some(t) = &mut self.entered {
            *t = t.saturating_add(us);
        }
    }

    pub(crate) fn still(&self) -> bool {
        self.eye.still() && self.pet.still() && self.entered.is_none()
    }

    /// The rows of the picture over the panel. The panel is as high for each
    /// hero, so the picture does not jump.
    fn high(&self, w: usize, h: usize) -> usize {
        panel::over(&self.hall, w, h, unit(w, h))
    }

    /// How deep in the picture the eye is, 0 to 1.
    fn depth(&self) -> f32 {
        let t = (self.entered.unwrap_or(0) as f32 / ENTER as f32).min(1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

/// Where things on the wall are in the picture.
struct Wall {
    /// Pixels to a square of the wall.
    k: f32,
    /// The picture's middle, and the eye's place along the wall.
    mid: (f32, f32),
    eye: f32,
    /// The portrait's side in pixels.
    side: i32,
}

impl Wall {
    fn of(open: &Open, w: usize, h: usize) -> Wall {
        // Whole units, but where a narrow frame has too few of them.
        let unit = match panel::narrow(w, h) {
            true => scale(w, h),
            false => unit(w, h) as f32,
        };
        let d = FAR + (NEAR - FAR) * open.depth();
        let proj = w as f32 / 2.0 / trig::tan(fov(w, h));
        Wall {
            k: proj / d,
            mid: (w as f32 / 2.0, open.high(w, h) as f32 / 2.0),
            eye: open.eye.at,
            side: (SIDE as f32 * unit * FAR / d) as i32,
        }
    }

    /// The pixel column of the middle of portrait `i`, or between two.
    fn x(&self, i: f32) -> i32 {
        (self.mid.0 + (i - self.eye) * APART * self.k) as i32
    }

    /// The hero whose portrait is at a point.
    fn hit(&self, n: usize, x: i32, y: i32) -> Option<usize> {
        let near = |a: i32, b: i32| (a - b).abs() <= self.side / 2;
        (0..n).find(|&i| near(x, self.x(i as f32)) && near(y, self.mid.1 as i32))
    }
}

/// A portrait in its frame, the plate with the name, and the things beside it.
fn portrait(p: &mut Pen, wall: &Wall, i: usize, hero: &HallHero) {
    let (u, side) = (p.unit as i32, wall.side);
    let (cx, y) = (wall.x(i as f32), wall.mid.1 as i32 - side / 2);
    let x = cx - side / 2;
    if x > p.c.width as i32 + side || x + 2 * side < 0 {
        return;
    }
    trim::edged(p, x - 3 * u, y - 3 * u, side + 6 * u, side + 6 * u);
    p.rect(
        x - u,
        y - u,
        side + 2 * u,
        side + 2 * u,
        RAMP_SLATE * 16 + 2,
    );
    if let Some(face) = &hero.face {
        picture(p, face, x, y, side);
    }
    let icon = side * 3 / 8;
    if let Some(look) = &hero.off {
        picture(
            p,
            look,
            x - 5 * u - icon,
            wall.mid.1 as i32 - icon / 2,
            icon,
        );
    }
    if let Some(look) = &hero.main {
        picture(
            p,
            look,
            x + side + 5 * u,
            wall.mid.1 as i32 - icon / 2,
            icon,
        );
    }
    let len = hero.name.chars().count().max(1) as i32;
    let s = (side / (8 * len)).clamp(1, u);
    let (w, h) = (len * 8 * s + 6 * u, 8 * s + 5 * u);
    let top = y + side + u;
    trim::edged(p, cx - w / 2, top, w, h);
    let ink = p.a.c16[11];
    p.text_at(cx - w / 2 + 3 * u, top + 3 * u, s, &hero.name, ink);
}

/// The dark away from the torches, in blocks of a unit; `veil` is dark over
/// all of it, 0 to 1.
fn shade(p: &mut Pen, high: usize, time: u32, veil: f32) {
    let (u, w) = (p.unit, p.c.width);
    let sway = trig::sin(time as f32 * 0.004) + 0.6 * trig::sin(time as f32 * 0.0111);
    for by in 0..high.div_ceil(u) {
        for bx in 0..w.div_ceil(u) {
            let dx = (bx * u) as f32 / w as f32 * 2.0 - 1.0;
            let dy = (by * u) as f32 / high as f32 * 2.0 - 1.0;
            let far = dx * dx * 1.1 + dy * dy * 0.45;
            let dark = (far - 0.3).max(0.0) * (11.0 + 0.7 * sway) + veil * 31.0;
            let table = p.a.light(31 - (dark as usize).min(31));
            for y in by * u..((by + 1) * u).min(high) {
                for px in &mut p.c.pixels[y * w + bx * u..y * w + ((bx + 1) * u).min(w)] {
                    *px = table[*px as usize];
                }
            }
        }
    }
}

/// The game's name over the wall, with a shadow.
fn title(p: &mut Pen, text: &str) {
    let u = p.unit as i32;
    let len = text.chars().count() as i32;
    let s = 2 * u;
    let x = (p.c.width as i32 - len * 8 * s) / 2;
    p.text_at(x + u, 5 * u, s, text, 0);
    let ink = p.a.c16[11];
    p.text_at(x, 4 * u, s, text, ink);
}

fn draw(open: &Open, canvas: &mut Canvas, a: &Assets, time: u32) {
    let (w, h) = (canvas.width, canvas.height);
    let high = open.high(w, h);
    let wall = Wall::of(open, w, h);
    let along = |i: f32| FIRST + i * APART;
    let depth = open.depth();
    let mut cam = Camera::at(&open.scene, Dir8::N);
    (cam.x, cam.y) = (along(open.eye.at), 1.0 + FAR + (NEAR - FAR) * depth);
    cam.half_fov = fov(w, h);
    let hero = &open.hall.heroes[open.chosen];
    let mut top = Canvas {
        width: w,
        height: high,
        pixels: &mut canvas.pixels[..w * high],
    };
    render(&open.scene, &cam, a, time, &mut top);
    let unit = unit(w, h);
    let mut p = Pen {
        c: &mut top,
        a,
        unit,
    };
    let u = unit as i32;
    for i in 0..=open.hall.heroes.len() {
        let x = wall.x(i as f32 - 0.5) - trim::END * u / 2;
        let y = wall.mid.1 as i32 - 24 * u;
        trim::torch(&mut p, x, y, 32 * u, time + 370 * i as u32, i % 2 == 1);
    }
    for (i, hero) in open.hall.heroes.iter().enumerate() {
        portrait(&mut p, &wall, i, hero);
    }
    pet(&mut p, &wall, open, hero, time);
    shade(&mut p, high, time, (depth * 1.6 - 0.6).max(0.0));
    if open.entered.is_none() {
        title(&mut p, &open.hall.title);
    }
    let mut p = Pen { c: canvas, a, unit };
    panel::draw(&mut p, high as i32, hero, &open.hall.hints);
}

/// The pet on the floor right of the portrait; it hops as it runs.
fn pet(p: &mut Pen, wall: &Wall, open: &Open, hero: &HallHero, time: u32) {
    let Some(look) = &hero.pet else { return };
    let d = FAR + (NEAR - FAR) * open.depth();
    // It sits a third of a square before the wall.
    let k = wall.k * d / (d - 0.35).max(0.15);
    let side = (0.4 * k) as i32;
    let along = (open.pet.at - open.eye.at) * APART + 0.6;
    let hop = open.pet.speed.abs().min(1.0) * trig::sin(time as f32 * 0.02).abs() * 0.08;
    let x = (wall.mid.0 + along * k) as i32 - side / 2;
    let y = (wall.mid.1 + (0.5 - hop) * k) as i32 - side;
    picture(p, look, x, y, side);
}

/// The frame darker by what is left of the veil.
pub(crate) fn veil(canvas: &mut Canvas, a: &Assets, left: u32) {
    let table = a.light(31 - (left as u64 * 31 / VEIL as u64).min(31) as usize);
    for px in canvas.pixels.iter_mut() {
        *px = table[*px as usize];
    }
}

impl View {
    /// Opens the hall before hero `chosen`, or shows other words in an open
    /// one. A hall with no heroes, like `None`, closes it.
    pub fn set_hall(&mut self, hall: Option<Hall>, chosen: usize) {
        let Some(hall) = hall.filter(|h| !h.heroes.is_empty()) else {
            // The game comes out of the dark the eye went into.
            if self.hall.take().is_some_and(|o| o.entered.is_some()) {
                self.veil = VEIL;
            }
            return;
        };
        let chosen = chosen.min(hall.heroes.len() - 1);
        match &mut self.hall {
            Some(open) if open.hall.heroes.len() == hall.heroes.len() => {
                (open.hall, open.chosen) = (hall, chosen);
            }
            _ => self.hall = Some(Open::new(hall, chosen)),
        }
    }

    /// The eye goes into the chosen hero's picture; the time it takes, in ms.
    pub fn hall_enter(&mut self) -> u32 {
        let Some(open) = &mut self.hall else { return 0 };
        open.entered.get_or_insert(0);
        ENTER / 1000
    }

    /// The hero whose portrait is at a point of a frame of `w` by `h`.
    pub fn hall_at(&self, w: usize, h: usize, x: i32, y: i32) -> Option<usize> {
        let open = self.hall.as_ref()?;
        Wall::of(open, w, h).hit(open.hall.heroes.len(), x, y)
    }

    /// Draws the hall when it is open.
    pub(crate) fn draw_hall(&self, canvas: &mut Canvas) -> bool {
        let Some(open) = &self.hall else { return false };
        if canvas.width < 8 || canvas.pixels.len() < canvas.width * canvas.height {
            return false;
        }
        draw(open, canvas, &self.assets, self.clock);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(n: usize) -> View {
        let hero = |i: usize| HallHero {
            face: Some(Look::new("hero:wizard:human", '@', 15)),
            name: format!("Hero {i}"),
            pet: Some(Look::new("mon:kitten", 'f', 15)),
            lines: vec!["St:10".into()],
            ..HallHero::default()
        };
        let mut v = View::new(Assets::builtin());
        let hall = Hall {
            title: "NetHackED".into(),
            heroes: (0..n).map(hero).collect(),
            hints: vec!["Enter".into()],
        };
        v.set_hall(Some(hall), 0);
        v
    }

    fn frame(v: &mut View, w: usize, h: usize) -> Vec<u8> {
        let mut pixels = vec![0; w * h];
        v.render(&mut Canvas {
            width: w,
            height: h,
            pixels: &mut pixels,
        });
        pixels
    }

    #[test]
    fn the_eye_comes_to_the_chosen_portrait_and_rests() {
        let mut v = view(9);
        assert!(!v.busy());
        let hall = v.hall.as_ref().unwrap().hall.clone();
        v.set_hall(Some(hall), 8);
        v.tick(16);
        assert!(v.busy());
        assert_ne!(v.hall_at(640, 400, 320, 168), Some(8));
        v.tick(900);
        v.tick(900);
        v.tick(900);
        assert!(!v.busy());
        assert_eq!(v.hall_at(640, 400, 320, 168), Some(8));
        assert_eq!(v.hall_at(640, 400, 630, 168), None, "the last one");
        assert_eq!(v.hall_at(640, 400, 10, 168), Some(7));
    }

    /// On an upright phone a portrait takes half of the width, and a tap
    /// still finds it.
    #[test]
    fn a_narrow_frame_shows_the_portrait_larger() {
        let v = view(9);
        let part = |w: usize, h: usize| {
            let y = v.hall.as_ref().unwrap().high(w, h) as i32 / 2;
            let hit = (0..w as i32).filter(|&x| v.hall_at(w, h, x, y) == Some(0));
            hit.count() as f32 / w as f32
        };
        assert!((part(640, 400) - 0.25).abs() < 0.01);
        assert!((part(390, 620) - 0.5).abs() < 0.01);
    }

    /// The way is the same however the time is cut.
    #[test]
    fn a_spring_goes_the_same_way_at_any_rate() {
        let run = |us: u32| {
            let mut s = Spring::default();
            (0..200_000 / us).for_each(|_| s.go(4.0, 9.0, us));
            s.at
        };
        assert!((run(8000) - run(20_000)).abs() < 0.02);
        assert!(run(8000) > 1.0 && run(8000) < 4.0);
    }

    #[test]
    fn it_draws_at_every_size_and_time() {
        for (w, h) in [
            (8, 5),
            (5, 8),
            (64, 40),
            (300, 500),
            (390, 520),
            (320, 200),
            (960, 400),
        ] {
            let mut v = view(3);
            frame(&mut v, w, h);
            v.hall_enter();
            for _ in 0..9 {
                v.tick(100);
                frame(&mut v, w, h);
            }
        }
    }

    #[test]
    fn a_game_comes_out_of_the_dark() {
        let mut v = view(2);
        assert_eq!(v.hall_enter(), 650);
        v.tick(700);
        v.set_hall(None, 0);
        assert!(v.hall.is_none() && v.busy());
        v.tick(500);
        assert!(!v.busy());
        // A hall left by another way brings no dark.
        let mut v = view(2);
        v.set_hall(None, 0);
        assert!(!v.busy());
    }
}

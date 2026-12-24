//! What the hero hears: which sound, how loud and on which side. The engine
//! only names the sounds; a host plays the files of `assets/sounds`.

use crate::effects::Queue;
use crate::motion::centre;
use nethacked_scene::{trig, Blast, Condition, Effect, Pos, Ray, Scene, Terrain};

/// Every sound's key. Each has its recipe in `assets/sounds.toml`.
pub const SOUND_KEYS: [&str; 27] = [
    "step",
    "door_open",
    "door_close",
    "throw",
    "kick",
    "swing",
    "dig",
    "flash",
    "shield",
    "hit",
    "kill",
    "hurt",
    "beam_magic_missile",
    "beam_fire",
    "beam_cold",
    "beam_sleep",
    "beam_death",
    "beam_lightning",
    "beam_poison_gas",
    "beam_acid",
    "blast_dark",
    "blast_noxious",
    "blast_muddy",
    "blast_wet",
    "blast_magical",
    "blast_fiery",
    "blast_frosty",
];

/// Sounds that wait for a host to ask; more are dropped.
const MOST_WAITING: usize = 32;
/// How far to one side a sound can be, of 1.
const WIDEST: f32 = 0.8;

/// A sound that began.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Heard {
    /// One of [`SOUND_KEYS`].
    pub key: &'static str,
    /// 0 to 1.
    pub gain: f32,
    /// -1 (left) to 1 (right).
    pub pan: f32,
}

/// A sound and its square; `None` is the hero's own.
struct Cue {
    key: &'static str,
    at: Option<Pos>,
}

/// The sounds that began since the host last asked.
#[derive(Default)]
pub(crate) struct Sounds {
    waiting: Vec<Cue>,
    /// Steps the eye has not begun: a game may send a run's squares at once.
    owed: usize,
}

impl Sounds {
    /// The effects of `scene` whose turn has come. A deaf hero hears nothing
    /// (sndprocs.h:211 `!Deaf`).
    pub fn effects(&mut self, queue: &mut Queue, scene: &Scene) {
        for e in queue.due() {
            self.push(scene, of_effect(e, scene.hero.at));
        }
    }

    /// What changed from `old` to `new` on one level: a step, the doors.
    pub fn change(&mut self, old: &Scene, new: &Scene) {
        if !old.hero.at.touches(new.hero.at) {
            self.owed = 0;
        } else if steps(old, new) && !deaf(new) {
            self.owed += 1;
        }
        let width = new.level.width as usize;
        for (i, (a, b)) in old.cells.iter().zip(&new.cells).enumerate() {
            let (Some(Terrain::Door { open: was, .. }), Some(Terrain::Door { open, .. })) =
                (a.terrain, b.terrain)
            else {
                continue;
            };
            // Out of sight it is memory: a door found open made no sound now.
            if was != open && a.seen && b.seen {
                let key = if open { "door_open" } else { "door_close" };
                let at = Some(Pos::new((i % width) as u16, (i / width) as u16));
                self.push(new, Cue { key, at });
            }
        }
    }

    /// The eye has `ahead` steps still to begin. One that it began sounds,
    /// and several in one frame sound as one.
    pub fn walk(&mut self, ahead: usize) {
        if self.owed > ahead {
            self.owed = ahead;
            self.wait(Cue {
                key: "step",
                at: None,
            });
        }
    }

    /// Another level: the steps owed on the last one are not walked.
    pub fn leave(&mut self) {
        self.owed = 0;
    }

    fn push(&mut self, scene: &Scene, cue: Cue) {
        if !deaf(scene) {
            self.wait(cue);
        }
    }

    fn wait(&mut self, cue: Cue) {
        if self.waiting.len() < MOST_WAITING {
            self.waiting.push(cue);
        }
    }

    /// Hands the sounds over, as heard from `eye`: x, y and the angle.
    pub fn take(&mut self, eye: (f32, f32, f32)) -> Vec<Heard> {
        self.waiting.drain(..).map(|c| heard(&c, eye)).collect()
    }
}

fn deaf(scene: &Scene) -> bool {
    scene.hud.conditions.contains(&Condition::Deaf)
}

/// The hero walked to a next square, feet on the ground.
fn steps(old: &Scene, new: &Scene) -> bool {
    let h = &new.hero;
    let walks = old.hero.at != h.at && old.hero.at.touches(h.at);
    let flies = h.levitating || new.hud.conditions.contains(&Condition::Flying);
    walks && !flies && !h.underwater && h.engulfed.is_none()
}

fn heard(cue: &Cue, (x, y, angle): (f32, f32, f32)) -> Heard {
    let (dx, dy) = cue.at.map_or((0.0, 0.0), |at| {
        let (cx, cy) = centre(at);
        (cx - x, cy - y)
    });
    let d = (dx * dx + dy * dy).sqrt();
    let right = -trig::sin(angle) * dx + trig::cos(angle) * dy;
    Heard {
        key: cue.key,
        gain: 1.0 / (1.0 + 0.25 * (d - 1.0).max(0.0)),
        pan: if d < 0.5 { 0.0 } else { WIDEST * right / d },
    }
}

fn of_effect(e: &Effect, hero: Pos) -> Cue {
    let (key, at) = match e {
        Effect::Beam { ray, path } => (of_ray(*ray), path.first().copied()),
        Effect::Flight { path, .. } => ("throw", path.first().copied()),
        Effect::Dig { path } => ("dig", path.first().copied()),
        Effect::Flash { path } => ("flash", path.first().copied()),
        Effect::Explosion { blast, at } => (of_blast(*blast), Some(*at)),
        Effect::Kick { .. } => ("kick", None),
        Effect::Swing { .. } => ("swing", None),
        Effect::Lunge { at, .. } => ("swing", Some(*at).filter(|at| *at != hero)),
        Effect::Shield { at } => ("shield", Some(*at)),
        Effect::Strike { at, .. } if *at == hero => ("hurt", None),
        Effect::Strike { at, lethal: true } => ("kill", Some(*at)),
        Effect::Strike { at, .. } => ("hit", Some(*at)),
    };
    Cue { key, at }
}

fn of_ray(r: Ray) -> &'static str {
    match r {
        Ray::MagicMissile => "beam_magic_missile",
        Ray::Fire => "beam_fire",
        Ray::Cold => "beam_cold",
        Ray::Sleep => "beam_sleep",
        Ray::Death => "beam_death",
        Ray::Lightning => "beam_lightning",
        Ray::PoisonGas => "beam_poison_gas",
        Ray::Acid => "beam_acid",
    }
}

fn of_blast(b: Blast) -> &'static str {
    match b {
        Blast::Dark => "blast_dark",
        Blast::Noxious => "blast_noxious",
        Blast::Muddy => "blast_muddy",
        Blast::Wet => "blast_wet",
        Blast::Magical => "blast_magical",
        Blast::Fiery => "blast_fiery",
        Blast::Frosty => "blast_frosty",
    }
}

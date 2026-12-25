//! The first-person view of NetHackED: a grid raycaster over a
//! [`nethacked_scene::Scene`].
//!
//! The engine draws into an indexed buffer (a 256-colour palette, 32 light
//! levels as colour maps). It has no clock and no random source: time enters
//! through arguments, and noise comes from hashes of coordinates, so the same
//! input gives the same pixels everywhere. It depends on the contract and on
//! small pure crates only, never on the game.

mod acts;
mod art;
pub mod art_hand;
pub mod art_key;
pub mod art_proc;
pub mod art_turn;
mod assets;
mod badges;
mod bar;
mod billboards;
mod compass;
mod corner;
mod death;
mod dress;
mod effects;
mod fall;
mod fist;
mod flat;
mod flight;
pub mod font;
mod foot;
mod gaze;
mod ground;
mod hall;
mod hands;
mod hud;
mod hurt;
mod light;
pub mod manifest;
pub mod modal;
mod motion;
mod paint;
pub mod palette;
mod particles;
mod portrait;
mod proc_tex;
mod quoin;
mod raycast;
mod rel;
mod render;
mod scroll;
mod sheet;
mod shield;
pub mod sketch;
mod sounds;
mod sprites;
mod stairs;
mod states;
mod swing;
pub mod texture;
mod trim;
mod tween;
mod underfoot;
mod view;
mod wire;

pub use assets::Assets;
pub use bar::{viewport, Layout};
pub use fall::{Falling, Way};
pub use foot::Kick;
pub use hall::{Hall, HallHero};
pub use manifest::{ScaleSettings, DEFAULT_SCALES};
pub use motion::Gliding;
pub use particles::Fx;
pub use rel::Rel;
pub use render::{render, Camera, Canvas, Flying, HALF_FOV};
pub use sheet::{fit as sheet_fit, Words};
pub use sounds::{Heard, SOUND_KEYS};
pub use swing::Swings;
pub use view::View;
pub use wire::scene_from_json;

/// The engine's default picture size.
pub const DEFAULT_SIZE: (usize, usize) = (640, 400);

//! The contract between NetHackED and its first-person view.
//!
//! A [`Scene`] is what the hero knows at one moment, said in the words a 3D
//! view needs: the ground, the furniture, the things and the creatures of
//! every square, and the effects that played out since the last scene. It
//! carries no glyph numbers, no screen characters and no screen colours,
//! save the fallback symbol of a [`Look`].
//!
//! Two sides meet here and neither reads the other:
//!
//! - the game side (a translator over the engine) makes scenes;
//! - the view side (`nethacked-view`) only reads them.
//!
//! A scene tells only what the hero knows. A square the hero never saw has no
//! ground; a monster the hero cannot see is not in the list; an object keeps
//! its appearance, never its identity. The view may not guess beyond it.
//!
//! The rules one scene keeps are [`Scene::check`]; the ones between two
//! scenes in a row are [`check_pair`]. The wire form is serde (JSON for the
//! fixtures and the page); the field names are part of the contract.
//!
//! The vocabulary comes from NetHack 5.0's C source, cited at each type.

mod check;
mod dir;
mod effect;
mod item;
mod keys;
mod look;
mod scene;
mod status;
pub mod trig;

pub use check::check_pair;
pub use dir::Dir8;
pub use effect::*;
pub use item::*;
pub use keys::known_keys;
pub use look::*;
pub use scene::*;
pub use status::*;

/// The contract's version. A scene with another number is refused.
///
/// Version 2 added the hero's hands (`Hero.hands`) and the inventory
/// (`Hud.inventory`) for the first-person hands and the inventory modal.
/// Version 3 added what the status bar shows: the hero's face
/// (`Hero.face`), and hunger, burden and conditions (`Hud`). Version 4 added
/// blows that land (`Effect::Strike`). Version 5 added the state of an
/// object (`Look.state`). Version 6 added the hero's kick (`Effect::Kick`). Version 7 added
/// the hero's blow (`Effect::Swing`). Version 8 added a creature's blow
/// (`Effect::Lunge`). Version 9 added
/// the hero's death (`Hero.dead`). Each is tagged `scene-v` and its number.
pub const CONTRACT: u32 = 9;

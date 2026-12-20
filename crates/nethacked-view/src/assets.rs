//! What the renderer draws with: the palette, the colour maps and the art.

use crate::palette::{self, map};
use crate::texture::{self, TexId, Texture, TEX_COUNT, THEMES};
use nethacked_scene::AltarAlign;

/// The palette, the colour maps and the textures. `Assets::builtin()` makes
/// all of them from code, with no file.
pub struct Assets {
    pub palette: [[u8; 3]; 256],
    pub maps: Vec<[u8; 256]>,
    /// C's sixteen colours as palette indices.
    pub c16: [u8; 16],
    tex: Vec<Texture>,
    /// Art by look key, in key order. W4 fills it from the manifest. A female
    /// look tries `<key>#f` first, then the plain key.
    pub art: std::collections::BTreeMap<String, Texture>,
}

const ALIGNS: [AltarAlign; 5] = [
    AltarAlign::Unaligned,
    AltarAlign::Chaotic,
    AltarAlign::Neutral,
    AltarAlign::Lawful,
    AltarAlign::Other,
];

fn all_ids() -> Vec<TexId> {
    use TexId::*;
    let mut v = Vec::new();
    v.extend(THEMES.iter().map(|&t| Wall(t)));
    v.extend(THEMES.iter().map(|&t| Floor(t)));
    v.extend(THEMES.iter().map(|&t| Ceil(t)));
    v.extend([
        Corridor, Rock, Door, Bars, Tree, Pool, Lava, Ice, Cloud, Water, LavaWall, Sky,
    ]);
    v.extend(ALIGNS.iter().map(|&a| Altar(a)));
    v.extend([
        Fountain,
        Throne,
        Sink,
        Grave,
        Ladder,
        StairsUp,
        Web,
        Portal,
        Boulder,
        DecalStairs,
        DecalHole,
        DecalTrapDoor,
        DecalPit,
        DecalEngraving,
        DecalTrap,
    ]);
    v
}

impl Assets {
    pub fn builtin() -> Assets {
        let palette = palette::palette();
        let maps = palette::build_maps(&palette);
        let c16 = palette::c16(&palette);
        let mut tex: Vec<Option<Texture>> = vec![None; TEX_COUNT];
        for id in all_ids() {
            tex[id.index()] = Some(texture::build(id));
        }
        let tex = tex.into_iter().map(|t| t.expect("a texture")).collect();
        Assets {
            palette,
            maps,
            c16,
            tex,
            art: Default::default(),
        }
    }

    /// The art of a look: `<key>#f` first when it is female, then the key.
    pub fn art_for(&self, look: &nethacked_scene::Look) -> Option<&Texture> {
        if look.female {
            if let Some(t) = self.art.get(&format!("{}#f", look.key)) {
                return Some(t);
            }
        }
        self.art.get(&look.key)
    }

    pub fn tex(&self, id: TexId) -> &Texture {
        &self.tex[id.index()]
    }

    /// The map that lights an index at `level` (0 to 31).
    pub fn light(&self, level: usize) -> &[u8; 256] {
        &self.maps[map::LIGHT + level.min(31)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_texture_sits_at_its_index() {
        for (i, id) in all_ids().into_iter().enumerate() {
            assert_eq!(id.index(), i);
        }
        assert_eq!(all_ids().len(), TEX_COUNT);
    }

    #[test]
    fn walls_have_no_key_pixels_and_bars_do() {
        let a = Assets::builtin();
        assert!(a
            .tex(TexId::Wall(nethacked_scene::Theme::Main))
            .px
            .iter()
            .all(|&p| p != 255));
        assert!(a.tex(TexId::Bars).px.contains(&255));
    }
}

//! What the renderer draws with: the palette, the colour maps and the art.

use crate::manifest::{self, ArtMeta, ArtMode, LookMeta, Manifest, ScaleSettings, DEFAULT_SCALES};
use crate::paint;
use crate::palette::{self, map, KEY};
use crate::texture::{self, TexId, Texture, SIZE, TEX_COUNT, THEMES, VARIANTS};
use nethacked_scene::{AltarAlign, Look, LookKind};
use std::collections::BTreeMap;

/// The palette, the colour maps and the textures. `Assets::builtin()` makes
/// all of them from code, with no file.
pub struct Assets {
    pub palette: [[u8; 3]; 256],
    pub maps: Vec<[u8; 256]>,
    /// C's sixteen colours as palette indices.
    pub c16: [u8; 16],
    tex: Vec<[Texture; VARIANTS]>,
    /// Art by look key, in key order. A female look tries `<key>#f` first,
    /// then the plain key.
    pub art: BTreeMap<String, Texture>,
    /// Size and flight metadata from `glyphs/looks.toml`.
    pub looks: BTreeMap<String, LookMeta>,
    /// Per-key rendering metadata from `assets/manifest.toml`.
    pub meta: BTreeMap<String, ArtMeta>,
    /// Scale and floating settings for creature sizes.
    pub scales: ScaleSettings,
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
        Web,
        Portal,
        Boulder,
        DecalHole,
        DecalTrapDoor,
        DecalPit,
        DecalEngraving,
        DecalTrap,
    ]);
    v
}

/// Scales an RGBA buffer to 64 × 64 by nearest neighbour and matches every
/// opaque pixel to `pal` once.
pub fn rgba_to_texture(
    pal: &[[u8; 3]; 256],
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<Texture, String> {
    if width == 0 || height == 0 {
        return Err("image dimensions must be positive".into());
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or("image dimensions overflow")?;
    if rgba.len() != expected {
        return Err(format!(
            "expected {expected} RGBA bytes for {width}x{height}, got {}",
            rgba.len()
        ));
    }
    let mut cache: BTreeMap<[u8; 3], u8> = BTreeMap::new();
    let mut px = Vec::with_capacity(SIZE * SIZE);
    for v in 0..SIZE as u32 {
        let sy = (v * height) / SIZE as u32;
        for u in 0..SIZE as u32 {
            let sx = (u * width) / SIZE as u32;
            let off = ((sy * width + sx) * 4) as usize;
            let a = rgba[off + 3];
            if a < 128 {
                px.push(KEY);
            } else {
                let rgb = [rgba[off], rgba[off + 1], rgba[off + 2]];
                let idx = *cache.entry(rgb).or_insert_with(|| {
                    palette::nearest(pal, [rgb[0] as f32, rgb[1] as f32, rgb[2] as f32])
                });
                px.push(idx);
            }
        }
    }
    Ok(Texture {
        px,
        cycle: false,
        world: None,
    })
}

impl Assets {
    pub fn builtin() -> Assets {
        let palette = palette::palette();
        let maps = palette::build_maps(&palette);
        let c16 = palette::c16(&palette);
        let mut tex: Vec<Option<[Texture; VARIANTS]>> = vec![None; TEX_COUNT];
        for id in all_ids() {
            let vars = std::array::from_fn(|v| texture::build_variant(id, v));
            tex[id.index()] = Some(vars);
        }
        let tex = tex.into_iter().map(|t| t.expect("a texture")).collect();
        Assets {
            palette,
            maps,
            c16,
            tex,
            art: BTreeMap::new(),
            looks: BTreeMap::new(),
            meta: BTreeMap::new(),
            scales: DEFAULT_SCALES,
        }
    }

    /// Validates `key`, matches the RGBA image to the palette once, and stores it.
    pub fn add_art(
        &mut self,
        key: &str,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<(), String> {
        manifest::validate_key(key)?;
        let tex = self.picture(key, width, height, rgba)?;
        self.install_texture(key, tex);
        Ok(())
    }

    /// The picture of `key`: a sprite of the world is painted at its size.
    fn picture(&self, key: &str, w: u32, h: u32, rgba: &[u8]) -> Result<Texture, String> {
        let tex = rgba_to_texture(&self.palette, w, h, rgba)?;
        let meta = self.meta.get(key).filter(|m| m.mode == ArtMode::Billboard);
        Ok(match meta.and_then(|m| m.scale) {
            Some(size) => paint::sprite(&self.palette, (w, rgba), tex, size),
            None => tex,
        })
    }

    fn install_texture(&mut self, key: &str, tex: Texture) {
        if let Some(id) = manifest::tex_id_from_name(key) {
            self.tex[id.index()] = std::array::from_fn(|_| tex.clone());
        } else {
            self.art.insert(key.to_string(), tex);
        }
    }

    /// Loads size and flight metadata from `glyphs/looks.toml`.
    pub fn load_looks_toml(&mut self, toml_str: &str) -> Result<(), String> {
        self.looks = manifest::parse_looks(toml_str)?;
        Ok(())
    }

    /// Validates `assets/manifest.toml` and stores per-key rendering metadata.
    pub fn load_manifest_meta(&mut self, toml_str: &str) -> Result<Manifest, String> {
        let m = Manifest::parse(toml_str)?;
        for entry in &m.entries {
            self.meta.insert(entry.key.clone(), entry.meta());
        }
        Ok(m)
    }

    /// Loads `glyphs/looks.toml` (if present), `assets/manifest.toml`, and all
    /// referenced PNGs under `root`.
    #[cfg(feature = "snap")]
    pub fn load_dir(&mut self, root: &std::path::Path) -> Result<(), String> {
        let looks_path = root.join("glyphs/looks.toml");
        if looks_path.exists() {
            let text = std::fs::read_to_string(&looks_path)
                .map_err(|e| format!("{}: {e}", looks_path.display()))?;
            self.load_looks_toml(&text)?;
        }
        let manifest_path = root.join("assets/manifest.toml");
        let text = std::fs::read_to_string(&manifest_path)
            .map_err(|e| format!("{}: {e}", manifest_path.display()))?;
        let manifest = self.load_manifest_meta(&text)?;
        let mut decoded = BTreeMap::new();
        let mut made: BTreeMap<(&str, Option<usize>), Texture> = BTreeMap::new();
        for entry in &manifest.entries {
            let Some(rel) = &entry.file else { continue };
            let sprite = entry.mode == ArtMode::Billboard;
            let grid = entry.scale.filter(|_| sprite).map(paint::grid);
            let tex = match made.get(&(rel.as_str(), grid)) {
                Some(tex) => tex.clone(),
                None => {
                    if !decoded.contains_key(rel) {
                        decoded.insert(rel, manifest::decode_png_rgba(&root.join(rel))?);
                    }
                    let (w, h, rgba) = &decoded[rel];
                    self.picture(&entry.key, *w, *h, rgba)?
                }
            };
            made.insert((rel, grid), tex.clone());
            self.install_texture(&entry.key, tex);
        }
        Ok(())
    }

    /// Metadata for a look: `<key>#f` first when female, then `<key>`.
    pub fn meta_for(&self, look: &Look) -> Option<ArtMeta> {
        if look.female {
            if let Some(m) = self.meta.get(&format!("{}#f", look.key)) {
                return Some(*m);
            }
        }
        self.meta.get(&look.key).copied()
    }

    /// The art of a look: `<key>#f` first when it is female, then the key.
    /// A statue without its own entry reuses the monster's art.
    pub fn art_for(&self, look: &Look) -> Option<&Texture> {
        if look.female {
            if let Some(t) = self.art.get(&format!("{}#f", look.key)) {
                return Some(t);
            }
        }
        if let Some(t) = self.art.get(&look.key) {
            return Some(t);
        }
        // A hero of a race with no portrait has the human's of the role.
        if let Some(LookKind::Hero { .. }) = look.kind() {
            let role = look.key.rsplit_once(':')?.0;
            let female = self.art.get(&format!("{role}:human#f"));
            let any = || self.art.get(&format!("{role}:human"));
            return female.filter(|_| look.female).or_else(any);
        }
        if let Some(LookKind::Statue(name)) = look.kind() {
            if look.female {
                if let Some(t) = self.art.get(&format!("mon:{name}#f")) {
                    return Some(t);
                }
            }
            return self.art.get(&format!("mon:{name}"));
        }
        None
    }

    /// A creature's picture as it strikes. One whose own picture is of her
    /// sex strikes in that.
    pub fn blow_of(&self, look: &Look) -> Option<&Texture> {
        // Most have one picture for both sexes, under two keys.
        let own = self.art.get(&format!("{}#f", look.key));
        let common = self.art.get(&look.key);
        if look.female && own.is_some_and(|f| common.is_none_or(|c| f.px != c.px)) {
            return None;
        }
        self.art.get(&format!("{}#blow", look.key))
    }

    pub fn tex(&self, id: TexId) -> &Texture {
        &self.tex[id.index()][0]
    }

    /// Returns variant `variant` (modulo `VARIANTS`) of `id`.
    pub fn tex_var(&self, id: TexId, variant: usize) -> &Texture {
        &self.tex[id.index()][variant & (VARIANTS - 1)]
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
            assert_eq!(
                manifest::tex_id_from_name(manifest::tex_id_name(id)),
                Some(id)
            );
        }
        assert_eq!(all_ids().len(), TEX_COUNT);
    }

    /// The page adds a creature's one picture under both keys.
    #[test]
    fn a_female_strikes_in_the_common_picture_and_not_out_of_her_own() {
        let text = "map\n###\n#.#\n###\nend\nhero 1 1\nmon 1 1 mon:jackal d 3\n";
        let mut look = crate::sketch::parse(text).unwrap().creatures[0]
            .look
            .clone()
            .unwrap();
        look.female = true;
        let flat = |v: u8| [v, v, v, 255].repeat(SIZE * SIZE);
        let mut a = Assets::builtin();
        let mut add = |key: &str, v: u8| {
            let (w, h) = (SIZE as u32, SIZE as u32);
            a.add_art(key, w, h, &flat(v)).unwrap();
            a.blow_of(&look).is_some()
        };
        add("mon:jackal", 90);
        add("mon:jackal#blow", 200);
        assert!(add("mon:jackal#f", 90));
        assert!(!add("mon:jackal#f", 150));
    }

    #[test]
    fn walls_have_no_key_pixels_and_bars_do() {
        let a = Assets::builtin();
        for v in 0..VARIANTS {
            assert!(a
                .tex_var(TexId::Wall(nethacked_scene::Theme::Main), v)
                .px
                .iter()
                .all(|&p| p != 255));
        }
        assert!(a.tex(TexId::Bars).px.contains(&255));
    }

    #[test]
    fn procedural_variants_differ_and_gehennom_cycles_only_lava() {
        let a = Assets::builtin();
        let w0 = a.tex_var(TexId::Wall(nethacked_scene::Theme::Main), 0);
        let w1 = a.tex_var(TexId::Wall(nethacked_scene::Theme::Main), 1);
        assert_ne!(w0.px, w1.px);
        let gw = a.tex_var(TexId::Wall(nethacked_scene::Theme::Gehennom), 0);
        assert!(gw.cycle);
        let mut lava_changed = false;
        let mut rock_steady = true;
        for y in 0..64 {
            for x in 0..64 {
                let p0 = gw.at_t(x, y, 0);
                let p1 = gw.at_t(x, y, 5);
                if (p0 >> 4) == palette::RAMP_LAVA {
                    if p0 != p1 {
                        lava_changed = true;
                    }
                } else if p0 != p1 {
                    rock_steady = false;
                }
            }
        }
        assert!(
            lava_changed,
            "expected animated lava veins in Gehennom wall"
        );
        assert!(rock_steady, "expected static rock pixels in Gehennom wall");
    }
}

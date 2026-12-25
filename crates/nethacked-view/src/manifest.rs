//! Art manifest, looks metadata, scale settings, and PNG decoding (under `snap`).

use crate::texture::TexId;
use nethacked_scene::{AltarAlign, Look, Theme};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Height and float settings for creature sizes from `glyphs/looks.toml`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ScaleSettings {
    pub tiny: f32,
    pub small: f32,
    pub medium: f32,
    pub large: f32,
    pub huge: f32,
    pub gigantic: f32,
    pub flier_float: f32,
    pub ceiling: f32,
}

pub const DEFAULT_SCALES: ScaleSettings = ScaleSettings {
    tiny: 0.3,
    small: 0.5,
    medium: 0.8,
    large: 0.9,
    huge: 0.97,
    gigantic: 1.0,
    flier_float: 0.22,
    ceiling: 1.0,
};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookSize {
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
    Gigantic,
}

impl ScaleSettings {
    /// Returns the target billboard height for a monster size, in squares.
    pub fn height(&self, size: LookSize) -> f32 {
        match size {
            LookSize::Tiny => self.tiny,
            LookSize::Small => self.small,
            LookSize::Medium => self.medium,
            LookSize::Large => self.large,
            LookSize::Huge => self.huge,
            LookSize::Gigantic => self.gigantic,
        }
    }
}

/// Metadata extracted from `glyphs/looks.toml` for one look key.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LookMeta {
    pub size: Option<LookSize>,
    pub flies: bool,
}

/// Where a sprite anchors relative to its floor position.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Anchor {
    #[default]
    #[serde(alias = "bottom_centre")]
    BottomCenter,
    #[serde(alias = "centre")]
    Center,
    #[serde(alias = "top_centre")]
    TopCenter,
}

/// How an art entry is drawn in the scene.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtMode {
    #[default]
    Billboard,
    Decal,
    Block,
}

/// Rendering hints stored alongside a loaded art key.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct ArtMeta {
    pub anchor: Anchor,
    pub scale: Option<f32>,
    pub float: Option<f32>,
    pub mode: ArtMode,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ManifestEntry {
    pub key: String,
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub anchor: Anchor,
    #[serde(default)]
    pub scale: Option<f32>,
    #[serde(default)]
    pub float: Option<f32>,
    #[serde(default)]
    pub mode: ArtMode,
    pub source: String,
}

impl ManifestEntry {
    pub fn meta(&self) -> ArtMeta {
        ArtMeta {
            anchor: self.anchor,
            scale: self.scale,
            float: self.float,
            mode: self.mode,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Manifest {
    #[serde(default, rename = "entry")]
    pub entries: Vec<ManifestEntry>,
}

fn theme_from_name(s: &str) -> Option<Theme> {
    match s {
        "main" => Some(Theme::Main),
        "mines" => Some(Theme::Mines),
        "gehennom" => Some(Theme::Gehennom),
        "knox" => Some(Theme::Knox),
        "sokoban" => Some(Theme::Sokoban),
        _ => None,
    }
}

fn theme_name(t: Theme) -> &'static str {
    match t {
        Theme::Main => "main",
        Theme::Mines => "mines",
        Theme::Gehennom => "gehennom",
        Theme::Knox => "knox",
        Theme::Sokoban => "sokoban",
    }
}

fn altar_from_name(s: &str) -> Option<AltarAlign> {
    match s {
        "unaligned" => Some(AltarAlign::Unaligned),
        "chaotic" => Some(AltarAlign::Chaotic),
        "neutral" => Some(AltarAlign::Neutral),
        "lawful" => Some(AltarAlign::Lawful),
        "other" => Some(AltarAlign::Other),
        _ => None,
    }
}

/// Maps a manifest texture name (`tex:...`) to a [`TexId`].
pub fn tex_id_from_name(name: &str) -> Option<TexId> {
    use TexId::*;
    let rest = name.strip_prefix("tex:")?;
    if let Some(t) = rest.strip_prefix("wall:") {
        return Some(Wall(theme_from_name(t)?));
    }
    if let Some(t) = rest.strip_prefix("floor:") {
        return Some(Floor(theme_from_name(t)?));
    }
    if let Some(t) = rest.strip_prefix("ceil:") {
        return Some(Ceil(theme_from_name(t)?));
    }
    if let Some(a) = rest.strip_prefix("altar:") {
        return Some(Altar(altar_from_name(a)?));
    }
    Some(match rest {
        "corridor" => Corridor,
        "rock" => Rock,
        "door" => Door,
        "bars" => Bars,
        "tree" => Tree,
        "pool" => Pool,
        "lava" => Lava,
        "ice" => Ice,
        "cloud" => Cloud,
        "water" => Water,
        "lava_wall" => LavaWall,
        "sky" => Sky,
        "fountain" => Fountain,
        "throne" => Throne,
        "sink" => Sink,
        "grave" => Grave,
        "ladder" => Ladder,
        "web" => Web,
        "portal" => Portal,
        "boulder" => Boulder,
        "decal:hole" => DecalHole,
        "decal:trap_door" => DecalTrapDoor,
        "decal:pit" => DecalPit,
        "decal:engraving" => DecalEngraving,
        "decal:trap" => DecalTrap,
        _ => return None,
    })
}

/// Returns the canonical manifest name for a [`TexId`].
pub fn tex_id_name(id: TexId) -> &'static str {
    use TexId::*;
    match id {
        Wall(t) => match theme_name(t) {
            "main" => "tex:wall:main",
            "mines" => "tex:wall:mines",
            "gehennom" => "tex:wall:gehennom",
            "knox" => "tex:wall:knox",
            _ => "tex:wall:sokoban",
        },
        Floor(t) => match theme_name(t) {
            "main" => "tex:floor:main",
            "mines" => "tex:floor:mines",
            "gehennom" => "tex:floor:gehennom",
            "knox" => "tex:floor:knox",
            _ => "tex:floor:sokoban",
        },
        Ceil(t) => match theme_name(t) {
            "main" => "tex:ceil:main",
            "mines" => "tex:ceil:mines",
            "gehennom" => "tex:ceil:gehennom",
            "knox" => "tex:ceil:knox",
            _ => "tex:ceil:sokoban",
        },
        Altar(AltarAlign::Unaligned) => "tex:altar:unaligned",
        Altar(AltarAlign::Chaotic) => "tex:altar:chaotic",
        Altar(AltarAlign::Neutral) => "tex:altar:neutral",
        Altar(AltarAlign::Lawful) => "tex:altar:lawful",
        Altar(AltarAlign::Other) => "tex:altar:other",
        Corridor => "tex:corridor",
        Rock => "tex:rock",
        Door => "tex:door",
        Bars => "tex:bars",
        Tree => "tex:tree",
        Pool => "tex:pool",
        Lava => "tex:lava",
        Ice => "tex:ice",
        Cloud => "tex:cloud",
        Water => "tex:water",
        LavaWall => "tex:lava_wall",
        Sky => "tex:sky",
        Fountain => "tex:fountain",
        Throne => "tex:throne",
        Sink => "tex:sink",
        Grave => "tex:grave",
        Ladder => "tex:ladder",
        Web => "tex:web",
        Portal => "tex:portal",
        Boulder => "tex:boulder",
        DecalHole => "tex:decal:hole",
        DecalTrapDoor => "tex:decal:trap_door",
        DecalPit => "tex:decal:pit",
        DecalEngraving => "tex:decal:engraving",
        DecalTrap => "tex:decal:trap",
    }
}

/// Validates a manifest art key: either a known `tex:...` name or a contract
/// [`Look`] key (with optional `#f` suffix for `mon:` and `statue:`).
pub fn validate_key(key: &str) -> Result<(), String> {
    if tex_id_from_name(key).is_some() {
        return Ok(());
    }
    // a monster's second picture, of its blow
    let key = match key.strip_suffix("#blow") {
        Some(k) if k.starts_with("mon:") => k,
        _ => key,
    };
    let (base, female) = match key.strip_suffix("#f") {
        Some(b) => (b, true),
        None => (key, false),
    };
    let mut look = Look::new(base, '?', 7);
    look.female = female;
    match look.check_key() {
        None => Ok(()),
        Some(msg) => Err(msg),
    }
}

impl Manifest {
    /// Parses and validates `assets/manifest.toml`.
    pub fn parse(toml_str: &str) -> Result<Manifest, String> {
        let manifest: Manifest = toml::from_str(toml_str).map_err(|e| format!("manifest: {e}"))?;
        for entry in &manifest.entries {
            validate_key(&entry.key)?;
            if entry.file.is_none() && entry.source != "procedural" {
                return Err(format!(
                    "manifest entry {:?} has no file and source is {:?}",
                    entry.key, entry.source
                ));
            }
        }
        Ok(manifest)
    }
}

#[derive(Deserialize)]
struct LookRow {
    key: String,
    #[serde(default)]
    size: Option<LookSize>,
    #[serde(default)]
    flies: bool,
}

#[derive(Deserialize)]
struct LooksFile {
    #[serde(default, rename = "look")]
    looks: Vec<LookRow>,
}

/// Parses `glyphs/looks.toml` into a deterministic map of look metadata.
pub fn parse_looks(toml_str: &str) -> Result<BTreeMap<String, LookMeta>, String> {
    let file: LooksFile = toml::from_str(toml_str).map_err(|e| format!("looks.toml: {e}"))?;
    let mut out = BTreeMap::new();
    for row in file.looks {
        validate_key(&row.key)?;
        out.insert(
            row.key,
            LookMeta {
                size: row.size,
                flies: row.flies,
            },
        );
    }
    Ok(out)
}

/// Converts any TOML document to JSON for browser callers.
pub fn toml_to_json(toml_str: &str) -> Result<String, String> {
    let value: toml::Value = toml::from_str(toml_str).map_err(|e| format!("toml: {e}"))?;
    serde_json::to_string(&value).map_err(|e| format!("json: {e}"))
}

/// Decodes a PNG file into 8-bit RGBA pixels. Errors include `path`.
#[cfg(feature = "snap")]
pub fn decode_png_rgba(path: &std::path::Path) -> Result<(u32, u32, Vec<u8>), String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let src = &buf[..info.buffer_size()];
    let (w, h) = (info.width, info.height);
    let rgba = match info.color_type {
        png::ColorType::Rgba => src.to_vec(),
        png::ColorType::Rgb => src
            .chunks_exact(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::Grayscale => src.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::GrayscaleAlpha => src
            .chunks_exact(2)
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Indexed => {
            return Err(format!(
                "{}: unexpected indexed PNG after expand",
                path.display()
            ));
        }
    };
    Ok((w, h, rgba))
}

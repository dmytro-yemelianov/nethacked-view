//! The sounds' recipes: read, baked with pfxr, changed. The tool (`main.rs`) and the page
//! `web/view/sounds.html` (`web.rs`) both bake here, so a page plays what the tool writes.

#[cfg(target_arch = "wasm32")]
mod web;

use rfxr::core::Prng;
use rfxr::pfxr::{mutate, query_from_sound, render, sound_from_query, MutationConfig, Sound};

const RATE: u32 = 22_050;
/// The files of one sound, numbered from 1.
pub const VARIANTS: u32 = 3;

#[derive(serde::Deserialize)]
struct Recipes {
    sound: Vec<Recipe>,
}

#[derive(Clone, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub key: String,
    /// The value of `?fx=` in a pfxr link.
    pub fx: String,
    /// The loudest sample, 0 to 1.
    pub peak: f32,
}

/// The recipes of a `sounds.toml`.
pub fn recipes(text: &str) -> Result<Vec<Recipe>, String> {
    let all: Recipes = toml::from_str(text).map_err(|e| e.to_string())?;
    Ok(all.sound)
}

/// FNV-1a: a sound's seed comes from its name, so a new recipe moves no other.
fn seed(key: &str) -> u32 {
    key.bytes().fold(0x811c_9dc5, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// pfxr's parameters in the order of `fx`, each `(name, min, max, step)`. Our recipes shake
/// the pitch deeper than the slider of pfxr's page goes; its synthesizer plays that as well.
pub fn fields() -> Vec<(&'static str, f64, f64, f64)> {
    let deep = |name, max| if name == "vibratoDepth" { 200.0 } else { max };
    Sound::FIELDS
        .iter()
        .map(|f| (f.name, f.min, deep(f.name, f.max), f.step))
        .collect()
}

/// pfxr skips a value it cannot read; a recipe with one is a mistake.
fn parse(fx: &str) -> Result<Sound, String> {
    let values: Vec<f64> = fx.split(',').filter_map(|f| f.parse().ok()).collect();
    let fields = fields();
    if values.len() != fields.len() || fx.split(',').count() != fields.len() {
        return Err(format!("not {} numbers", fields.len()));
    }
    for (v, (name, min, max, _)) in values.iter().zip(fields) {
        if !(min..=max).contains(v) {
            return Err(format!("{name}: {v} is not in {min} to {max}"));
        }
    }
    Ok(sound_from_query(fx))
}

/// The `fx` in a pasted text: a pfxr link, or the value itself.
pub fn read_fx(text: &str) -> Result<String, String> {
    let text = text.trim();
    let value = text.split_once("fx=").map_or(text, |(_, v)| v);
    let value = value.split(['&', '#']).next().unwrap_or_default();
    let value = value.replace("%2C", ",").replace("%2c", ",");
    parse(&value).map(|s| query_from_sound(&s))
}

/// The recipe itself, then its variants, none much longer than it.
fn variants(base: &Sound, rng: &mut Prng) -> Vec<Sound> {
    let cfg = MutationConfig {
        gene_probability: 0.3,
        ..MutationConfig::default()
    };
    let mut all = vec![*base];
    while all.len() < VARIANTS as usize {
        let v = mutate(base, rng, &cfg);
        if v.duration() <= base.duration() * 1.1 {
            all.push(v);
        }
    }
    all
}

/// The bytes of `<key>-<n>.wav`, `n` from 1 to [`VARIANTS`].
pub fn bake(r: &Recipe, n: u32) -> Result<Vec<u8>, String> {
    let base = parse(&r.fx).map_err(|e| format!("{}: fx: {e}", r.key))?;
    let all = variants(&base, &mut Prng::new(seed(&r.key)));
    let sound = (n as usize)
        .checked_sub(1)
        .and_then(|i| all.get(i))
        .ok_or_else(|| format!("{}: no variant {n}", r.key))?;
    let name = format!("{}-{n}.wav", r.key);
    let mut b = render(sound, RATE, &mut Prng::new(seed(&name)));
    // pfxr's noise goes far over 1, and the browser cuts it there.
    for s in &mut b.samples {
        *s = s.clamp(-1.0, 1.0);
    }
    b.normalize(r.peak);
    Ok(b.to_wav())
}

/// The longest a sound may be, in seconds.
fn longest(key: &str) -> f32 {
    match key {
        "step" => 0.12,
        k if k.starts_with("beam_") => 0.5,
        _ => 1.2,
    }
}

/// Why the game cannot have this sound, by the rules of the view's `tests/sound_files.rs`.
pub fn fault(key: &str, wav: &[u8]) -> Option<String> {
    let samples: Vec<i16> = wav
        .get(44..)
        .unwrap_or_default()
        .chunks_exact(2)
        .map(|s| i16::from_le_bytes([s[0], s[1]]))
        .collect();
    let (long, most) = (samples.len() as f32 / RATE as f32, longest(key));
    if long > most {
        return Some(format!("{long:.2} s, {most} s at most"));
    }
    let loud = samples.iter().filter(|s| s.unsigned_abs() > 1000).count();
    (loud * 10 <= samples.len()).then(|| "next to silent".into())
}

/// Another sound, close to this one.
pub fn near(fx: &str, seed: u32) -> Result<String, String> {
    let base = parse(fx)?;
    let mut rng = Prng::new(seed);
    let cfg = MutationConfig::default();
    // Rounding can bring a small change back to where it began.
    for _ in 0..100 {
        let new = query_from_sound(&mutate(&base, &mut rng, &cfg));
        if new != fx && parse(&new).is_ok() {
            return Ok(new);
        }
    }
    Err("found no near sound".into())
}

/// `sounds.toml` with this recipe's `fx` and `peak`; every other line stays as it is.
pub fn edit(text: &str, r: &Recipe) -> Result<String, String> {
    parse(&r.fx)?;
    let old = recipes(text)?
        .into_iter()
        .find(|o| o.key == r.key)
        .ok_or_else(|| format!("no sound {}", r.key))?;
    let (mut ours, mut out) = (false, String::with_capacity(text.len()));
    for line in text.split_inclusive('\n') {
        let name = line.split('=').next().unwrap_or_default().trim();
        if name == "key" {
            ours = line.contains(&format!("\"{}\"", r.key));
        }
        match name {
            "fx" if ours && old.fx != r.fx => out += &format!("fx = \"{}\"\n", r.fx),
            "peak" if ours && old.peak != r.peak => out += &format!("peak = {:?}\n", r.peak),
            _ => out += line,
        }
    }
    Ok(out)
}

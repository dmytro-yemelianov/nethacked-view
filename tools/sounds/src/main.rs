//! Bakes `assets/sounds.toml` into `assets/sounds/<key>-<1..3>.wav`.
//! With `--check` it writes nothing and names each file that differs.

use rfxr::core::Prng;
use rfxr::pfxr::{mutate, render, sound_from_query, MutationConfig, Sound};
use std::path::Path;
use std::process::ExitCode;

const RATE: u32 = 22_050;
const VARIANTS: u32 = 3;

#[derive(serde::Deserialize)]
struct Recipes {
    sound: Vec<Recipe>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Recipe {
    key: String,
    /// The value of `?fx=` in a pfxr link.
    fx: String,
    /// The loudest sample, 0 to 1.
    peak: f32,
}

/// FNV-1a: a sound's seed comes from its name, so a new recipe moves no other.
fn seed(key: &str) -> u32 {
    key.bytes().fold(0x811c_9dc5, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// pfxr skips a value it cannot read; a recipe with one is a mistake.
fn parse(r: &Recipe) -> Result<Sound, String> {
    let fields: Vec<&str> = r.fx.split(',').collect();
    let good = fields.iter().all(|f| f.parse::<f64>().is_ok());
    if !good || fields.len() != Sound::FIELDS.len() {
        return Err(format!(
            "{}: fx is not {} numbers",
            r.key,
            Sound::FIELDS.len()
        ));
    }
    Ok(sound_from_query(&r.fx))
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

fn wav(sound: &Sound, peak: f32, seed: u32) -> Vec<u8> {
    let mut b = render(sound, RATE, &mut Prng::new(seed));
    // pfxr's noise goes far over 1, and the browser cuts it there.
    for s in &mut b.samples {
        *s = s.clamp(-1.0, 1.0);
    }
    b.normalize(peak);
    b.to_wav()
}

fn run(check: bool) -> Result<usize, String> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let text = std::fs::read_to_string(assets.join("sounds.toml")).map_err(|e| e.to_string())?;
    let recipes: Recipes = toml::from_str(&text).map_err(|e| e.to_string())?;
    let mut differ = Vec::new();
    for r in &recipes.sound {
        let mut rng = Prng::new(seed(&r.key));
        for (n, v) in (1..).zip(variants(&parse(r)?, &mut rng)) {
            let name = format!("{}-{n}.wav", r.key);
            let path = assets.join("sounds").join(&name);
            let bytes = wav(&v, r.peak, seed(&name));
            if !check {
                std::fs::write(&path, bytes).map_err(|e| format!("{name}: {e}"))?;
            } else if std::fs::read(&path).ok() != Some(bytes) {
                differ.push(name);
            }
        }
    }
    if differ.is_empty() {
        Ok(recipes.sound.len())
    } else {
        Err(format!("not as baked: {}", differ.join(", ")))
    }
}

fn main() -> ExitCode {
    let check = std::env::args().any(|a| a == "--check");
    match run(check) {
        Ok(n) => {
            println!(
                "sounds: {n} recipes, {}",
                if check { "as baked" } else { "written" }
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("sounds: {e}");
            ExitCode::FAILURE
        }
    }
}

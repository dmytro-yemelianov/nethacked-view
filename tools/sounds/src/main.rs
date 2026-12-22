//! Bakes `assets/sounds.toml` into `assets/sounds/<key>-<1..3>.wav`.
//! With `--check` it writes nothing and names each file that differs.

use nethacked_view_sounds::{bake, fault, recipes, VARIANTS};
use std::path::Path;
use std::process::ExitCode;

fn run(check: bool) -> Result<usize, String> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let text = std::fs::read_to_string(assets.join("sounds.toml")).map_err(|e| e.to_string())?;
    let recipes = recipes(&text)?;
    let mut files = Vec::new();
    for r in &recipes {
        for n in 1..=VARIANTS {
            let (name, bytes) = (format!("{}-{n}.wav", r.key), bake(r, n)?);
            if let Some(why) = fault(&r.key, &bytes) {
                return Err(format!("{name}: {why}"));
            }
            files.push((name, bytes));
        }
    }
    // Nothing is written until every sound is good.
    let mut differ = Vec::new();
    for (name, bytes) in files {
        let path = assets.join("sounds").join(&name);
        if !check {
            std::fs::write(&path, bytes).map_err(|e| format!("{name}: {e}"))?;
        } else if std::fs::read(&path).ok() != Some(bytes) {
            differ.push(name);
        }
    }
    if differ.is_empty() {
        Ok(recipes.len())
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

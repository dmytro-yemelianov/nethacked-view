//! Every sound the engine names has its files, small and in one format.

use nethacked_view::SOUND_KEYS;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().unwrap())
}

/// The longest a sound may be, in seconds.
fn longest(key: &str) -> f32 {
    match key {
        "step" => 0.12,
        k if k.starts_with("beam_") => 0.5,
        _ => 1.2,
    }
}

#[test]
fn every_sound_has_its_files() {
    let (mut all, mut names) = (0, BTreeSet::new());
    for key in SOUND_KEYS {
        for n in 1..=3 {
            let name = format!("{key}-{n}.wav");
            let b = std::fs::read(root().join("assets/sounds").join(&name))
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(&b[..4], b"RIFF", "{name}");
            assert_eq!((b[22], b[34]), (1, 16), "{name}: mono, 16 bits");
            assert_eq!(u32_at(&b, 24), 22_050, "{name}");
            let samples: Vec<i16> = b[44..]
                .chunks_exact(2)
                .map(|s| i16::from_le_bytes([s[0], s[1]]))
                .collect();
            let long = samples.len() as f32 / 22_050.0;
            assert!(long <= longest(key), "{name}: {long} s");
            let loud = samples.iter().filter(|s| s.unsigned_abs() > 1000).count();
            assert!(loud * 10 > samples.len(), "{name}: next to silent");
            let copy = std::fs::read(root().join("web/view/assets/sounds").join(&name));
            assert!(
                copy.is_ok_and(|c| c == b),
                "{name}: run scripts/view-maps.sh"
            );
            all += b.len();
            names.insert(name);
        }
    }
    let there: BTreeSet<String> = std::fs::read_dir(root().join("assets/sounds"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".wav"))
        .collect();
    assert_eq!(there, names, "a file with no key");
    let recipes = |dir: &str| std::fs::read(root().join(dir).join("sounds.toml")).unwrap();
    assert!(
        recipes("assets") == recipes("web/view/assets"),
        "sounds.toml: run scripts/view-maps.sh"
    );
    assert!(all <= 2 << 20, "{all} bytes");
}

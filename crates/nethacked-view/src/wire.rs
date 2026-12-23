//! Scenes from JSON, for the page and the snap tool.

use nethacked_scene::{Scene, CONTRACT};

/// Reads a scene. Its contract's number is read first and alone: a scene of
/// another version says so, whatever else in it this version cannot read.
/// [`crate::View::take`] checks the rest.
pub fn scene_from_json(json: &str) -> Result<Scene, String> {
    #[derive(serde::Deserialize)]
    struct Stamp {
        contract: Option<u32>,
    }
    let stamp: Stamp = serde_json::from_str(json).map_err(|e| format!("not a scene: {e}"))?;
    match stamp.contract {
        Some(CONTRACT) => serde_json::from_str(json).map_err(|e| format!("a broken scene: {e}")),
        Some(n) => Err(format!(
            "the scene is of contract {n}, this view reads contract {CONTRACT}"
        )),
        None => Err("not a scene: it names no contract".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_version_says_so_before_anything_else() {
        // Terrain and fields this version never heard of.
        let e = scene_from_json(r#"{"contract":999,"cells":[{"terrain":{"kind":"marsh"}}]}"#);
        assert_eq!(
            e.unwrap_err(),
            format!("the scene is of contract 999, this view reads contract {CONTRACT}")
        );
        assert!(scene_from_json("{}").unwrap_err().contains("no contract"));
        for bad in ["", "null", "[]", "{", "7"] {
            assert!(scene_from_json(bad).unwrap_err().starts_with("not a scene"));
        }
        let e = scene_from_json(&format!(r#"{{"contract":{CONTRACT}}}"#));
        assert!(e.unwrap_err().starts_with("a broken scene"));
    }
}

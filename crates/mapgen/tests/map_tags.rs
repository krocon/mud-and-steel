//! Prompt 247: every map names its purpose (tags), and the tags fit the map.

use sim::{MapHeader, MapTag};
use std::path::{Path, PathBuf};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn has_toml(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|e| e.path().extension().is_some_and(|x| x == "toml"))
    })
}

#[test]
fn every_map_names_known_tags_that_fit_it() {
    let maps = data().join("maps");
    let mut names: Vec<String> = std::fs::read_dir(&maps)
        .unwrap()
        .flatten()
        .filter(|e| e.path().join("map.toml").exists())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(names.len() > 60, "{} maps", names.len());
    let mut problems = Vec::new();
    for name in &names {
        let text = std::fs::read_to_string(maps.join(name).join("map.toml")).unwrap();
        let header = match MapHeader::parse(&text) {
            Ok(h) => h,
            Err(e) => {
                problems.push(format!("{name}: {e}"));
                continue;
            }
        };
        if !text.lines().any(|l| l.starts_with("tags = ")) {
            problems.push(format!("{name}: map.toml names no tags"));
        }
        let tags = &header.tags;
        // Mission: a script on this map (menu mission or battle).
        let scripted = has_toml(&maps.join(name).join("missions"))
            || has_toml(&data().join("battles").join(name));
        if tags.contains(&MapTag::Mission) && !scripted {
            problems.push(format!("{name}: tagged mission without a mission script"));
        }
        let menu_missions = has_toml(&maps.join(name).join("missions"));
        if menu_missions && !tags.contains(&MapTag::Mission) {
            problems.push(format!("{name}: has menu missions but no mission tag"));
        }
        if tags.contains(&MapTag::Multiplayer) && header.starts.len() < 2 {
            problems.push(format!("{name}: multiplayer with fewer than two starts"));
        }
        if name.ends_with("_test") && !tags.contains(&MapTag::Test) {
            problems.push(format!("{name}: a test map without the test tag"));
        }
        // The sketch is the source of a sketch map: same tags.
        let sketch = data().join("map_sketches").join(format!("{name}.toml"));
        if let Ok(sketch_text) = std::fs::read_to_string(&sketch) {
            let table: toml::Table = sketch_text.parse().unwrap();
            let sketch_tags: Option<Vec<String>> = table.get("tags").map(|v| {
                v.as_array()
                    .unwrap()
                    .iter()
                    .map(|t| t.as_str().unwrap().to_owned())
                    .collect()
            });
            let map_tags: Vec<String> = tags.iter().map(|t| t.name().to_owned()).collect();
            if sketch_tags.as_ref() != Some(&map_tags) {
                problems.push(format!(
                    "{name}: sketch tags {sketch_tags:?}, map.toml {map_tags:?}"
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

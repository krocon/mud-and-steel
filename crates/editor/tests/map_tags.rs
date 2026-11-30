//! Map tags (prompt 247): a new map gets the default, the editor sets,
//! saves and undoes them, and the check wants them in `map.toml`.

use editor::EditMap;
use editor::validate::validate_files;
use sim::{Biome, MapTag};

#[test]
fn tags_are_saved_loaded_checked_and_undone() {
    let mut map = EditMap::new("tags_test", 400, 400, Biome::Forest).unwrap();
    assert_eq!(map.meta().tags, MapTag::DEFAULT);
    let files = map.files();
    assert!(
        files.map_toml.contains("tags = [\"multiplayer\"]\n"),
        "{}",
        files.map_toml
    );
    let hash = files.load().unwrap().hash();

    map.set_tags(&[MapTag::Test, MapTag::Demo]).unwrap();
    assert!(map.set_tags(&[]).is_err());
    let files = map.files();
    assert!(
        files.map_toml.contains("tags = [\"demo\", \"test\"]\n"),
        "{}",
        files.map_toml
    );
    let loaded = files.load().unwrap();
    assert_eq!(loaded.tags(), [MapTag::Demo, MapTag::Test]);
    assert_eq!(loaded.hash(), hash, "tags are no part of the map hash");
    let report = validate_files(&files);
    assert!(report.ok(), "{:?}", report.errors);
    let again = EditMap::from_files(&files).unwrap();
    assert_eq!(again.meta().tags, [MapTag::Demo, MapTag::Test]);

    // A map.toml without tags loads (default) but does not pass the check.
    let mut untagged = files.clone();
    untagged.map_toml = files
        .map_toml
        .lines()
        .filter(|l| !l.starts_with("tags"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_eq!(untagged.load().unwrap().tags(), MapTag::DEFAULT);
    let report = validate_files(&untagged);
    assert!(!report.ok());
    assert!(
        report.errors[0].contains("names no tags"),
        "{:?}",
        report.errors
    );
    assert_eq!(
        EditMap::from_files(&untagged).unwrap().meta().tags,
        MapTag::DEFAULT
    );

    map.undo();
    assert_eq!(map.meta().tags, MapTag::DEFAULT);
}

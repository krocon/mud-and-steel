//! Procedural map and terrain texture generators (extracted from `cli`, prompt 216).
//!
//! All generators run outside `crates/sim` and may use floating-point math
//! (restricted to basic arithmetic and `sqrt` so generated map files stay
//! bit-identical across platforms).

pub mod gen_blocks;
pub mod gen_borgo;
pub mod gen_city;
pub mod gen_land;
pub mod gen_map;
pub mod gen_sketch;
pub mod gen_textures;
pub mod gen_town;
pub mod gen_village;

/// Applies a map's prepared battleground (`map.toml` trenches, craters, puddles)
/// by constructing a dummy simulation, returning the dug map and its path grid.
pub fn prepared_ground(
    map: sim::Map,
    types: &[&str],
) -> Result<(sim::Map, Option<sim::path::PathGrid>), String> {
    if !map.prepared().has_ground() {
        return Ok((map, None));
    }
    let e = |e: &dyn std::fmt::Display| e.to_string();
    let catalog = sim::Catalog::builtin().map_err(|x| e(&x))?;
    let scale = sim::Scale::builtin().map_err(|x| e(&x))?;
    let config = sim::SimConfig {
        tick_hz: sim::SimConfig::DEFAULT_TICK_HZ,
        unit_types: sim::unit_types_from_catalog(&catalog, &scale, types).map_err(|x| e(&x))?,
        spawns: Vec::new(),
        map: map.reference(),
        terrain: sim::TerrainRules::builtin().map_err(|x| e(&x))?,
        combat: sim::CombatRules::builtin().map_err(|x| e(&x))?,
        vision: sim::VisionRules::builtin().map_err(|x| e(&x))?,
        infantry: sim::InfantryRules::builtin().map_err(|x| e(&x))?,
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    let sim = sim::Sim::new(&config, std::sync::Arc::new(map), 1).map_err(|x| e(&x))?;
    Ok(((**sim.map()).clone(), Some(sim.path_grid().clone())))
}

/// The `tags = [...]` line (with its newline) a generator without a source
/// file of its own writes into `out/map.toml` (prompt 247): the tags of the
/// `map.toml` already there, so generating a map again keeps its purpose,
/// else [`sim::MapTag::DEFAULT`]. Sketches and geodata sites name their
/// tags in their source instead.
pub fn kept_tags_line(out: &std::path::Path) -> String {
    let tags = std::fs::read_to_string(out.join("map.toml"))
        .ok()
        .and_then(|t| sim::MapHeader::parse(&t).ok())
        .map_or_else(|| sim::MapTag::DEFAULT.to_vec(), |h| h.tags);
    format!("{}\n", sim::MapTag::toml_line(&tags))
}

#[cfg(test)]
mod tests {
    #[test]
    fn generators_keep_the_tags_of_the_map_there() {
        let dir = std::env::temp_dir().join(format!("mapgen_kept_tags_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(super::kept_tags_line(&dir), "tags = [\"multiplayer\"]\n");
        std::fs::write(
            dir.join("map.toml"),
            "name = \"x\"\ntags = [\"demo\", \"test\"]\ncell_size_mm = 2000\nsamples = [3, 3]\n\
             height_base_mm = 0\nheight_step_mm = 1\n",
        )
        .unwrap();
        assert_eq!(super::kept_tags_line(&dir), "tags = [\"demo\", \"test\"]\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

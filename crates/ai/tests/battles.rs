//! The battles of `data/battles/<map>/<name>.toml` (shows of fighting, no
//! menu missions; docs/MISSIONS.md "Battles"): every file parses against
//! its map. Prompt 248: a battle plays the same twice (state hash), and the
//! ignored `battle_tick` measures the simulation of one in full.
//!
//! `BATTLE=bocage_front/assault SECONDS=180 cargo test --release -p ai --test battles battle_tick -- --ignored --nocapture`

// Wall-clock timing of the test itself (`battle_tick`), never seen by the
// simulation.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use ai::{Ai, Difficulty, PlayerView};
use sim::mission::{POINTS_FILE, parse_mission};
use sim::{Map, PlayerCommand, Sim, SimConfig};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

const SEED: u64 = 42;

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn load_map(name: &str) -> Arc<Map> {
    let dir = data().join("maps").join(name);
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let mut map = Map::load(
        &String::from_utf8(read("map.toml")).unwrap(),
        &read("height.png"),
        &read("terrain.png"),
    )
    .unwrap();
    map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
        .unwrap();
    Arc::new(map)
}

/// Every battle file: "<map>/<name>", sorted.
fn battles() -> Vec<String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(data().join("battles")).unwrap() {
        let dir = entry.unwrap().path();
        let map = dir.file_name().unwrap().to_string_lossy().into_owned();
        for file in std::fs::read_dir(&dir).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_some_and(|e| e == "toml") {
                out.push(format!(
                    "{map}/{}",
                    path.file_stem().unwrap().to_string_lossy()
                ));
            }
        }
    }
    out.sort();
    out
}

fn config(battle: &str) -> (Arc<Map>, SimConfig) {
    let (map_name, name) = battle.split_once('/').unwrap();
    let map = load_map(map_name);
    let text =
        std::fs::read_to_string(data().join("battles").join(format!("{battle}.toml"))).unwrap();
    let points = std::fs::read_to_string(data().join("maps").join(map_name).join(POINTS_FILE)).ok();
    let config = parse_mission(
        name,
        &text,
        points.as_deref(),
        &sim::Catalog::builtin().unwrap(),
        &sim::Scale::builtin().unwrap(),
        &sim::TerrainRules::builtin().unwrap(),
        &map,
    )
    .unwrap_or_else(|e| panic!("{battle}: {e}"));
    (map, config)
}

/// Plays `ticks` ticks with the battle's computer players; the human player
/// gives no orders (the script gives them). Returns the sim, the time of
/// every `Sim::step` and of the computers' think in microseconds.
fn play(map: &Arc<Map>, config: &SimConfig, ticks: u64) -> (Sim, Vec<u128>, Vec<u128>) {
    let mut sim = Sim::new(config, map.clone(), SEED).unwrap();
    let mission = config.mission.clone().unwrap();
    let mut ais: Vec<Ai> = mission
        .computers
        .iter()
        .map(|(p, d)| Ai::new(*p, d.parse::<Difficulty>().unwrap(), config, map, SEED))
        .collect();
    let (mut step_us, mut think_us) = (Vec::new(), Vec::new());
    while sim.tick() < ticks {
        let clock = Instant::now();
        let mut commands = Vec::new();
        for ai in &mut ais {
            let view = PlayerView::new(&sim, ai.player());
            commands.extend(
                ai.think(&view)
                    .into_iter()
                    .map(|c| PlayerCommand::new(ai.player(), c)),
            );
        }
        think_us.push(clock.elapsed().as_micros());
        commands.sort_by_key(|c| c.player);
        let clock = Instant::now();
        sim.step(&commands);
        step_us.push(clock.elapsed().as_micros());
    }
    (sim, step_us, think_us)
}

#[test]
fn every_battle_parses() {
    let all = battles();
    assert!(all.contains(&"bocage_front/assault".to_string()), "{all:?}");
    for battle in all {
        let (_, config) = config(&battle);
        assert!(!config.spawns.is_empty(), "{battle}: no units");
    }
}

#[test]
fn the_bocage_front_plays_the_same_twice() {
    let (map, config) = config("bocage_front/assault");
    // Prompt 248: at least 200 soldiers, 50 tanks and 50 guns a side.
    let catalog = sim::Catalog::builtin().unwrap();
    for owner in [0, 1] {
        let (mut men, mut tanks, mut guns) = (0, 0, 0);
        for s in config.spawns.iter().filter(|s| s.owner.0 == owner) {
            let entry = catalog.get(&s.unit_type).unwrap();
            let c = entry.category.code();
            if c.starts_with("inf_") {
                men += entry.squad_size.unwrap_or(0);
            } else if c.starts_with("tank_") || c == "assault_gun" {
                tanks += 1;
            } else if c.starts_with("gun_")
                || c.starts_with("mortar_")
                || c == "rocket_launcher"
                || c == "self_propelled"
            {
                guns += 1;
            }
        }
        assert!(
            men >= 200 && tanks >= 50 && guns >= 50,
            "player {owner}: {men} soldiers, {tanks} tanks, {guns} guns"
        );
    }
    // The first 40 s: the barrage and the start of the advance.
    let a = play(&map, &config, 800).0;
    let b = play(&map, &config, 800).0;
    assert_eq!(a.state_hash(), b.state_hash());
}

fn percentile(sorted: &[u128], pct: usize) -> u128 {
    sorted[(sorted.len() * pct / 100).min(sorted.len() - 1)]
}

#[test]
#[ignore = "measurement: BATTLE=<map>/<name> SECONDS=<n>, release build"]
fn battle_tick() {
    let battle = std::env::var("BATTLE").unwrap_or_else(|_| "bocage_front/assault".into());
    let seconds: u64 = std::env::var("SECONDS").map_or(180, |s| s.parse().unwrap());
    let (map, config) = config(&battle);
    let clock = Instant::now();
    let (sim, step, think) = play(&map, &config, seconds * 20);
    let total = clock.elapsed();
    for (name, times) in [("sim step", step), ("ai think", think)] {
        let mut sorted = times.clone();
        sorted.sort_unstable();
        let mean = times.iter().sum::<u128>() as f64 / times.len() as f64 / 1000.0;
        println!(
            "{battle}: {name} mean {mean:.2} ms, median {:.2}, p99 {:.2}, max {:.2} ms",
            percentile(&sorted, 50) as f64 / 1000.0,
            percentile(&sorted, 99) as f64 / 1000.0,
            *sorted.last().unwrap() as f64 / 1000.0,
        );
        // Every 30 s window.
        for (k, w) in times.chunks(600).enumerate() {
            let m = w.iter().sum::<u128>() as f64 / w.len() as f64 / 1000.0;
            println!("    {:3}-{:3} s: mean {m:.2} ms", k * 30, k * 30 + 30);
        }
    }
    let alive = |p: u8| sim.alive_units(sim::PlayerId(p));
    println!(
        "{battle}: {} units at the start, alive after {seconds} s: {} / {}, end hash {:#018x}, {:.1} s",
        config.spawns.len(),
        alive(0),
        alive(1),
        sim.state_hash(),
        total.as_secs_f64()
    );
}

//! The battles of `data/battles/<map>/<name>.toml` (shows of fighting, no
//! menu missions; docs/MISSIONS.md "Battles"): every file parses against
//! its map. Prompt 248: a battle plays the same twice (state hash), and the
//! ignored `battle_tick` measures the simulation of one in full. Prompt
//! 249: the bombing and the breakthrough of `bocage_front/assault` happen
//! (and play the same twice); the ignored `breakthrough_story` tells it.
//!
//! `BATTLE=bocage_front/assault SECONDS=180 cargo test --release -p ai --test battles battle_tick -- --ignored --nocapture`

// Wall-clock timing of the test itself (`battle_tick`), never seen by the
// simulation.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use ai::{Ai, Difficulty, PlayerView};
use sim::air::AirMission;
use sim::mission::{Action, POINTS_FILE, parse_mission};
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
    play_watching(map, config, ticks, |_| {})
}

/// [`play`], calling `watch` after every tick.
fn play_watching(
    map: &Arc<Map>,
    config: &SimConfig,
    ticks: u64,
    mut watch: impl FnMut(&Sim),
) -> (Sim, Vec<u128>, Vec<u128>) {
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
        watch(&sim);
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
    // Prompt 249: the Germans have 100 tanks of the breakthrough and five
    // StuG III G of the infantry more (56 + 5 + 100).
    let catalog = sim::Catalog::builtin().unwrap();
    let want_tanks = [161, 50];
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
            men >= 200 && tanks >= want_tanks[usize::from(owner)] && guns >= 50,
            "player {owner}: {men} soldiers, {tanks} tanks, {guns} guns"
        );
    }
    // Prompt 249: five free bomber sorties of the Germans along the Soviet
    // tank front, each line from north to south and each further south;
    // recon aircraft; no aircraft for the Soviets.
    let actions: Vec<&Action> = config
        .mission
        .as_ref()
        .unwrap()
        .triggers
        .iter()
        .flat_map(|t| &t.actions)
        .collect();
    let bombers: Vec<(sim::Vec2, sim::Vec2)> = actions
        .iter()
        .filter_map(|a| match a {
            Action::FreeAir {
                player: sim::PlayerId(0),
                mission: AirMission::Bomb,
                target,
                to: Some(to),
            } => Some((*target, *to)),
            _ => None,
        })
        .collect();
    assert_eq!(bombers.len(), 5, "bomber sorties");
    assert!(
        bombers.iter().all(|(a, b)| a.y < b.y) && bombers.windows(2).all(|w| w[0].1.y <= w[1].0.y),
        "the carpets run from north to south: {bombers:?}"
    );
    assert!(
        actions.iter().any(|a| matches!(
            a,
            Action::FreeAir {
                mission: AirMission::ReconLoiter,
                ..
            }
        )),
        "no recon aircraft"
    );
    assert!(
        !actions.iter().any(|a| matches!(
            a,
            Action::Air {
                player: sim::PlayerId(1),
                ..
            } | Action::FreeAir {
                player: sim::PlayerId(1),
                ..
            }
        )),
        "Soviet aircraft"
    );
    // 250 s: the barrage, the advance, the bombing (5 × 3 He 111 with 8
    // SC 250 each) and the first tanks of the breakthrough through the
    // corridor; twice the same.
    let mut released = 0;
    let a = play_watching(&map, &config, 250 * 20, |sim| {
        released += sim
            .air_events()
            .iter()
            .filter(|e| matches!(e, sim::air::AirEvent::Released { .. }))
            .count();
    })
    .0;
    assert_eq!(released, 5 * 3 * 8, "bombs released");
    let through = (1..=100)
        .filter_map(|k| a.mission_group(&format!("de_pz_{k:02}")).first().copied())
        .filter(|&id| {
            a.snapshot()
                .units
                .iter()
                .any(|u| u.id == id && u.hp > 0 && u.position.x > sim::Fixed::from_num(262))
        })
        .count();
    assert!(
        through >= 5,
        "{through} tanks through the corridor after 250 s"
    );
    let b = play(&map, &config, 250 * 20).0;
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

/// Prompt 249: what the breakthrough of `bocage_front/assault` does, every
/// 10 s: units alive, aircraft in the air, bombs released, units destroyed
/// by bombs (per side), and the 100 tanks of the breakthrough (`de_pz_*`):
/// still west of the corridor, in it, through it, destroyed, and how many
/// have not moved 2 m in 10 s although they are more than 15 m short of
/// their last place (halts to fight included); at the end the flak fired
/// at the aircraft, the aircraft shot down and the tanks the simulation
/// reported stuck (`MoveEvent::Stuck`).
///
/// `SECONDS=480 cargo test --release -p ai --test battles breakthrough_story -- --ignored --nocapture`
#[test]
#[ignore = "diagnostics: SECONDS=<n>, release build"]
fn breakthrough_story() {
    let seconds: u64 = std::env::var("SECONDS").map_or(480, |s| s.parse().unwrap());
    let (map, config) = config("bocage_front/assault");
    let mut sim = Sim::new(&config, map.clone(), SEED).unwrap();
    let mission = config.mission.clone().unwrap();
    let mut ais: Vec<Ai> = mission
        .computers
        .iter()
        .map(|(p, d)| Ai::new(*p, d.parse::<Difficulty>().unwrap(), &config, &map, SEED))
        .collect();
    let pz: Vec<(String, sim::UnitId)> = (1..=100)
        .filter_map(|k| {
            let name = format!("de_pz_{k:02}");
            sim.mission_group(&name).first().map(|&id| (name, id))
        })
        .collect();
    assert_eq!(pz.len(), 100, "the breakthrough has 100 tanks");
    let mut last: Vec<Option<sim::Vec2>> = vec![None; pz.len()];
    let (mut released, mut by_air) = (0u32, [0u32; 2]);
    let mut stuck: Vec<String> = Vec::new();
    let (mut flak, mut shot_down) = (0u32, 0u32);
    let fixed = |v: i32| sim::Fixed::from_num(v);
    // STORY_TRACE=<s>: from that second on, every tank east of x = 0.
    let trace_from: u64 = std::env::var("STORY_TRACE").map_or(u64::MAX, |s| s.parse().unwrap());
    while sim.tick() < seconds * 20 {
        let mut commands = Vec::new();
        for ai in &mut ais {
            let view = PlayerView::new(&sim, ai.player());
            commands.extend(
                ai.think(&view)
                    .into_iter()
                    .map(|c| PlayerCommand::new(ai.player(), c)),
            );
        }
        commands.sort_by_key(|c| c.player);
        sim.step(&commands);
        for e in sim.air_events() {
            match e {
                sim::air::AirEvent::Released { .. } => released += 1,
                sim::air::AirEvent::Flak { .. } => flak += 1,
                sim::air::AirEvent::ShotDown { by, at, .. } => {
                    shot_down += 1;
                    let shooter = sim
                        .snapshot()
                        .units
                        .iter()
                        .find(|u| u.id == *by)
                        .map(|u| config.unit_types[u.unit_type as usize].name.clone());
                    println!(
                        "    {} s: an aircraft shot down by {shooter:?} at ({}, {}) {} m up",
                        sim.tick() / 20,
                        at.x.to_num::<i32>(),
                        at.y.to_num::<i32>(),
                        at.z.to_num::<i32>()
                    );
                }
                _ => {}
            }
        }
        for e in sim.move_events() {
            let sim::MoveEvent::Stuck { unit, at } = e;
            if let Some((name, _)) = pz.iter().find(|(_, id)| id == unit) {
                stuck.push(format!(
                    "{name}({},{})@{}s",
                    at.x.to_num::<i32>(),
                    at.y.to_num::<i32>(),
                    sim.tick() / 20
                ));
            }
        }
        let snap = sim.snapshot();
        for e in sim.events() {
            if let sim::CombatEvent::Destroyed { unit, by, .. } = e
                && *by == sim::air::AIR_SHOOTER
                && let Some(u) = snap.units.iter().find(|u| u.id == *unit)
            {
                by_air[usize::from(u.owner.0.min(1))] += 1;
            }
        }
        if !sim.tick().is_multiple_of(200) {
            continue;
        }
        let (mut west, mut inside, mut through, mut dead, mut stalled) = (0, 0, 0, 0, 0);
        let mut stalled_at = Vec::new();
        let trace = sim.tick() / 20 >= trace_from;
        for (k, (name, id)) in pz.iter().enumerate() {
            let Some(u) = snap.units.iter().find(|u| u.id == *id) else {
                dead += 1;
                continue;
            };
            if u.hp == 0 {
                dead += 1;
                if trace {
                    println!(
                        "    {name} destroyed at ({},{})",
                        u.position.x.to_num::<i32>(),
                        u.position.y.to_num::<i32>()
                    );
                }
                continue;
            }
            let p = u.position;
            if trace && p.x > fixed(0) {
                println!(
                    "    {name} ({},{}) hp {} -> {:?}",
                    p.x.to_num::<i32>(),
                    p.y.to_num::<i32>(),
                    u.hp,
                    u.target.map(|t| (t.x.to_num::<i32>(), t.y.to_num::<i32>()))
                );
            }
            if p.x < fixed(64) {
                west += 1;
            } else if p.x <= fixed(262) && p.y > fixed(396) && p.y < fixed(444) {
                inside += 1;
            } else {
                through += 1;
            }
            let moving = last[k].is_none_or(|q| (p - q).length() >= fixed(2));
            let far = u.target.is_some_and(|t| (t - p).length() > fixed(15));
            if !moving && far && sim.tick() > 185 * 20 {
                stalled += 1;
                stalled_at.push(format!(
                    "{name}({},{})",
                    p.x.to_num::<i32>(),
                    p.y.to_num::<i32>()
                ));
            }
            last[k] = Some(p);
        }
        let alive = |p: u8| sim.alive_units(sim::PlayerId(p));
        println!(
            "{:3} s: alive {} / {}, aircraft {}, bombs {released}, killed by bombs de {} su {}; pz west {west} corridor {inside} through {through} lost {dead} stalled {stalled} {}",
            sim.tick() / 20,
            alive(0),
            alive(1),
            snap.aircraft.len(),
            by_air[0],
            by_air[1],
            stalled_at.join(" ")
        );
    }
    println!(
        "anti-aircraft rounds fired at German aircraft: {flak}, aircraft shot down: {shot_down}"
    );
    println!(
        "breakthrough tanks reported stuck (MoveEvent::Stuck): {} {}",
        stuck.len(),
        stuck.join(" ")
    );
    println!("end hash {:#018x}", sim.state_hash());
}

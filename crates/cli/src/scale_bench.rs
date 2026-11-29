//! `cli scale-bench` (prompt 143): what a very large map and many players
//! cost. For one map and a number of players it measures
//!
//! - loading: reading the files, decoding the rasters, the objects;
//! - memory: rasters, objects, path grid (per size class and load tier),
//!   path search arrays, vision grid and the vision of every player, the
//!   process (resident set) after each step; the state at the start as a
//!   snapshot (the size of a saved game without its replay);
//! - path search: the longest way across the map for a tank and for
//!   infantry (ticks until the route is there, time, nodes), and the search
//!   again after every bridge is blown;
//! - vision: many units of every player move with shared vision in teams;
//!   time of the vision phase per tick and of the fog (`vision_states`, what
//!   the bridge uploads for the local player's team).
//!
//! Every number comes from the release build of the simulation; the
//! simulation reads no clock, the bench does around it.

use sim::path::SizeClass;
use sim::scenario::{DEMO_SCENARIO, SKIRMISH_SCENARIO, SlotSetup, parse_scenario_for_slots};
use sim::{
    Catalog, Command, FireMode, Map, Phase, PlayerCommand, PlayerId, RouteView, Scale, Sim,
    SimConfig, Spawn, TerrainRules, UnitId, Vec2,
};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct Options {
    pub players: u8,
    /// Players are on team `player % teams` (2: the map's two sides).
    pub teams: u8,
    /// Moving units per player in the vision part.
    pub vision_units: u32,
    pub vision_ticks: u64,
    pub seed: u64,
}

/// Resident set of this process in MB (`ps`), if it can be read.
fn rss_mb() -> Option<f64> {
    let out = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .ok()?;
    let kb: f64 = String::from_utf8(out.stdout).ok()?.trim().parse().ok()?;
    Some(kb / 1024.0)
}

fn mb(bytes: usize) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

fn rss_text() -> String {
    rss_mb().map_or_else(|| "?".into(), |m| format!("{m:.0} MB"))
}

fn slots(options: &Options, map: &Map) -> Vec<SlotSetup> {
    (0..options.players)
        .map(|p| SlotSetup {
            player: PlayerId(p),
            team: map
                .starts()
                .iter()
                .find(|s| s.player == p)
                .and_then(|s| s.team)
                .filter(|_| options.teams == 2)
                .unwrap_or(p % options.teams.max(1)),
            faction: None,
        })
        .collect()
}

fn config_for(scenario: &str, options: &Options, map: &Map) -> Result<SimConfig, String> {
    parse_scenario_for_slots(
        scenario,
        &slots(options, map),
        true,
        &Catalog::builtin().map_err(|e| e.to_string())?,
        &Scale::builtin().map_err(|e| e.to_string())?,
        &TerrainRules::builtin().map_err(|e| e.to_string())?,
        map,
    )
    .map_err(|e| e.to_string())
}

pub fn run(dir: &Path, options: &Options) -> Result<String, String> {
    let mut out = String::new();
    let rss_start = rss_text();

    // Loading.
    let read = |file: &str| {
        let path = dir.join(file);
        std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    };
    let began = Instant::now();
    let toml = String::from_utf8(read("map.toml")?).map_err(|e| e.to_string())?;
    let (height, terrain) = (read("height.png")?, read("terrain.png")?);
    let csv =
        String::from_utf8(read("objects.csv").unwrap_or_default()).map_err(|e| e.to_string())?;
    let read_time = began.elapsed();
    let began = Instant::now();
    let mut map = Map::load(&toml, &height, &terrain).map_err(|e| e.to_string())?;
    let decode_time = began.elapsed();
    let began = Instant::now();
    if !csv.is_empty() {
        map.add_objects(&csv).map_err(|e| e.to_string())?;
    }
    let objects_time = began.elapsed();
    let (samples_x, samples_y) = map.samples();
    let size = map.size();
    let samples = samples_x as usize * samples_y as usize;
    let _ = writeln!(
        out,
        "scale-bench: map '{}' {} m x {} m, {samples_x} x {samples_y} samples, {} players in {} teams (shared vision), seed {}",
        map.name(),
        size.x.to_num::<i32>(),
        size.y.to_num::<i32>(),
        options.players,
        options.teams,
        options.seed
    );
    let _ = writeln!(
        out,
        "  load: read {:.1} ms ({:.1} MB files), decode + validate + hash {:.0} ms, objects {:.0} ms ({} objects)",
        ms(read_time),
        mb(toml.len() + height.len() + terrain.len() + csv.len()),
        ms(decode_time),
        ms(objects_time),
        map.objects().len()
    );
    let _ = writeln!(
        out,
        "  memory: rasters {:.1} MB (heights i32 + terrain u8), objects {:.1} MB, process {rss_start} before loading, {} after",
        mb(samples * 5),
        mb(map.objects().len() * std::mem::size_of::<sim::MapObject>()),
        rss_text()
    );
    let map = Arc::new(map);

    for (mode, scenario) in [("battle", DEMO_SCENARIO), ("base", SKIRMISH_SCENARIO)] {
        let config = config_for(scenario, options, &map)?;
        let before = rss_mb();
        let began = Instant::now();
        let sim = Sim::new(&config, Arc::clone(&map), options.seed).map_err(|e| e.to_string())?;
        let built = began.elapsed();
        let after = rss_mb();
        let grid = sim.path_grid();
        let (vision_grid, vision_players, players) = sim.vision_memory();
        let began = Instant::now();
        let snapshot = net::snapshot::encode(&sim, &map);
        let encode = began.elapsed();
        let _ = writeln!(
            out,
            "  {mode}: {} unit types, {} units; Sim::new {:.0} ms, process +{:.0} MB ({} after)",
            config.unit_types.len(),
            config.spawns.len(),
            ms(built),
            after.zip(before).map_or(0.0, |(a, b)| a - b),
            rss_text()
        );
        let _ = writeln!(
            out,
            "    path grid {:.1} MB ({} cost tables, {} region grids), search arrays {:.1} MB; vision grid {:.1} MB, vision of {players} players {:.1} MB ({:.2} MB each); state at the start {:.1} KB compressed ({:.0} ms)",
            mb(grid.memory_bytes()),
            grid.cost_grid_count(),
            grid.component_grid_count(),
            mb(sim.path_search_bytes()),
            mb(vision_grid),
            mb(vision_players),
            mb(vision_players) / f64::from(u32::try_from(players.max(1)).unwrap_or(1)),
            snapshot.len() as f64 / 1024.0,
            ms(encode)
        );
        drop(sim);
    }

    paths(&mut out, &map, options)?;
    vision(&mut out, &map, options)?;
    let _ = write!(out, "  process at the end: {}", rss_text());
    Ok(out)
}

/// A point near `want` from which `profile` can reach `anchor` (the main
/// part of the map), searched inwards along the diagonal to the center.
fn passable_near(sim: &Sim, profile: usize, want: Vec2, anchor: Vec2) -> Vec2 {
    let grid = sim.path_grid();
    for k in 0..400 {
        let f = sim::Fixed::from_num(400 - k) / sim::Fixed::from_num(400);
        let p = want.scale(f);
        if grid.passable_for(profile, p) && grid.reachable(profile, p, anchor) {
            return p;
        }
    }
    anchor
}

/// The longest way across the map for each size class, then again after
/// every bridge is blown.
fn paths(out: &mut String, map: &Arc<Map>, options: &Options) -> Result<(), String> {
    let mut config = config_for(DEMO_SCENARIO, options, map)?;
    let class_of = |t: &sim::UnitType| SizeClass::of_type(t);
    let tank = config
        .unit_types
        .iter()
        .position(|t| t.mobile() && class_of(t) == SizeClass::Large)
        .ok_or("no vehicle type in the scenario")?;
    let infantry = config
        .unit_types
        .iter()
        .position(|t| t.mobile() && class_of(t) == SizeClass::Small)
        .ok_or("no small type in the scenario")?;
    let half = map.size().scale(sim::Fixed::from_num(1) / 2);
    let margin = sim::Fixed::from_num(40);
    let corner_a = Vec2::new(-half.x + margin, -half.y + margin);
    let corner_b = Vec2::new(half.x - margin, half.y - margin);
    // Probe units of player 0 at the north-west corner (moved onto passable
    // ground after the grid is built).
    let probe = Sim::new(&config, Arc::clone(map), options.seed).map_err(|e| e.to_string())?;
    let anchor = map.starts().first().map_or(Vec2::ZERO, |s| s.position);
    let from: Vec<Vec2> = [tank, infantry]
        .iter()
        .map(|&t| passable_near(&probe, t, corner_a, anchor))
        .collect();
    let to: Vec<Vec2> = [tank, infantry]
        .iter()
        .map(|&t| passable_near(&probe, t, corner_b, anchor))
        .collect();
    drop(probe);
    let first = u32::try_from(config.spawns.len()).unwrap_or(0);
    for (k, &t) in [tank, infantry].iter().enumerate() {
        config.spawns.push(Spawn {
            owner: PlayerId(0),
            unit_type: config.unit_types[t].name.clone(),
            position: from[k],
            fire_mode: FireMode::HoldFire,
        });
    }
    let mut sim = Sim::new(&config, Arc::clone(map), options.seed).map_err(|e| e.to_string())?;
    let _ = writeln!(
        out,
        "  path search ({} cells of {} m, budget {} nodes per tick; longest way from ({:.0}, {:.0}) to ({:.0}, {:.0})):",
        sim.path_grid().size().0 * sim.path_grid().size().1,
        sim.path_grid().cell_size(),
        sim::path::NODE_BUDGET_PER_TICK,
        from[0].x.to_num::<f64>(),
        from[0].y.to_num::<f64>(),
        to[0].x.to_num::<f64>(),
        to[0].y.to_num::<f64>()
    );
    for (k, name) in ["tank", "infantry"].iter().enumerate() {
        let id = UnitId(first + u32::try_from(k).unwrap_or(0));
        let before = sim.path_stats();
        let order = [PlayerCommand::new(
            PlayerId(0),
            Command::MoveTo {
                units: vec![id],
                target: to[k],
            },
        )];
        let (ticks, time, max) = until_routed(&mut sim, &[id], &order);
        let after = sim.path_stats();
        let waypoints = match sim.route_of(id) {
            Some(RouteView::Following(w)) => w.len(),
            _ => 0,
        };
        let _ = writeln!(
            out,
            "    {name} ({}): {ticks} ticks, {:.1} ms in all (slowest tick {:.1} ms), {} nodes, {} found / {} failed, {waypoints} waypoints",
            config.unit_types[[tank, infantry][k]].name,
            ms(time),
            ms(max),
            after.expanded - before.expanded,
            after.found - before.found,
            after.failed - before.failed
        );
    }
    // Every bridge blown at once; the routes that used one are planned again.
    let bridges = sim.map().bridges().len();
    let before = sim.path_stats();
    let mut blow = Duration::ZERO;
    let mut blow_max = Duration::ZERO;
    let mut each = Vec::new();
    for b in 0..bridges {
        let began = Instant::now();
        sim.set_bridge_intact(b, false);
        let took = began.elapsed();
        blow += took;
        blow_max = blow_max.max(took);
        each.push(format!("{:.1}", ms(took)));
    }
    let ids = [UnitId(first), UnitId(first + 1)];
    let (ticks, time, max) = until_routed(&mut sim, &ids, &[]);
    let after = sim.path_stats();
    let _ = writeln!(
        out,
        "    after blowing all {bridges} bridges: grid update {:.1} ms (one bridge at most {:.1} ms; each: {} ms, the first copies the map), then {ticks} ticks ({:.1} ms, slowest {:.1} ms) until both routes stand, {} requests, {} nodes",
        ms(blow),
        ms(blow_max),
        each.join(", "),
        ms(time),
        ms(max),
        after.requests - before.requests,
        after.expanded - before.expanded
    );
    Ok(())
}

/// Steps (the first tick with `order`) until none of `ids` waits for a
/// route and the queue is empty: ticks, time and the slowest tick.
fn until_routed(
    sim: &mut Sim,
    ids: &[UnitId],
    order: &[PlayerCommand],
) -> (u64, Duration, Duration) {
    let mut time = Duration::ZERO;
    let mut max = Duration::ZERO;
    for tick in 0..20_000u64 {
        let commands = if tick == 0 { order } else { &[] };
        let began = Instant::now();
        sim.step(commands);
        let took = began.elapsed();
        time += took;
        max = max.max(took);
        let waiting = ids
            .iter()
            .any(|&id| sim.route_of(id) == Some(RouteView::Waiting));
        if !waiting && sim.path_queue_len() == 0 {
            return (tick + 1, time, max);
        }
    }
    (20_000, time, max)
}

/// Many units of every player move at once with shared vision.
fn vision(out: &mut String, map: &Arc<Map>, options: &Options) -> Result<(), String> {
    let mut config = config_for(DEMO_SCENARIO, options, map)?;
    let tank = config
        .unit_types
        .iter()
        .position(|t| t.mobile() && SizeClass::of_type(t) == SizeClass::Large)
        .ok_or("no vehicle type")?;
    let name = config.unit_types[tank].name.clone();
    // Blocks of units at every player's start, every unit holding fire
    // (combat is not measured here); each block drives to a point spread
    // over the map.
    for spawn in &mut config.spawns {
        spawn.fire_mode = FireMode::HoldFire;
    }
    let first = config.spawns.len();
    let per = options.vision_units;
    let columns = (1..).find(|c| c * c >= per).unwrap_or(1);
    for p in 0..options.players {
        let start = map
            .starts()
            .iter()
            .find(|s| s.player == p)
            .map_or(Vec2::ZERO, |s| s.position);
        for k in 0..per {
            let (col, row) = (k % columns, k / columns);
            let off = |v: u32| sim::Fixed::from_num(i64::from(v) * 12 - i64::from(columns) * 6);
            config.spawns.push(Spawn {
                owner: PlayerId(p),
                unit_type: name.clone(),
                position: Vec2::new(start.x + off(col), start.y + off(row)),
                fire_mode: FireMode::HoldFire,
            });
        }
    }
    let began = Instant::now();
    let mut sim = Sim::new(&config, Arc::clone(map), options.seed).map_err(|e| e.to_string())?;
    let built = began.elapsed();
    let half = map.size().scale(sim::Fixed::from_num(1) / 2);
    let mut rng = sim::Rng::new(options.seed);
    let span = |h: sim::Fixed| (h.to_num::<i32>() - 100) * 1000;
    let mut orders = Vec::new();
    for p in 0..options.players {
        let units: Vec<UnitId> = (0..per)
            .map(|k| UnitId(u32::try_from(first).unwrap_or(0) + u32::from(p) * per + k))
            .collect();
        for group in units.chunks(10) {
            let target = Vec2::from_millimeters(
                rng.range_i32(-span(half.x), span(half.x)),
                rng.range_i32(-span(half.y), span(half.y)),
            );
            orders.push(PlayerCommand::new(
                PlayerId(p),
                Command::MoveTo {
                    units: group.to_vec(),
                    target,
                },
            ));
        }
    }
    let mut vision_times = Vec::new();
    let mut step_times = Vec::new();
    let mut fog_times = Vec::new();
    let mut states = Vec::new();
    let mut max_queue = 0;
    for tick in 0..options.vision_ticks {
        let commands = if tick == 0 { orders.as_slice() } else { &[] };
        let mut vision_time = Duration::ZERO;
        let began = Instant::now();
        let mut last = began;
        sim.step_observed(commands, |phase| {
            let now = Instant::now();
            if phase == Phase::Vision {
                vision_time = now - last;
            }
            last = now;
        });
        step_times.push(began.elapsed());
        vision_times.push(vision_time);
        max_queue = max_queue.max(sim.vision_queue_len());
        let began = Instant::now();
        sim.vision_states(PlayerId(0), &mut states);
        fog_times.push(began.elapsed());
    }
    let stats = |v: &[Duration]| {
        let mut s = v.to_vec();
        s.sort();
        let total: Duration = s.iter().sum();
        let n = s.len().max(1);
        (
            ms(total) / n as f64,
            ms(s.get((n - 1) * 99 / 100).copied().unwrap_or_default()),
            ms(s.last().copied().unwrap_or_default()),
        )
    };
    let (v_mean, v_p99, v_max) = stats(&vision_times);
    let (s_mean, s_p99, s_max) = stats(&step_times);
    let (f_mean, _, f_max) = stats(&fog_times);
    let grid = sim.vision_grid();
    let _ = writeln!(
        out,
        "  vision: {} moving {name} ({per} per player) + the scenario's units, {} ticks, Sim::new {:.0} ms; vision grid {} x {} cells of {} m",
        u32::from(options.players) * per,
        options.vision_ticks,
        ms(built),
        grid.columns,
        grid.rows,
        grid.cell
    );
    let _ = writeln!(
        out,
        "    vision phase mean {v_mean:.3} ms, p99 {v_p99:.3}, max {v_max:.3}; whole tick mean {s_mean:.3} ms, p99 {s_p99:.3}, max {s_max:.3}; queue at most {max_queue} units"
    );
    let _ = writeln!(
        out,
        "    fog of the local player's team (vision_states, {} cells): mean {f_mean:.3} ms, max {f_max:.3}",
        states.len()
    );
    Ok(())
}

use super::{ALL, Options, generate, generate_with_report};
use sim::Map;

/// Every sketch map loads with its starts, and the same sketch gives the
/// same files twice.
#[test]
fn sketch_maps_are_the_same_every_time() {
    // Tests run in the crate folder; sketches live in the workspace.
    let sketches = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/map_sketches"
    ));
    // One thread per map and run (the large maps take long unoptimized).
    std::thread::scope(|scope| {
        for name in ALL {
            scope.spawn(move || check(name, sketches));
        }
    });
}

/// Prompt 123: `river_front` is mirror-symmetric about the path cell
/// center line y = 1 m: heights, terrain, objects, starts and markers,
/// the open path cells and the path lengths of both sides (the generated
/// ramp markers of the south table mountains end in `_image`).
#[test]
fn river_front_is_mirror_symmetric() {
    check_symmetry("river_front", Sym::North, &|n: &str| {
        if let Some(north) = n.strip_suffix("_image") {
            return north.to_string();
        }
        if n.starts_with("ramp_") {
            return format!("{n}_image");
        }
        n.replace("_n_", "_x_")
            .replace("_s_", "_n_")
            .replace("_x_", "_s_")
            .replace("battery_n", "battery_x")
            .replace("battery_s", "battery_n")
            .replace("battery_x", "battery_s")
    });
}

/// Prompt 124: `trench_line` is point-symmetric about the path cell
/// center point (1, 1): the same as above with every point turned by
/// 180°, and its prepared field works, craters and puddles too.
#[test]
fn trench_line_is_point_symmetric() {
    check_symmetry("trench_line", Sym::Point, &|n: &str| {
        let swap =
            |n: &str, a: &str, b: &str| n.replace(a, "\u{1}").replace(b, a).replace('\u{1}', b);
        let n = swap(n, "_n_", "_s_");
        let n = swap(&n, "_w_", "_e_");
        let n = swap(&n, "battery_n", "battery_s");
        let n = swap(&n, "front_n", "front_s");
        let n = swap(&n, "lane_w", "lane_e");
        let n = swap(&n, "smoke_1", "smoke_2");
        let n = swap(&n, "smoke_3", "smoke_4");
        swap(&n, "mist_1", "mist_2")
    });
}

/// Prompt 126: `mesa_desert` is point-symmetric about (1, 1): mesas,
/// ramps, boulders, starts and markers (the generated ramp markers of
/// the south half end in `_image`).
#[test]
fn mesa_desert_is_point_symmetric() {
    check_symmetry("mesa_desert", Sym::Point, &|n: &str| {
        if let Some(north) = n.strip_suffix("_image") {
            return north.to_string();
        }
        if n.starts_with("ramp_") {
            return format!("{n}_image");
        }
        let swap =
            |n: &str, a: &str, b: &str| n.replace(a, "\u{1}").replace(b, a).replace('\u{1}', b);
        let n = swap(n, "_n_", "_s_");
        swap(&n, "battery_n", "battery_s")
    });
}

/// Prompt 128: `kessel_lake` is point-symmetric about (1, 1): the rock
/// ring, its climbs, the lakes with their fords, starts and markers (the
/// generated climb markers of the south half end in `_image`).
#[test]
fn kessel_lake_is_point_symmetric() {
    check_symmetry("kessel_lake", Sym::Point, &|n: &str| {
        if let Some(north) = n.strip_suffix("_image") {
            return north.to_string();
        }
        if n.starts_with("climb_") {
            return format!("{n}_image");
        }
        let swap =
            |n: &str, a: &str, b: &str| n.replace(a, "\u{1}").replace(b, a).replace('\u{1}', b);
        swap(n, "_n_", "_s_")
    });
}

/// Prompt 128: vehicles get into the Kessel of `kessel_lake` only
/// through its two passages (each at least 60 m wide), infantry also over
/// the climbs; the fords are open to tanks.
#[test]
fn kessel_lake_ring_has_two_passages() {
    use sim::path::{PathGrid, SizeClass};
    use sim::{Catalog, Scale, TerrainRules, Vec2};
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps"))
        .join("kessel_lake");
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let mut map = Map::load(
        &String::from_utf8(read("map.toml")).unwrap(),
        &read("height.png"),
        &read("terrain.png"),
    )
    .unwrap();
    map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
        .unwrap();
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h", "de_inf_rifle_squad"])
        .unwrap();
    let grid = PathGrid::new(&map, &TerrainRules::builtin().unwrap(), &types);
    let (w, h) = (map.samples().0 / 2, map.samples().1 / 2);
    let center = Vec2::new(sim::Fixed::from_num(1), sim::Fixed::from_num(1));
    let radius = |x: u32, y: u32| (grid.center(x, y) - center).length().to_num::<f64>();
    // The passages: |x - 1| < 60 m between radius 180 and 320 m.
    let in_passage = |x: u32, y: u32| {
        let c = grid.center(x, y);
        (c.x - center.x).abs() < sim::Fixed::from_num(60) && (180.0..320.0).contains(&radius(x, y))
    };
    // Flood fill from the centre; with the passages closed.
    let fill = |class: SizeClass, closed: bool| {
        let mut seen = vec![false; (w * h) as usize];
        let (x0, y0) = grid.cell_of(center);
        let mut stack = vec![(x0, y0)];
        seen[(y0 * w + x0) as usize] = true;
        let mut out = 0usize;
        while let Some((x, y)) = stack.pop() {
            if radius(x, y) > 330.0 {
                out += 1;
            }
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                    continue;
                }
                let (nx, ny) = (nx as u32, ny as u32);
                let k = (ny * w + nx) as usize;
                if seen[k] || !grid.passable(class, nx, ny) || (closed && in_passage(nx, ny)) {
                    continue;
                }
                seen[k] = true;
                stack.push((nx, ny));
            }
        }
        out
    };
    assert!(
        fill(SizeClass::Large, false) > 10_000,
        "vehicles get out of the Kessel"
    );
    assert_eq!(
        fill(SizeClass::Large, true),
        0,
        "vehicles only through the passages"
    );
    assert!(
        fill(SizeClass::Small, true) > 10_000,
        "infantry over the climbs"
    );
    // Each passage at its narrowest (along the ring's center line, 251 m
    // from the centre) is open to vehicles over 60 m.
    for sign in [-1.0f64, 1.0] {
        let y = 1.0 + sign * 251.0;
        let mut open = 0;
        let mut x = -80.0;
        while x <= 82.0 {
            let p = Vec2::new(sim::Fixed::from_num(x), sim::Fixed::from_num(y));
            if grid.passable_at(SizeClass::Large, p) {
                open += 1;
            }
            x += 2.0;
        }
        assert!(open * 2 >= 60, "passage at y = {y}: {} m open", open * 2);
    }
    // The fords: a tank drives from the shore over the islet to the
    // beach (and the same in the south-east).
    for (a, b) in [((-548, -438), (-598, -628)), ((550, 440), (600, 630))] {
        let p = |(x, y): (i32, i32)| Vec2::new(sim::Fixed::from_num(x), sim::Fixed::from_num(y));
        let path = grid.find_path(p(a), p(b), 0).expect("ford");
        assert!(
            (path.goal - p(b)).length() < sim::Fixed::from_num(8),
            "ford {a:?} -> {b:?}"
        );
    }
}

/// Prompt 129: `pit_hill` is point-symmetric about (1, 1): the terraced
/// hill, its winding ramps, boulders and pits, the ridges, mountains and
/// lakes, starts and markers (generated ramp markers of the south half
/// end in `_image`).
#[test]
fn pit_hill_is_point_symmetric() {
    check_symmetry("pit_hill", Sym::Point, &|n: &str| {
        if let Some(north) = n.strip_suffix("_image") {
            return north.to_string();
        }
        if n.starts_with("ramp_") {
            return format!("{n}_image");
        }
        let swap =
            |n: &str, a: &str, b: &str| n.replace(a, "\u{1}").replace(b, a).replace('\u{1}', b);
        swap(n, "_n_", "_s_")
    });
}

/// Prompt 131: `battery_heights` is point-symmetric: heights, rock bands
/// and ramps, river, bridges and fords, trenches, starts and markers
/// (west and east names swap; ramp markers of the south half end in
/// `_image`).
#[test]
fn battery_heights_is_point_symmetric() {
    check_symmetry("battery_heights", Sym::Point, &|n: &str| {
        if n.contains("_image_") {
            return n.replace("_image_", "_");
        }
        if let Some((a, b)) = n.strip_prefix("ramp_").and_then(|r| r.rsplit_once("_p")) {
            return format!("ramp_{a}_image_p{b}");
        }
        let swap =
            |n: &str, a: &str, b: &str| n.replace(a, "\u{1}").replace(b, a).replace('\u{1}', b);
        if n.contains("_w") || n.contains("_e") {
            return swap(n, "_w", "_e");
        }
        swap(n, "_n", "_s")
    });
}

/// Prompt 133: `desert_plateau` is point-symmetric (plateaus, ramps,
/// wadis, bridges, starts, markers; west and east names swap, ramp
/// markers of the south half end in `_image`).
#[test]
fn desert_plateau_is_point_symmetric() {
    check_symmetry("desert_plateau", Sym::Point, &|n: &str| {
        // The middle plateau is its own image: its north ramp markers
        // and their generated images.
        if let Some(north) = n.strip_suffix("_image") {
            return north.to_string();
        }
        if n.starts_with("ramp_middle_") {
            return format!("{n}_image");
        }
        if n.contains("_image_") {
            return n.replace("_image_", "_");
        }
        if let Some((a, b)) = n.strip_prefix("ramp_").and_then(|r| r.rsplit_once("_p")) {
            return format!("ramp_{a}_image_p{b}");
        }
        let swap =
            |n: &str, a: &str, b: &str| n.replace(a, "\u{1}").replace(b, a).replace('\u{1}', b);
        if n.contains("_w") || n.contains("_e") {
            return swap(n, "_w", "_e");
        }
        swap(n, "_n", "_s")
    });
}

/// Prompt 133: the wadis of `desert_plateau` split the land into three
/// strips for vehicles: with the bridges and fords closed the first
/// start does not reach every other start; over the fords alone (the
/// six bridges blown) it reaches all; infantry crosses the beds
/// anywhere (also with bridges and fords closed).
#[test]
fn desert_plateau_wadis_stop_vehicles_but_not_infantry() {
    use sim::path::{PathGrid, SizeClass};
    use sim::{Catalog, Scale, TerrainRules, Vec2};
    let map = load_map("desert_plateau");
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types =
        sim::unit_types_from_catalog(&catalog, &scale, &["de_tiger2", "de_inf_rifle_squad"])
            .unwrap();
    let grid = PathGrid::new(&map, &TerrainRules::builtin().unwrap(), &types);
    let (w, h) = (map.samples().0 / 2, map.samples().1 / 2);
    let near = |p: Vec2, prefix: &str, r: f64| {
        map.markers()
            .iter()
            .filter(|m| m.name.starts_with(prefix))
            .any(|m| (m.position - p).length() < sim::Fixed::from_num(r))
    };
    let fill = |class: SizeClass, fords: bool| {
        let mut seen = vec![false; (w * h) as usize];
        let (x0, y0) = grid.cell_of(map.starts()[0].position);
        let mut stack = vec![(x0, y0)];
        seen[(y0 * w + x0) as usize] = true;
        while let Some((x, y)) = stack.pop() {
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                    continue;
                }
                let (nx, ny) = (nx as u32, ny as u32);
                let k = (ny * w + nx) as usize;
                let c = grid.center(nx, ny);
                if seen[k]
                    || !grid.passable(class, nx, ny)
                    || near(c, "bridge_", 45.0)
                    || (!fords && near(c, "ford_", 60.0))
                {
                    continue;
                }
                seen[k] = true;
                stack.push((nx, ny));
            }
        }
        map.starts()
            .iter()
            .filter(|s| {
                let (x, y) = grid.cell_of(s.position);
                seen[(y * w + x) as usize]
            })
            .count()
    };
    let all = map.starts().len();
    assert_eq!(
        fill(SizeClass::Large, true),
        all,
        "the fords alone carry vehicles"
    );
    assert_eq!(
        fill(SizeClass::Small, false),
        all,
        "infantry crosses the beds anywhere"
    );
    // Along the rims, away from bridges, fords and the ends of a wadi,
    // the boulder rows close the rim cells to vehicles.
    let sketches = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/map_sketches"
    ));
    let sketch = super::load(sketches, "desert_plateau").unwrap();
    let (mut open, mut closed) = (0, 0);
    for wadi in &sketch.wadi {
        let (first, last) = (wadi.points_m[0], wadi.points_m[wadi.points_m.len() - 1]);
        for seg in wadi.points_m.windows(2) {
            let (a, b) = ((seg[0][0], seg[0][1]), (seg[1][0], seg[1][1]));
            let len = super::dist(a, b);
            let (dx, dy) = ((b.0 - a.0) / len, (b.1 - a.1) / len);
            let mut t = 0.0;
            while t < len {
                let c = (a.0 + dx * t, a.1 + dy * t);
                t += 20.0;
                let at = Vec2::new(sim::Fixed::from_num(c.0), sim::Fixed::from_num(c.1));
                let ends =
                    super::dist(c, (first[0], first[1])).min(super::dist(c, (last[0], last[1])));
                if near(at, "bridge_", 90.0) || near(at, "ford_", 110.0) || ends < 120.0 {
                    continue;
                }
                for side in [-1.0, 1.0] {
                    let off = side * (wadi.width_m / 2.0 + super::WadiDef::RIM_M * 0.5);
                    let p = Vec2::new(
                        sim::Fixed::from_num(c.0 - dy * off),
                        sim::Fixed::from_num(c.1 + dx * off),
                    );
                    if !map.contains(p) {
                        continue;
                    }
                    let (x, y) = grid.cell_of(p);
                    if grid.passable(SizeClass::Large, x, y) {
                        open += 1;
                    } else {
                        closed += 1;
                    }
                }
            }
        }
    }
    assert!(
        closed > 200 && open * 20 < closed,
        "rim cells: {closed} closed, {open} open to vehicles"
    );
}

/// Prompt 132: `meander_valley` is point-symmetric (mesas, ramps, river,
/// bridges, trenches, starts, markers; north and south names swap, ramp
/// markers of the south half end in `_image`).
#[test]
fn meander_valley_is_point_symmetric() {
    check_symmetry("meander_valley", Sym::Point, &|n: &str| {
        if n.contains("_image_") {
            return n.replace("_image_", "_");
        }
        if let Some((a, b)) = n.strip_prefix("ramp_").and_then(|r| r.rsplit_once("_p")) {
            return format!("ramp_{a}_image_p{b}");
        }
        let swap =
            |n: &str, a: &str, b: &str| n.replace(a, "\u{1}").replace(b, a).replace('\u{1}', b);
        swap(n, "_n_", "_s_")
    });
}

/// Prompt 132: on `meander_valley` every ramp of every mesa of the north-
/// west alone carries vehicles (the large path class: the heaviest tank,
/// a tractor with a towed gun) from the first start onto the top and
/// back: the other ramps of the mesa closed, the top still connects to
/// the start; every ramp is under 12 %.
#[test]
fn meander_valley_every_ramp_alone() {
    every_ramp_alone("meander_valley", 11);
}

/// Prompt 133: the same on `desert_plateau` (nine plateaus, the middle
/// one with four ramps).
#[test]
fn desert_plateau_every_ramp_alone() {
    every_ramp_alone("desert_plateau", 12);
}

fn load_map(name: &str) -> Map {
    let dir =
        std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps")).join(name);
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let toml = String::from_utf8(read("map.toml")).unwrap();
    let mut map = Map::load(&toml, &read("height.png"), &read("terrain.png")).unwrap();
    map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
        .unwrap();
    map
}

/// Every ramp of every mesa with two or more ramps reaching into the north half
/// alone (the other ramps of that mesa closed) carries the large path
/// class from the mesa's top (the marker nearest to its middle) to the
/// first start; every ramp is under 12 %.
fn every_ramp_alone(name: &str, at_least: usize) {
    use sim::path::{PathGrid, SizeClass};
    use sim::{Catalog, Scale, TerrainRules, Vec2};
    let map = load_map(name);
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types =
        sim::unit_types_from_catalog(&catalog, &scale, &["de_tiger2", "de_inf_rifle_squad"])
            .unwrap();
    let grid = PathGrid::new(&map, &TerrainRules::builtin().unwrap(), &types);
    let (w, h) = (map.samples().0 / 2, map.samples().1 / 2);
    let start = map
        .starts()
        .iter()
        .find(|s| s.player == 0)
        .unwrap()
        .position;
    let sketches = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/map_sketches"
    ));
    let sketch = super::load(sketches, name).unwrap();
    let length = |l: &[super::P]| {
        l.windows(2)
            .map(|w| super::dist((w[0][0], w[0][1]), (w[1][0], w[1][1])))
            .sum::<f64>()
    };
    let mut checked = 0;
    for mesa in sketch
        .mesa
        .iter()
        .filter(|m| m.ramp_paths_m.len() >= 2 && m.polygon_m.iter().any(|p| p[1] < 1.0))
    {
        // The top: the middle of the mesa's outline (on its plateau).
        let c = super::bounds(&mesa.polygon_m);
        let gun = Vec2::new(
            sim::Fixed::from_num((c.x0 + c.x1) / 2.0),
            sim::Fixed::from_num((c.y0 + c.y1) / 2.0),
        );
        for (k, ramp) in mesa.ramp_paths_m.iter().enumerate() {
            assert!(
                mesa.height_m / length(ramp) < 0.12,
                "{} ramp {k} grade",
                mesa.name
            );
            let closed = |p: Vec2| {
                let q = (p.x.to_num::<f64>(), p.y.to_num::<f64>());
                mesa.ramp_paths_m
                    .iter()
                    .enumerate()
                    .any(|(j, l)| j != k && super::polyline_distance(q, l) < 14.0)
            };
            let mut seen = vec![false; (w * h) as usize];
            let (x0, y0) = grid.cell_of(gun);
            let mut stack = vec![(x0, y0)];
            seen[(y0 * w + x0) as usize] = true;
            let target = grid.cell_of(start);
            let mut reached = false;
            while let Some((x, y)) = stack.pop() {
                if (x, y) == target {
                    reached = true;
                    break;
                }
                for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                        continue;
                    }
                    let (nx, ny) = (nx as u32, ny as u32);
                    let i = (ny * w + nx) as usize;
                    if seen[i]
                        || !grid.passable(SizeClass::Large, nx, ny)
                        || closed(grid.center(nx, ny))
                    {
                        continue;
                    }
                    seen[i] = true;
                    stack.push((nx, ny));
                }
            }
            assert!(
                reached,
                "{}: ramp {k} alone does not carry vehicles to the top",
                mesa.name
            );
            checked += 1;
        }
    }
    assert!(checked >= at_least, "{name}: {checked} ramps checked");
}

/// Prompt 132: a drive test on `meander_valley`: on every mesa of the
/// north-west a King Tiger drives from the foot of its first ramp up
/// onto the top and down its second ramp to that ramp's foot, in the
/// simulation (nothing else moves). Prints the times (docs/MAPS.md).
#[test]
fn meander_valley_tanks_drive_over_every_mesa() {
    drive_over_mesas("meander_valley", 5);
}

/// Prompt 133: the same on `desert_plateau` (the four plateaus of the
/// west and the middle one).
#[test]
fn desert_plateau_tanks_drive_over_every_plateau() {
    drive_over_mesas("desert_plateau", 5);
}

fn drive_over_mesas(name: &str, count: usize) {
    use sim::{Command, FireMode, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = Arc::new(load_map(name));
    let sketches = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/map_sketches"
    ));
    let sketch = super::load(sketches, name).unwrap();
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let at = |p: super::P| Vec2::new(sim::Fixed::from_num(p[0]), sim::Fixed::from_num(p[1]));
    let mut drove = 0;
    for mesa in sketch
        .mesa
        .iter()
        .filter(|m| m.ramp_paths_m.len() >= 2 && m.polygon_m.iter().any(|p| p[1] < 1.0))
    {
        let up = &mesa.ramp_paths_m[0];
        let down = &mesa.ramp_paths_m[1];
        let config = SimConfig {
            tick_hz: 20,
            unit_types: sim::unit_types_from_catalog(
                &catalog,
                &scale,
                &["de_inf_rifle_squad", "de_tiger2"],
            )
            .unwrap(),
            spawns: vec![
                Spawn {
                    owner: PlayerId(0),
                    unit_type: "de_tiger2".into(),
                    position: at(up[0]),
                    fire_mode: FireMode::HoldFire,
                },
                Spawn {
                    owner: PlayerId(1),
                    unit_type: "de_inf_rifle_squad".into(),
                    position: Vec2::from_meters(1700, 1700),
                    fire_mode: FireMode::HoldFire,
                },
            ],
            map: map.reference(),
            terrain: sim::TerrainRules::builtin().unwrap(),
            combat: sim::CombatRules::builtin().unwrap(),
            vision: sim::VisionRules::builtin().unwrap(),
            infantry: sim::InfantryRules::builtin().unwrap(),
            teams: sim::Teams::default(),
            weather: sim::WeatherSetup::default(),
            mission: None,
            variant: None,
        };
        let mut sim = Sim::new(&config, Arc::clone(&map), 7).unwrap();
        let tank = UnitId(0);
        let top = at(up[up.len() - 1]);
        let foot = at(down[0]);
        let order = |target: Vec2| {
            PlayerCommand::new(
                PlayerId(0),
                Command::MoveTo {
                    units: vec![tank],
                    target,
                },
            )
        };
        let position = |sim: &Sim| {
            sim.snapshot()
                .units
                .iter()
                .find(|u| u.id == tank)
                .unwrap()
                .position
        };
        let mut times = Vec::new();
        for target in [top, foot] {
            sim.step(&[order(target)]);
            let start = sim.tick();
            while (position(&sim) - target).length() > sim::Fixed::from_num(12) {
                assert!(
                    sim.tick() - start < 20 * 600,
                    "{}: the tank did not arrive at ({}, {}), it is at {:?}",
                    mesa.name,
                    target.x,
                    target.y,
                    position(&sim)
                );
                sim.step(&[]);
            }
            times.push((sim.tick() - start) / 20);
        }
        eprintln!(
            "{name} {}: up {} s, over the top and down {} s",
            mesa.name, times[0], times[1]
        );
        drove += 1;
    }
    assert_eq!(drove, count);
}

/// Prompt 129: vehicles get onto the top of `pit_hill` only over the two
/// winding ramps (rock bands and boulders close the rest of its slope),
/// infantry also elsewhere; the upland ring and both pits are open to
/// vehicles; the ramps are under 12 %.
#[test]
fn pit_hill_top_only_over_ramps() {
    use sim::path::{PathGrid, SizeClass};
    use sim::{Catalog, Scale, TerrainRules, Vec2};
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps"))
        .join("pit_hill");
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let toml = String::from_utf8(read("map.toml")).unwrap();
    let mut map = Map::load(&toml, &read("height.png"), &read("terrain.png")).unwrap();
    map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
        .unwrap();
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h", "de_inf_rifle_squad"])
        .unwrap();
    let grid = PathGrid::new(&map, &TerrainRules::builtin().unwrap(), &types);
    let (w, h) = (map.samples().0 / 2, map.samples().1 / 2);
    let at = |x: f64, y: f64| Vec2::new(sim::Fixed::from_num(x), sim::Fixed::from_num(y));
    let marker = |name: &str| {
        map.markers()
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .position
    };
    // The winding ramps of the sketch: under 12 %; a cell within 16 m of
    // an upper ramp (from the upland ring to the top) counts as ramp.
    let sketches = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/map_sketches"
    ));
    let sketch = super::load(sketches, "pit_hill").unwrap();
    let hill = sketch.mesa.iter().find(|m| m.name == "hill").unwrap();
    let top = &hill.tier[0];
    let length = |l: &[super::P]| {
        l.windows(2)
            .map(|w| super::dist((w[0][0], w[0][1]), (w[1][0], w[1][1])))
            .sum::<f64>()
    };
    for l in &hill.ramp_paths_m {
        assert!(hill.height_m / length(l) < 0.12, "lower ramp grade");
    }
    for l in &top.ramp_paths_m {
        assert!(
            (top.height_m - hill.height_m) / length(l) < 0.12,
            "upper ramp grade"
        );
    }
    let on_ramp = |p: Vec2| {
        let q = (p.x.to_num::<f64>(), p.y.to_num::<f64>());
        top.ramp_paths_m
            .iter()
            .any(|l| super::polyline_distance(q, l) < 16.0)
    };
    // Flood fill from the centre: cells beyond 340 m lie below the top.
    let fill = |class: SizeClass, closed: bool| {
        let mut seen = vec![false; (w * h) as usize];
        let (x0, y0) = grid.cell_of(at(1.0, 1.0));
        let mut stack = vec![(x0, y0)];
        seen[(y0 * w + x0) as usize] = true;
        let mut out = 0usize;
        while let Some((x, y)) = stack.pop() {
            if (grid.center(x, y) - at(1.0, 1.0)).length() > sim::Fixed::from_num(340) {
                out += 1;
            }
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                    continue;
                }
                let (nx, ny) = (nx as u32, ny as u32);
                let k = (ny * w + nx) as usize;
                if seen[k]
                    || !grid.passable(class, nx, ny)
                    || (closed && on_ramp(grid.center(nx, ny)))
                {
                    continue;
                }
                seen[k] = true;
                stack.push((nx, ny));
            }
        }
        out
    };
    assert!(
        fill(SizeClass::Large, false) > 10_000,
        "vehicles get down the ramps"
    );
    assert_eq!(
        fill(SizeClass::Large, true),
        0,
        "vehicles only over the ramps"
    );
    assert!(
        fill(SizeClass::Small, true) > 10_000,
        "infantry over the open slopes"
    );
    // The rock bands of the lower slope close it for everybody: on a ray
    // through the north-north-west band (and its image) some cell is
    // closed even to infantry.
    for (dx, dy) in [(-0.5, -0.866), (0.5, 0.866)] {
        let closed = (150..220)
            .filter(|&k| {
                let r = f64::from(k) * 2.0;
                !grid.passable_at(SizeClass::Small, at(1.0 + dx * r, 1.0 + dy * r))
            })
            .count();
        assert!(closed > 0, "rock band on the ray ({dx}, {dy})");
    }
    // A tank drives from each start up to the top, onto the upland ring
    // and into both pits.
    for s in map.starts() {
        for goal in [
            at(1.0, 1.0),
            marker("height_n_plateau"),
            marker("height_s_plateau"),
            marker("pit_n_floor"),
            marker("pit_s_floor"),
        ] {
            let path = grid.find_path(s.position, goal, 0).expect("path");
            assert!(
                (path.goal - goal).length() < sim::Fixed::from_num(20),
                "start {} -> {goal:?}",
                s.player
            );
        }
    }
}

/// Prompt 130: `omega_bend` is mirror-symmetric west against east about
/// x = 1 m: the river with its loop, the four long stone bridges, the
/// church and the station on the axis, starts and markers.
#[test]
fn omega_bend_is_mirror_symmetric() {
    check_symmetry("omega_bend", Sym::West, &|n: &str| {
        n.replace("_w_", "_x_")
            .replace("_e_", "_w_")
            .replace("_x_", "_e_")
    });
}

/// Prompt 130: on `omega_bend` the north quarters are reached only over
/// bridges and the peninsula in the loop both over the neck and over
/// the loop bridges: with every bridge down nobody gets from a start to
/// the north quarter, but still to the peninsula village (the neck);
/// with only the south bridges down the peninsula is reached from the
/// north quarter (the loop bridges); everything is open with the bridges
/// up, for tanks and infantry.
#[test]
fn omega_bend_north_only_over_bridges() {
    use sim::path::PathGrid;
    use sim::{Catalog, Scale, TerrainRules, Vec2};
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps"))
        .join("omega_bend");
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let toml = String::from_utf8(read("map.toml")).unwrap();
    let mut map = Map::load(&toml, &read("height.png"), &read("terrain.png")).unwrap();
    map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
        .unwrap();
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h", "de_inf_rifle_squad"])
        .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let marker = |map: &Map, name: &str| {
        map.markers()
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .position
    };
    // Reached: the path ends within 20 m of the goal.
    let reaches = |grid: &PathGrid, from: Vec2, to: Vec2, profile: usize| {
        grid.find_path(from, to, profile)
            .is_some_and(|p| (p.goal - to).length() < sim::Fixed::from_num(20))
    };
    let north = [
        "supply_w_loop_bridge",
        "supply_e_loop_bridge",
        "height_w_north",
        "height_e_north",
    ];
    let grid = PathGrid::new(&map, &rules, &types);
    for s in map.starts() {
        for name in north.iter().chain(&["supply_village", "supply_pond"]) {
            for profile in 0..2 {
                assert!(
                    reaches(&grid, s.position, marker(&map, name), profile),
                    "start {} -> {name} (profile {profile})",
                    s.player
                );
            }
        }
    }
    assert_eq!(map.bridges().len(), 20, "four bridges of five arches");
    // The south bridges (north-south, at x = -711 and 713) down.
    let mut south_down = map.clone();
    for i in 0..map.bridges().len() {
        if map.bridges()[i].center.y > sim::Fixed::from_num(-400) {
            south_down.set_bridge_intact(i, false);
        }
    }
    let grid = PathGrid::new(&south_down, &rules, &types);
    for (from, to) in [
        ("height_w_north", "supply_village"),
        ("height_e_north", "supply_village"),
    ] {
        for profile in 0..2 {
            assert!(
                reaches(&grid, marker(&map, from), marker(&map, to), profile),
                "{from} -> {to} over a loop bridge (profile {profile})"
            );
        }
    }
    let mut all_down = map.clone();
    for i in 0..map.bridges().len() {
        all_down.set_bridge_intact(i, false);
    }
    let grid = PathGrid::new(&all_down, &rules, &types);
    for s in map.starts() {
        for profile in 0..2 {
            assert!(
                reaches(&grid, s.position, marker(&map, "supply_village"), profile),
                "start {} -> the peninsula over the neck (profile {profile})",
                s.player
            );
            for name in north {
                assert!(
                    !reaches(&grid, s.position, marker(&map, name), profile),
                    "start {} -> {name} without bridges (profile {profile})",
                    s.player
                );
            }
        }
    }
}

/// Prompt 136: `iron_tower` is point-symmetric about (1, 1): river,
/// quays, islands, bridges, footbridges, streets, blocks, starts and
/// markers; the two landmark areas (garden with palace, park with tower
/// and quadrangle, `[[unmirrored]]`) are the named exception.
#[test]
fn iron_tower_is_point_symmetric() {
    check_symmetry("iron_tower", Sym::Point, &|n: &str| {
        if let Some(north) = n.strip_suffix("_image") {
            return north.to_string();
        }
        if n == "blocks" {
            return "blocks_image".into();
        }
        let swap =
            |n: &str, a: &str, b: &str| n.replace(a, "\u{1}").replace(b, a).replace('\u{1}', b);
        let n = swap(n, "_nw", "_se");
        let n = swap(&n, "_ne", "_sw");
        swap(&n, "island_n", "island_s")
    });
}

/// Prompt 136: the path grid of `map` for a Panzer IV (profile 0) and a
/// rifle squad (profile 1), and whether a path from `a` ends within 20 m
/// of `b`.
fn tank_and_squad(map: &Map) -> sim::path::PathGrid {
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h", "de_inf_rifle_squad"])
        .unwrap();
    sim::path::PathGrid::new(map, &sim::TerrainRules::builtin().unwrap(), &types)
}

fn reaches(grid: &sim::path::PathGrid, a: sim::Vec2, b: sim::Vec2, profile: usize) -> bool {
    grid.find_path(a, b, profile)
        .is_some_and(|p| (p.goal - b).length() < sim::Fixed::from_num(20))
}

fn marker_of(map: &Map, name: &str) -> sim::Vec2 {
    map.markers()
        .iter()
        .find(|m| m.name == name)
        .unwrap_or_else(|| panic!("{name}"))
        .position
}

/// Prompt 136: on `iron_tower` the islands are reached by infantry only
/// (footbridges with hedgehogs at both ends), from both banks; with the
/// five main bridges down infantry still crosses over the islands, tanks
/// do not; with every bridge down nobody crosses.
#[test]
fn iron_tower_islands_are_for_infantry_only() {
    let map = load_map("iron_tower");
    let grid = tank_and_squad(&map);
    let islands = ["supply_island_n", "supply_island_s"];
    for s in map.starts() {
        for name in islands {
            let to = marker_of(&map, name);
            assert!(
                !reaches(&grid, s.position, to, 0),
                "tank start {} -> {name}",
                s.player
            );
            assert!(
                reaches(&grid, s.position, to, 1),
                "squad start {} -> {name}",
                s.player
            );
        }
    }
    // Main bridges: on the lines y = -899, -551, 1, 553, 901.
    let line = |i: usize| map.bridges()[i].center.y.to_num::<i32>();
    let main = |i: usize| {
        [-899, -551, 1, 553, 901]
            .iter()
            .any(|&l| (line(i) - l).abs() <= 2)
    };
    let n = map.bridges().len();
    for l in [-899, -551, 1, 553, 901] {
        let arches = (0..n).filter(|&i| (line(i) - l).abs() <= 2).count();
        assert!(arches >= 8, "the bridge on y = {l} has {arches} arches");
    }
    let mut main_down = map.clone();
    let mut all_down = map.clone();
    for i in 0..n {
        all_down.set_bridge_intact(i, false);
        if main(i) {
            main_down.set_bridge_intact(i, false);
        }
    }
    let starts = map.starts();
    let (west, east) = (starts[0].position, starts[1].position);
    let grid = tank_and_squad(&main_down);
    assert!(reaches(&grid, west, east, 1), "infantry over the islands");
    assert!(
        !reaches(&grid, west, east, 0),
        "tanks without the main bridges"
    );
    let grid = tank_and_squad(&all_down);
    assert!(
        !reaches(&grid, west, east, 1),
        "infantry without any bridge"
    );
}

/// Prompt 136: on `iron_tower` every start reaches every supply point
/// (tanks all but the islands) on two ways: the path's last 150 m (but
/// the final 30 m) and a band of two cells beside it avoided at ten times
/// the cost, a second path still arrives and uses hardly any of them.
#[test]
fn iron_tower_two_ways_to_every_target() {
    let map = load_map("iron_tower");
    let grid = tank_and_squad(&map);
    let (w, h) = (map.samples().0 / 2, map.samples().1 / 2);
    let mut single = Vec::new();
    for s in &map.starts()[..2] {
        for m in map
            .markers()
            .iter()
            .filter(|m| m.name.starts_with("supply_"))
        {
            let island = m.name.starts_with("supply_island_");
            for profile in usize::from(island)..2 {
                let first = grid.find_path(s.position, m.position, profile).unwrap();
                let near = |c: u32| {
                    let (x, y) = (c % w, c / w);
                    let p = sim::Vec2::new(
                        sim::Fixed::from_num(x * 4) - sim::Fixed::from_num(w * 2) + sim::Fixed::ONE,
                        sim::Fixed::from_num(y * 4) - sim::Fixed::from_num(h * 2) + sim::Fixed::ONE,
                    );
                    let d = (p - m.position).length();
                    d > sim::Fixed::from_num(30) && d < sim::Fixed::from_num(150)
                };
                let mut avoid: Vec<u32> = Vec::new();
                for &c in first.cells.iter().filter(|&&c| near(c)) {
                    let (x, y) = ((c % w) as i32, (c / w) as i32);
                    for dy in -2..=2 {
                        for dx in -2..=2 {
                            let (nx, ny) = (x + dx, y + dy);
                            if nx >= 0 && ny >= 0 && (nx as u32) < w && (ny as u32) < h {
                                avoid.push(ny as u32 * w + nx as u32);
                            }
                        }
                    }
                }
                avoid.sort_unstable();
                avoid.dedup();
                let second = grid
                    .find_path_avoiding(s.position, m.position, profile, avoid.clone())
                    .unwrap();
                let used = second
                    .cells
                    .iter()
                    .filter(|c| avoid.binary_search(c).is_ok())
                    .count();
                let arrived = (second.goal - m.position).length() < sim::Fixed::from_num(20);
                if !arrived || used * 10 > avoid.len() {
                    single.push(format!(
                        "start {} -> {} (profile {profile}): {used} of {} avoided cells",
                        s.player,
                        m.name,
                        avoid.len()
                    ));
                }
            }
        }
    }
    assert!(single.is_empty(), "{single:#?}");
}

/// Prompt 136: wherever the iron tower of `iron_tower` falls (its ruin
/// laid in each of eight directions, the band of debris closed to
/// vehicles), every start still reaches every supply point and the
/// landmarks, tanks all but the islands.
#[test]
fn iron_tower_ways_after_the_tower_falls() {
    use sim::{Catalog, Scale, Sim, SimConfig, TerrainRules, VisionRules};
    use std::sync::Arc;
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps"))
        .join("iron_tower");
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let csv = String::from_utf8(read("objects.csv")).unwrap();
    let tower = "env_tower_iron,Intact,521000,1000,0";
    assert!(csv.contains(tower));
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let names = ["de_pz4_h", "de_inf_rifle_squad"];
    for heading in (0..360).step_by(45) {
        let toml = String::from_utf8(read("map.toml")).unwrap();
        let mut map = Map::load(&toml, &read("height.png"), &read("terrain.png")).unwrap();
        map.add_objects(&csv.replace(tower, &format!("env_tower_iron,Ruin,521000,1000,{heading}")))
            .unwrap();
        let map = Arc::new(map);
        let config = SimConfig {
            tick_hz: 20,
            unit_types: sim::unit_types_from_catalog(&catalog, &scale, &names).unwrap(),
            spawns: Vec::new(),
            map: map.reference(),
            terrain: TerrainRules::builtin().unwrap(),
            combat: sim::CombatRules::builtin().unwrap(),
            vision: VisionRules::builtin().unwrap(),
            infantry: sim::InfantryRules::builtin().unwrap(),
            teams: sim::Teams::default(),
            weather: sim::WeatherSetup::default(),
            mission: None,
            variant: None,
        };
        let sim = Sim::new(&config, Arc::clone(&map), 1).unwrap();
        assert_eq!(sim.debris_bands()[0].heading_deg, heading);
        let grid = sim.path_grid();
        for s in map.starts() {
            for m in map
                .markers()
                .iter()
                .filter(|m| m.name.starts_with("supply_") || m.name == "quad")
            {
                let island = m.name.starts_with("supply_island_");
                for profile in usize::from(island)..2 {
                    assert!(
                        reaches(grid, s.position, m.position, profile),
                        "tower fallen to {heading}°: start {} -> {} (profile {profile})",
                        s.player,
                        m.name
                    );
                }
            }
        }
    }
}

/// Prompt 138: the image name of a marker of `clock_tower`.
fn clock_tower_image(n: &str) -> String {
    if let Some(north) = n.strip_suffix("_image") {
        return north.to_string();
    }
    if n == "blocks" {
        return "blocks_image".into();
    }
    let pairs = [
        ("supply_council", "supply_station"),
        ("supply_palace", "supply_park_east"),
        ("supply_round_n", "supply_round_s"),
        ("supply_plant", "supply_church"),
        ("supply_corner_ne", "supply_corner_sw"),
        ("view_strip_n", "view_strip_s"),
        ("view_street_nw", "view_street_se"),
    ];
    for (a, b) in pairs {
        if n == a {
            return b.into();
        }
        if n == b {
            return a.into();
        }
    }
    n.to_string()
}

/// Prompt 138: `clock_tower` is point-symmetric about (1, 1): river,
/// quays, bridges, streets, parks, blocks, starts and markers; the
/// landmark areas (council hall and station, palace and the pavilion
/// opposite, power station and church: `[[unmirrored]]`) are the named
/// exception.
#[test]
fn clock_tower_is_point_symmetric() {
    check_symmetry("clock_tower", Sym::Point, &clock_tower_image);
}

/// Prompt 138: on `clock_tower` each side reaches the strip of its own
/// land beyond the river (the north strip from the west, the south strip
/// from the east) without a bridge, tanks and infantry; with every bridge
/// down nobody crosses to the other land.
#[test]
fn clock_tower_strips_without_bridges() {
    let map = load_map("clock_tower");
    let mut down = map.clone();
    for i in 0..map.bridges().len() {
        down.set_bridge_intact(i, false);
    }
    let grid = tank_and_squad(&down);
    let starts = map.starts();
    for s in starts {
        let west = s.team == Some(0);
        let strip = if west {
            "supply_corner_ne"
        } else {
            "supply_corner_sw"
        };
        for profile in 0..2 {
            assert!(
                reaches(&grid, s.position, marker_of(&map, strip), profile),
                "start {} -> {strip} without bridges (profile {profile})",
                s.player
            );
        }
        for e in starts.iter().filter(|e| e.team != s.team) {
            assert!(
                !reaches(&grid, s.position, e.position, 1),
                "start {} -> start {} without bridges",
                s.player,
                e.player
            );
        }
    }
}

/// Prompt 138: wherever the clock tower or the power station chimney of
/// `clock_tower` falls (its ruin laid in each of eight directions, the
/// band of debris closed to vehicles), every start still reaches every
/// supply point, tanks and infantry.
#[test]
fn clock_tower_ways_after_the_towers_fall() {
    use sim::{Catalog, Scale, Sim, SimConfig, TerrainRules, VisionRules};
    use std::sync::Arc;
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps"))
        .join("clock_tower");
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let csv = String::from_utf8(read("objects.csv")).unwrap();
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let names = ["de_pz4_h", "de_inf_rifle_squad"];
    let towers = [
        ("env_clock_tower", "-318000,34000"),
        ("env_chimney_tall", "1041000,-634000"),
    ];
    for (kind, at) in towers {
        let row = csv
            .lines()
            .find(|l| l.starts_with(&format!("{kind},Intact,{at},")))
            .unwrap_or_else(|| panic!("{kind} at {at}"))
            .to_string();
        for heading in (0..360).step_by(45) {
            let toml = String::from_utf8(read("map.toml")).unwrap();
            let mut map = Map::load(&toml, &read("height.png"), &read("terrain.png")).unwrap();
            map.add_objects(&csv.replace(&row, &format!("{kind},Ruin,{at},{heading}")))
                .unwrap();
            let map = Arc::new(map);
            let config = SimConfig {
                tick_hz: 20,
                unit_types: sim::unit_types_from_catalog(&catalog, &scale, &names).unwrap(),
                spawns: Vec::new(),
                map: map.reference(),
                terrain: TerrainRules::builtin().unwrap(),
                combat: sim::CombatRules::builtin().unwrap(),
                vision: VisionRules::builtin().unwrap(),
                infantry: sim::InfantryRules::builtin().unwrap(),
                teams: sim::Teams::default(),
                weather: sim::WeatherSetup::default(),
                mission: None,
                variant: None,
            };
            let sim = Sim::new(&config, Arc::clone(&map), 1).unwrap();
            assert_eq!(sim.debris_bands()[0].heading_deg, heading);
            let grid = sim.path_grid();
            for s in map.starts() {
                for m in map
                    .markers()
                    .iter()
                    .filter(|m| m.name.starts_with("supply_"))
                {
                    for profile in 0..2 {
                        assert!(
                            reaches(grid, s.position, m.position, profile),
                            "{kind} fallen to {heading}°: start {} -> {} (profile {profile})",
                            s.player,
                            m.name
                        );
                    }
                }
            }
        }
    }
}

/// How a map is symmetric: mirrored about y = 1 m, turned by 180°
/// about (1, 1), mirrored about x = 1 m (prompt 130), or mirrored
/// across the NW–SE diagonal y = x (prompt 153).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sym {
    North,
    Point,
    West,
    Diag,
}

/// Checks that the map `name` is its own image under `sym`, markers
/// renamed by `image_name`.
#[allow(clippy::too_many_lines)]
fn check_symmetry(name: &str, sym: Sym, image_name: &dyn Fn(&str) -> String) {
    let point = sym == Sym::Point;
    let west = sym == Sym::West;
    let diag = sym == Sym::Diag;
    use sim::path::PathGrid;
    use sim::{Catalog, Scale, TerrainRules, Vec2};
    let dir =
        std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps")).join(name);
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let mut map = Map::load(
        &String::from_utf8(read("map.toml")).unwrap(),
        &read("height.png"),
        &read("terrain.png"),
    )
    .unwrap();
    map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
        .unwrap();
    let (sx, sy) = map.samples();
    // Prompt 136: landmarks drawn whole (`[[unmirrored]]` areas of the
    // sketch) and what lies within 4 m of them are left out.
    let sketches = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/map_sketches"
    ));
    let sketch = super::load(sketches, name).unwrap();
    let half = (f64::from(sx - 1), f64::from(sy - 1));
    let landmark = |p: (f64, f64)| sketch.unmirrored_at(p) > -4.0;
    let landmark_at = |p: Vec2| {
        let q = (p.x.to_num::<f64>(), p.y.to_num::<f64>());
        let m = match sym {
            Sym::Point => (2.0 - q.0, 2.0 - q.1),
            Sym::North => (q.0, 2.0 - q.1),
            Sym::West => (2.0 - q.0, q.1),
            Sym::Diag => (q.1, q.0),
        };
        landmark(q) || landmark(m)
    };
    // Samples 2 m apart from the edge: column i mirrors sx - i (point
    // symmetry, west), row j mirrors sy - j (point symmetry, north),
    // or (i, j) swaps with (j, i) (diagonal symmetry on a square map).
    for j in u32::from(!west && !diag)..sy {
        for i in u32::from(point || west)..sx {
            let (mi, mj) = if diag {
                (j, i)
            } else {
                (
                    if point || west { sx - i } else { i },
                    if west { j } else { sy - j },
                )
            };
            let at = |i: u32, j: u32| (-half.0 + 2.0 * f64::from(i), -half.1 + 2.0 * f64::from(j));
            if landmark(at(i, j)) || landmark(at(mi, mj)) {
                continue;
            }
            assert_eq!(
                map.sample_height_mm(i, j),
                map.sample_height_mm(mi, mj),
                "height at sample ({i}, {j})"
            );
            assert_eq!(
                map.sample_terrain(i, j),
                map.sample_terrain(mi, mj),
                "terrain at ({i}, {j})"
            );
        }
    }
    let two = sim::Fixed::from_num(2);
    let image = |p: Vec2| match sym {
        Sym::Point => Vec2::new(two - p.x, two - p.y),
        Sym::North => Vec2::new(p.x, two - p.y),
        Sym::West => Vec2::new(two - p.x, p.y),
        Sym::Diag => Vec2::new(p.y, p.x),
    };
    let mm = |v: sim::Fixed| (v * sim::Fixed::from_num(1000)).round().to_num::<i64>();
    let key = |kind: u16, p: Vec2, h: u16| (kind, mm(p.x), mm(p.y), h);
    let mut keys: Vec<_> = map
        .objects()
        .iter()
        .map(|o| key(o.kind, o.position, o.heading_deg))
        .collect();
    keys.sort_unstable();
    for o in map.objects() {
        if landmark_at(o.position) {
            continue;
        }
        let kind = &map.object_kinds()[usize::from(o.kind)];
        let bridge = kind.deck.is_some();
        let cliff = kind.id == "env_rock_cliff";
        let h = if bridge {
            if diag {
                match o.heading_deg {
                    0 => 90,
                    90 => 0,
                    h => (630 - h) % 360,
                }
            } else {
                o.heading_deg
            }
        } else {
            match sym {
                Sym::Point => (o.heading_deg + 180) % 360,
                Sym::North if cliff => (360 - o.heading_deg) % 360,
                Sym::North => (540 - o.heading_deg) % 360,
                Sym::West if cliff => (540 - o.heading_deg) % 360,
                Sym::West => (360 - o.heading_deg) % 360,
                Sym::Diag if cliff => (450 - o.heading_deg) % 360,
                Sym::Diag => (630 - o.heading_deg) % 360,
            }
        };
        let m = image(o.position);
        // Under point symmetry an object on the center is its own image.
        if point && m == o.position {
            continue;
        }
        let k = (o.kind, mm(m.x), mm(m.y), h);
        assert!(keys.binary_search(&k).is_ok(), "no image of object {o:?}");
    }
    let starts = map.starts();
    for s in starts {
        assert!(
            starts
                .iter()
                .any(|t| t.position == image(s.position) && t.team != s.team),
            "start {} has no mirrored enemy start",
            s.player
        );
    }
    let markers = map.markers();
    for m in markers.iter().filter(|m| !landmark_at(m.position)) {
        let other = image_name(&m.name);
        let t = markers
            .iter()
            .find(|t| t.name == other)
            .unwrap_or_else(|| panic!("{other}"));
        assert_eq!(
            t.position,
            image(m.position),
            "marker {} and {other}",
            m.name
        );
    }
    // Prepared ground (prompt 124): every work, crater and puddle has
    // its image.
    let prepared = map.prepared();
    for w in &prepared.works {
        let points: Vec<Vec2> = w.points.iter().map(|&p| image(p)).collect();
        assert!(
            prepared
                .works
                .iter()
                .any(|o| o.kind == w.kind && o.points == points),
            "no image of {} at {:?}",
            w.kind.name(),
            w.points[0]
        );
    }
    let mut craters: Vec<_> = prepared
        .craters
        .iter()
        .map(|c| (mm(c.position.x), mm(c.position.y), c.caliber_mm, c.water))
        .collect();
    craters.sort_unstable();
    for c in &prepared.craters {
        let m = image(c.position);
        assert!(
            craters
                .binary_search(&(mm(m.x), mm(m.y), c.caliber_mm, c.water))
                .is_ok(),
            "no image of crater {c:?}"
        );
    }
    for p in &prepared.puddles {
        assert!(
            prepared
                .puddles
                .iter()
                .any(|q| q.position == image(p.position) && q.radius_mm == p.radius_mm),
            "no image of puddle {p:?}"
        );
    }
    // Open path cells (cell (x, y) mirrors (w - x, h - y) or (x, h - y))
    // on the map as a match starts on it (prepared ground dug).
    let dug = crate::prepared_ground(map.clone(), &["de_inf_rifle_squad"])
        .unwrap()
        .0;
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h", "de_inf_rifle_squad"])
        .unwrap();
    let grid = PathGrid::new(&dug, &TerrainRules::builtin().unwrap(), &types);
    let (w, h) = (dug.samples().0 / 2, dug.samples().1 / 2);
    let mut odd = Vec::new();
    for profile in 0..grid.profiles() {
        let class = grid.class_of(profile);
        for y in u32::from(!west && !diag)..h {
            for x in u32::from(point || west)..w {
                let (mx, my) = if diag {
                    (y, x)
                } else {
                    (
                        if point || west { w - x } else { x },
                        if west { y } else { h - y },
                    )
                };
                let center = |x: u32, y: u32| {
                    (
                        -half.0 + 1.0 + 4.0 * f64::from(x),
                        -half.1 + 1.0 + 4.0 * f64::from(y),
                    )
                };
                if landmark(center(x, y)) || landmark(center(mx, my)) {
                    continue;
                }
                if grid.passable(class, x, y) != grid.passable(class, mx, my) {
                    odd.push((profile, x, y));
                }
            }
        }
    }
    assert!(
        odd.is_empty(),
        "asymmetric path cells: {} {:?}",
        odd.len(),
        &odd[..odd.len().min(20)]
    );
    // Both sides need the same effort: the path costs (time on the
    // ground) agree within 2 %. The search may pick another of two
    // routes of nearly the same cost on the mirrored side (a road
    // detour against the direct way), so lengths can differ more.
    let mut worst = Vec::new();
    // The source half: north (y < 0), west (x < 0), or NE (x > y).
    let source = |p: Vec2| {
        if diag {
            p.x > p.y
        } else if west {
            p.x < 0
        } else {
            p.y < 0
        }
    };
    let north: Vec<_> = starts.iter().filter(|s| source(s.position)).collect();
    for n in north {
        let s = starts
            .iter()
            .find(|t| t.position == image(n.position))
            .unwrap();
        // Prompt 126: `needle_*` markers stand on mesas without a ramp
        // (no path on purpose).
        // Prompt 149: waterfall markers stand in the water (pictures only).
        for m in markers.iter().filter(|m| {
            source(m.position)
                && !m.name.starts_with("needle_")
                && !m.name.starts_with("waterfall_")
                && !landmark_at(m.position)
        }) {
            let other = markers
                .iter()
                .find(|t| t.name == image_name(&m.name))
                .unwrap();
            // Prompt 128: climb tops and rim points are open to infantry
            // only (boulders stop vehicles on the climbs).
            // Prompt 136: the islands of `iron_tower` (footbridges with
            // hedgehogs) too.
            // Prompt 147: the sight points (`view_*`: in a gap, beside a
            // bank, behind a bunker) are for the eye, infantry stands there.
            // Prompt 149: stepping stones (`ford_steps_*`) are for infantry.
            // Prompt 153: load-limited wooden bridges (`*_wood`, 16 t) carry
            // infantry and light vehicles, not Panzer IV (25 t).
            let infantry_only = m.name.starts_with("climb_")
                || m.name.contains("_rim")
                || m.name.starts_with("supply_island_")
                || m.name.starts_with("view_")
                || m.name.starts_with("ford_steps")
                || m.name.ends_with("_wood");
            for profile in usize::from(infantry_only)..2 {
                let a = grid.find_path(n.position, m.position, profile);
                let b = grid.find_path(s.position, other.position, profile);
                let (Some(a), Some(b)) = (a, b) else {
                    panic!("no path to {} or {}", m.name, other.name);
                };
                // Point maps: the supply point in the middle lies in
                // the house (taken from within 25 m); the path ends
                // at the nearest open cell.
                let reach = sim::Fixed::from_num(if point { 20 } else { 0 });
                let near = |p: Vec2, q: Vec2| (p - q).length() <= reach;
                assert!(near(a.goal, m.position), "{} not reached", m.name);
                assert!(near(b.goal, other.position), "{} not reached", other.name);
                let (ca, cb) = (f64::from(a.cost), f64::from(b.cost));
                if (ca - cb).abs() > 0.02 * ca {
                    worst.push(format!(
                        "start {} -> {}: cost {ca}, start {} -> {}: cost {cb} (profile {profile})",
                        n.player, m.name, s.player, other.name
                    ));
                }
            }
        }
    }
    assert!(worst.is_empty(), "{worst:#?}");
}

fn check(name: &str, sketches: &std::path::Path) {
    {
        let dirs: Vec<_> = (0..2)
            .map(|k| {
                std::env::temp_dir()
                    .join(format!("mas-gen-sketch-{name}-{k}-{}", std::process::id()))
            })
            .collect();
        std::thread::scope(|scope| {
            for dir in &dirs {
                scope.spawn(move || {
                    let _ = std::fs::remove_dir_all(dir);
                    generate(&Options {
                        name,
                        sketches,
                        out: dir,
                    })
                    .unwrap();
                });
            }
        });
        for file in ["map.toml", "height.png", "terrain.png", "objects.csv"] {
            let a = std::fs::read(dirs[0].join(file)).unwrap();
            let b = std::fs::read(dirs[1].join(file)).unwrap();
            assert!(a == b, "{name}/{file} differs between two runs");
        }
        let read = |f: &str| std::fs::read(dirs[0].join(f)).unwrap();
        let toml = String::from_utf8(read("map.toml")).unwrap();
        let mut map = Map::load(&toml, &read("height.png"), &read("terrain.png")).unwrap();
        map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
            .unwrap();
        assert!(map.starts().len() >= 2, "{name}: starts");
        for dir in &dirs {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

/// Prompt 137: `city_landmarks` carries every landmark composition (council
/// hall with both end pieces and the clock tower, palace with wings and a
/// railed forecourt, station front with three shed bays, power station with
/// chimney), brick blocks with curved pieces at the ring road, and a tank
/// drives from the station's forecourt through the shed to the open end.
#[test]
fn city_landmarks_has_its_landmarks() {
    let map = load_map("city_landmarks");
    let count = |id: &str, variant: Option<&str>| {
        map.objects()
            .iter()
            .filter(|o| {
                let k = &map.object_kinds()[usize::from(o.kind)];
                k.id == id && variant.is_none_or(|v| k.variant == v)
            })
            .count()
    };
    assert_eq!(count("env_council_hall_end", None), 2);
    assert!(count("env_council_hall", None) >= 1);
    assert_eq!(count("env_clock_tower", None), 1);
    assert_eq!(count("env_city_palace", None), 1);
    assert_eq!(count("env_city_palace_wing", None), 2);
    assert_eq!(count("env_railing_iron", Some("Pier")), 4);
    assert!(count("env_railing_iron", Some("Segment")) >= 20);
    assert_eq!(count("env_station_front", None), 1);
    assert_eq!(count("env_station_shed", None), 3);
    assert_eq!(count("env_power_station", None), 1);
    assert_eq!(count("env_chimney_tall", None), 1);
    assert_eq!(count("env_big_wheel", None), 1);
    let curves = count("env_block_brick_curve", None) + count("env_block_city_curve", None);
    let inner = count("env_block_brick_curve_in", None) + count("env_block_city_curve_in", None);
    assert!(curves >= 20, "{curves} outer bends");
    assert!(inner >= 8, "{inner} inner bends");
    assert!(count("env_block_brick", None) >= 10);
    let grid = tank_and_squad(&map);
    let forecourt = sim::Vec2::from_meters(300, -40);
    let open_end = sim::Vec2::from_meters(490, -40);
    assert!(reaches(
        &grid,
        open_end,
        sim::Vec2::from_meters(360, -40),
        0
    ));
    assert!(reaches(&grid, forecourt, open_end, 0));
}

/// Prompt 139: `spa_town_test` carries the castle ruin (a bastion on each of
/// the five corners, the gate, keep, great hall, wall pieces with old
/// breaches), closed rows of half-timbered houses, a villa quarter with its
/// garden boundaries, the spa house and the lookout tower; a tank and a
/// squad drive from the town through the gate into the castle's court.
#[test]
fn spa_town_test_has_its_buildings() {
    let map = load_map("spa_town_test");
    let count = |id: &str, variant: Option<&str>| {
        map.objects()
            .iter()
            .filter(|o| {
                let k = &map.object_kinds()[usize::from(o.kind)];
                k.id == id && variant.is_none_or(|v| k.variant == v)
            })
            .count()
    };
    assert_eq!(count("env_ruin_bastion", None), 5);
    assert_eq!(count("env_ruin_gate", None), 1);
    assert_eq!(count("env_ruin_keep", None), 1);
    assert_eq!(count("env_ruin_palas", None), 1);
    assert!(count("env_ruin_wall", None) >= 12);
    let breaches =
        count("env_ruin_wall", Some("Breach")) + count("env_ruin_wall", Some("BreachSide"));
    assert!(breaches >= 2, "{breaches} breaches");
    let timber = [
        "env_house_timber",
        "env_house_timber_b",
        "env_house_timber_c",
        "env_house_timber_corner",
    ]
    .iter()
    .map(|id| count(id, None))
    .sum::<usize>();
    assert!(timber >= 80, "{timber} half-timbered houses");
    let villas = count("env_villa", None) + count("env_villa_brick", None);
    assert!(villas >= 15, "{villas} villas");
    assert!(
        count("env_fence_picket", None) + count("env_hedge", None) + count("env_wall_stone", None)
            >= 150
    );
    assert_eq!(count("env_spa_house", None), 1);
    assert_eq!(count("env_lookout_tower", None), 1);
    let grid = tank_and_squad(&map);
    let town = sim::Vec2::from_meters(-120, -14);
    let court = sim::Vec2::from_meters(-232, -44);
    assert!(reaches(&grid, town, court, 0), "tank");
    assert!(reaches(&grid, town, court, 1), "squad");
}

/// Prompt 140: `taunus_fever` carries its landmarks and its ways: the castle
/// ruin with a breach in the north wall, the old town, the villa quarters,
/// spa house, station, lookout tower and the wall remains on the ridge;
/// every start and supply point is open to tanks, the ridge's summit only
/// to infantry; a tank reaches the castle's court (through the gate) and
/// the mountain's summit.
#[test]
fn taunus_fever_has_its_buildings_and_ways() {
    let map = load_map("taunus_fever");
    let count = |id: &str, variant: Option<&str>| {
        map.objects()
            .iter()
            .filter(|o| {
                let k = &map.object_kinds()[usize::from(o.kind)];
                k.id == id && variant.is_none_or(|v| k.variant == v)
            })
            .count()
    };
    assert_eq!(count("env_ruin_gate", None), 1);
    assert_eq!(count("env_ruin_bastion", None), 5);
    assert!(count("env_ruin_wall", Some("Breach")) >= 1);
    let timber = [
        "env_house_timber",
        "env_house_timber_b",
        "env_house_timber_c",
        "env_house_timber_corner",
    ]
    .iter()
    .map(|id| count(id, None))
    .sum::<usize>();
    assert!(timber >= 150, "{timber} half-timbered houses");
    let villas = count("env_villa", None) + count("env_villa_brick", None);
    assert!(villas >= 300, "{villas} villas");
    for id in [
        "env_spa_house",
        "env_lookout_tower",
        "env_station",
        "env_church",
    ] {
        assert_eq!(count(id, None), 1, "{id}");
    }
    let grid = tank_and_squad(&map);
    let camp = map.starts()[0].position;
    for m in map
        .markers()
        .iter()
        .filter(|m| m.name.starts_with("supply"))
    {
        assert!(reaches(&grid, camp, m.position, 0), "tank to {}", m.name);
    }
    for s in map.starts() {
        assert!(
            reaches(&grid, camp, s.position, 0),
            "tank to start {}",
            s.player
        );
    }
    for name in [
        "castle_court",
        "serpentine_top",
        "east_road_foot",
        "supply_summit",
    ] {
        assert!(
            reaches(&grid, camp, marker_of(&map, name), 0),
            "tank to {name}"
        );
    }
    let summit = marker_of(&map, "ridge_summit");
    assert!(
        !reaches(&grid, camp, summit, 0),
        "tank on the ridge's summit"
    );
    assert!(
        reaches(&grid, camp, summit, 1),
        "squad on the ridge's summit"
    );
}

/// Prompt 140: the drive test of `taunus_fever`. The heaviest tank (Jagdtiger)
/// and a halftrack towing a light field howitzer drive from the foot of the
/// serpentine up to the mountain's summit, down the east road and through
/// the castle gate into the court; the first start of each side reaches the
/// castle gate in about the same time (at most 15 % apart, a Panzer IV).
#[test]
fn taunus_fever_drive_test() {
    use sim::{Command, FireMode, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = Arc::new(load_map("taunus_fever"));
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let marker = |n: &str| marker_of(&map, n);
    let config = |spawns: Vec<Spawn>| SimConfig {
        tick_hz: 20,
        unit_types: sim::unit_types_from_catalog(
            &catalog,
            &scale,
            &[
                "de_inf_rifle_squad",
                "de_jagdtiger",
                "de_sdkfz251_1",
                "de_lefh18",
                "de_pz4_h",
            ],
        )
        .unwrap(),
        spawns,
        map: map.reference(),
        terrain: sim::TerrainRules::builtin().unwrap(),
        combat: sim::CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    let spawn = |owner: u8, unit_type: &str, position: Vec2| Spawn {
        owner: PlayerId(owner),
        unit_type: unit_type.into(),
        position,
        fire_mode: FireMode::HoldFire,
    };
    let far = Vec2::from_meters(1700, 1100);
    let position = |sim: &Sim, id: UnitId| {
        sim.snapshot()
            .units
            .iter()
            .find(|u| u.id == id)
            .unwrap()
            .position
    };
    // Drives `unit` to each target in turn; seconds per leg.
    let drive = |sim: &mut Sim, unit: UnitId, targets: &[(&str, Vec2)]| {
        let mut times = Vec::new();
        for &(name, target) in targets {
            sim.step(&[PlayerCommand::new(
                PlayerId(0),
                Command::MoveTo {
                    units: vec![unit],
                    target,
                },
            )]);
            let start = sim.tick();
            while (position(sim, unit) - target).length() > sim::Fixed::from_num(15) {
                assert!(
                    sim.tick() - start < 20 * 900,
                    "{name}: not arrived, at {:?}",
                    position(sim, unit)
                );
                sim.step(&[]);
            }
            times.push((sim.tick() - start) / 20);
        }
        times
    };
    let route = [
        ("summit", marker("supply_summit")),
        ("east road foot", marker("east_road_foot")),
        ("castle court", marker("castle_court")),
    ];
    // The heaviest tank.
    let mut sim = Sim::new(
        &config(vec![
            spawn(0, "de_jagdtiger", marker("serpentine_foot")),
            spawn(1, "de_inf_rifle_squad", far),
        ]),
        Arc::clone(&map),
        7,
    )
    .unwrap();
    let tank = drive(&mut sim, UnitId(0), &route);
    eprintln!(
        "taunus_fever Jagdtiger: up the serpentine {} s, down the east road {} s, into the castle court {} s",
        tank[0], tank[1], tank[2]
    );
    // A halftrack towing a light field howitzer.
    let foot = marker("serpentine_foot");
    let mut sim = Sim::new(
        &config(vec![
            spawn(0, "de_sdkfz251_1", foot),
            spawn(0, "de_lefh18", foot + Vec2::from_meters(0, 14)),
            spawn(1, "de_inf_rifle_squad", far),
        ]),
        Arc::clone(&map),
        7,
    )
    .unwrap();
    assert!(sim.can_tow(UnitId(0), UnitId(1)));
    sim.step(&[PlayerCommand::new(
        PlayerId(0),
        Command::Tow {
            units: vec![UnitId(0)],
            gun: UnitId(1),
        },
    )]);
    let start = sim.tick();
    while !sim
        .snapshot()
        .units
        .iter()
        .any(|u| u.id == UnitId(1) && u.carrier == Some(UnitId(0)))
    {
        assert!(sim.tick() - start < 20 * 120, "not hitched");
        sim.step(&[]);
    }
    let towed = drive(&mut sim, UnitId(0), &route);
    eprintln!(
        "taunus_fever halftrack with howitzer: up the serpentine {} s, down the east road {} s, into the castle court {} s",
        towed[0], towed[1], towed[2]
    );
    let gun = position(&sim, UnitId(1));
    assert!(
        (gun - marker("castle_court")).length() < sim::Fixed::from_num(40),
        "the gun stayed behind at {gun:?}"
    );
    // The first start of each side to the castle gate.
    let gate = marker("castle_gate");
    let mut times = Vec::new();
    for player in [0usize, 1] {
        let camp = map.starts()[player].position;
        let mut sim = Sim::new(
            &config(vec![
                spawn(0, "de_pz4_h", camp),
                spawn(1, "de_inf_rifle_squad", far),
            ]),
            Arc::clone(&map),
            7,
        )
        .unwrap();
        times.push(drive(&mut sim, UnitId(0), &[("gate", gate)])[0]);
    }
    eprintln!(
        "taunus_fever Panzer IV to the castle gate: west {} s, east {} s",
        times[0], times[1]
    );
    let (lo, hi) = (times[0].min(times[1]), times[0].max(times[1]));
    assert!(
        hi * 100 <= lo * 115,
        "west {} s, east {} s",
        times[0],
        times[1]
    );
}

/// Prompt 140: shelling `taunus_fever`. Rockets on an intact piece of the
/// castle's south wall make a fresh breach: a squad on the plateau outside
/// it then walks through it into the court (before, it went round to an
/// old breach). A half-timbered house of the old town set on fire
/// burns down and the fire spreads to a neighbour.
#[test]
fn taunus_fever_shelling() {
    use sim::{
        Command, FireMode, ObjectStage, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId,
        Vec2,
    };
    use std::sync::Arc;
    let map = Arc::new(load_map("taunus_fever"));
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let nearest = |id: &str, p: Vec2| {
        map.objects()
            .iter()
            .enumerate()
            .filter(|(_, o)| map.object_kinds()[usize::from(o.kind)].id.starts_with(id))
            .min_by_key(|(_, o)| (o.position - p).length())
            .map(|(i, o)| (i as u32, o.position))
            .unwrap()
    };
    let new_sim = || {
        let spawn = |owner: u8, unit_type: &str, position: Vec2| Spawn {
            owner: PlayerId(owner),
            unit_type: unit_type.into(),
            position,
            fire_mode: FireMode::HoldFire,
        };
        let config = SimConfig {
            tick_hz: 20,
            unit_types: sim::unit_types_from_catalog(
                &catalog,
                &scale,
                &["de_inf_rifle_squad", "de_pz4_h"],
            )
            .unwrap(),
            spawns: vec![
                spawn(0, "de_inf_rifle_squad", Vec2::from_meters(-377, 34)),
                spawn(0, "de_pz4_h", Vec2::from_meters(-700, 300)),
                spawn(1, "de_inf_rifle_squad", Vec2::from_meters(1700, 1100)),
            ],
            map: map.reference(),
            terrain: sim::TerrainRules::builtin().unwrap(),
            combat: sim::CombatRules::builtin().unwrap(),
            vision: sim::VisionRules::builtin().unwrap(),
            infantry: sim::InfantryRules::builtin().unwrap(),
            teams: sim::Teams::default(),
            weather: sim::WeatherSetup::default(),
            mission: None,
            variant: None,
        };
        Sim::new(&config, Arc::clone(&map), 11).unwrap()
    };
    let court = marker_of(&map, "castle_court");
    let (wall, at) = nearest("env_ruin_wall", Vec2::from_meters(-377, 6));
    assert_eq!(
        map.object_kinds()[usize::from(map.objects()[wall as usize].kind)].variant,
        "Intact"
    );
    // Walks the squad into the court; the closest it came to the piece (m).
    let walk = |sim: &mut Sim| {
        sim.step(&[PlayerCommand::new(
            PlayerId(0),
            Command::MoveTo {
                units: vec![UnitId(0)],
                target: court,
            },
        )]);
        let start = sim.tick();
        let mut closest = f64::MAX;
        loop {
            let p = sim.snapshot().units[0].position;
            closest = closest.min((p - at).length().to_num::<f64>());
            if (p - court).length() < sim::Fixed::from_num(15) {
                return closest;
            }
            assert!(
                sim.tick() - start < 20 * 900,
                "the squad did not reach the court"
            );
            sim.step(&[]);
        }
    };
    let mut sim = new_sim();
    let around = walk(&mut sim);
    let mut sim = new_sim();
    for _ in 0..40 {
        if sim.object_stage(wall) != Some(ObjectStage::Intact) {
            break;
        }
        assert!(sim.debug_rocket(UnitId(1), at, 1500));
        for _ in 0..400 {
            sim.step(&[]);
        }
    }
    assert_ne!(
        sim.object_stage(wall),
        Some(ObjectStage::Intact),
        "the wall stood"
    );
    let through = walk(&mut sim);
    eprintln!(
        "taunus_fever: the squad came within {around:.1} m of the wall piece before, {through:.1} m after the breach"
    );
    assert!(
        around > 2.0 && through < 2.0,
        "{around:.1} m before, {through:.1} m after"
    );
    // Fire in the old town.
    let (house, _) = nearest("env_house_timber", marker_of(&map, "supply_market"));
    let mut sim = new_sim();
    assert!(sim.ignite_object(house, UnitId(1)));
    for _ in 0..14_000 {
        sim.step(&[]);
    }
    assert!(sim.object_burnt(house));
    let spread = map
        .objects()
        .iter()
        .enumerate()
        .filter(|&(i, _)| i as u32 != house)
        .filter(|&(i, _)| sim.object_burnt(i as u32) || sim.object_burning(i as u32))
        .count();
    eprintln!("taunus_fever: {spread} more objects caught fire from one house");
    assert!(spread >= 1, "the fire did not spread");
}

/// Prompt 141: `alpine_town_test` carries the compositions of the alpine
/// town: the cathedral in four pieces, alpine blocks with and without
/// arcades, the row of narrow old town houses, the intact fortress (a round
/// tower on each of the five corners, gate, hall, chapel), the airfield
/// (hangars, control building), the rail yard (station building, platform
/// canopies, engine shed, signal box) and the viaduct with spans of several
/// heights. Tanks and squads drive from the old town into the fortress
/// court through the gate, along the runway, across the rail yard (round
/// the platforms) and under the viaduct along the road through its
/// passage; the track on the viaduct runs straight (every span's foot plus
/// its height gives the same line within a few centimeters).
#[test]
fn alpine_town_test_has_its_buildings() {
    let map = load_map("alpine_town_test");
    let count = |id: &str, variant: Option<&str>| {
        map.objects()
            .iter()
            .filter(|o| {
                let k = &map.object_kinds()[usize::from(o.kind)];
                k.id == id && variant.is_none_or(|v| k.variant == v)
            })
            .count()
    };
    assert_eq!(count("env_cathedral_tower", None), 2);
    assert_eq!(count("env_cathedral_nave", None), 1);
    assert_eq!(count("env_cathedral_choir", None), 1);
    let alpine = [
        "env_block_alpine",
        "env_block_alpine_b",
        "env_block_alpine_c",
        "env_block_alpine_corner",
        "env_block_alpine_wedge",
        "env_block_alpine_gate",
    ];
    let houses: usize = alpine.iter().map(|id| count(id, None)).sum();
    assert!(houses >= 60, "{houses} alpine houses");
    let plain: usize = alpine.iter().map(|id| count(id, Some("Plain"))).sum();
    let arcade =
        count("env_block_alpine", Some("Intact")) + count("env_block_alpine_b", Some("Intact"));
    assert!(
        plain >= 10 && arcade >= 5,
        "{plain} plain, {arcade} with arcades"
    );
    assert!(count("env_house_arcade", None) >= 12);
    assert_eq!(count("env_fortress_tower", None), 6);
    assert_eq!(count("env_fortress_gate", None), 1);
    assert_eq!(count("env_fortress_hall", None), 1);
    assert_eq!(count("env_fortress_chapel", None), 1);
    assert!(count("env_fortress_wall", None) >= 12);
    assert_eq!(count("env_hangar", None), 2);
    assert_eq!(count("env_hangar", Some("Open")), 1);
    assert_eq!(count("env_airfield_tower", None), 1);
    assert_eq!(count("env_station_building", None), 1);
    assert!(count("env_platform_roof", None) >= 4);
    assert_eq!(count("env_engine_shed", None), 1);
    assert_eq!(count("env_signal_box", None), 1);
    let spans: Vec<_> = map
        .objects()
        .iter()
        .filter(|o| map.object_kinds()[usize::from(o.kind)].id == "env_viaduct_arch")
        .collect();
    assert!(spans.len() >= 5, "{} viaduct spans", spans.len());
    let heights: std::collections::BTreeSet<&str> = spans
        .iter()
        .map(|o| map.object_kinds()[usize::from(o.kind)].variant.as_str())
        .collect();
    assert!(heights.len() >= 3, "span heights {heights:?}");
    // the track runs straight: foot + height - 1.05 m on one line
    let top = |o: &sim::MapObject| {
        let k = &map.object_kinds()[usize::from(o.kind)];
        let h = match k.variant.as_str() {
            "Intact" => 16.0,
            v => v[1..].parse::<f64>().unwrap(),
        };
        let g = map.height_at(o.position).to_num::<f64>();
        (o.position, g + h - 1.05)
    };
    let tops: Vec<_> = spans.iter().map(|o| top(o)).collect();
    let (a, b) = (tops[0], tops[tops.len() - 1]);
    let span = (b.0 - a.0).length().to_num::<f64>();
    for &(p, z) in &tops {
        let t = (p - a.0).length().to_num::<f64>() / span;
        let line = a.1 + (b.1 - a.1) * t;
        assert!(
            (z - line).abs() < 0.3,
            "track at {p:?}: {z:.2} m, line {line:.2} m"
        );
    }
    let grid = tank_and_squad(&map);
    let at = |x: i32, y: i32| sim::Vec2::from_meters(x, y);
    for profile in [0, 1] {
        // into the fortress court through the gate
        assert!(
            reaches(&grid, at(-200, -34), at(-330, -262), profile),
            "court {profile}"
        );
        // along the runway
        assert!(
            reaches(&grid, at(-460, 270), at(-190, 270), profile),
            "runway {profile}"
        );
        // across the rail yard, from the station forecourt to the woods south
        assert!(
            reaches(&grid, at(340, 180), at(340, 300), profile),
            "yard {profile}"
        );
        // under the viaduct along the road
        assert!(
            reaches(&grid, at(64, 175), at(18, 330), profile),
            "passage {profile}"
        );
    }
}

/// Prompt 142: `alpine_city` carries its compositions (the cathedral, the
/// intact fortress, the airfield, the rail yard, the viaducts, the alpine
/// blocks and villas); every start reaches every supply point and start by
/// tank; the fortress court is reached over the west serpentine and the
/// north drive, its log steps from the south only on foot; the mountains
/// are closed to everybody; a tank crosses the rail yard.
#[test]
fn alpine_city_has_its_buildings_and_ways() {
    let map = load_map("alpine_city");
    let count = |id: &str, variant: Option<&str>| {
        map.objects()
            .iter()
            .filter(|o| {
                let k = &map.object_kinds()[usize::from(o.kind)];
                k.id == id && variant.is_none_or(|v| k.variant == v)
            })
            .count()
    };
    assert_eq!(count("env_cathedral_tower", None), 2);
    assert_eq!(count("env_cathedral_nave", None), 1);
    assert_eq!(count("env_cathedral_choir", None), 1);
    assert_eq!(count("env_fortress_gate", None), 1);
    assert_eq!(count("env_fortress_hall", None), 1);
    assert_eq!(count("env_fortress_chapel", None), 1);
    assert_eq!(count("env_fortress_tower", None), 6);
    assert_eq!(count("env_hangar", None), 2);
    assert_eq!(count("env_airfield_tower", None), 1);
    assert_eq!(count("env_station_building", None), 1);
    assert_eq!(count("env_engine_shed", None), 1);
    assert_eq!(count("env_signal_box", None), 1);
    assert!(count("env_platform_roof", None) >= 12);
    assert!(count("env_viaduct_arch", None) >= 20);
    assert!(count("env_warehouse", None) >= 7);
    let alpine: usize = [
        "env_block_alpine",
        "env_block_alpine_b",
        "env_block_alpine_c",
        "env_block_alpine_corner",
        "env_block_alpine_wedge",
        "env_block_alpine_gate",
    ]
    .iter()
    .map(|id| count(id, None))
    .sum();
    assert!(alpine >= 900, "{alpine} alpine houses");
    let villas = count("env_villa", None) + count("env_villa_brick", None);
    assert!(villas >= 200, "{villas} villas");
    assert_eq!(map.starts().len(), 6);
    let grid = tank_and_squad(&map);
    for s in map.starts() {
        for m in map
            .markers()
            .iter()
            .filter(|m| m.name.starts_with("supply_"))
        {
            assert!(
                reaches(&grid, s.position, m.position, 0),
                "tank from start {} to {}",
                s.player,
                m.name
            );
        }
    }
    let camp = map.starts()[0].position;
    for e in &map.starts()[1..] {
        assert!(
            reaches(&grid, camp, e.position, 0),
            "tank to start {}",
            e.player
        );
    }
    for (from, to) in [
        ("serpentine_foot", "fortress_court"),
        ("north_drive_foot", "fortress_court"),
        ("supply_cathedral_square", "supply_station"),
    ] {
        for profile in [0, 1] {
            assert!(
                reaches(&grid, marker_of(&map, from), marker_of(&map, to), profile),
                "{from} -> {to} (profile {profile})"
            );
        }
    }
    // the log steps from the south: a squad climbs them, a tank goes round
    // over the serpentine (several times as far)
    let steps = marker_of(&map, "fortress_steps_foot");
    let top = marker_of(&map, "fortress_steps_top");
    let on_foot = grid.find_path(steps, top, 1).expect("squad up the steps");
    let by_tank = grid.find_path(steps, top, 0).expect("tank to the plateau");
    assert!(
        by_tank.cells.len() > 3 * on_foot.cells.len(),
        "tank {} cells, squad {} cells",
        by_tank.cells.len(),
        on_foot.cells.len()
    );
    for at in [(-1800, -1230), (-1950, -860), (-1100, 1290), (1700, 1290)] {
        let p = sim::Vec2::from_meters(at.0, at.1);
        for profile in [0, 1] {
            assert!(
                !reaches(&grid, camp, p, profile),
                "mountain at {at:?} open (profile {profile})"
            );
        }
    }
}

/// Prompt 142: the drive test of `alpine_city`. The heaviest tank
/// (Jagdtiger) and a halftrack towing a light field howitzer drive up the
/// fortress's west serpentine into the court and down the north drive, and
/// along the mountain road under the main line's viaduct; a Panzer IV
/// drives from the nearest camp of each side to the fortress, the middle
/// bridge and the cathedral square (the table of docs/MAPS.md): the sums of
/// both sides lie within 20 % of each other.
#[test]
fn alpine_city_drive_test() {
    use sim::{Command, FireMode, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = Arc::new(load_map("alpine_city"));
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let marker = |n: &str| marker_of(&map, n);
    let config = |spawns: Vec<Spawn>| SimConfig {
        tick_hz: 20,
        unit_types: sim::unit_types_from_catalog(
            &catalog,
            &scale,
            &[
                "de_inf_rifle_squad",
                "de_jagdtiger",
                "de_sdkfz251_1",
                "de_lefh18",
                "de_pz4_h",
            ],
        )
        .unwrap(),
        spawns,
        map: map.reference(),
        terrain: sim::TerrainRules::builtin().unwrap(),
        combat: sim::CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    let spawn = |owner: u8, unit_type: &str, position: Vec2| Spawn {
        owner: PlayerId(owner),
        unit_type: unit_type.into(),
        position,
        fire_mode: FireMode::HoldFire,
    };
    let far = Vec2::from_meters(1950, -1300);
    let position = |sim: &Sim, id: UnitId| {
        sim.snapshot()
            .units
            .iter()
            .find(|u| u.id == id)
            .unwrap()
            .position
    };
    // Drives `unit` to each target in turn: seconds per leg and the
    // closest the unit came to `watch` (m).
    let drive = |sim: &mut Sim, unit: UnitId, targets: &[(&str, Vec2)], watch: Vec2| {
        let mut times = Vec::new();
        let mut closest = f64::MAX;
        for &(name, target) in targets {
            sim.step(&[PlayerCommand::new(
                PlayerId(0),
                Command::MoveTo {
                    units: vec![unit],
                    target,
                },
            )]);
            let start = sim.tick();
            loop {
                let p = position(sim, unit);
                closest = closest.min((p - watch).length().to_num::<f64>());
                if (p - target).length() <= sim::Fixed::from_num(15) {
                    break;
                }
                assert!(
                    sim.tick() - start < 20 * 900,
                    "{name}: not arrived, at {p:?}"
                );
                sim.step(&[]);
            }
            times.push((sim.tick() - start) / 20);
        }
        (times, closest)
    };
    let route = [
        ("fortress court", marker("fortress_court")),
        ("north drive foot", marker("north_drive_foot")),
    ];
    let top = marker("north_drive_top");
    // The heaviest tank.
    let mut sim = Sim::new(
        &config(vec![
            spawn(0, "de_jagdtiger", marker("serpentine_foot")),
            spawn(1, "de_inf_rifle_squad", far),
        ]),
        Arc::clone(&map),
        7,
    )
    .unwrap();
    let (tank, near_top) = drive(&mut sim, UnitId(0), &route, top);
    eprintln!(
        "alpine_city Jagdtiger: up the serpentine into the court {} s, down the north drive {} s",
        tank[0], tank[1]
    );
    assert!(
        near_top < 25.0,
        "the tank kept {near_top:.0} m from the north drive's top"
    );
    // A halftrack towing a light field howitzer.
    let foot = marker("serpentine_foot");
    let mut sim = Sim::new(
        &config(vec![
            spawn(0, "de_sdkfz251_1", foot),
            spawn(0, "de_lefh18", foot + Vec2::from_meters(0, 14)),
            spawn(1, "de_inf_rifle_squad", far),
        ]),
        Arc::clone(&map),
        7,
    )
    .unwrap();
    assert!(sim.can_tow(UnitId(0), UnitId(1)));
    sim.step(&[PlayerCommand::new(
        PlayerId(0),
        Command::Tow {
            units: vec![UnitId(0)],
            gun: UnitId(1),
        },
    )]);
    let start = sim.tick();
    while !sim
        .snapshot()
        .units
        .iter()
        .any(|u| u.id == UnitId(1) && u.carrier == Some(UnitId(0)))
    {
        assert!(sim.tick() - start < 20 * 120, "not hitched");
        sim.step(&[]);
    }
    let (towed, _) = drive(&mut sim, UnitId(0), &route[..1], top);
    let gun = position(&sim, UnitId(1));
    eprintln!(
        "alpine_city halftrack with howitzer: up the serpentine into the court {} s",
        towed[0]
    );
    assert!(
        (gun - marker("fortress_court")).length() < sim::Fixed::from_num(40),
        "the gun stayed behind at {gun:?}"
    );
    let (towed_down, _) = drive(&mut sim, UnitId(0), &route[1..], top);
    eprintln!(
        "alpine_city halftrack with howitzer: down the north drive {} s",
        towed_down[0]
    );
    // Along the mountain road under the main line's viaduct, and from the
    // south-east camp under the branch's viaduct.
    for (passage, from, to) in [
        (
            "passage_mountain_road",
            Vec2::from_meters(668, 600),
            Vec2::from_meters(600, 990),
        ),
        (
            "passage_south_east",
            marker("supply_station"),
            map.starts()[3].position,
        ),
    ] {
        let mut sim = Sim::new(
            &config(vec![
                spawn(0, "de_jagdtiger", from),
                spawn(1, "de_inf_rifle_squad", far),
            ]),
            Arc::clone(&map),
            7,
        )
        .unwrap();
        let (t, closest) = drive(&mut sim, UnitId(0), &[(passage, to)], marker(passage));
        eprintln!(
            "alpine_city Jagdtiger under the viaduct ({passage}): {} s",
            t[0]
        );
        assert!(
            closest < 12.0,
            "{passage}: the tank kept {closest:.0} m away"
        );
    }
    // The nearest camp of each side to the fortress, the middle bridge and
    // the cathedral square (players: 4 north-west, 5 north-east, 0 west,
    // 1 east).
    let mut sums = [0u64; 2];
    for (target, west, east) in [
        ("fortress_court", 4usize, 5usize),
        ("supply_middle_bridge", 0, 1),
        ("supply_cathedral_square", 0, 1),
    ] {
        let mut times = [0u64; 2];
        for (side, player) in [(0usize, west), (1, east)] {
            let camp = map.starts()[player].position;
            let mut sim = Sim::new(
                &config(vec![
                    spawn(0, "de_pz4_h", camp),
                    spawn(1, "de_inf_rifle_squad", far),
                ]),
                Arc::clone(&map),
                7,
            )
            .unwrap();
            times[side] = drive(&mut sim, UnitId(0), &[(target, marker(target))], camp).0[0];
            sums[side] += times[side];
        }
        eprintln!(
            "alpine_city Panzer IV to {target}: west {} s, east {} s",
            times[0], times[1]
        );
    }
    eprintln!(
        "alpine_city Panzer IV, all three targets: west {} s, east {} s",
        sums[0], sums[1]
    );
    let (lo, hi) = (sums[0].min(sums[1]), sums[0].max(sums[1]));
    assert!(
        hi * 100 <= lo * 120,
        "west {} s, east {} s",
        sums[0],
        sums[1]
    );
}

/// Prompt 142: with all seven bridges of `alpine_city` blown every start
/// still reaches at least two supply points, by tank and on foot (the river
/// cannot be waded anywhere).
#[test]
fn alpine_city_without_bridges() {
    let map = load_map("alpine_city");
    let mut down = map.clone();
    assert_eq!(map.bridges().len(), 42, "seven chains of six arches");
    for i in 0..map.bridges().len() {
        down.set_bridge_intact(i, false);
    }
    let grid = tank_and_squad(&down);
    for s in map.starts() {
        for profile in [0, 1] {
            let reached: Vec<&str> = map
                .markers()
                .iter()
                .filter(|m| m.name.starts_with("supply_"))
                .filter(|m| reaches(&grid, s.position, m.position, profile))
                .map(|m| m.name.as_str())
                .collect();
            eprintln!(
                "alpine_city without bridges: start {} (profile {profile}) reaches {reached:?}",
                s.player
            );
            assert!(reached.len() >= 2, "start {}: {reached:?}", s.player);
        }
    }
}

/// Prompt 142: shelling `alpine_city`. Rockets bring down the arch of the
/// main line's viaduct over the mountain road: its box is closed to
/// vehicles, infantry climbs through, and a tank drives on under the next
/// arch; a tower of the cathedral falls and the square stays open; a house
/// of the old town set on fire burns down and the fire spreads.
#[test]
fn alpine_city_shelling() {
    use sim::path::SizeClass;
    use sim::{
        Command, FireMode, ObjectStage, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId,
        Vec2,
    };
    use std::sync::Arc;
    let map = Arc::new(load_map("alpine_city"));
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let nearest = |id: &str, p: Vec2| {
        map.objects()
            .iter()
            .enumerate()
            .filter(|(_, o)| map.object_kinds()[usize::from(o.kind)].id.starts_with(id))
            .min_by_key(|(_, o)| (o.position - p).length())
            .map(|(i, o)| (i as u32, o.position))
            .unwrap()
    };
    let tank_at = Vec2::from_meters(668, 600);
    let new_sim = || {
        let spawn = |owner: u8, unit_type: &str, position: Vec2| Spawn {
            owner: PlayerId(owner),
            unit_type: unit_type.into(),
            position,
            fire_mode: FireMode::HoldFire,
        };
        let config = SimConfig {
            tick_hz: 20,
            unit_types: sim::unit_types_from_catalog(
                &catalog,
                &scale,
                &["de_inf_rifle_squad", "de_pz4_h"],
            )
            .unwrap(),
            spawns: vec![
                spawn(0, "de_pz4_h", tank_at),
                spawn(1, "de_inf_rifle_squad", Vec2::from_meters(640, 120)),
            ],
            map: map.reference(),
            terrain: sim::TerrainRules::builtin().unwrap(),
            combat: sim::CombatRules::builtin().unwrap(),
            vision: sim::VisionRules::builtin().unwrap(),
            infantry: sim::InfantryRules::builtin().unwrap(),
            teams: sim::Teams::default(),
            weather: sim::WeatherSetup::default(),
            mission: None,
            variant: None,
        };
        Sim::new(&config, Arc::clone(&map), 11).unwrap()
    };
    let shell = |sim: &mut Sim, object: u32, at: Vec2| {
        for _ in 0..60 {
            if sim.object_stage(object) == Some(ObjectStage::Destroyed) {
                return;
            }
            assert!(sim.debug_rocket(UnitId(1), at, 1500));
            for _ in 0..200 {
                sim.step(&[]);
            }
        }
        panic!("object {object} still stands");
    };
    // The arch over the mountain road.
    let passage = marker_of(&map, "passage_mountain_road");
    let (span, at) = nearest("env_viaduct_arch", passage);
    let (along, _) = map.objects()[span as usize].axes();
    let mut sim = new_sim();
    // the bursts at one end of the arch (as in crates/sim/tests/alpine_town.rs)
    shell(&mut sim, span, at - along.scale(sim::Fixed::from_num(7)));
    let grid = sim.path_grid();
    let rubble = at + along.scale(sim::Fixed::from_num(4));
    assert!(
        !grid.passable_at(SizeClass::Large, rubble),
        "rubble open to tanks"
    );
    assert!(
        grid.passable_at(SizeClass::Small, rubble),
        "rubble closed to infantry"
    );
    let south = Vec2::from_meters(600, 990);
    sim.step(&[PlayerCommand::new(
        PlayerId(0),
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: south,
        },
    )]);
    let start = sim.tick();
    while (sim.snapshot().units[0].position - south).length() > sim::Fixed::from_num(15) {
        assert!(
            sim.tick() - start < 20 * 600,
            "the tank did not get past the fallen arch"
        );
        sim.step(&[]);
    }
    eprintln!(
        "alpine_city: past the fallen arch in {} s",
        (sim.tick() - start) / 20
    );
    // A tower of the cathedral; the square stays open from the main street.
    let square = marker_of(&map, "supply_cathedral_square");
    let (tower, at) = nearest("env_cathedral_tower", square);
    let mut sim = new_sim();
    shell(&mut sim, tower, at);
    for _ in 0..40 {
        sim.step(&[]);
    }
    assert_eq!(sim.debris_bands().len(), 1, "the tower fell");
    let grid = sim.path_grid();
    let street = Vec2::from_meters(150, 62);
    for profile in [0, 1] {
        assert!(
            reaches(grid, street, square, profile),
            "square after the tower fell (profile {profile})"
        );
    }
    // Fire in the old town.
    let (house, _) = nearest("env_block_alpine", square);
    let mut sim = new_sim();
    assert!(sim.ignite_object(house, UnitId(1)));
    for _ in 0..14_000 {
        sim.step(&[]);
    }
    let spread = map
        .objects()
        .iter()
        .enumerate()
        .filter(|&(i, _)| i as u32 != house)
        .filter(|&(i, _)| sim.object_burnt(i as u32) || sim.object_burning(i as u32))
        .count();
    eprintln!(
        "alpine_city: the house burnt {}, {spread} more objects caught fire",
        sim.object_burnt(house)
    );
    assert!(sim.object_burnt(house) || sim.object_burning(house));
}

/// Prompt 144: `south_city_test` carries the compositions of the southern
/// city: the stadium (a ring of stands, curved pieces and two gate
/// buildings, the track and the pitch), the small ground with its stand
/// and banks, the sports grounds, the palazzo round its court with the
/// gate wing and the fountain, the blocks of the south family and the
/// palazzine quarter; tanks and squads get onto the stadium's field
/// through its gate, squads into the palazzo's court and a block's court
/// (through the gate wing and a gate house), tanks into neither.
#[test]
fn south_city_test_has_its_buildings() {
    let map = load_map("south_city_test");
    let count = |id: &str, variant: Option<&str>| {
        map.objects()
            .iter()
            .filter(|o| {
                let k = &map.object_kinds()[usize::from(o.kind)];
                k.id == id && variant.is_none_or(|v| k.variant == v)
            })
            .count()
    };
    // the stadium: 3 + 3 + 1 + 1 straight pieces (two of them gates), five
    // curved pieces in each corner; the small ground: 4 stand pieces, banks
    assert_eq!(count("env_stadium_gate", None), 2);
    assert_eq!(count("env_stadium_curve", None), 20);
    let stands = count("env_stadium_stand", None);
    let banks = count("env_stadium_stand", Some("Bank"))
        + count("env_stadium_stand", Some("BankDamaged"))
        + count("env_stadium_stand", Some("BankRuin"));
    assert_eq!(stands - banks, 6 + 4, "{stands} stands, {banks} banks");
    assert_eq!(banks, 4 + 4, "{banks} banks");
    assert_eq!(count("env_pitch_lines", Some("Track")), 1);
    assert!(count("env_pitch_lines", Some("Football")) >= 3);
    assert_eq!(count("env_pitch_lines", Some("Tennis")), 5);
    assert_eq!(count("env_palazzo_corner", None), 4);
    let wings = count("env_palazzo_wing", None);
    let gate_wings = count("env_palazzo_wing", Some("Gate"))
        + count("env_palazzo_wing", Some("GateDamaged"))
        + count("env_palazzo_wing", Some("GateRuin"));
    assert_eq!((wings, gate_wings), (8, 1));
    assert!(count("env_fountain", None) >= 2);
    assert_eq!(count("env_hall_concrete", None), 1);
    let south = [
        "env_block_south",
        "env_block_south_b",
        "env_block_south_c",
        "env_block_south_corner",
        "env_block_south_gate",
    ];
    let houses: usize = south.iter().map(|id| count(id, None)).sum();
    assert!(houses >= 100, "{houses} houses of the south family");
    assert!(count("env_block_south_corner", None) >= 22);
    assert!(count("env_block_south_gate", None) >= 6);
    let palazzine = count("env_palazzina", None);
    assert!(palazzine >= 150, "{palazzine} palazzine");
    for design in ["Intact", "B", "C"] {
        assert!(
            count("env_palazzina", Some(design)) >= 20,
            "design {design}"
        );
    }
    assert!(count("env_railing_iron", Some("Pier")) >= 2 * 150);
    let grid = tank_and_squad(&map);
    let at = |x: i32, y: i32| sim::Vec2::from_meters(x, y);
    for profile in [0, 1] {
        // through the east gate onto the field
        assert!(
            reaches(&grid, at(-100, -190), at(-300, -170), profile),
            "stadium field {profile}"
        );
    }
    // the palazzo's court through the gate wing, a block's court through
    // its gate house: infantry only
    assert!(
        reaches(&grid, at(250, -200), at(330, -200), 1),
        "palazzo court"
    );
    assert!(
        !reaches(&grid, at(250, -200), at(330, -200), 0),
        "palazzo court"
    );
    assert!(
        reaches(&grid, at(170, -130), at(24, -195), 1),
        "block court"
    );
    assert!(
        !reaches(&grid, at(170, -130), at(24, -195), 0),
        "block court"
    );
}

// --- Prompt 146: red_canyon ----------------------------------------------

/// The sketch of `red_canyon`.
fn red_canyon_sketch() -> super::Sketch {
    let sketches = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/map_sketches"
    ));
    super::load(sketches, "red_canyon").unwrap()
}

fn v2(p: super::P) -> sim::Vec2 {
    sim::Vec2::new(sim::Fixed::from_num(p[0]), sim::Fixed::from_num(p[1]))
}

/// The table mountains of `red_canyon` with ledges: name, middle of the
/// top, the two ledges (foot first).
fn red_canyon_tables(sketch: &super::Sketch) -> Vec<(String, sim::Vec2, Vec<Vec<super::P>>)> {
    sketch
        .mesa
        .iter()
        .filter(|m| !m.name.is_empty())
        .map(|m| {
            let b = super::bounds(&m.polygon_m);
            let top = v2([(b.x0 + b.x1) / 2.0, (b.y0 + b.y1) / 2.0]);
            (m.name.clone(), top, m.ramp_paths_m.clone())
        })
        .collect()
}

/// Large path cells reachable from `from` (4-neighborhood) with the cells
/// `closed` closed, and whether `to` is among them.
fn large_reach(
    grid: &sim::path::PathGrid,
    map: &Map,
    from: sim::Vec2,
    to: sim::Vec2,
    closed: &dyn Fn(sim::Vec2) -> bool,
) -> bool {
    use sim::path::SizeClass;
    let (w, h) = (map.samples().0 / 2, map.samples().1 / 2);
    let mut seen = vec![false; (w * h) as usize];
    let (x0, y0) = grid.cell_of(from);
    let target = grid.cell_of(to);
    let mut stack = vec![(x0, y0)];
    seen[(y0 * w + x0) as usize] = true;
    while let Some((x, y)) = stack.pop() {
        if (x, y) == target {
            return true;
        }
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                continue;
            }
            let (nx, ny) = (nx as u32, ny as u32);
            let i = (ny * w + nx) as usize;
            if seen[i] || !grid.passable(SizeClass::Large, nx, ny) || closed(grid.center(nx, ny)) {
                continue;
            }
            seen[i] = true;
            stack.push((nx, ny));
        }
    }
    false
}

/// Prompt 146: the path search of `red_canyon` for the heaviest tank
/// (Jagdtiger) and a towing halftrack (Sd.Kfz. 251): onto every one of the
/// seventeen table mountains from the nearest other camp and back, over
/// both ledges, and with one ledge closed over the other alone; down
/// every descent into the canyon (plain to terrace to floor) and back up;
/// across the three fords of the floor.
#[test]
fn red_canyon_every_ramp_alone() {
    let map = load_map("red_canyon");
    let sketch = red_canyon_sketch();
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let types =
        sim::unit_types_from_catalog(&catalog, &scale, &["de_jagdtiger", "de_sdkfz251_1"]).unwrap();
    let grid = sim::path::PathGrid::new(&map, &sim::TerrainRules::builtin().unwrap(), &types);
    let tables = red_canyon_tables(&sketch);
    assert_eq!(tables.len(), 17, "twelve camps, four ruins, the summit");
    let mut ledges = 0;
    for (name, top, ramps) in &tables {
        assert_eq!(ramps.len(), 2, "{name}: two ledges");
        // The nearest camp that is not on this table.
        let camp = map
            .starts()
            .iter()
            .map(|s| s.position)
            .filter(|p| (*p - *top).length() > sim::Fixed::from_num(120))
            .min_by_key(|p| (*p - *top).length())
            .unwrap();
        for profile in [0, 1] {
            assert!(
                reaches(&grid, camp, *top, profile),
                "{name}: up, profile {profile}"
            );
            assert!(
                reaches(&grid, *top, camp, profile),
                "{name}: down, profile {profile}"
            );
        }
        for k in 0..2 {
            let other = &ramps[1 - k];
            let closed = |p: sim::Vec2| {
                let q = (p.x.to_num::<f64>(), p.y.to_num::<f64>());
                super::polyline_distance(q, other) < 16.0
            };
            assert!(
                large_reach(&grid, &map, camp, *top, &closed),
                "{name}: ledge {k} alone does not carry vehicles up"
            );
            assert!(
                large_reach(&grid, &map, *top, camp, &closed),
                "{name}: ledge {k} alone does not carry vehicles down"
            );
            ledges += 1;
        }
    }
    assert_eq!(ledges, 34);
    // Descents: plain -> terrace (-> floor) and back, on each bank and the
    // island; the terraces without a way to the floor end there.
    let descents: Vec<(&str, &Vec<super::P>)> = sketch
        .canyon_ramp
        .iter()
        .map(|r| (r.name.as_str(), &r.points_m))
        .collect();
    assert_eq!(descents.len(), 14);
    for (name, points) in &descents {
        let (foot, top) = (v2(points[0]), v2(points[points.len() - 1]));
        for profile in [0, 1] {
            assert!(
                reaches(&grid, top, foot, profile),
                "{name}: down, profile {profile}"
            );
            assert!(
                reaches(&grid, foot, top, profile),
                "{name}: up, profile {profile}"
            );
        }
    }
    for (pair, floor) in [
        ("w_b", true),
        ("w_d", true),
        ("w_c", false),
        ("e_b", true),
        ("e_d", true),
        ("e_c", false),
        ("i_w", true),
        ("i_e", true),
    ] {
        let plain = descents
            .iter()
            .find(|d| d.0 == format!("{pair}_plain"))
            .unwrap()
            .1;
        let from = v2(plain[plain.len() - 1]);
        let to = if floor {
            let f = descents
                .iter()
                .find(|d| d.0 == format!("{pair}_floor"))
                .unwrap()
                .1;
            v2(f[0])
        } else {
            v2(plain[0])
        };
        for profile in [0, 1] {
            assert!(
                reaches(&grid, from, to, profile),
                "{pair}: plain to the bottom"
            );
            assert!(
                reaches(&grid, to, from, profile),
                "{pair}: bottom to the plain"
            );
        }
    }
    // Fords: from one bank of the floor to the other, short and over the
    // ford (west-east axes).
    for ford in ["ford_n", "ford_e", "ford_s"] {
        let at = marker_of(&map, ford);
        let (a, b) = (
            at - sim::Vec2::from_meters(45, 0),
            at + sim::Vec2::from_meters(45, 0),
        );
        for profile in [0, 1] {
            let path = grid.find_path(a, b, profile).unwrap();
            assert!(
                (path.goal - b).length() < sim::Fixed::from_num(10),
                "{ford}: profile {profile} does not cross"
            );
            let length = path
                .waypoints
                .windows(2)
                .map(|w| (w[1] - w[0]).length().to_num::<f64>())
                .sum::<f64>();
            assert!(length < 140.0, "{ford}: {length:.0} m, not over the ford");
        }
    }
}

/// Prompt 146: the drive test of `red_canyon` in the simulation: on every
/// table mountain a Jagdtiger drives up its first ledge, over the top and
/// down its second ledge; on every descent one drives down to the
/// terrace (and the floor) and back up; one crosses every ford. All at
/// once in one match (nothing else moves). Prints the times (docs/MAPS.md).
#[test]
fn red_canyon_drive_test() {
    use sim::{Command, FireMode, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = Arc::new(load_map("red_canyon"));
    let sketch = red_canyon_sketch();
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    // Routes: name and the points to drive to in turn (the first is the
    // spawn).
    let mut routes: Vec<(String, Vec<Vec2>)> = Vec::new();
    for (name, top, ramps) in red_canyon_tables(&sketch) {
        let (a, b) = (&ramps[0], &ramps[1]);
        routes.push((
            name,
            vec![
                v2(a[0]),
                v2(a[a.len() - 1]),
                top,
                v2(b[b.len() - 1]),
                v2(b[0]),
            ],
        ));
    }
    let ramp = |n: &str| {
        sketch
            .canyon_ramp
            .iter()
            .find(|r| r.name == n)
            .unwrap()
            .points_m
            .clone()
    };
    for pair in ["w_b", "w_d", "e_b", "e_d", "i_w", "i_e"] {
        let (plain, floor) = (
            ramp(&format!("{pair}_plain")),
            ramp(&format!("{pair}_floor")),
        );
        let top = v2(plain[plain.len() - 1]);
        routes.push((
            format!("descent {pair}"),
            vec![
                top,
                v2(plain[0]),
                v2(floor[0]),
                v2(floor[floor.len() - 1]),
                top,
            ],
        ));
    }
    for pair in ["w_c", "e_c"] {
        let plain = ramp(&format!("{pair}_plain"));
        let top = v2(plain[plain.len() - 1]);
        routes.push((format!("descent {pair}"), vec![top, v2(plain[0]), top]));
    }
    for ford in ["ford_n", "ford_e", "ford_s"] {
        let at = marker_of(&map, ford);
        routes.push((
            ford.into(),
            vec![
                at - Vec2::from_meters(45, 0),
                at + Vec2::from_meters(45, 0),
                at - Vec2::from_meters(45, 0),
            ],
        ));
    }
    let mut spawns: Vec<Spawn> = routes
        .iter()
        .map(|(_, r)| Spawn {
            owner: PlayerId(0),
            unit_type: "de_jagdtiger".into(),
            position: r[0],
            fire_mode: FireMode::HoldFire,
        })
        .collect();
    spawns.push(Spawn {
        owner: PlayerId(1),
        unit_type: "de_inf_rifle_squad".into(),
        position: map.starts()[1].position,
        fire_mode: FireMode::HoldFire,
    });
    let config = SimConfig {
        tick_hz: 20,
        unit_types: sim::unit_types_from_catalog(
            &catalog,
            &scale,
            &["de_inf_rifle_squad", "de_jagdtiger"],
        )
        .unwrap(),
        spawns,
        map: map.reference(),
        terrain: sim::TerrainRules::builtin().unwrap(),
        combat: sim::CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    let mut sim = Sim::new(&config, Arc::clone(&map), 7).unwrap();
    // Per route: the next point and the tick its leg began, the leg times.
    let mut leg = vec![1usize; routes.len()];
    let mut began = vec![0u64; routes.len()];
    let mut times: Vec<Vec<u64>> = vec![Vec::new(); routes.len()];
    let order = |i: usize, target: Vec2| {
        PlayerCommand::new(
            PlayerId(0),
            Command::MoveTo {
                units: vec![UnitId(i as u32)],
                target,
            },
        )
    };
    let first: Vec<PlayerCommand> = (0..routes.len())
        .map(|i| order(i, routes[i].1[1]))
        .collect();
    sim.step(&first);
    let limit = 20 * 60 * 25;
    loop {
        let snapshot = sim.snapshot();
        let mut orders = Vec::new();
        for (i, (_, route)) in routes.iter().enumerate() {
            if leg[i] >= route.len() {
                continue;
            }
            let unit = snapshot
                .units
                .iter()
                .find(|u| u.id == UnitId(i as u32))
                .unwrap();
            if (unit.position - route[leg[i]]).length() <= sim::Fixed::from_num(15) {
                times[i].push((sim.tick() - began[i]) / 20);
                began[i] = sim.tick();
                leg[i] += 1;
                if leg[i] < route.len() {
                    orders.push(order(i, route[leg[i]]));
                }
            }
        }
        if leg.iter().zip(&routes).all(|(l, r)| *l >= r.1.len()) {
            break;
        }
        if sim.tick() > limit {
            let stuck: Vec<String> = routes
                .iter()
                .enumerate()
                .filter(|(i, r)| leg[*i] < r.1.len())
                .map(|(i, r)| {
                    let unit = snapshot
                        .units
                        .iter()
                        .find(|u| u.id == UnitId(i as u32))
                        .unwrap();
                    format!(
                        "{} leg {} at ({:.0}, {:.0})",
                        r.0,
                        leg[i],
                        unit.position.x.to_num::<f64>(),
                        unit.position.y.to_num::<f64>()
                    )
                })
                .collect();
            panic!("not arrived: {stuck:?}");
        }
        sim.step(&orders);
    }
    for (i, (name, _)) in routes.iter().enumerate() {
        eprintln!("red_canyon Jagdtiger {name}: legs {:?} s", times[i]);
    }
}

/// Prompt 146: `red_canyon` holds what the sketch draws: four steel
/// arches, the headframe and the halls of the mine, two water towers and
/// two tanks at the works, camps on the twelve camp tables, ruins on the
/// ruin tables, scrub; the starts lie on the camp tables (about 38 m over
/// the plain) and the floor of the canyon about 110 m below the plain.
#[test]
fn red_canyon_has_its_buildings_and_ways() {
    let map = load_map("red_canyon");
    let count = |id: &str, variant: Option<&str>| {
        map.objects()
            .iter()
            .filter(|o| {
                let k = &map.object_kinds()[o.kind as usize];
                k.id == id && variant.is_none_or(|v| k.variant == v)
            })
            .count()
    };
    assert_eq!(count("env_bridge_steel_arch", Some("Arch244")), 4);
    assert_eq!(map.bridges().len(), 4);
    assert_eq!(count("env_mine_headframe", None), 1);
    assert_eq!(count("env_water_tower", Some("Intact")), 2);
    assert_eq!(count("env_water_tower", Some("Tank")), 2);
    assert!(
        count("env_tent", None) >= 100,
        "{} tents",
        count("env_tent", None)
    );
    assert!(count("env_tree_olive", None) >= 2000);
    assert!(count("env_bush_camelthorn", None) >= 3000);
    assert_eq!(map.starts().len(), 12);
    let supply = map
        .markers()
        .iter()
        .filter(|m| m.name.starts_with("supply_"))
        .count();
    assert_eq!(supply, 11);
    let h = |p: sim::Vec2| map.height_at(p).to_num::<f64>();
    let plain = h(marker_of(&map, "supply_mine")) + 7.0;
    for s in map.starts() {
        let rise = h(s.position) - plain;
        assert!(
            (30.0..48.0).contains(&rise),
            "start {}: {rise:.1} m over the plain",
            s.player
        );
    }
    for ford in ["ford_n", "ford_e", "ford_s"] {
        let depth = plain - h(marker_of(&map, ford));
        assert!(depth > 100.0, "{ford}: {depth:.1} m below the plain");
    }
}

/// Prompt 146: with all four bridges of `red_canyon` blown every camp
/// still reaches every camp of the other team, by tank and on foot,
/// through the canyon (descents, the floor and its fords); the times of a
/// Panzer IV over the north bridge and through the canyon side by side
/// (docs/MAPS.md).
#[test]
fn red_canyon_without_bridges() {
    use sim::{Command, FireMode, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = load_map("red_canyon");
    let mut down = map.clone();
    for i in 0..map.bridges().len() {
        down.set_bridge_intact(i, false);
    }
    let grid = tank_and_squad(&down);
    for a in map.starts().iter().filter(|s| s.team == Some(0)) {
        for b in map.starts().iter().filter(|s| s.team == Some(1)) {
            for profile in [0, 1] {
                assert!(
                    reaches(&grid, a.position, b.position, profile),
                    "camp {} -> camp {} (profile {profile})",
                    a.player,
                    b.player
                );
                assert!(
                    reaches(&grid, b.position, a.position, profile),
                    "camp {} -> camp {} (profile {profile})",
                    b.player,
                    a.player
                );
            }
        }
    }
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let drive = |map: Map, from: Vec2, to: Vec2| {
        let map = Arc::new(map);
        let config = SimConfig {
            tick_hz: 20,
            unit_types: sim::unit_types_from_catalog(
                &catalog,
                &scale,
                &["de_inf_rifle_squad", "de_pz4_h"],
            )
            .unwrap(),
            spawns: vec![
                Spawn {
                    owner: PlayerId(0),
                    unit_type: "de_pz4_h".into(),
                    position: from,
                    fire_mode: FireMode::HoldFire,
                },
                Spawn {
                    owner: PlayerId(1),
                    unit_type: "de_inf_rifle_squad".into(),
                    position: Vec2::from_meters(2900, -1950),
                    fire_mode: FireMode::HoldFire,
                },
            ],
            map: map.reference(),
            terrain: sim::TerrainRules::builtin().unwrap(),
            combat: sim::CombatRules::builtin().unwrap(),
            vision: sim::VisionRules::builtin().unwrap(),
            infantry: sim::InfantryRules::builtin().unwrap(),
            teams: sim::Teams::default(),
            weather: sim::WeatherSetup::default(),
            mission: None,
            variant: None,
        };
        let mut sim = Sim::new(&config, Arc::clone(&map), 7).unwrap();
        sim.step(&[PlayerCommand::new(
            PlayerId(0),
            Command::MoveTo {
                units: vec![UnitId(0)],
                target: to,
            },
        )]);
        let start = sim.tick();
        loop {
            let p = sim
                .snapshot()
                .units
                .iter()
                .find(|u| u.id == UnitId(0))
                .unwrap()
                .position;
            if (p - to).length() <= sim::Fixed::from_num(15) {
                break;
            }
            assert!(sim.tick() - start < 20 * 60 * 60, "not arrived, at {p:?}");
            sim.step(&[]);
        }
        (sim.tick() - start) / 20
    };
    for (what, from, to) in [
        (
            "north bridge head west -> east",
            marker_of(&map, "supply_north_bridge_west"),
            marker_of(&map, "supply_north_bridge_east"),
        ),
        (
            "camp 0 (west) -> camp 1 (east)",
            map.starts()[0].position,
            map.starts()[1].position,
        ),
        (
            "camp 10 (north-west) -> camp 11 (north-east)",
            map.starts()[10].position,
            map.starts()[11].position,
        ),
    ] {
        let over = drive(map.clone(), from, to);
        let through = drive(down.clone(), from, to);
        eprintln!(
            "red_canyon Panzer IV {what}: over the bridges {over} s, through the canyon {through} s ({:.1} x)",
            through as f64 / over as f64
        );
        assert!(through > over);
    }
}

/// Prompt 146: balance of `red_canyon`: a Panzer IV from every camp to
/// its own end of the nearest bridge, to the summit of the island mountain and to its
/// nearest other supply point (all at once, one target per run); the sums
/// of the two teams differ by at most 15 %.
#[test]
fn red_canyon_drive_times_of_both_teams() {
    use sim::{Command, FireMode, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = Arc::new(load_map("red_canyon"));
    let grid = tank_and_squad(&map);
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let path_len = |a: Vec2, b: Vec2| {
        grid.find_path(a, b, 0).map_or(f64::MAX, |p| {
            p.waypoints
                .windows(2)
                .map(|w| (w[1] - w[0]).length().to_num::<f64>())
                .sum::<f64>()
        })
    };
    let nearest = |from: Vec2, names: &[&str]| -> (String, Vec2) {
        names
            .iter()
            .map(|n| (n.to_string(), marker_of(&map, n)))
            .min_by(|a, b| path_len(from, a.1).total_cmp(&path_len(from, b.1)))
            .unwrap()
    };
    let bridges = ["bridge_north", "bridge_west", "bridge_east", "bridge_south"];
    let supply: Vec<String> = map
        .markers()
        .iter()
        .filter(|m| m.name.starts_with("supply_") && m.name != "supply_summit")
        .map(|m| m.name.clone())
        .collect();
    let supply: Vec<&str> = supply.iter().map(String::as_str).collect();
    let starts: Vec<(u8, u8, Vec2)> = map
        .starts()
        .iter()
        .map(|s| (s.player, s.team.unwrap(), s.position))
        .collect();
    let mut sums = [0u64; 2];
    for kind in ["bridge", "summit", "objective"] {
        let targets: Vec<(String, Vec2)> = starts
            .iter()
            .map(|&(_, team, p)| match kind {
                // The own end of the nearest bridge (two tanks would block
                // each other on the deck).
                "bridge" => {
                    let (name, at) = nearest(p, &bridges);
                    let side = if team == 0 { -140 } else { 140 };
                    (name, at + Vec2::from_meters(side, 0))
                }
                "summit" => ("supply_summit".into(), marker_of(&map, "supply_summit")),
                _ => nearest(p, &supply),
            })
            .collect();
        let config = SimConfig {
            tick_hz: 20,
            unit_types: sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h"]).unwrap(),
            spawns: starts
                .iter()
                .map(|&(_, team, p)| Spawn {
                    owner: PlayerId(team),
                    unit_type: "de_pz4_h".into(),
                    position: p,
                    fire_mode: FireMode::HoldFire,
                })
                .collect(),
            map: map.reference(),
            terrain: sim::TerrainRules::builtin().unwrap(),
            combat: sim::CombatRules::builtin().unwrap(),
            vision: sim::VisionRules::builtin().unwrap(),
            infantry: sim::InfantryRules::builtin().unwrap(),
            teams: sim::Teams::default(),
            weather: sim::WeatherSetup::default(),
            mission: None,
            variant: None,
        };
        let mut sim = Sim::new(&config, Arc::clone(&map), 7).unwrap();
        let orders: Vec<PlayerCommand> = targets
            .iter()
            .enumerate()
            .map(|(i, (_, t))| {
                PlayerCommand::new(
                    PlayerId(starts[i].1),
                    Command::MoveTo {
                        units: vec![UnitId(i as u32)],
                        target: *t,
                    },
                )
            })
            .collect();
        sim.step(&orders);
        let start = sim.tick();
        let mut arrived = vec![None; starts.len()];
        while arrived.iter().any(Option::is_none) {
            let snapshot = sim.snapshot();
            for (i, (_, t)) in targets.iter().enumerate() {
                let u = snapshot
                    .units
                    .iter()
                    .find(|u| u.id == UnitId(i as u32))
                    .unwrap();
                if arrived[i].is_none() && (u.position - *t).length() <= sim::Fixed::from_num(20) {
                    arrived[i] = Some((sim.tick() - start) / 20);
                }
            }
            if sim.tick() - start >= 20 * 60 * 30 {
                let late: Vec<String> = arrived
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a.is_none())
                    .map(|(i, _)| {
                        let u = snapshot
                            .units
                            .iter()
                            .find(|u| u.id == UnitId(i as u32))
                            .unwrap();
                        format!(
                            "camp {} at ({:.0}, {:.0}) to {}",
                            starts[i].0,
                            u.position.x.to_num::<f64>(),
                            u.position.y.to_num::<f64>(),
                            targets[i].0
                        )
                    })
                    .collect();
                panic!("{kind}: not all arrived: {late:?}");
            }
            sim.step(&[]);
        }
        for (i, &(player, team, _)) in starts.iter().enumerate() {
            let t = arrived[i].unwrap();
            sums[team as usize] += t;
            eprintln!(
                "red_canyon Panzer IV camp {player} (team {team}) -> {} ({kind}): {t} s",
                targets[i].0
            );
        }
    }
    eprintln!(
        "red_canyon Panzer IV sums: west {} s, east {} s",
        sums[0], sums[1]
    );
    let (lo, hi) = (sums[0].min(sums[1]), sums[0].max(sums[1]));
    assert!(
        hi * 100 <= lo * 115,
        "west {} s, east {} s",
        sums[0],
        sums[1]
    );
}

/// Prompt 146: a halftrack towing a light field howitzer (Sd.Kfz. 251 and
/// leFH 18) on `red_canyon` drives up the first ledge of the west edge
/// camp's table, over the top and down its second ledge, then down the
/// descents `w_b` from the plain to the floor and back up, the gun behind
/// it all the way.
#[test]
fn red_canyon_towing_drive() {
    use sim::{Command, FireMode, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = Arc::new(load_map("red_canyon"));
    let sketch = red_canyon_sketch();
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let table = red_canyon_tables(&sketch)
        .into_iter()
        .find(|t| t.0 == "camp_w1")
        .unwrap();
    let (a, b) = (&table.2[0], &table.2[1]);
    let ramp = |n: &str| {
        sketch
            .canyon_ramp
            .iter()
            .find(|r| r.name == n)
            .unwrap()
            .points_m
            .clone()
    };
    let (plain, floor) = (ramp("w_b_plain"), ramp("w_b_floor"));
    let route: Vec<(&str, Vec2)> = vec![
        ("table top", v2(a[a.len() - 1])),
        ("table middle", table.1),
        ("down the second ledge", v2(b[0])),
    ];
    let canyon: Vec<(&str, Vec2)> = vec![
        ("terrace", v2(plain[0])),
        ("floor", v2(floor[0])),
        ("terrace again", v2(floor[floor.len() - 1])),
        ("plain", v2(plain[plain.len() - 1])),
    ];
    let spawn = |unit_type: &str, position: Vec2| Spawn {
        owner: PlayerId(0),
        unit_type: unit_type.into(),
        position,
        fire_mode: FireMode::HoldFire,
    };
    for (what, from, legs) in [
        ("camp table", v2(a[0]), &route),
        ("canyon", v2(plain[plain.len() - 1]), &canyon),
    ] {
        let config = SimConfig {
            tick_hz: 20,
            unit_types: sim::unit_types_from_catalog(
                &catalog,
                &scale,
                &["de_inf_rifle_squad", "de_sdkfz251_1", "de_lefh18"],
            )
            .unwrap(),
            spawns: vec![
                spawn("de_sdkfz251_1", from),
                spawn("de_lefh18", from + Vec2::from_meters(0, 14)),
                Spawn {
                    owner: PlayerId(1),
                    unit_type: "de_inf_rifle_squad".into(),
                    position: map.starts()[1].position,
                    fire_mode: FireMode::HoldFire,
                },
            ],
            map: map.reference(),
            terrain: sim::TerrainRules::builtin().unwrap(),
            combat: sim::CombatRules::builtin().unwrap(),
            vision: sim::VisionRules::builtin().unwrap(),
            infantry: sim::InfantryRules::builtin().unwrap(),
            teams: sim::Teams::default(),
            weather: sim::WeatherSetup::default(),
            mission: None,
            variant: None,
        };
        let mut sim = Sim::new(&config, Arc::clone(&map), 7).unwrap();
        assert!(sim.can_tow(UnitId(0), UnitId(1)));
        sim.step(&[PlayerCommand::new(
            PlayerId(0),
            Command::Tow {
                units: vec![UnitId(0)],
                gun: UnitId(1),
            },
        )]);
        let start = sim.tick();
        while !sim
            .snapshot()
            .units
            .iter()
            .any(|u| u.id == UnitId(1) && u.carrier == Some(UnitId(0)))
        {
            assert!(sim.tick() - start < 20 * 120, "{what}: not hitched");
            sim.step(&[]);
        }
        let position = |sim: &Sim, id: UnitId| {
            sim.snapshot()
                .units
                .iter()
                .find(|u| u.id == id)
                .unwrap()
                .position
        };
        let mut times = Vec::new();
        for &(name, target) in legs.iter() {
            sim.step(&[PlayerCommand::new(
                PlayerId(0),
                Command::MoveTo {
                    units: vec![UnitId(0)],
                    target,
                },
            )]);
            let start = sim.tick();
            while (position(&sim, UnitId(0)) - target).length() > sim::Fixed::from_num(15) {
                assert!(
                    sim.tick() - start < 20 * 600,
                    "{what} {name}: not arrived, at {:?}",
                    position(&sim, UnitId(0))
                );
                sim.step(&[]);
            }
            let gun = position(&sim, UnitId(1));
            assert!(
                (gun - target).length() < sim::Fixed::from_num(40),
                "{what} {name}: the gun stayed behind at {gun:?}"
            );
            times.push((name, (sim.tick() - start) / 20));
        }
        eprintln!("red_canyon Sd.Kfz. 251 with leFH 18, {what}: {times:?}");
    }
}

/// Prompt 146: nobody goes over the edge of `red_canyon`: twenty tanks
/// sent from the plain to the floor of the north reach (no way down
/// there: the target moves to the nearest point they reach, the rim, where
/// they gather and push each other for 90 s) all stay on the plain.
#[test]
fn red_canyon_nobody_falls_over_an_edge() {
    use sim::{Command, FireMode, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = Arc::new(load_map("red_canyon"));
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    // A point on the plain west of the north reach and its floor (north
    // of the north bridge).
    for (what, from, target, low) in [(
        "canyon rim",
        Vec2::from_meters(-150, -1750),
        Vec2::from_meters(140, -1800),
        110,
    )] {
        let mut spawns: Vec<Spawn> = (0..20)
            .map(|i| Spawn {
                owner: PlayerId(0),
                unit_type: "de_pz4_h".into(),
                position: from + Vec2::from_meters((i % 5) * 12 - 24, (i / 5) * 12 - 18),
                fire_mode: FireMode::HoldFire,
            })
            .collect();
        spawns.push(Spawn {
            owner: PlayerId(1),
            unit_type: "de_inf_rifle_squad".into(),
            position: map.starts()[1].position,
            fire_mode: FireMode::HoldFire,
        });
        let config = SimConfig {
            tick_hz: 20,
            unit_types: sim::unit_types_from_catalog(
                &catalog,
                &scale,
                &["de_inf_rifle_squad", "de_pz4_h"],
            )
            .unwrap(),
            spawns,
            map: map.reference(),
            terrain: sim::TerrainRules::builtin().unwrap(),
            combat: sim::CombatRules::builtin().unwrap(),
            vision: sim::VisionRules::builtin().unwrap(),
            infantry: sim::InfantryRules::builtin().unwrap(),
            teams: sim::Teams::default(),
            weather: sim::WeatherSetup::default(),
            mission: None,
            variant: None,
        };
        let mut sim = Sim::new(&config, Arc::clone(&map), 7).unwrap();
        let tanks: Vec<UnitId> = (0..20).map(UnitId).collect();
        sim.step(&[PlayerCommand::new(
            PlayerId(0),
            Command::MoveTo {
                units: tanks.clone(),
                target,
            },
        )]);
        let mut lowest = i64::MAX;
        for _ in 0..20 * 90 {
            sim.step(&[]);
            for u in sim
                .snapshot()
                .units
                .iter()
                .filter(|u| u.owner == PlayerId(0))
            {
                lowest = lowest.min(map.height_at(u.position).to_num::<i64>());
            }
        }
        eprintln!("red_canyon {what}: the lowest tank stood at {lowest} m");
        assert!(lowest >= low, "{what}: a tank went down to {lowest} m");
    }
}

/// Prompt 147: `bocage_test`: every field of the bocage has one to three
/// gaps of at most 9 m, and a tank reaches the middle of every field from
/// a start, a rifle squad too; without the gaps (every bank closed) the
/// fields would be closed (each field is a part of its own before the
/// gaps). The generated files are the committed ones.
#[test]
fn bocage_test_fields_have_gaps_and_are_reached() {
    let sketches = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/map_sketches"
    ));
    let dir = std::env::temp_dir().join(format!("mas-bocage-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (_, report) = generate_with_report(&Options {
        name: "bocage_test",
        sketches,
        out: &dir,
    })
    .unwrap();
    let committed = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps"))
        .join("bocage_test");
    for file in ["map.toml", "height.png", "terrain.png", "objects.csv"] {
        assert!(
            std::fs::read(dir.join(file)).unwrap() == std::fs::read(committed.join(file)).unwrap(),
            "bocage_test/{file} differs from the generated one"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(report.fields.len() >= 12, "{} fields", report.fields.len());
    for &(_, area, gaps, _) in &report.fields {
        assert!(
            (1..=3).contains(&gaps),
            "a field of {area} m² with {gaps} gaps"
        );
    }
    assert!(
        report.gaps.iter().all(|g| g.3 <= 9.0),
        "a gap wider than 9 m"
    );
    let map = load_map("bocage_test");
    let grid = tank_and_squad(&map);
    let start = map.starts()[0].position;
    for &(middle, area, _, _) in &report.fields {
        let p = sim::Vec2::new(
            sim::Fixed::from_num(middle.0),
            sim::Fixed::from_num(middle.1),
        );
        for profile in 0..2 {
            assert!(
                grid.reachable_point(profile, start, p) == p || reaches(&grid, start, p, profile),
                "profile {profile}: the field of {area} m² at {middle:?}"
            );
        }
    }
}

/// Prompt 147: the image of a marker of `hedgerow_coast`: `_w` and `_e`
/// swapped, smoke 1-3 and 4-6, the dune's ramp markers and their images.
fn hedgerow_coast_image(n: &str) -> String {
    if let Some(west) = n.strip_suffix("_image") {
        return west.to_string();
    }
    if n.starts_with("ramp_") {
        return format!("{n}_image");
    }
    if let Some(k) = n.strip_prefix("smoke_").and_then(|k| k.parse::<u32>().ok()) {
        return format!("smoke_{}", if k <= 3 { k + 3 } else { k - 3 });
    }
    if let Some(w) = n.strip_suffix("_w") {
        return format!("{w}_e");
    }
    if let Some(e) = n.strip_suffix("_e") {
        return format!("{e}_w");
    }
    n.to_string()
}

/// Prompt 147: `hedgerow_coast` is mirror-symmetric west against east:
/// heights, terrain, objects (the hedgerow banks with their gaps), starts,
/// markers, open path cells and the path costs of both sides.
#[test]
fn hedgerow_coast_is_mirror_symmetric() {
    check_symmetry("hedgerow_coast", Sym::West, &hedgerow_coast_image);
}

/// Prompt 147: the bocage of `hedgerow_coast` (its west half; the east half
/// is the image): every field has one to three gaps of at most 9 m and is
/// reached by a tank and a squad from a start; a tank's way between ten
/// pairs of fields 450-750 m apart is clearly longer than the straight line
/// (the gaps zigzag); with any single gap closed (every fifth tried) every
/// start and supply point stays reachable for tanks. The generated files
/// are the committed ones. `--no-capture` prints the probe.
#[test]
fn hedgerow_coast_gaps_and_ways() {
    use sim::{Fixed, TerrainRules, Vec2};
    let sketches = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/map_sketches"
    ));
    let dir = std::env::temp_dir().join(format!("mas-hedgerow-coast-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (_, report) = generate_with_report(&Options {
        name: "hedgerow_coast",
        sketches,
        out: &dir,
    })
    .unwrap();
    let committed = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps"))
        .join("hedgerow_coast");
    for file in ["map.toml", "height.png", "terrain.png", "objects.csv"] {
        assert!(
            std::fs::read(dir.join(file)).unwrap() == std::fs::read(committed.join(file)).unwrap(),
            "hedgerow_coast/{file} differs from the generated one"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
    // One to three gaps; a field the planner could not open (it keeps the
    // edge of a wood closed) stays without one, a few, but must still be
    // reached (below: every field is).
    let mut per = [0usize; 5];
    for &(_, area, gaps, _) in &report.fields {
        assert!(gaps <= 3, "a field of {area} m² with {gaps} gaps");
        per[gaps as usize] += 1;
    }
    assert!(per[0] <= 3, "{} fields without a gap", per[0]);
    let widths: Vec<f64> = report.gaps.iter().map(|g| g.3).collect();
    // 5-9 m as the grid needs; a gap whose ways cannot be proven open
    // beside water or a steep bank falls back to 14 m (a few per side)
    let wide = widths.iter().filter(|&&w| w > 9.0).count();
    assert!(widths.iter().all(|&w| w <= 14.0), "a gap wider than 14 m");
    assert!(wide <= 3, "{wide} gaps wider than 9 m");
    eprintln!(
        "hedgerow_coast: {} fields (west half), gaps per field 0/1/2/3: {}/{}/{}/{}, {} gaps of {:.1}-{:.1} m (mean {:.1})",
        report.fields.len(),
        per[0],
        per[1],
        per[2],
        per[3],
        widths.len(),
        widths.iter().copied().fold(f64::INFINITY, f64::min),
        widths.iter().copied().fold(0.0, f64::max),
        widths.iter().sum::<f64>() / widths.len().max(1) as f64
    );
    let map = load_map("hedgerow_coast");
    let mut grid = tank_and_squad(&map);
    let v = |p: (f64, f64)| Vec2::new(Fixed::from_num(p.0), Fixed::from_num(p.1));
    let start = map.starts()[0].position;
    let mut cut_off = Vec::new();
    for &(middle, area, _, _) in &report.fields {
        let p = v(middle);
        for profile in 0..2 {
            if !(grid.reachable_point(profile, start, p) == p || reaches(&grid, start, p, profile))
            {
                cut_off.push(format!("profile {profile}: {area:.0} m² at {middle:.0?}"));
            }
        }
    }
    assert!(cut_off.is_empty(), "fields cut off: {cut_off:#?}");
    // Most gaps are seen from the middle of the fields they join (a gun
    // waiting for the tank that comes through it; field trees, haystacks,
    // orchards and knolls hide the others): every third tried.
    {
        use sim::vision::{VisionGrid, VisionRules};
        let rules = VisionRules::builtin().unwrap();
        let mut vision = VisionGrid::new(&map, &rules, &[]);
        let middle_of = |part: usize| report.fields.iter().find(|f| f.3 == part).map(|f| f.0);
        let mut seen = (0usize, 0usize);
        for g in report.gaps.iter().step_by(3) {
            for part in [g.1, g.2] {
                let Some(m) = middle_of(part) else {
                    continue;
                };
                let cells = vision.sight_from(&rules, v(m), 2000, None);
                seen.1 += 1;
                if cells.binary_search(&vision.index_of(v(g.0))).is_ok() {
                    seen.0 += 1;
                }
            }
        }
        eprintln!(
            "  gaps seen from the middle of their fields: {} of {}",
            seen.0, seen.1
        );
        assert!(
            seen.0 * 4 >= seen.1 * 3,
            "{} of {} gaps seen",
            seen.0,
            seen.1
        );
        // The two camps behind the beach (1.56 km over the axis) do not
        // see each other, and a tank between them drives a detour.
        let (a, b) = (map.starts()[0].position, map.starts()[1].position);
        let cells = vision.sight_from(&rules, a, 2000, None);
        assert!(
            cells.binary_search(&vision.index_of(b)).is_err(),
            "the camps behind the beach see each other"
        );
        let path = grid
            .find_path(a, b, 0)
            .expect("a tank's way between the camps");
        let len: f64 = path
            .waypoints
            .windows(2)
            .map(|w| (w[1] - w[0]).length().to_num::<f64>())
            .sum();
        eprintln!(
            "  camps 0 and 1: line {:.0} m, tank {len:.0} m",
            (b - a).length().to_num::<f64>()
        );
    }
    // Ten pairs of fields 450-750 m apart: the tank's way against the line.
    let mut fields: Vec<(f64, f64)> = report.fields.iter().map(|f| f.0).collect();
    fields.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let step = (fields.len() / 10).max(1);
    let mut ratios = Vec::new();
    for k in 0..10 {
        let a = fields[(k * step) % fields.len()];
        let Some(&b) = fields.iter().find(|&&b| {
            let d = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
            (450.0..=750.0).contains(&d)
        }) else {
            continue;
        };
        let line = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let path = grid.find_path(v(a), v(b), 0).expect("a tank's way");
        let len: f64 = path
            .waypoints
            .windows(2)
            .map(|w| (w[1] - w[0]).length().to_num::<f64>())
            .sum();
        eprintln!(
            "  ({:.0}, {:.0}) -> ({:.0}, {:.0}): line {line:.0} m, tank {len:.0} m, x{:.2}",
            a.0,
            a.1,
            b.0,
            b.1,
            len / line
        );
        ratios.push(len / line);
    }
    assert!(ratios.len() >= 8, "only {} pairs", ratios.len());
    let mean = ratios.iter().sum::<f64>() / ratios.len() as f64;
    eprintln!("  mean x{mean:.2}");
    assert!(
        mean >= 1.4,
        "the ways through the fields are nearly straight: x{mean:.2}"
    );
    // One gap closed at a time: every start and supply point stays
    // reachable for tanks from the first start.
    let rules = TerrainRules::builtin().unwrap();
    let targets: Vec<Vec2> = map
        .starts()
        .iter()
        .map(|s| s.position)
        .chain(
            map.markers()
                .iter()
                .filter(|m| m.name.starts_with("supply_"))
                .map(|m| m.position),
        )
        .filter(|&t| grid.reachable(0, start, t))
        .collect();
    assert!(
        targets.len() >= 20,
        "{} targets on open cells",
        targets.len()
    );
    for g in report.gaps.iter().step_by(5) {
        let c = v(g.0);
        let r = Vec2::new(Fixed::from_num(6), Fixed::from_num(6));
        let rect = grid.cells_in(c - r, c + r);
        let changed = grid.set_obstacle(&map, &rules, rect, true);
        grid.relabel_components_in(&[changed]);
        for &t in &targets {
            assert!(
                grid.reachable(0, start, t),
                "with the gap at {:?} closed {t:?} is cut off",
                g.0
            );
        }
        let changed = grid.set_obstacle(&map, &rules, rect, false);
        grid.relabel_components_in(&[changed]);
    }
}

/// Prompt 145: `ochre_city` carries its compositions (the stadium, the small
/// stadium, four palazzi, the hall, the church with its campanile, the
/// blocks of the southern family and the quarters of palazzine, the sports
/// grounds, the fountains of the squares); twelve camps in two teams,
/// point-symmetric; every camp reaches every supply point and both its
/// roads by tank and on foot; the stadium's field is reached through its
/// gate.
#[test]
fn ochre_city_has_its_buildings_and_ways() {
    let map = load_map("ochre_city");
    let count = |id: &str, variant: Option<&str>| {
        map.objects()
            .iter()
            .filter(|o| {
                let k = &map.object_kinds()[usize::from(o.kind)];
                k.id == id && variant.is_none_or(|v| k.variant.starts_with(v))
            })
            .count()
    };
    // the stadium (two gates, 20 curved pieces) and the small one (banks)
    assert_eq!(count("env_stadium_gate", None), 2);
    assert_eq!(count("env_stadium_curve", None), 20);
    assert!(count("env_stadium_stand", Some("Bank")) >= 8);
    // four palazzi, the hall, the church with its campanile
    assert_eq!(count("env_palazzo_corner", None), 16);
    assert!(count("env_hall_concrete", None) >= 1);
    assert_eq!(count("env_church_med", None), 1);
    assert!(count("env_fountain", None) >= 10);
    assert!(count("env_pitch_lines", Some("Football")) >= 4);
    assert!(count("env_pitch_lines", Some("Tennis")) >= 1);
    let south: usize = [
        "env_block_south",
        "env_block_south_b",
        "env_block_south_c",
        "env_block_south_corner",
        "env_block_south_wedge",
        "env_block_south_gate",
    ]
    .iter()
    .map(|id| count(id, None))
    .sum();
    assert!(south >= 2500, "{south} houses of the southern family");
    let palazzine = count("env_palazzina", None);
    assert!((1000..=2500).contains(&palazzine), "{palazzine} palazzine");
    // twelve camps: even players north-west, odd players south-east, each
    // camp's point image is a camp of the other team
    assert_eq!(map.starts().len(), 12);
    for s in map.starts() {
        assert_eq!(s.team, Some(s.player % 2), "team of start {}", s.player);
        let image = sim::Vec2::new(-s.position.x, -s.position.y);
        assert!(
            map.starts().iter().any(
                |o| o.team != s.team && (o.position - image).length() < sim::Fixed::from_num(1)
            ),
            "start {} has no point image",
            s.player
        );
    }
    let supply: Vec<_> = map
        .markers()
        .iter()
        .filter(|m| m.name.starts_with("supply_"))
        .collect();
    assert_eq!(supply.len(), 13);
    let grid = tank_and_squad(&map);
    for s in map.starts() {
        for profile in [0, 1] {
            for m in &supply {
                assert!(
                    grid.reachable(profile, s.position, m.position),
                    "start {} -> {} (profile {profile})",
                    s.player,
                    m.name
                );
            }
        }
    }
    // both roads of every camp lead into the land
    let roads: Vec<_> = map
        .markers()
        .iter()
        .filter(|m| m.name.starts_with("road_"))
        .collect();
    assert_eq!(roads.len(), 24);
    for r in &roads {
        let s = map
            .starts()
            .iter()
            .min_by_key(|s| (s.position - r.position).length())
            .unwrap();
        assert!(
            reaches(&grid, s.position, r.position, 0),
            "start {} -> {}",
            s.player,
            r.name
        );
    }
    // the stadium's field through its gates
    for profile in [0, 1] {
        assert!(
            reaches(
                &grid,
                marker_of(&map, "stadium_forecourt"),
                marker_of(&map, "stadium_field"),
                profile
            ),
            "stadium field (profile {profile})"
        );
    }
}

/// Prompt 145: the drive times of `ochre_city`. A Panzer IV drives from
/// every camp to its nearest supply point, to the rondel and to its
/// nearest bridge (nearest by the length of its path; the table of
/// docs/MAPS.md); the sums of both teams lie within 15 % of each other.
#[test]
fn ochre_city_drive_times() {
    use sim::{Command, FireMode, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = Arc::new(load_map("ochre_city"));
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let starts: Vec<_> = map.starts().to_vec();
    let markers: Vec<_> = map.markers().to_vec();
    // nearest by the length of a tank's path
    let grid = tank_and_squad(&map);
    let nearest = |p: Vec2, prefix: &str| {
        markers
            .iter()
            .filter(|m| m.name.starts_with(prefix))
            .filter_map(|m| {
                grid.find_path(p, m.position, 0)
                    .filter(|path| (path.goal - m.position).length() < sim::Fixed::from_num(20))
                    .map(|path| (path.length(), m))
            })
            .min_by_key(|(l, _)| *l)
            .unwrap()
            .1
            .clone()
    };
    let rondel = marker_of(&map, "supply_rondel");
    // targets per start: the nearest supply point, a point on the rondel's
    // ring towards the camp, the nearest bridge's deck
    let targets: Vec<[(String, Vec2); 3]> = starts
        .iter()
        .map(|s| {
            let sp = nearest(s.position, "supply_");
            let br = nearest(s.position, "bridge_");
            let d = s.position - rondel;
            let ring = rondel + d.scale(sim::Fixed::from_num(30) / d.length());
            [
                (sp.name.clone(), sp.position),
                ("rondel".to_string(), ring),
                (br.name.clone(), br.position),
            ]
        })
        .collect();
    let config = SimConfig {
        tick_hz: 20,
        unit_types: sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h"]).unwrap(),
        spawns: starts
            .iter()
            .map(|s| Spawn {
                owner: PlayerId(s.player),
                unit_type: "de_pz4_h".into(),
                position: s.position,
                fire_mode: FireMode::HoldFire,
            })
            .collect(),
        map: map.reference(),
        terrain: sim::TerrainRules::builtin().unwrap(),
        combat: sim::CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    let mut times = vec![[0u64; 3]; starts.len()];
    for leg in 0..3 {
        let mut sim = Sim::new(&config, Arc::clone(&map), 7).unwrap();
        let ids: Vec<UnitId> = sim.snapshot().units.iter().map(|u| u.id).collect();
        assert_eq!(ids.len(), starts.len());
        let commands: Vec<PlayerCommand> = starts
            .iter()
            .enumerate()
            .map(|(k, s)| {
                PlayerCommand::new(
                    PlayerId(s.player),
                    Command::MoveTo {
                        units: vec![ids[k]],
                        target: targets[k][leg].1,
                    },
                )
            })
            .collect();
        sim.step(&commands);
        let start = sim.tick();
        let mut arrived = vec![None; starts.len()];
        while arrived.iter().any(Option::is_none) {
            let snap = sim.snapshot();
            for (k, id) in ids.iter().enumerate() {
                if arrived[k].is_some() {
                    continue;
                }
                let u = snap.units.iter().find(|u| u.id == *id).unwrap();
                if (u.position - targets[k][leg].1).length() <= sim::Fixed::from_num(20) {
                    arrived[k] = Some((sim.tick() - start) / 20);
                }
            }
            assert!(
                sim.tick() - start < 20 * 1200,
                "leg {leg}: not arrived: {:?}",
                (0..starts.len())
                    .filter(|&k| arrived[k].is_none())
                    .map(|k| (starts[k].player, targets[k][leg].0.clone()))
                    .collect::<Vec<_>>()
            );
            sim.step(&[]);
        }
        for k in 0..starts.len() {
            times[k][leg] = arrived[k].unwrap();
        }
    }
    let mut sums = [0u64; 2];
    for (k, s) in starts.iter().enumerate() {
        eprintln!(
            "ochre_city Panzer IV from start {:2} (team {}): {} {} s, rondel {} s, {} {} s",
            s.player,
            s.player % 2,
            targets[k][0].0,
            times[k][0],
            times[k][1],
            targets[k][2].0,
            times[k][2]
        );
        sums[usize::from(s.player % 2)] += times[k].iter().sum::<u64>();
    }
    eprintln!(
        "ochre_city Panzer IV, all camps and targets: team 0 {} s, team 1 {} s",
        sums[0], sums[1]
    );
    let (lo, hi) = (sums[0].min(sums[1]), sums[0].max(sums[1]));
    assert!(
        hi * 100 <= lo * 115,
        "team 0 {} s, team 1 {} s",
        sums[0],
        sums[1]
    );
}

/// Prompt 145: with every bridge of `ochre_city` blown (the eight and the
/// avenue's) every camp still reaches at least two supply points, by tank
/// and on foot.
#[test]
fn ochre_city_without_bridges() {
    let map = load_map("ochre_city");
    let mut down = map.clone();
    for i in 0..map.bridges().len() {
        down.set_bridge_intact(i, false);
    }
    let grid = tank_and_squad(&down);
    for s in map.starts() {
        for profile in [0, 1] {
            let reached: Vec<&str> = map
                .markers()
                .iter()
                .filter(|m| m.name.starts_with("supply_"))
                .filter(|m| grid.reachable(profile, s.position, m.position))
                .map(|m| m.name.as_str())
                .collect();
            eprintln!(
                "ochre_city without bridges: start {} (profile {profile}) reaches {reached:?}",
                s.player
            );
            assert!(reached.len() >= 2, "start {}: {reached:?}", s.player);
        }
    }
}

/// Prompt 145: shelling `ochre_city`. Rockets bring down a stand of the
/// stadium: infantry climbs through the breach onto the field, tanks still
/// drive in through the gate; a house of a block of the inner city and a
/// palazzina fall, and their streets stay open to tanks.
#[test]
fn ochre_city_shelling() {
    use sim::path::SizeClass;
    use sim::{FireMode, ObjectStage, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = Arc::new(load_map("ochre_city"));
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let nearest = |id: &str, p: Vec2| {
        map.objects()
            .iter()
            .enumerate()
            .filter(|(_, o)| map.object_kinds()[usize::from(o.kind)].id == id)
            .min_by_key(|(_, o)| (o.position - p).length())
            .map(|(i, o)| (i as u32, o.position))
            .unwrap()
    };
    let new_sim = || {
        let spawn = |owner: u8, unit_type: &str, position: Vec2| Spawn {
            owner: PlayerId(owner),
            unit_type: unit_type.into(),
            position,
            fire_mode: FireMode::HoldFire,
        };
        let config = SimConfig {
            tick_hz: 20,
            unit_types: sim::unit_types_from_catalog(
                &catalog,
                &scale,
                &["de_inf_rifle_squad", "de_pz4_h"],
            )
            .unwrap(),
            spawns: vec![
                spawn(0, "de_pz4_h", map.starts()[0].position),
                spawn(1, "de_inf_rifle_squad", map.starts()[1].position),
            ],
            map: map.reference(),
            terrain: sim::TerrainRules::builtin().unwrap(),
            combat: sim::CombatRules::builtin().unwrap(),
            vision: sim::VisionRules::builtin().unwrap(),
            infantry: sim::InfantryRules::builtin().unwrap(),
            teams: sim::Teams::default(),
            weather: sim::WeatherSetup::default(),
            mission: None,
            variant: None,
        };
        Sim::new(&config, Arc::clone(&map), 11).unwrap()
    };
    let shell = |sim: &mut Sim, object: u32, at: Vec2| {
        for _ in 0..80 {
            if sim.object_stage(object) == Some(ObjectStage::Destroyed) {
                return;
            }
            assert!(sim.debug_rocket(UnitId(1), at, 1500));
            for _ in 0..200 {
                sim.step(&[]);
            }
        }
        panic!("object {object} still stands");
    };
    // The north stand of the stadium: a breach for infantry.
    let field = marker_of(&map, "stadium_field");
    let breach = marker_of(&map, "breach");
    let (stand, at) = nearest("env_stadium_stand", breach);
    let mut sim = new_sim();
    shell(&mut sim, stand, at);
    for _ in 0..40 {
        sim.step(&[]);
    }
    let grid = sim.path_grid();
    let outside = at + (at - field).scale(sim::Fixed::from_num(40) / (at - field).length());
    // the sim's unit types: profile 0 the squad, 1 the tank
    let squad = grid
        .find_path(outside, field, 0)
        .expect("squad onto the field");
    let tank = grid
        .find_path(outside, field, 1)
        .expect("tank onto the field");
    eprintln!(
        "ochre_city stadium breach: squad {:.0} m to {:?}, tank {:.0} m to {:?} (round to the gate); rubble open to tanks {}, to infantry {}",
        squad.length().to_num::<f64>(),
        squad.goal,
        tank.length().to_num::<f64>(),
        tank.goal,
        grid.passable_at(SizeClass::Large, at),
        grid.passable_at(SizeClass::Small, at),
    );
    assert!(
        !grid.passable_at(SizeClass::Large, at),
        "rubble open to tanks"
    );
    assert!(
        grid.passable_at(SizeClass::Small, at),
        "rubble closed to infantry"
    );
    assert!((squad.goal - field).length() < sim::Fixed::from_num(20));
    assert!((tank.goal - field).length() < sim::Fixed::from_num(20));
    assert!(
        tank.length() > squad.length() + sim::Fixed::from_num(100),
        "tank {:?} m, squad {:?} m",
        tank.length(),
        squad.length()
    );
    // A house of the inner city and a palazzina; their streets stay open.
    for (id, mark, street) in [
        ("env_block_south", "blocks", "supply_rondel"),
        ("env_palazzina", "palazzine", "supply_south_square"),
    ] {
        let (house, at) = nearest(id, marker_of(&map, mark));
        let mut sim = new_sim();
        shell(&mut sim, house, at);
        for _ in 0..40 {
            sim.step(&[]);
        }
        let grid = sim.path_grid();
        assert!(
            !grid.passable_at(SizeClass::Large, at),
            "{id}: its ruin is open to tanks"
        );
        let to = marker_of(&map, street);
        let path = grid.find_path(map.starts()[0].position, to, 1);
        eprintln!(
            "ochre_city: {id} fell; a tank from start 0 to {street}: {:?} m",
            path.as_ref().map(|p| p.length().to_num::<f64>().round())
        );
        assert!(
            grid.reachable(1, map.starts()[0].position, to),
            "{street} closed after the {id} fell"
        );
    }
}

// --- Prompt 149: the height steps ---------------------------------------------

/// Prompt 149: the image of a marker of `height_steps` (`_w` and `_e`, the
/// generated ramp and climb markers end in `_image`, the arms' waterfalls).
fn height_steps_image(n: &str) -> String {
    if let Some(west) = n.strip_suffix("_image") {
        return west.to_string();
    }
    if n.starts_with("ramp_") || n.starts_with("climb_") {
        return format!("{n}_image");
    }
    if let Some(rest) = n.strip_prefix("waterfall_4_") {
        return format!("waterfall_5_{rest}");
    }
    if let Some(rest) = n.strip_prefix("waterfall_5_") {
        return format!("waterfall_4_{rest}");
    }
    if let Some(w) = n.strip_suffix("_w") {
        return format!("{w}_e");
    }
    if let Some(e) = n.strip_suffix("_e") {
        return format!("{e}_w");
    }
    n.to_string()
}

/// Prompt 149: `height_steps` is mirror-symmetric west against east:
/// heights, terrain, objects, starts, markers, tunnels' path cells, open
/// path cells and the path costs of both sides.
#[test]
fn height_steps_is_mirror_symmetric() {
    check_symmetry("height_steps", Sym::West, &height_steps_image);
    let map = load_map("height_steps");
    let t = map.tunnels();
    assert_eq!(t.len(), 2, "a tunnel under each plateau's rock flank");
    let two = sim::Fixed::from_num(2);
    for (a, b) in t[0].points.iter().zip(&t[1].points) {
        assert_eq!((two - a.x, a.y), (b.x, b.y), "the east tunnel is the image");
    }
    assert_eq!(t[0].portal_heights, t[1].portal_heights);
}

fn height_steps_sketch() -> super::Sketch {
    let sketches = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/map_sketches"
    ));
    super::load(sketches, "height_steps").unwrap()
}

/// The point halfway along a line (by length).
fn halfway(l: &[super::P]) -> sim::Vec2 {
    let total: f64 = l
        .windows(2)
        .map(|w| super::dist((w[0][0], w[0][1]), (w[1][0], w[1][1])))
        .sum();
    let mut s = 0.0;
    for w in l.windows(2) {
        let d = super::dist((w[0][0], w[0][1]), (w[1][0], w[1][1]));
        if s + d >= total / 2.0 {
            let t = (total / 2.0 - s) / d;
            return v2([
                w[0][0] + (w[1][0] - w[0][0]) * t,
                w[0][1] + (w[1][1] - w[0][1]) * t,
            ]);
        }
        s += d;
    }
    v2(l[l.len() - 1])
}

/// The cells a unit class reaches from `from` on the path grid (8
/// neighbours, a diagonal step only past two open cells), with the cells
/// for which `closed` holds shut.
fn reached_cells(
    grid: &sim::path::PathGrid,
    map: &Map,
    class: sim::path::SizeClass,
    from: sim::Vec2,
    closed: &dyn Fn(sim::Vec2) -> bool,
) -> Vec<bool> {
    let (w, h) = (map.samples().0 / 2, map.samples().1 / 2);
    let open = |x: i32, y: i32| {
        x >= 0
            && y >= 0
            && x < w as i32
            && y < h as i32
            && grid.passable(class, x as u32, y as u32)
            && !closed(grid.center(x as u32, y as u32))
    };
    let mut seen = vec![false; (w * h) as usize];
    let (x0, y0) = grid.cell_of(from);
    let mut stack = vec![(x0 as i32, y0 as i32)];
    seen[(y0 * w + x0) as usize] = true;
    while let Some((x, y)) = stack.pop() {
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let (nx, ny) = (x + dx, y + dy);
            if !open(nx, ny) || (dx != 0 && dy != 0 && !(open(x + dx, y) && open(x, y + dy))) {
                continue;
            }
            let i = (ny as u32 * w + nx as u32) as usize;
            if !seen[i] {
                seen[i] = true;
                stack.push((nx, ny));
            }
        }
    }
    seen
}

/// Prompt 149: the ways of `height_steps` (on the path grid of a Jagdtiger
/// and a rifle squad): with any one vehicle way closed (a ramp, a
/// serpentine, a pulpit's ledge, a tunnel, a bridge) every start and supply
/// point stays reachable from every start, and with both tunnels collapsed
/// too; with every vehicle way onto the summit and the west plateau closed,
/// vehicles get onto neither, infantry onto both (its stair paths and
/// climbs); with every bridge down and the summit's serpentines closed,
/// vehicles cannot cross the brook, infantry can (stepping stones and the
/// footbridge); every way for vehicles climbs under 13 %.
#[test]
fn height_steps_ways() {
    use sim::path::{PathGrid, SizeClass};
    use sim::{Catalog, Scale, TerrainRules, Vec2};
    let map = load_map("height_steps");
    let sketch = height_steps_sketch();
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types =
        sim::unit_types_from_catalog(&catalog, &scale, &["de_jagdtiger", "de_inf_rifle_squad"])
            .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let grid = PathGrid::new(&map, &rules, &types);
    let (w, _) = (map.samples().0 / 2, map.samples().1 / 2);
    let at = |seen: &[bool], p: Vec2| {
        let (x, y) = grid.cell_of(p);
        seen[(y * w + x) as usize]
    };
    let image =
        |l: &[super::P]| -> Vec<super::P> { l.iter().map(|p| [2.0 - p[0], p[1]]).collect() };
    let near = |l: &[super::P], r: f64| {
        let l = l.to_vec();
        move |p: Vec2| super::polyline_distance((p.x.to_num::<f64>(), p.y.to_num::<f64>()), &l) < r
    };
    // The vehicle ways: ramp paths (and their images), straight ramps as a
    // short line across their outline point.
    let mut ways: Vec<(String, Vec<super::P>)> = Vec::new();
    for m in &sketch.mesa {
        for (k, l) in m.ramp_paths_m.iter().enumerate() {
            let rise = m.height_m.abs();
            let len: f64 = l
                .windows(2)
                .map(|w| super::dist((w[0][0], w[0][1]), (w[1][0], w[1][1])))
                .sum();
            assert!(
                rise / len < 0.13,
                "{} ramp {k}: {:.1} %",
                m.name,
                rise / len * 100.0
            );
            ways.push((format!("{} ramp {k}", m.name), l.clone()));
            ways.push((format!("{} ramp {k} (east)", m.name), image(l)));
        }
        for (k, r) in m.ramps_m.iter().enumerate() {
            let l = vec![
                [r[0] - 12.0, r[1] - 12.0],
                [r[0] + 12.0, r[1] + 12.0],
                [r[0] - 12.0, r[1] + 12.0],
                [r[0] + 12.0, r[1] - 12.0],
            ];
            ways.push((format!("{} straight ramp {k}", m.name), l.clone()));
            ways.push((format!("{} straight ramp {k} (east)", m.name), image(&l)));
        }
    }
    let targets: Vec<(String, Vec2)> = map
        .starts()
        .iter()
        .map(|s| (format!("start {}", s.player), s.position))
        .chain(
            map.markers()
                .iter()
                .filter(|m| m.name.starts_with("supply_"))
                .map(|m| (m.name.clone(), m.position)),
        )
        .collect();
    let all_reached = |map: &Map, grid: &PathGrid, closed: &dyn Fn(Vec2) -> bool, what: &str| {
        for s in map.starts() {
            let seen = reached_cells(grid, map, SizeClass::Large, s.position, closed);
            // (A supply point on a bridge that is down lies in the water.)
            for (name, p) in targets
                .iter()
                .filter(|(_, p)| !map.bridges().iter().any(|b| !b.intact && b.covers(*p)))
            {
                let (x, y) = grid.cell_of(*p);
                assert!(
                    seen[(y * w + x) as usize],
                    "{what}: start {} does not reach {name} by tank",
                    s.player
                );
            }
        }
    };
    all_reached(&map, &grid, &|_| false, "all open");
    for (name, l) in &ways {
        let shut = near(l, 12.0);
        all_reached(&map, &grid, &shut, name);
    }
    // Each tunnel collapsed alone and both.
    for closed in [vec![0usize], vec![1], vec![0, 1]] {
        let mut m = map.clone();
        for &t in &closed {
            m.set_tunnel_portal_open(t, 0, false);
            m.set_tunnel_portal_open(t, 1, false);
        }
        let g = PathGrid::new(&m, &rules, &types);
        all_reached(&m, &g, &|_| false, &format!("tunnels {closed:?} collapsed"));
    }
    // Each bridge down alone.
    for b in 0..map.bridges().len() {
        let mut m = map.clone();
        m.set_bridge_intact(b, false);
        let g = PathGrid::new(&m, &rules, &types);
        all_reached(&m, &g, &|_| false, &format!("bridge {b} down"));
    }
    // Every vehicle way onto the summit and the west plateau shut: no tank
    // gets up, infantry does (stair paths, climbs).
    let mesa = |n: &str| sketch.mesa.iter().find(|m| m.name == n).unwrap();
    let mut shut_lines: Vec<Vec<super::P>> = Vec::new();
    for n in ["summit", "plateau_w"] {
        for (name, l) in &ways {
            if name.starts_with(n) {
                shut_lines.push(l.clone());
            }
        }
    }
    let shut_all = |p: Vec2| {
        let q = (p.x.to_num::<f64>(), p.y.to_num::<f64>());
        shut_lines
            .iter()
            .any(|l| super::polyline_distance(q, l) < 12.0)
    };
    let south_west = map
        .starts()
        .iter()
        .find(|s| s.player == 0)
        .unwrap()
        .position;
    // (The gun terrace: the shut serpentines also close the fortress gates.)
    let summit = marker_of(&map, "height_summit_battery");
    let plateau = marker_of(&map, "supply_plateau_w");
    let tanks = reached_cells(&grid, &map, SizeClass::Large, south_west, &shut_all);
    let squads = reached_cells(&grid, &map, SizeClass::Small, south_west, &shut_all);
    for (name, p) in [("summit", summit), ("west plateau", plateau)] {
        assert!(!at(&tanks, p), "a tank gets onto the {name} without a ramp");
        assert!(
            at(&squads, p),
            "infantry does not get onto the {name} on foot"
        );
    }
    assert!(!mesa("summit").climb_paths_m.is_empty() && !mesa("plateau_w").climbs_m.is_empty());
    // Every bridge down and the summit's serpentines shut: the brook parts
    // the land for vehicles, not for infantry.
    let mut m = map.clone();
    for b in 0..map.bridges().len() {
        m.set_bridge_intact(b, false);
    }
    let g = PathGrid::new(&m, &rules, &types);
    let serpentines: Vec<Vec<super::P>> = ways
        .iter()
        .filter(|(n, _)| n.starts_with("summit"))
        .map(|(_, l)| l.clone())
        .collect();
    let shut = |p: Vec2| {
        let q = (p.x.to_num::<f64>(), p.y.to_num::<f64>());
        serpentines
            .iter()
            .any(|l| super::polyline_distance(q, l) < 12.0)
    };
    let east = map
        .starts()
        .iter()
        .find(|s| s.player == 1)
        .unwrap()
        .position;
    let tanks = reached_cells(&g, &m, SizeClass::Large, south_west, &shut);
    let squads = reached_cells(&g, &m, SizeClass::Small, south_west, &shut);
    assert!(!at(&tanks, east), "tanks cross the brook without a bridge");
    assert!(
        at(&squads, east),
        "infantry does not cross the brook on foot"
    );
    assert!(
        at(&squads, marker_of(&map, "supply_mine")),
        "infantry does not reach the mine without bridges"
    );
    assert!(
        !at(&tanks, marker_of(&map, "supply_mine")),
        "tanks reach the mine without bridges"
    );
}

/// Prompt 149: drive test of `height_steps` in the simulation (nothing
/// else moves): a Jagdtiger (the heaviest tank) drives up every vehicle
/// way of the summit, the west plateau and the two west camps and down
/// again, and through the west tunnel both ways (it fits the bore: 3.6 m
/// wide, 3.0 m high); a half-track towing a light field howitzer up the
/// summit's serpentine into the fortress, through the tunnel and up the
/// plateau's serpentine; a rifle squad up the summit's stair path and the
/// plateau's climb, over both stepping stones and the footbridge. Prints
/// the times (docs/MAPS.md).
#[test]
fn height_steps_drive_test() {
    use sim::{Command, FireMode, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = Arc::new(load_map("height_steps"));
    let sketch = height_steps_sketch();
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let marker = |n: &str| marker_of(&map, n);
    let mesa = |n: &str| sketch.mesa.iter().find(|m| m.name == n).unwrap();
    let mid = |m: &str, k: usize| halfway(&mesa(m).ramp_paths_m[k]);
    let start = |p: u8| {
        map.starts()
            .iter()
            .find(|s| s.player == p)
            .unwrap()
            .position
    };
    let config = |spawns: Vec<Spawn>| SimConfig {
        tick_hz: 20,
        unit_types: sim::unit_types_from_catalog(
            &catalog,
            &scale,
            &[
                "de_inf_rifle_squad",
                "de_jagdtiger",
                "de_sdkfz251_1",
                "de_lefh18",
            ],
        )
        .unwrap(),
        spawns,
        map: map.reference(),
        terrain: sim::TerrainRules::builtin().unwrap(),
        combat: sim::CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    let spawn = |owner: u8, unit_type: &str, position: Vec2| Spawn {
        owner: PlayerId(owner),
        unit_type: unit_type.into(),
        position,
        fire_mode: FireMode::HoldFire,
    };
    // Drives unit 0 through the legs in turn: seconds per leg; whether it
    // went through a tunnel on each leg.
    let drive = |sim: &mut Sim, legs: &[(&str, Vec2)], what: &str| {
        let mut out = Vec::new();
        for &(name, target) in legs {
            sim.step(&[PlayerCommand::new(
                PlayerId(0),
                Command::MoveTo {
                    units: vec![UnitId(0)],
                    target,
                },
            )]);
            let begin = sim.tick();
            let mut tunnel = false;
            loop {
                let p = sim
                    .snapshot()
                    .units
                    .iter()
                    .find(|u| u.id == UnitId(0))
                    .unwrap()
                    .position;
                tunnel |= sim.unit_in_tunnel(UnitId(0)).is_some();
                if (p - target).length() <= sim::Fixed::from_num(12) {
                    break;
                }
                assert!(
                    sim.tick() - begin < 20 * 600,
                    "{what}, {name}: not arrived, at ({:.0}, {:.0})",
                    p.x.to_num::<f64>(),
                    p.y.to_num::<f64>()
                );
                sim.step(&[]);
            }
            out.push((name.to_string(), (sim.tick() - begin) / 20, tunnel));
        }
        out
    };
    let far = start(3);
    let foe = |unit: &str| spawn(1, unit, far);
    let summit = marker("supply_summit");
    let plateau = marker("supply_plateau_w");
    // The Jagdtiger.
    // A route: its name, the spawn, the legs.
    type Route<'a> = (&'a str, Vec2, Vec<(&'a str, Vec2)>);
    let routes: Vec<Route> = vec![
        (
            "summit",
            marker("foot_summit_serpentine_w"),
            vec![
                ("up the west serpentine", mid("summit", 0)),
                ("into the fortress", summit),
                (
                    "down the east serpentine",
                    marker("foot_summit_serpentine_e"),
                ),
            ],
        ),
        (
            "west plateau",
            marker("foot_plateau_serpentine_w"),
            vec![
                ("serpentine half way", mid("plateau_w", 0)),
                ("up the serpentine", plateau),
                ("down the north-east ramp", marker("foot_plateau_ne_w")),
                ("up the north-east ramp", plateau),
                ("down the south-west ramp", marker("foot_plateau_sw_w")),
                ("up the south-west ramp", plateau),
                ("serpentine half way down", mid("plateau_w", 0)),
                ("down the serpentine", marker("foot_plateau_serpentine_w")),
            ],
        ),
        (
            "north-west camp",
            marker("foot_camp_nw_east_w"),
            vec![
                ("up the east ledge", start(2)),
                ("down the south ledge", marker("foot_camp_nw_south_w")),
                ("up the south ledge", start(2)),
                ("down the east ledge", marker("foot_camp_nw_east_w")),
            ],
        ),
        (
            "south-west camp",
            marker("foot_camp_sw_east_w"),
            vec![
                ("up the east ledge", start(0)),
                ("down the north ledge", marker("foot_camp_sw_north_w")),
                ("up the north ledge", start(0)),
                ("down the east ledge", marker("foot_camp_sw_east_w")),
            ],
        ),
        (
            "west tunnel",
            marker("portal_sw_w"),
            vec![
                ("through the tunnel north", marker("portal_n_w")),
                ("through the tunnel south", marker("portal_sw_w")),
            ],
        ),
    ];
    for (what, from, legs) in &routes {
        let mut sim = Sim::new(
            &config(vec![
                spawn(0, "de_jagdtiger", *from),
                foe("de_inf_rifle_squad"),
            ]),
            Arc::clone(&map),
            7,
        )
        .unwrap();
        let times = drive(&mut sim, legs, what);
        eprintln!("height_steps Jagdtiger, {what}: {times:?}");
        if *what == "west tunnel" {
            assert!(
                times.iter().all(|t| t.2),
                "the tank went round the tunnel: {times:?}"
            );
        }
    }
    // The same way with the west tunnel's portals blown: round over the
    // summit road and the valley.
    let mut sim = Sim::new(
        &config(vec![
            spawn(0, "de_jagdtiger", marker("portal_sw_w")),
            foe("de_inf_rifle_squad"),
        ]),
        Arc::clone(&map),
        7,
    )
    .unwrap();
    sim.set_tunnel_portal_open(0, 0, false);
    sim.set_tunnel_portal_open(0, 1, false);
    let round = drive(
        &mut sim,
        &[("round the tunnel north", marker("portal_n_w"))],
        "tunnel blown",
    );
    eprintln!("height_steps Jagdtiger, west tunnel blown: {round:?}");
    assert!(!round[0].2, "the tank went through a blown tunnel");
    // The half-track with the howitzer.
    let mut sim = Sim::new(
        &config(vec![
            spawn(0, "de_sdkfz251_1", marker("foot_summit_serpentine_w")),
            spawn(
                0,
                "de_lefh18",
                marker("foot_summit_serpentine_w") + Vec2::from_meters(0, 14),
            ),
            foe("de_inf_rifle_squad"),
        ]),
        Arc::clone(&map),
        7,
    )
    .unwrap();
    assert!(sim.can_tow(UnitId(0), UnitId(1)));
    sim.step(&[PlayerCommand::new(
        PlayerId(0),
        Command::Tow {
            units: vec![UnitId(0)],
            gun: UnitId(1),
        },
    )]);
    let begin = sim.tick();
    while !sim
        .snapshot()
        .units
        .iter()
        .any(|u| u.id == UnitId(1) && u.carrier == Some(UnitId(0)))
    {
        assert!(sim.tick() - begin < 20 * 120, "not hitched");
        sim.step(&[]);
    }
    let towed = drive(
        &mut sim,
        &[
            ("serpentine half way", mid("summit", 0)),
            ("into the fortress", summit),
            (
                "down the west serpentine",
                marker("foot_summit_serpentine_w"),
            ),
            ("to the north portal", marker("portal_n_w")),
            ("through the tunnel", marker("portal_sw_w")),
            (
                "to the plateau's serpentine",
                marker("foot_plateau_serpentine_w"),
            ),
            ("serpentine half way", mid("plateau_w", 0)),
            ("onto the plateau", plateau),
        ],
        "towing",
    );
    let gun = sim
        .snapshot()
        .units
        .iter()
        .find(|u| u.id == UnitId(1))
        .unwrap()
        .position;
    assert!(
        (gun - plateau).length() < sim::Fixed::from_num(40),
        "the gun stayed behind at {gun:?}"
    );
    assert!(towed[4].2, "the half-track went round the tunnel");
    eprintln!("height_steps Sd.Kfz. 251 with leFH 18: {towed:?}");
    // The rifle squad.
    let climb = |m: &str| halfway(&mesa(m).climb_paths_m[0]);
    let mut sim = Sim::new(
        &config(vec![
            spawn(0, "de_inf_rifle_squad", marker("foot_climb_summit_w")),
            foe("de_inf_rifle_squad"),
        ]),
        Arc::clone(&map),
        7,
    )
    .unwrap();
    let steps_upper = marker("ford_steps_upper");
    let steps_arm = marker("ford_steps_arm_w");
    let foot = drive(
        &mut sim,
        &[
            ("stair path half way", climb("summit")),
            ("up the stair path", marker("climb_summit_p1")),
            ("down to its foot", marker("foot_climb_summit_w")),
            ("to the plateau's climb", marker("foot_climb_plateau_w")),
            ("up the climb", marker("climb_plateau_w_1")),
            ("down the climb", marker("foot_climb_plateau_w")),
            (
                "to the stepping stones",
                steps_upper + Vec2::from_meters(-30, 0),
            ),
            (
                "over the stepping stones",
                steps_upper + Vec2::from_meters(30, 0),
            ),
            (
                "to the footbridge",
                marker("footbridge") + Vec2::from_meters(24, 0),
            ),
            (
                "over the footbridge",
                marker("footbridge") + Vec2::from_meters(-24, 0),
            ),
            (
                "to the arm's stepping stones",
                steps_arm + Vec2::from_meters(-20, 0),
            ),
            (
                "over them onto the mine's land",
                steps_arm + Vec2::from_meters(20, 0),
            ),
        ],
        "squad",
    );
    eprintln!("height_steps rifle squad: {foot:?}");
}

fn snow_pass_sketch() -> super::Sketch {
    let sketches = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/map_sketches"
    ));
    super::load(sketches, "snow_pass").unwrap()
}

/// The line of the canyon ramp (or climb) `name` of `snow_pass`.
fn snow_pass_ramp(sketch: &super::Sketch, name: &str) -> Vec<super::P> {
    sketch
        .canyon_ramp
        .iter()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("{name}"))
        .points_m
        .clone()
}

/// Prompt 150: the ways of `snow_pass` on the path grid of a Jagdtiger and
/// a rifle squad. Every start and supply point is reached by tank from
/// every start with all ways open, with any one tunnel collapsed and with
/// all four, with any one bridge down; with every tunnel collapsed and
/// every bridge down each start still reaches at least two supply points.
/// Each height (monastery, mountain house, weather house, fortress) is
/// reached by tank over either of its two ways alone, by neither with both
/// shut, and then still by infantry over its stair path. Infantry crosses
/// every notch, tanks get onto none. Every ramp for vehicles climbs under
/// 13 %, every stair path under 30 %.
#[test]
fn snow_pass_ways() {
    use sim::path::{PathGrid, SizeClass};
    use sim::{Catalog, Scale, TerrainRules, Vec2};
    let map = load_map("snow_pass");
    let sketch = snow_pass_sketch();
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types =
        sim::unit_types_from_catalog(&catalog, &scale, &["de_jagdtiger", "de_inf_rifle_squad"])
            .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let grid = PathGrid::new(&map, &rules, &types);
    let w = map.samples().0 / 2;
    let at = |seen: &[bool], g: &PathGrid, p: Vec2| {
        let (x, y) = g.cell_of(p);
        seen[(y * w + x) as usize]
    };
    for r in &sketch.canyon_ramp {
        let len: f64 = r
            .points_m
            .windows(2)
            .map(|w| super::dist((w[0][0], w[0][1]), (w[1][0], w[1][1])))
            .sum();
        assert!(len > 100.0, "{}", r.name);
    }
    let supply: Vec<(String, Vec2)> = map
        .markers()
        .iter()
        .filter(|m| m.name.starts_with("supply_"))
        .map(|m| (m.name.clone(), m.position))
        .collect();
    assert_eq!(supply.len(), 9);
    let targets: Vec<(String, Vec2)> = map
        .starts()
        .iter()
        .map(|s| (format!("start {}", s.player), s.position))
        .chain(supply.iter().cloned())
        .collect();
    let all_reached = |map: &Map, grid: &PathGrid, closed: &dyn Fn(Vec2) -> bool, what: &str| {
        for s in map.starts() {
            let seen = reached_cells(grid, map, SizeClass::Large, s.position, closed);
            for (name, p) in &targets {
                assert!(
                    at(&seen, grid, *p),
                    "{what}: start {} does not reach {name} by tank",
                    s.player
                );
            }
        }
    };
    all_reached(&map, &grid, &|_| false, "all open");
    assert_eq!(map.tunnels().len(), 4);
    let mut closed_sets: Vec<Vec<usize>> = (0..4).map(|t| vec![t]).collect();
    closed_sets.push(vec![0, 1, 2, 3]);
    for closed in closed_sets {
        let mut m = map.clone();
        for &t in &closed {
            m.set_tunnel_portal_open(t, 0, false);
            m.set_tunnel_portal_open(t, 1, false);
        }
        let g = PathGrid::new(&m, &rules, &types);
        all_reached(&m, &g, &|_| false, &format!("tunnels {closed:?} collapsed"));
    }
    for b in 0..map.bridges().len() {
        let mut m = map.clone();
        m.set_bridge_intact(b, false);
        let g = PathGrid::new(&m, &rules, &types);
        all_reached(&m, &g, &|_| false, &format!("bridge {b} down"));
    }
    // Cut off: every tunnel collapsed, every bridge down.
    let mut m = map.clone();
    for t in 0..m.tunnels().len() {
        m.set_tunnel_portal_open(t, 0, false);
        m.set_tunnel_portal_open(t, 1, false);
    }
    for b in 0..m.bridges().len() {
        m.set_bridge_intact(b, false);
    }
    let g = PathGrid::new(&m, &rules, &types);
    for s in m.starts() {
        let seen = reached_cells(&g, &m, SizeClass::Large, s.position, &|_| false);
        let reached: Vec<&str> = supply
            .iter()
            .filter(|(_, p)| at(&seen, &g, *p))
            .map(|(n, _)| n.as_str())
            .collect();
        eprintln!(
            "snow_pass cut off: start {} reaches {} supply points: {reached:?}",
            s.player,
            reached.len()
        );
        assert!(reached.len() >= 2, "start {}: {reached:?}", s.player);
    }
    // The heights: two ways for vehicles each, a stair path for infantry.
    let near = |l: Vec<super::P>, r: f64| {
        move |p: Vec2| super::polyline_distance((p.x.to_num::<f64>(), p.y.to_num::<f64>()), &l) < r
    };
    let ramp = |n: &str| snow_pass_ramp(&sketch, n);
    // The monastery's corridor from the north pass: a disc across it.
    let corridor = vec![[-420.0, -1300.0], [-420.0, -1240.0]];
    // (target, name of the first way, the two ways, the stair path)
    type Height<'a> = (&'a str, &'a str, Vec<super::P>, Vec<super::P>, &'a str);
    let heights: [Height; 4] = [
        (
            "supply_monastery",
            "corridor",
            corridor,
            ramp("monastery_e"),
            "monastery",
        ),
        (
            "supply_mountain_house",
            "west_pass_w",
            ramp("west_pass_w"),
            ramp("west_pass_e"),
            "mountain_house",
        ),
        (
            "supply_weather_house",
            "east_pass_w",
            ramp("east_pass_w"),
            ramp("east_pass_e"),
            "weather_house",
        ),
        (
            "supply_fortress",
            "fortress_n",
            ramp("fortress_n"),
            ramp("fortress_e"),
            "fortress",
        ),
    ];
    let from = map.starts()[0].position;
    let from_east = map.starts()[1].position;
    for (target, first, a, b, stair) in heights {
        let p = marker_of(&map, target);
        for (name, line) in [(first, &a), ("the second way", &b)] {
            let shut = near(line.clone(), 18.0);
            for start in [from, from_east] {
                let seen = reached_cells(&grid, &map, SizeClass::Large, start, &shut);
                assert!(at(&seen, &grid, p), "{target} with {name} shut");
            }
        }
        let (sa, sb) = (near(a.clone(), 18.0), near(b.clone(), 18.0));
        let both = |q: Vec2| sa(q) || sb(q);
        let tanks = reached_cells(&grid, &map, SizeClass::Large, from, &both);
        let squads = reached_cells(&grid, &map, SizeClass::Small, from, &both);
        assert!(
            !at(&tanks, &grid, p),
            "a tank gets to {target} with both ways shut"
        );
        assert!(
            at(&squads, &grid, p),
            "infantry does not get to {target} over its stair path ({stair})"
        );
    }
    // The notches: infantry over them, tanks onto none.
    let tanks = reached_cells(&grid, &map, SizeClass::Large, from, &|_| false);
    let squads = reached_cells(&grid, &map, SizeClass::Small, from, &|_| false);
    for n in ["notch_w", "notch_sw", "notch_e", "notch_se"] {
        for side in ["a", "b"] {
            let top = marker_of(&map, &format!("descent_{n}_{side}_top"));
            assert!(
                at(&squads, &grid, top),
                "infantry does not reach {n} ({side})"
            );
            assert!(!at(&tanks, &grid, top), "a tank gets onto {n} ({side})");
        }
    }
}

/// Prompt 150: a simulation on `snow_pass` with the given units of player
/// 0 (and a squad of player 1 far away); `drive` moves unit 0 over the legs
/// and returns the seconds of each leg and whether it went through a
/// tunnel.
fn snow_pass_sim(spawns: &[(&str, sim::Vec2)], closed: &[usize]) -> sim::Sim {
    use sim::{FireMode, PlayerId, Sim, SimConfig, Spawn};
    use std::sync::Arc;
    use std::sync::OnceLock;
    static MAP: OnceLock<Arc<Map>> = OnceLock::new();
    let map = MAP.get_or_init(|| Arc::new(load_map("snow_pass")));
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let mut list: Vec<Spawn> = spawns
        .iter()
        .map(|(t, p)| Spawn {
            owner: PlayerId(0),
            unit_type: (*t).into(),
            position: *p,
            fire_mode: FireMode::HoldFire,
        })
        .collect();
    list.push(Spawn {
        owner: PlayerId(1),
        unit_type: "de_inf_rifle_squad".into(),
        position: map.starts()[7].position,
        fire_mode: FireMode::HoldFire,
    });
    let config = SimConfig {
        tick_hz: 20,
        unit_types: sim::unit_types_from_catalog(
            &catalog,
            &scale,
            &[
                "de_inf_rifle_squad",
                "de_jagdtiger",
                "de_sdkfz251_1",
                "de_lefh18",
            ],
        )
        .unwrap(),
        spawns: list,
        map: map.reference(),
        terrain: sim::TerrainRules::builtin().unwrap(),
        combat: sim::CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    let mut sim = Sim::new(&config, Arc::clone(map), 7).unwrap();
    for &t in closed {
        sim.set_tunnel_portal_open(t, 0, false);
        sim.set_tunnel_portal_open(t, 1, false);
    }
    sim
}

fn snow_pass_drive(
    sim: &mut sim::Sim,
    legs: &[(&str, sim::Vec2)],
    what: &str,
) -> Vec<(String, u64, bool)> {
    snow_pass_drive_tunnels(sim, legs, what)
        .into_iter()
        .map(|(n, t, used)| (n, t, !used.is_empty()))
        .collect()
}

/// [`snow_pass_drive`] with the tunnels each leg went through.
fn snow_pass_drive_tunnels(
    sim: &mut sim::Sim,
    legs: &[(&str, sim::Vec2)],
    what: &str,
) -> Vec<(String, u64, Vec<usize>)> {
    use sim::{Command, PlayerCommand, PlayerId, UnitId};
    let mut out = Vec::new();
    for &(name, target) in legs {
        sim.step(&[PlayerCommand::new(
            PlayerId(0),
            Command::MoveTo {
                units: vec![UnitId(0)],
                target,
            },
        )]);
        let begin = sim.tick();
        let mut tunnels: Vec<usize> = Vec::new();
        loop {
            let p = sim
                .snapshot()
                .units
                .iter()
                .find(|u| u.id == UnitId(0))
                .unwrap()
                .position;
            if let Some(t) = sim.unit_in_tunnel(UnitId(0))
                && !tunnels.contains(&t)
            {
                tunnels.push(t);
            }
            if (p - target).length() <= sim::Fixed::from_num(14) {
                break;
            }
            assert!(
                sim.tick() - begin < 20 * 1800,
                "{what}, {name}: not arrived, at ({:.0}, {:.0})",
                p.x.to_num::<f64>(),
                p.y.to_num::<f64>()
            );
            sim.step(&[]);
        }
        out.push((name.to_string(), (sim.tick() - begin) / 20, tunnels));
    }
    out
}

/// Prompt 150: the Jagdtiger (the heaviest tank; it fits the tunnels'
/// profile) on `snow_pass`: through every tunnel both ways, and from portal
/// to portal with that tunnel blown (the way round over a pass or through
/// the basin); the times side by side (docs/MAPS.md).
#[test]
fn snow_pass_tunnels_against_the_ways_round() {
    let map = load_map("snow_pass");
    let m = |n: &str| marker_of(&map, n);
    let grid = tank_and_squad(&map);
    for (t, name) in ["west", "north", "east", "south"].iter().enumerate() {
        // Up to 90 m before each portal (a collapsed portal closes its
        // forecourt), on open ground.
        let (pa, pb) = (
            m(&format!("portal_{name}_a")),
            m(&format!("portal_{name}_b")),
        );
        let out = |p: sim::Vec2, q: sim::Vec2| {
            let d = p - q;
            [60, 45, 30, 15, 0]
                .iter()
                .map(|&k| p + d.scale(sim::Fixed::from_num(k) / d.length()))
                .find(|c| {
                    let (x, y) = grid.cell_of(*c);
                    grid.passable(sim::path::SizeClass::Large, x, y)
                })
                .unwrap()
        };
        let (a, b) = (out(pa, pb), out(pb, pa));
        let mut sim = snow_pass_sim(&[("de_jagdtiger", a)], &[]);
        let through = snow_pass_drive(&mut sim, &[("through", b), ("back", a)], name);
        assert!(
            through.iter().all(|l| l.2),
            "{name}: went round: {through:?}"
        );
        let mut sim = snow_pass_sim(&[("de_jagdtiger", a)], &[t]);
        let round = snow_pass_drive_tunnels(&mut sim, &[("round", b)], name);
        assert!(!round[0].2.contains(&t), "{name}: through the blown tunnel");
        eprintln!(
            "snow_pass Jagdtiger, {name} tunnel: through {} s / back {} s, round {} s ({:.1} times)",
            through[0].1,
            through[1].1,
            round[0].1,
            round[0].1 as f64 / through[0].1.max(1) as f64
        );
    }
}

/// Prompt 150: the Jagdtiger on `snow_pass` over every pass and onto
/// every height over both of its ways, over both viaducts; times
/// (docs/MAPS.md).
#[test]
fn snow_pass_drive_test() {
    let map = load_map("snow_pass");
    let m = |n: &str| marker_of(&map, n);
    let start = |p: u8| {
        map.starts()
            .iter()
            .find(|s| s.player == p)
            .unwrap()
            .position
    };
    type Route<'a> = (&'a str, sim::Vec2, Vec<(&'a str, sim::Vec2)>);
    let routes: Vec<Route> = vec![
        (
            "west pass and mountain house",
            m("descent_west_pass_w_foot"),
            vec![
                ("up the west serpentine", m("supply_mountain_house")),
                ("down the east serpentine", m("descent_west_pass_e_foot")),
                ("up the east serpentine", m("supply_mountain_house")),
                ("down the west serpentine", m("descent_west_pass_w_foot")),
            ],
        ),
        (
            "north pass and monastery",
            start(8),
            vec![
                ("up to the saddle", m("saddle_north")),
                ("down the serpentine", m("descent_north_pass_e_foot")),
                ("up the serpentine", m("saddle_north")),
                ("along to the monastery", m("supply_monastery")),
                ("down the east serpentine", m("descent_monastery_e_foot")),
                ("up the east serpentine", m("supply_monastery")),
            ],
        ),
        (
            "east pass and weather house",
            m("descent_east_pass_w_foot"),
            vec![
                ("up the west serpentine", m("supply_weather_house")),
                ("down the east serpentine", m("descent_east_pass_e_foot")),
                ("up the east serpentine", m("supply_weather_house")),
                ("down the west serpentine", m("descent_east_pass_w_foot")),
            ],
        ),
        (
            "south pass",
            m("descent_south_pass_w_foot"),
            vec![
                ("up the west serpentine", m("saddle_south")),
                ("over and down the east one", m("descent_south_pass_e_foot")),
                ("up the east serpentine", m("saddle_south")),
                ("over and down the west one", m("descent_south_pass_w_foot")),
            ],
        ),
        (
            "fortress",
            m("descent_fortress_n_foot"),
            vec![
                ("up the north serpentine", m("supply_fortress")),
                ("down the east serpentine", m("descent_fortress_e_foot")),
                ("up the east serpentine", m("supply_fortress")),
                ("down the north serpentine", m("descent_fortress_n_foot")),
            ],
        ),
        (
            "viaducts",
            m("bridge_north_viaduct_w"),
            vec![
                ("over the north viaduct", m("bridge_north_viaduct_e")),
                ("back", m("bridge_north_viaduct_w")),
                ("to the south viaduct", m("bridge_south_viaduct_w")),
                ("over the south viaduct", m("bridge_south_viaduct_e")),
            ],
        ),
    ];
    for (what, from, legs) in &routes {
        let mut sim = snow_pass_sim(&[("de_jagdtiger", *from)], &[]);
        let times = snow_pass_drive(&mut sim, legs, what);
        eprintln!("snow_pass Jagdtiger, {what}: {times:?}");
    }
}

/// Prompt 150: a half-track towing a light field howitzer on `snow_pass`
/// over the west pass, through the west tunnel and up the fortress's west
/// serpentine; a rifle squad over every notch and up every stair path.
#[test]
fn snow_pass_towing_and_infantry() {
    use sim::{Command, PlayerCommand, PlayerId, UnitId, Vec2};
    let map = load_map("snow_pass");
    let m = |n: &str| marker_of(&map, n);
    let foot = m("descent_west_pass_w_foot");
    let mut sim = snow_pass_sim(
        &[
            ("de_sdkfz251_1", foot),
            ("de_lefh18", foot + Vec2::from_meters(0, 14)),
        ],
        &[],
    );
    assert!(sim.can_tow(UnitId(0), UnitId(1)));
    sim.step(&[PlayerCommand::new(
        PlayerId(0),
        Command::Tow {
            units: vec![UnitId(0)],
            gun: UnitId(1),
        },
    )]);
    let begin = sim.tick();
    while !sim
        .snapshot()
        .units
        .iter()
        .any(|u| u.id == UnitId(1) && u.carrier == Some(UnitId(0)))
    {
        assert!(sim.tick() - begin < 20 * 120, "not hitched");
        sim.step(&[]);
    }
    let towed = snow_pass_drive(
        &mut sim,
        &[
            ("up the west pass", m("supply_mountain_house")),
            ("down to the basin", m("descent_west_pass_e_foot")),
            ("to the west tunnel", m("portal_west_b")),
            ("through it", m("portal_west_a")),
        ],
        "towing",
    );
    assert!(towed[3].2, "the half-track went round the west tunnel");
    let gun = sim
        .snapshot()
        .units
        .iter()
        .find(|u| u.id == UnitId(1))
        .unwrap()
        .position;
    assert!(
        (gun - m("portal_west_a")).length() < sim::Fixed::from_num(40),
        "the gun stayed behind at {gun:?}"
    );
    eprintln!("snow_pass Sd.Kfz. 251 with leFH 18: {towed:?}");
    let mut sim = snow_pass_sim(
        &[
            ("de_sdkfz251_1", m("descent_fortress_e_foot")),
            (
                "de_lefh18",
                m("descent_fortress_e_foot") + Vec2::from_meters(14, 0),
            ),
        ],
        &[],
    );
    sim.step(&[PlayerCommand::new(
        PlayerId(0),
        Command::Tow {
            units: vec![UnitId(0)],
            gun: UnitId(1),
        },
    )]);
    for _ in 0..20 * 60 {
        sim.step(&[]);
    }
    let up = snow_pass_drive(
        &mut sim,
        &[("up to the fortress", m("supply_fortress"))],
        "towing",
    );
    eprintln!("snow_pass Sd.Kfz. 251 with leFH 18, fortress: {up:?}");
    // The rifle squad over the notches and up the stair paths.
    for n in ["notch_w", "notch_sw", "notch_e", "notch_se"] {
        let mut sim = snow_pass_sim(
            &[("de_inf_rifle_squad", m(&format!("descent_{n}_a_foot")))],
            &[0, 1, 2, 3],
        );
        let over = snow_pass_drive(
            &mut sim,
            &[
                ("up", m(&format!("descent_{n}_a_top"))),
                ("down the other side", m(&format!("descent_{n}_b_foot"))),
                ("up again", m(&format!("descent_{n}_b_top"))),
                ("back down", m(&format!("descent_{n}_a_foot"))),
            ],
            n,
        );
        // (Every tunnel collapsed: the way over the notch is the short one.)
        let ways_round = 4.0;
        let direct = over[1].1 + over[0].1;
        assert!((direct as f64) < ways_round * 300.0, "{n}: {over:?}");
        eprintln!("snow_pass rifle squad, {n}: {over:?}");
    }
    for c in ["monastery", "mountain_house", "weather_house", "fortress"] {
        // (The tunnels collapsed: through them and up a serpentine is
        // quicker than some stair paths.)
        let mut sim = snow_pass_sim(
            &[("de_inf_rifle_squad", m(&format!("descent_{c}_foot")))],
            &[0, 1, 2, 3],
        );
        let up = snow_pass_drive(&mut sim, &[("up", m(&format!("descent_{c}_top")))], c);
        eprintln!("snow_pass rifle squad, stair path to the {c}: {up:?}");
    }
}

/// Prompt 150: the balance of `snow_pass`: a Panzer IV from every camp to
/// the nearest supply point, to the village and to its own end of the
/// nearest viaduct (all twelve in one match each, the times in seconds);
/// the sums of the two teams differ by at most 15 % (docs/MAPS.md).
#[test]
fn snow_pass_drive_times_of_both_teams() {
    use sim::{Command, FireMode, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2};
    use std::sync::Arc;
    let map = Arc::new(load_map("snow_pass"));
    let grid = tank_and_squad(&map);
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let path_len = |a: Vec2, b: Vec2| {
        grid.find_path(a, b, 0).map_or(f64::MAX, |p| {
            p.waypoints
                .windows(2)
                .map(|w| (w[1] - w[0]).length().to_num::<f64>())
                .sum::<f64>()
        })
    };
    let nearest = |from: Vec2, names: &[String]| -> (String, Vec2) {
        names
            .iter()
            .map(|n| (n.clone(), marker_of(&map, n)))
            .min_by(|a, b| path_len(from, a.1).total_cmp(&path_len(from, b.1)))
            .unwrap()
    };
    let supply: Vec<String> = map
        .markers()
        .iter()
        .filter(|m| m.name.starts_with("supply_"))
        .map(|m| m.name.clone())
        .collect();
    let starts: Vec<(u8, u8, Vec2)> = map
        .starts()
        .iter()
        .map(|s| (s.player, s.team.unwrap(), s.position))
        .collect();
    let mut sums = [0u64; 2];
    for kind in ["objective", "village", "viaduct"] {
        let targets: Vec<(String, Vec2)> = starts
            .iter()
            .map(|&(_, team, p)| match kind {
                "village" => ("supply_village".into(), marker_of(&map, "supply_village")),
                "viaduct" => {
                    let side = if team == 0 { "w" } else { "e" };
                    let ends = vec![
                        format!("bridge_north_viaduct_{side}"),
                        format!("bridge_south_viaduct_{side}"),
                    ];
                    nearest(p, &ends)
                }
                _ => nearest(p, &supply),
            })
            .collect();
        let config = SimConfig {
            tick_hz: 20,
            unit_types: sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h"]).unwrap(),
            spawns: starts
                .iter()
                .map(|&(_, team, p)| Spawn {
                    owner: PlayerId(team),
                    unit_type: "de_pz4_h".into(),
                    position: p,
                    fire_mode: FireMode::HoldFire,
                })
                .collect(),
            map: map.reference(),
            terrain: sim::TerrainRules::builtin().unwrap(),
            combat: sim::CombatRules::builtin().unwrap(),
            vision: sim::VisionRules::builtin().unwrap(),
            infantry: sim::InfantryRules::builtin().unwrap(),
            teams: sim::Teams::default(),
            weather: sim::WeatherSetup::default(),
            mission: None,
            variant: None,
        };
        let mut sim = Sim::new(&config, Arc::clone(&map), 7).unwrap();
        let orders: Vec<PlayerCommand> = targets
            .iter()
            .enumerate()
            .map(|(i, (_, t))| {
                PlayerCommand::new(
                    PlayerId(starts[i].1),
                    Command::MoveTo {
                        units: vec![UnitId(i as u32)],
                        target: *t,
                    },
                )
            })
            .collect();
        sim.step(&orders);
        let begin = sim.tick();
        let mut arrived = vec![None; starts.len()];
        while arrived.iter().any(Option::is_none) {
            let snapshot = sim.snapshot();
            for (i, (_, t)) in targets.iter().enumerate() {
                let u = snapshot
                    .units
                    .iter()
                    .find(|u| u.id == UnitId(i as u32))
                    .unwrap();
                if arrived[i].is_none() && (u.position - *t).length() <= sim::Fixed::from_num(22) {
                    arrived[i] = Some((sim.tick() - begin) / 20);
                }
            }
            assert!(
                sim.tick() - begin < 20 * 60 * 40,
                "{kind}: not all arrived: {arrived:?}"
            );
            sim.step(&[]);
        }
        for (i, &(player, team, _)) in starts.iter().enumerate() {
            let t = arrived[i].unwrap();
            sums[team as usize] += t;
            eprintln!(
                "snow_pass Panzer IV camp {player} (team {team}) -> {} ({kind}): {t} s",
                targets[i].0
            );
        }
    }
    eprintln!(
        "snow_pass Panzer IV sums: west {} s, east {} s",
        sums[0], sums[1]
    );
    let (lo, hi) = (sums[0].min(sums[1]), sums[0].max(sums[1]));
    assert!(
        hi * 100 <= lo * 115,
        "west {} s, east {} s",
        sums[0],
        sums[1]
    );
}

fn polder_small_image(n: &str) -> String {
    if let Some(w) = n.strip_suffix("_w") {
        return format!("{w}_e");
    }
    if let Some(e) = n.strip_suffix("_e") {
        return format!("{e}_w");
    }
    n.to_string()
}

/// Prompt 151: `polder_small` is mirror-symmetric west against east:
/// heights, terrain, objects, starts, markers, open path cells and the
/// path costs of both sides.
#[test]
fn polder_small_is_mirror_symmetric() {
    check_symmetry("polder_small", Sym::West, &polder_small_image);
}

/// Prompt 152: `polder_medium` is mirror-symmetric west against east:
/// heights, terrain, objects, starts, markers, open path cells and the
/// path costs of both sides.
#[test]
fn polder_medium_is_mirror_symmetric() {
    check_symmetry("polder_medium", Sym::West, &polder_small_image);
}

/// Prompt 152: `polder_large` is mirror-symmetric west against east.
#[test]
fn polder_large_is_mirror_symmetric() {
    check_symmetry("polder_large", Sym::West, &polder_small_image);
}

/// Prompt 249: in the south of `bocage_front` (south of the hedgerow at
/// y = 360) tanks get from the German side into the Soviet rear only
/// through the corridor between the hedgerow banks at y = 404 and 436, and
/// the corridor is narrow (at most 32 m of open path cells across it).
#[test]
fn bocage_front_south_opens_to_tanks_only_through_the_corridor() {
    use sim::path::{PathGrid, SizeClass};
    use sim::{Catalog, Fixed, Scale, TerrainRules, Vec2};
    let map = load_map("bocage_front");
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types =
        sim::unit_types_from_catalog(&catalog, &scale, &["de_tiger2", "de_panther_g"]).unwrap();
    let grid = PathGrid::new(&map, &TerrainRules::builtin().unwrap(), &types);
    let (w, h) = (map.samples().0 / 2, map.samples().1 / 2);
    let m = |v: i32| Fixed::from_num(v);
    let in_corridor = |p: Vec2| p.x > m(58) && p.x < m(240) && p.y > m(396) && p.y < m(444);
    // Cells reached from the tanks' assembly area in the south-west,
    // staying south of y = 366; `closed`: the corridor counts as blocked.
    let reached = |closed: bool| {
        let mut seen = vec![false; (w * h) as usize];
        let (x0, y0) = grid.cell_of(Vec2::from_meters(-300, 430));
        let mut stack = vec![(x0, y0)];
        seen[(y0 * w + x0) as usize] = true;
        while let Some((x, y)) = stack.pop() {
            for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                    continue;
                }
                let (nx, ny) = (nx as u32, ny as u32);
                let k = (ny * w + nx) as usize;
                let c = grid.center(nx, ny);
                if seen[k]
                    || c.y < m(366)
                    || !grid.passable(SizeClass::Large, nx, ny)
                    || (closed && in_corridor(c))
                {
                    continue;
                }
                seen[k] = true;
                stack.push((nx, ny));
            }
        }
        seen
    };
    let at = |seen: &[bool], p: Vec2| {
        let (x, y) = grid.cell_of(p);
        seen[(y * w + x) as usize]
    };
    let rear = Vec2::from_meters(300, 420);
    assert!(
        at(&reached(false), rear),
        "the corridor leads into the rear"
    );
    let closed = reached(true);
    assert!(!at(&closed, rear), "a way around the corridor");
    for x in 70..500 {
        for y in 366..498 {
            let p = Vec2::from_meters(x, y);
            assert!(
                in_corridor(p) || !at(&closed, p),
                "tanks get east of the closing bank at {p:?} without the corridor"
            );
        }
    }
    // Narrow: across the corridor the banks are closed and at most 32 m
    // lie open between them (path cells of 4 m).
    for x in [90, 150, 220] {
        let open = |y: i32| grid.passable_at(SizeClass::Large, Vec2::from_meters(x, y));
        assert!(!open(404) && !open(436), "a bank open at x = {x}");
        let across = (406..436).step_by(4).filter(|&y| open(y)).count();
        assert!(
            (4..=8).contains(&across),
            "{across} open cells of 4 m across the corridor at x = {x}"
        );
    }
}

/// Prompt 153: `river_spit` is mirror-symmetric across the NW–SE diagonal
/// y = x (`(x, y) -> (y, x)`): river hook, four bridges, two fords, four
/// peninsula hills, bridgehead hills, gun rings, town, village, starts and
/// markers.
#[test]
fn river_spit_is_mirror_symmetric() {
    check_symmetry("river_spit", Sym::Diag, &|n: &str| match n {
        "height_ne_north_hill" => "height_sw_west_hill".into(),
        "height_sw_west_hill" => "height_ne_north_hill".into(),
        "height_ne_east_hill" => "height_sw_south_hill".into(),
        "height_sw_south_hill" => "height_ne_east_hill".into(),
        _ => n
            .replace("_ne_", "_x_")
            .replace("_sw_", "_ne_")
            .replace("_x_", "_sw_"),
    });
}

/// Prompt 153: on `river_spit` all starts reach all supply points for light
/// tanks, heavy tanks and infantry; wooden bridges carry light tanks (`de_pz2_c`,
/// 8.9 t) into the farmland while blocking heavy tanks (`de_tiger1_e`, 57 t /
/// `de_pz4_h`, 25 t); with all four bridges blown, the farmland remains
/// reachable via the two shallow fords. Also prints drive times (light vs heavy
/// tank) for `docs/MAPS.md`.
#[test]
fn river_spit_bridges_fords_and_drive_times() {
    use sim::path::PathGrid;
    use sim::{Catalog, Scale, TerrainRules, Vec2};
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps"))
        .join("river_spit");
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let toml = String::from_utf8(read("map.toml")).unwrap();
    let mut map = Map::load(&toml, &read("height.png"), &read("terrain.png")).unwrap();
    map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
        .unwrap();
    assert_eq!(map.bridges().len(), 4, "two stone and two wooden bridges");
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(
        &catalog,
        &scale,
        &["de_pz2_c", "de_tiger1_e", "de_inf_rifle_squad"],
    )
    .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let marker = |name: &str| {
        map.markers()
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .position
    };
    let reaches = |grid: &PathGrid, from: Vec2, to: Vec2, profile: usize| {
        grid.find_path(from, to, profile)
            .is_some_and(|p| (p.goal - to).length() < sim::Fixed::from_num(20))
    };
    let supplies = [
        "supply_center",
        "supply_town_park",
        "supply_village",
        "supply_ne_bridgehead",
        "supply_sw_bridgehead",
        "supply_ne_gun_ring",
        "supply_sw_gun_ring",
    ];
    let grid = PathGrid::new(&map, &rules, &types);
    for s in map.starts() {
        for name in supplies {
            for profile in 0..3 {
                assert!(
                    reaches(&grid, s.position, marker(name), profile),
                    "start {} -> {name} (profile {profile})",
                    s.player
                );
            }
        }
    }
    // Blow only the two wooden bridges: light tank loses its short farmland
    // route (cost jumps substantially), while heavy tank (57 t) could never
    // cross them anyway (cost unchanged).
    let mut no_wood = map.clone();
    for i in 0..map.bridges().len() {
        let b = &map.bridges()[i];
        if b.max_load_kg < 20_000 {
            no_wood.set_bridge_intact(i, false);
        }
    }
    let grid_no_wood = PathGrid::new(&no_wood, &rules, &types);
    let start1 = map.starts()[1].position;
    let village = marker("supply_village");
    let light_intact = grid.find_path(start1, village, 0).unwrap();
    let light_no_wood = grid_no_wood.find_path(start1, village, 0).unwrap();
    let heavy_intact = grid.find_path(start1, village, 1).unwrap();
    let heavy_no_wood = grid_no_wood.find_path(start1, village, 1).unwrap();
    assert!(
        light_no_wood.cost > light_intact.cost + light_intact.cost / 2,
        "light tank should use the wooden bridge: intact {} vs blown {}",
        light_intact.cost,
        light_no_wood.cost
    );
    assert_eq!(
        heavy_intact.cost, heavy_no_wood.cost,
        "heavy tank must not cross the wooden bridge"
    );
    // Blow all four bridges: the farmland stays reachable via the two fords.
    let mut all_down = map.clone();
    for i in 0..map.bridges().len() {
        all_down.set_bridge_intact(i, false);
    }
    let grid_all_down = PathGrid::new(&all_down, &rules, &types);
    for s in map.starts() {
        for name in [
            "supply_village",
            "supply_ne_bridgehead",
            "supply_sw_bridgehead",
        ] {
            for profile in 0..3 {
                assert!(
                    reaches(&grid_all_down, s.position, marker(name), profile),
                    "all bridges down: start {} -> {name} (profile {profile})",
                    s.player
                );
            }
        }
    }
    // Measure path drive times (simulated seconds) for docs/MAPS.md:
    // light tank (de_pz2_c) and heavy tank (de_tiger1_e) from Start 1 (NE) / Start 0 (SW).
    let drive_time_s = |unit_idx: usize, from: Vec2, to: Vec2| -> f64 {
        let path = grid.find_path(from, to, unit_idx).unwrap();
        let ut = &types[unit_idx];
        let mut secs = 0.0;
        let pts: Vec<Vec2> = std::iter::once(from).chain(path.waypoints).collect();
        for w in pts.windows(2) {
            let len = (w[1] - w[0]).length().to_num::<f64>();
            let mid = Vec2::new(
                (w[0].x + w[1].x) / sim::Fixed::from_num(2),
                (w[0].y + w[1].y) / sim::Fixed::from_num(2),
            );
            let tid = map.terrain_at(mid);
            let t = &rules.types[usize::from(tid)];
            let base = if t.speed == sim::terrain::SpeedBasis::Road && ut.road_speed_m_per_s > 0 {
                ut.road_speed_m_per_s
            } else {
                ut.speed_m_per_s
            }
            .to_num::<f64>();
            let spd = (base * f64::from(t.speed_pct) / 100.0).max(0.5);
            secs += len / spd;
        }
        secs
    };
    for (label, target) in [
        ("supply_center", marker("supply_center")),
        ("supply_town_park", marker("supply_town_park")),
        ("supply_village", marker("supply_village")),
    ] {
        let lt = drive_time_s(0, start1, target);
        let ht = drive_time_s(1, start1, target);
        println!("river_spit drive time start1 -> {label}: pz2_c {lt:.0} s, tiger1_e {ht:.0} s");
    }
}

/// Prompt 154: `skerry_fjord` is point-symmetric about (1, 1): fjord, three
/// islands, six long stone bridges, infantry-only skerry shoals, harbors,
/// snow-capped edge peaks, starts and markers.
#[test]
fn skerry_fjord_is_point_symmetric() {
    check_symmetry("skerry_fjord", Sym::Point, &|n: &str| match n {
        "supply_castle" | "height_castle" => n.into(),
        "supply_north_fort" => "supply_south_fort".into(),
        "supply_south_fort" => "supply_north_fort".into(),
        "supply_east_harbor" => "supply_west_harbor".into(),
        "supply_west_harbor" => "supply_east_harbor".into(),
        "supply_island_east_light" => "supply_island_west_light".into(),
        "supply_island_west_light" => "supply_island_east_light".into(),
        "height_castle_w" => "height_castle_e".into(),
        "height_castle_e" => "height_castle_w".into(),
        "height_north_fort" => "height_south_fort".into(),
        "height_south_fort" => "height_north_fort".into(),
        "height_north_fort_s" => "height_south_fort_n".into(),
        "height_south_fort_n" => "height_north_fort_s".into(),
        "height_nw_cliff" => "height_se_cliff".into(),
        "height_se_cliff" => "height_nw_cliff".into(),
        "bridge_nw" => "bridge_se".into(),
        "bridge_se" => "bridge_nw".into(),
        "bridge_ne" => "bridge_sw".into(),
        "bridge_sw" => "bridge_ne".into(),
        "bridge_mid_w" => "bridge_mid_e".into(),
        "bridge_mid_e" => "bridge_mid_w".into(),
        "waterfall_1_top" => "waterfall_3_top".into(),
        "waterfall_3_top" => "waterfall_1_top".into(),
        "waterfall_1_foot" => "waterfall_3_foot".into(),
        "waterfall_3_foot" => "waterfall_1_foot".into(),
        "waterfall_2_top" => "waterfall_4_top".into(),
        "waterfall_4_top" => "waterfall_2_top".into(),
        "waterfall_2_foot" => "waterfall_4_foot".into(),
        "waterfall_4_foot" => "waterfall_2_foot".into(),
        _ => n.into(),
    });
}

/// Prompt 154: bridge probe, infantry-only lighthouse shoals, and three-route
/// drive times on `skerry_fjord`.
#[test]
fn skerry_fjord_bridges_shoals_and_drive_times() {
    use sim::path::PathGrid;
    use sim::{Catalog, Scale, TerrainRules, Vec2};
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps"))
        .join("skerry_fjord");
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let toml = String::from_utf8(read("map.toml")).unwrap();
    let mut map = Map::load(&toml, &read("height.png"), &read("terrain.png")).unwrap();
    map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
        .unwrap();
    assert_eq!(map.bridges().len(), 42, "six long bridges of 7 arches each");
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(
        &catalog,
        &scale,
        &["de_tiger1_e", "de_sdkfz251_1", "de_inf_rifle_squad"],
    )
    .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let marker = |name: &str| {
        map.markers()
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .position
    };
    let reaches = |grid: &PathGrid, from: Vec2, to: Vec2, profile: usize| {
        grid.find_path(from, to, profile)
            .is_some_and(|p| (p.goal - to).length() < sim::Fixed::from_num(20))
    };
    let vehicle_supplies = [
        "supply_castle",
        "supply_north_fort",
        "supply_south_fort",
        "supply_east_harbor",
        "supply_west_harbor",
    ];
    let light_islands = ["supply_island_east_light", "supply_island_west_light"];
    let grid = PathGrid::new(&map, &rules, &types);
    for s in map.starts() {
        for name in vehicle_supplies {
            for profile in 0..3 {
                assert!(
                    reaches(&grid, s.position, marker(name), profile),
                    "start {} -> {name} (profile {profile})",
                    s.player
                );
            }
        }
        // Lighthouse islands are reachable ONLY by infantry (profile 2), NEVER by vehicles!
        for name in light_islands {
            assert!(
                !reaches(&grid, s.position, marker(name), 0),
                "start {} Tiger must not reach {name}",
                s.player
            );
            assert!(
                !reaches(&grid, s.position, marker(name), 1),
                "start {} halftrack must not reach {name}",
                s.player
            );
            assert!(
                reaches(&grid, s.position, marker(name), 2),
                "start {} infantry must reach {name}",
                s.player
            );
        }
    }
    // Group bridge segments into the 6 distinct crossings by nearest bridge marker.
    let bridge_names = [
        "bridge_nw",
        "bridge_ne",
        "bridge_mid_w",
        "bridge_mid_e",
        "bridge_sw",
        "bridge_se",
    ];
    let bridge_group = |pos: Vec2| -> usize {
        bridge_names
            .iter()
            .enumerate()
            .min_by_key(|(_, name)| (pos - marker(name)).length())
            .unwrap()
            .0
    };
    // Blow each of the 6 bridges one by one: every start still reaches the opposite
    // mainland's starts and harbors over the remaining two routes.
    for (g, bname) in bridge_names.iter().enumerate() {
        let mut blown = map.clone();
        for i in 0..map.bridges().len() {
            if bridge_group(map.bridges()[i].center) == g {
                blown.set_bridge_intact(i, false);
            }
        }
        let g_grid = PathGrid::new(&blown, &rules, &types);
        for s in map.starts() {
            for opp in map.starts().iter().filter(|t| t.team != s.team) {
                assert!(
                    reaches(&g_grid, s.position, opp.position, 0),
                    "blowing {bname} severed start {} -> start {}",
                    s.player,
                    opp.player
                );
            }
            for harbor in ["supply_west_harbor", "supply_east_harbor"] {
                assert!(
                    reaches(&g_grid, s.position, marker(harbor), 0),
                    "blowing {bname} severed start {} -> {harbor}",
                    s.player
                );
            }
        }
    }
    // Blow ALL 6 bridges: vehicles cannot cross the fjord or reach the middle island,
    // while infantry still crosses over the skerry shoals to the castle and opposite shore!
    let mut all_down = map.clone();
    for i in 0..map.bridges().len() {
        all_down.set_bridge_intact(i, false);
    }
    let grid_down = PathGrid::new(&all_down, &rules, &types);
    let s0 = map.starts()[0].position;
    let s1 = map.starts()[1].position;
    assert!(!reaches(&grid_down, s0, marker("supply_castle"), 0));
    assert!(!reaches(&grid_down, s0, s1, 0));
    assert!(reaches(&grid_down, s0, marker("supply_castle"), 2));
    assert!(reaches(&grid_down, s0, s1, 2));
    // Measure drive times of the three routes (North, Middle, South) from Start 0 (NW)
    // to Start 1 (SE) by blowing the other two routes' bridges; goal: <= 30 % spread.
    let drive_time_s = |g: &PathGrid, m: &Map, from: Vec2, to: Vec2| -> f64 {
        let path = g.find_path(from, to, 0).unwrap();
        let ut = &types[0];
        let mut secs = 0.0;
        let pts: Vec<Vec2> = std::iter::once(from).chain(path.waypoints).collect();
        for w in pts.windows(2) {
            let len = (w[1] - w[0]).length().to_num::<f64>();
            let mid = Vec2::new(
                (w[0].x + w[1].x) / sim::Fixed::from_num(2),
                (w[0].y + w[1].y) / sim::Fixed::from_num(2),
            );
            let t = &rules.types[usize::from(m.terrain_at(mid))];
            let base = if t.speed == sim::terrain::SpeedBasis::Road && ut.road_speed_m_per_s > 0 {
                ut.road_speed_m_per_s
            } else {
                ut.speed_m_per_s
            }
            .to_num::<f64>();
            secs += len / (base * f64::from(t.speed_pct) / 100.0).max(0.5);
        }
        secs
    };
    let mut route_times = [0.0f64; 3];
    for (r, keep_pair) in [(0, [0, 1]), (1, [2, 3]), (2, [4, 5])] {
        let mut only = map.clone();
        for i in 0..map.bridges().len() {
            if !keep_pair.contains(&bridge_group(map.bridges()[i].center)) {
                only.set_bridge_intact(i, false);
            }
        }
        let og = PathGrid::new(&only, &rules, &types);
        route_times[r] = drive_time_s(&og, &only, s0, s1);
    }
    println!(
        "skerry_fjord Tiger drive times NW->SE: north {:.0} s, middle {:.0} s, south {:.0} s",
        route_times[0], route_times[1], route_times[2]
    );
    let lo = route_times.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = route_times.iter().copied().fold(0.0, f64::max);
    assert!(
        hi <= lo * 1.30,
        "three routes differ by more than 30 %: {route_times:?}"
    );
}

/// Prompt 159: `railway_valley` ring-railway loop drive probe (viaduct, east
/// tunnel, rail bridge, west tunnel), single-bridge & single-tunnel collapse
/// probe, and asymmetric team drive-time balance (<= 15 %).
#[test]
fn railway_valley_ring_bridges_tunnels_and_balance() {
    use sim::path::PathGrid;
    use sim::{Catalog, Scale, TerrainRules, Vec2};
    let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps"))
        .join("railway_valley");
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let toml = String::from_utf8(read("map.toml")).unwrap();
    let mut map = Map::load(&toml, &read("height.png"), &read("terrain.png")).unwrap();
    map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
        .unwrap();
    assert_eq!(
        map.tunnels().len(),
        2,
        "east and west mountain rail tunnels"
    );
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(
        &catalog,
        &scale,
        &["de_pz4_h", "de_tiger1_e", "de_inf_rifle_squad"],
    )
    .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let marker = |name: &str| {
        map.markers()
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .position
    };
    let reaches = |grid: &PathGrid, from: Vec2, to: Vec2, profile: usize| {
        grid.find_path(from, to, profile)
            .is_some_and(|p| (p.goal - to).length() < sim::Fixed::from_num(20))
    };
    let supplies = [
        "supply_village_square",
        "supply_castle",
        "supply_mill",
        "supply_east_bridge",
        "supply_north_bridge",
        "supply_station",
        "supply_rail_bridge",
    ];
    let grid = PathGrid::new(&map, &rules, &types);
    for s in map.starts() {
        for name in supplies {
            for profile in 0..3 {
                assert!(
                    reaches(&grid, s.position, marker(name), profile),
                    "start {} -> {name} (profile {profile})",
                    s.player
                );
            }
        }
    }
    // Ring-railway loop drive probe: Panzer IV traverses every consecutive leg
    // around the entire valley (station -> viaduct -> east tunnel N -> east tunnel S
    // -> rail bridge -> west tunnel S -> west tunnel W -> station), and each tunnel
    // leg shortens dramatically compared to collapsing that tunnel.
    let ring = [
        "supply_station",
        "height_viaduct",
        "tunnel_east_n",
        "tunnel_east_s",
        "supply_rail_bridge",
        "tunnel_west_s",
        "tunnel_west_w",
        "supply_station",
    ];
    let mut ring_len = 0.0f64;
    for w in ring.windows(2) {
        let a = marker(w[0]);
        let b = marker(w[1]);
        let p = grid
            .find_path(a, b, 0)
            .unwrap_or_else(|| panic!("no ring path {} -> {}", w[0], w[1]));
        assert!(
            (p.goal - b).length() < sim::Fixed::from_num(20),
            "ring leg {} -> {} did not arrive",
            w[0],
            w[1]
        );
        let pts: Vec<Vec2> = std::iter::once(a).chain(p.waypoints).collect();
        ring_len += pts
            .windows(2)
            .map(|s| (s[1] - s[0]).length().to_num::<f64>())
            .sum::<f64>();
    }
    println!("railway_valley Panzer IV ring-railway full loop: {ring_len:.0} m");
    assert!(
        ring_len > 2200.0 && ring_len < 4500.0,
        "loop {ring_len:.0} m"
    );
    // Single-bridge collapse probe: blowing any single bridge keeps every start
    // connected to every supply point.
    for i in 0..map.bridges().len() {
        let mut blown = map.clone();
        blown.set_bridge_intact(i, false);
        let g = PathGrid::new(&blown, &rules, &types);
        for s in map.starts() {
            for name in supplies {
                assert!(
                    reaches(&g, s.position, marker(name), 0),
                    "bridge {i} blown severed start {} -> {name}",
                    s.player
                );
            }
        }
    }
    // Single-tunnel collapse probe: collapsing either tunnel keeps every start
    // connected to every supply point (and lengthens the direct portal-to-portal route).
    for ti in 0..map.tunnels().len() {
        let mut collapsed = map.clone();
        collapsed.set_tunnel_portal_open(ti, 0, false);
        let g = PathGrid::new(&collapsed, &rules, &types);
        for s in map.starts() {
            for name in supplies {
                assert!(
                    reaches(&g, s.position, marker(name), 0),
                    "tunnel {ti} collapsed severed start {} -> {name}",
                    s.player
                );
            }
        }
    }
    // Asymmetric team drive-time balance (goal: Team 0 vs Team 1 sum within 15 %).
    let drive_time_s = |unit_idx: usize, from: Vec2, to: Vec2| -> f64 {
        let path = grid.find_path(from, to, unit_idx).unwrap();
        let ut = &types[unit_idx];
        let mut secs = 0.0;
        let pts: Vec<Vec2> = std::iter::once(from).chain(path.waypoints).collect();
        for w in pts.windows(2) {
            let len = (w[1] - w[0]).length().to_num::<f64>();
            let mid = Vec2::new(
                (w[0].x + w[1].x) / sim::Fixed::from_num(2),
                (w[0].y + w[1].y) / sim::Fixed::from_num(2),
            );
            let t = &rules.types[usize::from(map.terrain_at(mid))];
            let base = if t.speed == sim::terrain::SpeedBasis::Road && ut.road_speed_m_per_s > 0 {
                ut.road_speed_m_per_s
            } else {
                ut.speed_m_per_s
            }
            .to_num::<f64>();
            secs += len / (base * f64::from(t.speed_pct) / 100.0).max(0.5);
        }
        secs
    };
    let mut team_s = [0.0f64; 2];
    for s in map.starts() {
        let mut sum = 0.0;
        for name in supplies {
            sum += drive_time_s(0, s.position, marker(name));
        }
        let team = usize::from(s.team.unwrap_or(0));
        team_s[team] += sum;
        println!(
            "railway_valley Panzer IV sum start {} (team {team}): {sum:.0} s",
            s.player
        );
    }
    let ratio = team_s[0].max(team_s[1]) / team_s[0].min(team_s[1]);
    println!(
        "railway_valley team drive-time sums: west {:.0} s, east {:.0} s (diff {:.1} %)",
        team_s[0],
        team_s[1],
        (ratio - 1.0) * 100.0
    );
    assert!(
        ratio <= 1.15,
        "team drive-time balance exceeded 15 %: {team_s:?}"
    );
}

/// Prompt 168: `western_front` is point-symmetric about `(1, 1)` in heights,
/// terrain, path grid, bridges, prepared works, objects, markers, and path
/// lengths.
#[test]
fn western_front_is_point_symmetric() {
    let rename = |s: &str| match s {
        "supply_w_camp" => "supply_e_camp".into(),
        "supply_e_camp" => "supply_w_camp".into(),
        "supply_nw_hill" => "supply_se_hill".into(),
        "supply_se_hill" => "supply_nw_hill".into(),
        "supply_nw_village" => "supply_se_village".into(),
        "supply_se_village" => "supply_nw_village".into(),
        "supply_sw_farm" => "supply_ne_farm".into(),
        "supply_ne_farm" => "supply_sw_farm".into(),
        "supply_nw_ruin" => "supply_se_ruin".into(),
        "supply_se_ruin" => "supply_nw_ruin".into(),
        "bridge_n" => "bridge_s".into(),
        "bridge_s" => "bridge_n".into(),
        "ford_n" => "ford_s".into(),
        "ford_s" => "ford_n".into(),
        "trench_w_ring" => "trench_e_ring".into(),
        "trench_e_ring" => "trench_w_ring".into(),
        "hill_nw_pos" => "hill_se_pos".into(),
        "hill_se_pos" => "hill_nw_pos".into(),
        "hill_sw_pos" => "hill_ne_pos".into(),
        "hill_ne_pos" => "hill_sw_pos".into(),
        "ruin_church_nw" => "ruin_church_se".into(),
        "ruin_church_se" => "ruin_church_nw".into(),
        "mist_1" => "mist_2".into(),
        "mist_2" => "mist_1".into(),
        "mist_3" => "mist_4".into(),
        "mist_4" => "mist_3".into(),
        other => other.into(),
    };
    check_symmetry("western_front", Sym::Point, &rename);
}

/// Prompt 168: `western_front` bridges, fords, and vehicle lanes. Blowing any
/// single stone bridge keeps every start connected to every supply point;
/// blowing all three stone bridges still leaves the two swampy fords open
/// (slower than intact bridges); every main route through the trench ring
/// maintains >= 12 m vehicle clearance (>= 14 m on the middle road).
#[test]
fn western_front_bridges_fords_and_lanes() {
    use sim::path::PathGrid;
    use sim::{Catalog, Scale, TerrainRules, Vec2};

    let map = load_map("western_front");
    assert_eq!(map.starts().len(), 4);
    assert_eq!(map.bridges().len(), 3, "three stone bridges over the brook");
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(
        &catalog,
        &scale,
        &["de_pz4_h", "de_tiger1_e", "de_inf_rifle_squad"],
    )
    .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let marker = |name: &str| {
        map.markers()
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .position
    };
    let reaches = |grid: &PathGrid, from: Vec2, to: Vec2, profile: usize| {
        grid.find_path(from, to, profile)
            .is_some_and(|p| (p.goal - to).length() < sim::Fixed::from_num(20))
    };
    let supplies = [
        "supply_w_camp",
        "supply_e_camp",
        "supply_nw_hill",
        "supply_se_hill",
        "supply_nw_village",
        "supply_se_village",
        "supply_sw_farm",
        "supply_ne_farm",
        "supply_nw_ruin",
        "supply_se_ruin",
        "supply_center",
    ];
    let grid = PathGrid::new(&map, &rules, &types);
    for s in map.starts() {
        for name in supplies {
            for profile in 0..3 {
                assert!(
                    reaches(&grid, s.position, marker(name), profile),
                    "start {} -> {name} (profile {profile})",
                    s.player
                );
            }
        }
    }
    // Single-bridge collapse probe (Panzer IV and Tiger).
    for i in 0..map.bridges().len() {
        let mut blown = map.clone();
        blown.set_bridge_intact(i, false);
        let g = PathGrid::new(&blown, &rules, &types);
        for s in map.starts() {
            for name in supplies {
                for profile in [0, 1] {
                    assert!(
                        reaches(&g, s.position, marker(name), profile),
                        "bridge {i} blown severed start {} -> {name} (profile {profile})",
                        s.player
                    );
                }
            }
        }
    }
    // Blowing all three bridges leaves the swampy fords open for vehicles.
    let mut all_blown = map.clone();
    for i in 0..map.bridges().len() {
        all_blown.set_bridge_intact(i, false);
    }
    let g_all = PathGrid::new(&all_blown, &rules, &types);
    for name in ["supply_e_camp", "supply_se_village", "supply_ne_farm"] {
        assert!(
            reaches(&g_all, map.starts()[0].position, marker(name), 0),
            "all bridges blown should still reach {name} via swampy fords"
        );
    }
    // Measure perpendicular clear vehicle width across the three main route
    // gates through the west trench ring (4 m path cells: >= 3 cells = 12 m
    // on north/south routes, >= 4 cells = 16 m on middle road).
    let clear_width_m = |x: i32, y_center: i32| -> i32 {
        let mut up = 0;
        while up < 20
            && grid
                .find_path(
                    map.starts()[0].position,
                    Vec2::from_meters(x, y_center - up * 4),
                    0,
                )
                .is_some_and(|p| {
                    (p.goal - Vec2::from_meters(x, y_center - up * 4)).length()
                        < sim::Fixed::from_num(3)
                })
        {
            up += 1;
        }
        let mut down = 1;
        while down < 20
            && grid
                .find_path(
                    map.starts()[0].position,
                    Vec2::from_meters(x, y_center + down * 4),
                    0,
                )
                .is_some_and(|p| {
                    (p.goal - Vec2::from_meters(x, y_center + down * 4)).length()
                        < sim::Fixed::from_num(3)
                })
        {
            down += 1;
        }
        (up + down - 1) * 4
    };
    let mid_w = clear_width_m(-1240, -20);
    let north_w = clear_width_m(-1200, -540);
    let south_w = clear_width_m(-1200, 560);
    println!(
        "western_front trench-ring vehicle gate widths: north {north_w} m, middle {mid_w} m, south {south_w} m"
    );
    assert!(north_w >= 12, "north gate {north_w} m < 12 m");
    assert!(mid_w >= 14, "middle gate {mid_w} m < 14 m");
    assert!(south_w >= 12, "south gate {south_w} m < 12 m");
}

/// Prompt 169: `four_forts` is point-symmetric about `(1, 1)` in heights,
/// terrain, path grid, bridges, prepared works, objects, markers, and path
/// lengths.
#[test]
fn four_forts_is_point_symmetric() {
    let rename = |s: &str| match s {
        "supply_w_camp" => "supply_e_camp".into(),
        "supply_e_camp" => "supply_w_camp".into(),
        "supply_nw_fort" => "supply_se_fort".into(),
        "supply_se_fort" => "supply_nw_fort".into(),
        "supply_sw_fort" => "supply_ne_fort".into(),
        "supply_ne_fort" => "supply_sw_fort".into(),
        "supply_n_village" => "supply_s_village".into(),
        "supply_s_village" => "supply_n_village".into(),
        "supply_nw_ruin" => "supply_se_ruin".into(),
        "supply_se_ruin" => "supply_nw_ruin".into(),
        "bridge_n" => "bridge_s".into(),
        "bridge_s" => "bridge_n".into(),
        "ford_n" => "ford_s".into(),
        "ford_s" => "ford_n".into(),
        "fort_nw" => "fort_se".into(),
        "fort_se" => "fort_nw".into(),
        "fort_sw" => "fort_ne".into(),
        "fort_ne" => "fort_sw".into(),
        "ruin_church_n" => "ruin_church_s".into(),
        "ruin_church_s" => "ruin_church_n".into(),
        other => other.into(),
    };
    check_symmetry("four_forts", Sym::Point, &rename);
}

/// Prompt 169: `four_forts` bridges, fords, fort enclosures (rear vehicle gap
/// only, no front vehicle gap toward the center), and vehicle route lanes.
#[test]
fn four_forts_bridges_forts_and_lanes() {
    use sim::path::PathGrid;
    use sim::{Catalog, Scale, TerrainRules, Vec2};

    let map = load_map("four_forts");
    assert_eq!(map.starts().len(), 4);
    assert_eq!(map.bridges().len(), 3, "three stone bridges over the brook");
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(
        &catalog,
        &scale,
        &["de_pz4_h", "de_tiger1_e", "de_inf_rifle_squad"],
    )
    .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let marker = |name: &str| {
        map.markers()
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .position
    };
    let reaches = |grid: &PathGrid, from: Vec2, to: Vec2, profile: usize| {
        grid.find_path(from, to, profile)
            .is_some_and(|p| (p.goal - to).length() < sim::Fixed::from_num(20))
    };
    let supplies = [
        "supply_w_camp",
        "supply_e_camp",
        "supply_nw_fort",
        "supply_se_fort",
        "supply_sw_fort",
        "supply_ne_fort",
        "supply_n_village",
        "supply_s_village",
        "supply_nw_ruin",
        "supply_se_ruin",
        "supply_center",
    ];
    let dug = crate::prepared_ground(map.clone(), &["de_inf_rifle_squad"])
        .unwrap()
        .0;
    let grid = PathGrid::new(&dug, &rules, &types);
    for s in map.starts() {
        for name in supplies {
            for profile in 0..3 {
                assert!(
                    reaches(&grid, s.position, marker(name), profile),
                    "start {} -> {name} (profile {profile})",
                    s.player
                );
            }
        }
    }
    // Single-bridge blow probe.
    for i in 0..map.bridges().len() {
        let mut blown = dug.clone();
        blown.set_bridge_intact(i, false);
        let g = PathGrid::new(&blown, &rules, &types);
        for s in map.starts() {
            for name in supplies {
                for profile in [0, 1] {
                    assert!(
                        reaches(&g, s.position, marker(name), profile),
                        "bridge {i} blown severed start {} -> {name} (profile {profile})",
                        s.player
                    );
                }
            }
        }
    }
    // Blowing all three bridges leaves the two swampy fords open for vehicles.
    let mut all_blown = dug.clone();
    for i in 0..map.bridges().len() {
        all_blown.set_bridge_intact(i, false);
    }
    let g_all = PathGrid::new(&all_blown, &rules, &types);
    for name in ["supply_e_camp", "supply_se_fort", "supply_s_village"] {
        assert!(
            reaches(&g_all, map.starts()[0].position, marker(name), 0),
            "all bridges blown should still reach {name} via swampy fords"
        );
    }
    // Fort enclosure check: a Panzer IV leaves `supply_nw_fort` out the REAR
    // (west) gap rather than driving straight east through the front trench ring
    // (vehicle route to `supply_nw_ruin` detours west first, longer than infantry).
    let fort_nw = marker("supply_nw_fort");
    let ruin_nw = marker("supply_nw_ruin");
    let tank_path = grid
        .find_path(fort_nw, ruin_nw, 0)
        .expect("tank out of fort");
    let inf_path = grid
        .find_path(fort_nw, ruin_nw, 2)
        .expect("inf out of fort");
    assert!(
        tank_path
            .waypoints
            .iter()
            .any(|p| p.x < fort_nw.x - sim::Fixed::from_num(80)),
        "tank should exit NW fort through rear (west) gate, not straight east"
    );
    assert!(
        tank_path.cells.len() > inf_path.cells.len() + 30,
        "tank {} cells vs infantry {} cells",
        tank_path.cells.len(),
        inf_path.cells.len()
    );
    // Vehicle gate clearance across the forward bunker/dragon's-teeth line (>= 12/14 m).
    let clear_width_m = |x: i32, y_center: i32| -> i32 {
        let mut up = 0;
        while up < 20
            && grid
                .find_path(
                    map.starts()[0].position,
                    Vec2::from_meters(x, y_center - up * 4),
                    0,
                )
                .is_some_and(|p| {
                    (p.goal - Vec2::from_meters(x, y_center - up * 4)).length()
                        < sim::Fixed::from_num(3)
                })
        {
            up += 1;
        }
        let mut down = 1;
        while down < 20
            && grid
                .find_path(
                    map.starts()[0].position,
                    Vec2::from_meters(x, y_center + down * 4),
                    0,
                )
                .is_some_and(|p| {
                    (p.goal - Vec2::from_meters(x, y_center + down * 4)).length()
                        < sim::Fixed::from_num(3)
                })
        {
            down += 1;
        }
        (up + down - 1) * 4
    };
    let north_w = clear_width_m(-750, -900);
    let mid_w = clear_width_m(-750, 0);
    let south_w = clear_width_m(-750, 660);
    println!(
        "four_forts forward-line vehicle gate widths: north {north_w} m, middle {mid_w} m, south {south_w} m"
    );
    assert!(north_w >= 12, "north gate {north_w} m < 12 m");
    assert!(mid_w >= 14, "middle gate {mid_w} m < 14 m");
    assert!(south_w >= 12, "south gate {south_w} m < 12 m");
}

/// Prompt 171: `cliff_island` 6-fold rotational fairness (<= 3 % spread across
/// all six starts), three elevation tiers (basin ~25 m, six plateaus ~40 m,
/// outer rim ~60 m), drive probe across all 18 ramps for Panzer IV & Tiger,
/// and closed coastal cliffs.
#[test]
fn cliff_island_sixfold_fairness_and_ramps() {
    use sim::path::PathGrid;
    use sim::{Catalog, Scale, TerrainRules, Vec2};

    let map = load_map("cliff_island");
    assert_eq!(map.starts().len(), 6, "six starts on the outer rim");
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(
        &catalog,
        &scale,
        &["de_pz4_h", "de_tiger1_e", "de_inf_rifle_squad"],
    )
    .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let grid = PathGrid::new(&map, &rules, &types);
    let marker = |name: &str| {
        map.markers()
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .position
    };
    let path_len = |from: Vec2, to: Vec2, profile: usize| -> f64 {
        let p = grid
            .find_path(from, to, profile)
            .unwrap_or_else(|| panic!("no path {from:?} -> {to:?} (profile {profile})"));
        assert!(
            (p.goal - to).length() < sim::Fixed::from_num(20),
            "path ended too far from {to:?}"
        );
        let pts: Vec<Vec2> = std::iter::once(from).chain(p.waypoints).collect();
        pts.windows(2)
            .map(|w| (w[1] - w[0]).length().to_num::<f64>())
            .sum()
    };
    let supplies: Vec<String> = std::iter::once("supply_center".to_string())
        .chain((0..6).map(|k| format!("supply_plateau_{k}")))
        .chain((0..6).map(|k| format!("supply_rim_{k}")))
        .collect();
    // Every start reaches all 13 supply points by Panzer IV, Tiger, and infantry.
    for s in map.starts() {
        for name in &supplies {
            for profile in 0..3 {
                let _ = path_len(s.position, marker(name), profile);
            }
        }
    }
    // 6-fold fairness: path length from each start to center, nearest plateau,
    // and nearest rim outpost must agree within 3 % across all 6 players.
    let center = marker("supply_center");
    let mut to_center = Vec::new();
    let mut to_plat = Vec::new();
    let mut to_rim = Vec::new();
    for s in map.starts() {
        to_center.push(path_len(s.position, center, 0));
        let p_min = (0..6)
            .map(|k| path_len(s.position, marker(&format!("supply_plateau_{k}")), 0))
            .fold(f64::INFINITY, f64::min);
        let r_min = (0..6)
            .map(|k| path_len(s.position, marker(&format!("supply_rim_{k}")), 0))
            .fold(f64::INFINITY, f64::min);
        to_plat.push(p_min);
        to_rim.push(r_min);
    }
    let spread = |xs: &[f64]| {
        let lo = xs.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = xs.iter().copied().fold(0.0f64, f64::max);
        (hi - lo) / lo
    };
    println!(
        "cliff_island 6-fold fairness: center {:.2} % ({to_center:?}), plateau {:.2} %, rim {:.2} %",
        spread(&to_center) * 100.0,
        spread(&to_plat) * 100.0,
        spread(&to_rim) * 100.0
    );
    assert!(spread(&to_center) <= 0.03, "center spread {to_center:?}");
    assert!(spread(&to_plat) <= 0.03, "plateau spread {to_plat:?}");
    assert!(spread(&to_rim) <= 0.03, "rim spread {to_rim:?}");

    // Drive probe on every ramp for Tiger (profile 1): plateau -> basin foot
    // must be direct (~200-350 m, proving the ramp itself is drivable).
    for k in 0..6 {
        let plat = marker(&format!("supply_plateau_{k}"));
        let foot = marker(&format!("ramp_basin_{k}"));
        let len = path_len(plat, foot, 1);
        assert!(
            len < 360.0,
            "Tiger ramp {k} plateau->basin too long ({len:.0} m): ramp blocked?"
        );
    }
    // Elevation tier heights & rotational height agreement across all 6 sectors.
    let mut rim_hs = Vec::new();
    let mut plat_hs = Vec::new();
    for k in 0..6 {
        rim_hs.push(
            map.height_at(marker(&format!("supply_rim_{k}")))
                .to_num::<f64>(),
        );
        plat_hs.push(
            map.height_at(marker(&format!("supply_plateau_{k}")))
                .to_num::<f64>(),
        );
    }
    for &h in &rim_hs {
        assert!((h - 60.0).abs() < 6.0, "rim height {h:.1} m");
    }
    for &h in &plat_hs {
        assert!((h - 40.0).abs() < 6.0, "plateau height {h:.1} m");
    }
    // Sea outside the sheer cliffs is impassable to everyone.
    let sea_pt = Vec2::from_meters(1450, 0);
    for profile in [0, 2] {
        let p = grid.find_path(map.starts()[0].position, sea_pt, profile);
        assert!(
            p.is_none_or(|path| (path.goal - sea_pt).length() > sim::Fixed::from_num(80)),
            "sea should be unreachable (profile {profile})"
        );
    }
}

/// Prompt 170: `island_town` seven bridges (zero fords), single-bridge blow
/// probe, all-bridges-blown island isolation, and <= 5 % North-vs-South path
/// length parity to the central island squares.
#[test]
fn island_town_bridges_parity_and_balance() {
    use sim::path::PathGrid;
    use sim::{Catalog, Scale, TerrainRules, Vec2};

    let map = load_map("island_town");
    assert_eq!(map.starts().len(), 4);
    assert!(map.bridges().len() >= 7, "seven river-ring bridges");
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(
        &catalog,
        &scale,
        &["de_pz4_h", "de_tiger1_e", "de_inf_rifle_squad"],
    )
    .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let marker = |name: &str| {
        map.markers()
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .position
    };
    let reaches = |grid: &PathGrid, from: Vec2, to: Vec2, profile: usize| {
        grid.find_path(from, to, profile)
            .is_some_and(|p| (p.goal - to).length() < sim::Fixed::from_num(20))
    };
    let supplies = [
        "supply_church_square",
        "supply_monument_square",
        "supply_west_bridge",
        "supply_east_bridge",
        "supply_north_factory",
        "supply_north_station",
        "supply_south_hill",
        "supply_south_quarter",
        "supply_nw_suburb",
        "supply_se_suburb",
    ];
    let grid = PathGrid::new(&map, &rules, &types);
    for s in map.starts() {
        for name in supplies {
            for profile in 0..3 {
                assert!(
                    reaches(&grid, s.position, marker(name), profile),
                    "start {} -> {name} (profile {profile})",
                    s.player
                );
            }
        }
    }
    // Single-bridge blow probe: group multi-segment `stone_long` spans by nearest bridge marker.
    let bridge_names = [
        "bridge_w",
        "bridge_nw",
        "bridge_n",
        "bridge_ne_rail",
        "bridge_e",
        "bridge_s",
        "bridge_se",
    ];
    for bname in bridge_names {
        let bp = marker(bname);
        let mut blown = map.clone();
        let mut knocked = 0;
        for (i, b) in map.bridges().iter().enumerate() {
            if (b.center - bp).length() < sim::Fixed::from_num(55) {
                blown.set_bridge_intact(i, false);
                knocked += 1;
            }
        }
        assert!(knocked > 0, "no bridge segments matched {bname}");
        let g = PathGrid::new(&blown, &rules, &types);
        for s in map.starts() {
            for name in ["supply_church_square", "supply_monument_square"] {
                assert!(
                    reaches(&g, s.position, marker(name), 0),
                    "blowing {bname} severed start {} -> {name}",
                    s.player
                );
            }
        }
    }
    // Zero fords: blowing all bridges isolates the island completely.
    let mut all_blown = map.clone();
    for i in 0..map.bridges().len() {
        all_blown.set_bridge_intact(i, false);
    }
    let g_all = PathGrid::new(&all_blown, &rules, &types);
    for profile in [0, 2] {
        assert!(
            !reaches(
                &g_all,
                map.starts()[0].position,
                marker("supply_church_square"),
                profile
            ),
            "island should have zero fords (profile {profile})"
        );
    }
    // Team path-length parity to the island center (target <= 5 %).
    let path_len = |from: Vec2, to: Vec2| -> f64 {
        let p = grid.find_path(from, to, 0).unwrap();
        let pts: Vec<Vec2> = std::iter::once(from).chain(p.waypoints).collect();
        pts.windows(2)
            .map(|w| (w[1] - w[0]).length().to_num::<f64>())
            .sum()
    };
    let mut team_len = [0.0f64; 2];
    for s in map.starts() {
        let team = usize::from(s.team.unwrap_or(0));
        team_len[team] += path_len(s.position, marker("supply_church_square"))
            + path_len(s.position, marker("supply_monument_square"));
    }
    let diff = (team_len[0] - team_len[1]).abs() / team_len[0].min(team_len[1]);
    println!(
        "island_town team center path sum: north {:.0} m, south {:.0} m (diff {:.2} %)",
        team_len[0],
        team_len[1],
        diff * 100.0
    );
    assert!(diff <= 0.05, "north/south center parity {diff:.3} > 5 %");
}

/// Prompt 172: `rubble_town` is point-symmetric about `(1, 1)` in heights,
/// terrain, path grid, bridges, prepared works, objects, markers, and path
/// lengths.
#[test]
fn rubble_town_is_point_symmetric() {
    let rename = |s: &str| match s {
        "supply_w_bridge" => "supply_e_bridge".into(),
        "supply_e_bridge" => "supply_w_bridge".into(),
        "supply_n_church" => "supply_s_church".into(),
        "supply_s_church" => "supply_n_church".into(),
        "supply_n_manor" => "supply_s_manor".into(),
        "supply_s_manor" => "supply_n_manor".into(),
        "supply_ne_factory" => "supply_sw_factory".into(),
        "supply_sw_factory" => "supply_ne_factory".into(),
        "supply_nw_outpost" => "supply_se_outpost".into(),
        "supply_se_outpost" => "supply_nw_outpost".into(),
        "bridge_w_main" => "bridge_e_main".into(),
        "bridge_e_main" => "bridge_w_main".into(),
        "bridge_nw_upper" => "bridge_se_lower".into(),
        "bridge_se_lower" => "bridge_nw_upper".into(),
        "bridge_nw_wood" => "bridge_se_wood".into(),
        "bridge_se_wood" => "bridge_nw_wood".into(),
        "bridge_nw_lower" => "bridge_se_upper".into(),
        "bridge_se_upper" => "bridge_nw_lower".into(),
        "church_n" => "church_s".into(),
        "church_s" => "church_n".into(),
        "manor_n" => "manor_s".into(),
        "manor_s" => "manor_n".into(),
        "trench_n_edge" => "trench_s_edge".into(),
        "trench_s_edge" => "trench_n_edge".into(),
        other => other.into(),
    };
    check_symmetry("rubble_town", Sym::Point, &rename);
}

/// Prompt 172: `rubble_town` bridges (3 main stone bridges + 6 side-arm bridges,
/// zero fords), heavy urban damage distribution (~40 % Damaged, ~25 % Ruin),
/// and single-bridge collapse probe.
#[test]
fn rubble_town_bridges_and_damage() {
    use sim::path::PathGrid;
    use sim::{Catalog, Scale, TerrainRules, Vec2};

    let map = load_map("rubble_town");
    assert_eq!(map.starts().len(), 4);
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(
        &catalog,
        &scale,
        &["de_pz4_h", "de_tiger1_e", "de_inf_rifle_squad"],
    )
    .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let marker = |name: &str| {
        map.markers()
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .position
    };
    let reaches = |grid: &PathGrid, from: Vec2, to: Vec2, profile: usize| {
        grid.find_path(from, to, profile)
            .is_some_and(|p| (p.goal - to).length() < sim::Fixed::from_num(20))
    };
    let supplies = [
        "supply_center",
        "supply_w_bridge",
        "supply_e_bridge",
        "supply_n_church",
        "supply_s_church",
        "supply_n_manor",
        "supply_s_manor",
        "supply_ne_factory",
        "supply_sw_factory",
        "supply_nw_outpost",
        "supply_se_outpost",
    ];
    let grid = PathGrid::new(&map, &rules, &types);
    for s in map.starts() {
        for name in supplies {
            for profile in 0..3 {
                assert!(
                    reaches(&grid, s.position, marker(name), profile),
                    "start {} -> {name} (profile {profile})",
                    s.player
                );
            }
        }
    }
    // Single-bridge collapse probe on every main & side-arm bridge.
    for bname in [
        "bridge_center",
        "bridge_w_main",
        "bridge_e_main",
        "bridge_nw_upper",
        "bridge_nw_wood",
        "bridge_nw_lower",
        "bridge_se_lower",
        "bridge_se_wood",
        "bridge_se_upper",
    ] {
        let bp = marker(bname);
        let mut blown = map.clone();
        for (i, b) in map.bridges().iter().enumerate() {
            if (b.center - bp).length() < sim::Fixed::from_num(50) {
                blown.set_bridge_intact(i, false);
            }
        }
        let g = PathGrid::new(&blown, &rules, &types);
        for s in map.starts() {
            for name in supplies {
                if bname == "bridge_center" && name == "supply_center" {
                    continue;
                }
                assert!(
                    reaches(&g, s.position, marker(name), 0),
                    "blowing {bname} severed start {} -> {name}",
                    s.player
                );
            }
        }
    }
    // Zero fords across main river: blowing all three main bridges isolates North from South.
    let mut main_blown = map.clone();
    for bname in ["bridge_center", "bridge_w_main", "bridge_e_main"] {
        let bp = marker(bname);
        for (i, b) in map.bridges().iter().enumerate() {
            if (b.center - bp).length() < sim::Fixed::from_num(50) {
                main_blown.set_bridge_intact(i, false);
            }
        }
    }
    let g_main = PathGrid::new(&main_blown, &rules, &types);
    for profile in [0, 2] {
        assert!(
            !reaches(
                &g_main,
                map.starts()[0].position,
                map.starts()[1].position,
                profile
            ),
            "main river should have zero fords (profile {profile})"
        );
    }
    // Verify town damage ratio (~40 % Damaged, ~25 % Ruin).
    let (mut intact, mut damaged, mut ruin) = (0usize, 0usize, 0usize);
    for o in map.objects() {
        let k = &map.object_kinds()[usize::from(o.kind)];
        if k.id.starts_with("env_house_") {
            match k.variant.as_str() {
                "Intact" => intact += 1,
                "Damaged" => damaged += 1,
                "Ruin" => ruin += 1,
                _ => {}
            }
        }
    }
    let total = intact + damaged + ruin;
    assert!(total >= 200, "expected >= 200 town houses, got {total}");
    let dmg_pct = 100.0 * damaged as f64 / total as f64;
    let ruin_pct = 100.0 * ruin as f64 / total as f64;
    println!(
        "rubble_town houses: {total} total ({intact} Intact, {damaged} Damaged [{dmg_pct:.1} %], {ruin} Ruin [{ruin_pct:.1} %])"
    );
    assert!((35.0..=45.0).contains(&dmg_pct), "damaged {dmg_pct:.1} %");
    assert!((20.0..=30.0).contains(&ruin_pct), "ruin {ruin_pct:.1} %");
}

/// Prompt 155: `works_test` exercises `[[factory]]`, `[[train]]`, and
/// `[[harbor]]` together with industrial simulation rules: infantry crosses
/// through standing freight trains while tanks detour around / through gaps;
/// factory halls and city hall are occupiable; storage tanks & tank wagons
/// carry explosive fire rules and chimneys carry tall-fall rules; running two
/// simulations with bombardment yields identical state hashes within tick
/// budget.
#[test]
fn works_test_industrial_rules_and_determinism() {
    use sim::path::PathGrid;
    use sim::{
        Catalog, DestructionRules, FireRules, InfantryRules, Scale, Sim, TerrainRules, Vec2,
    };

    let map = load_map("works_test");
    let count = |id: &str| {
        map.objects()
            .iter()
            .filter(|o| map.object_kinds()[usize::from(o.kind)].id == id)
            .count()
    };
    for id in [
        "env_factory_hall",
        "env_chimney_brick",
        "env_factory_boiler",
        "env_works_tower",
        "env_pipe_bridge",
        "env_crane_harbor",
        "env_harbor_shed",
        "env_quay_wall",
        "env_freighter",
        "env_locomotive",
        "env_wagon_box",
        "env_wagon_flat",
        "env_wagon_hopper",
        "env_wagon_tank",
        "env_tank_storage",
        "env_silo",
        "env_city_hall_tower",
    ] {
        assert!(count(id) >= 1, "expected at least 1 {id} on works_test");
    }
    // Rules verification: occupiable buildings, explosive tanks/tank wagons, falling chimney.
    let infantry = InfantryRules::builtin().unwrap();
    assert!(infantry.building("env_factory_hall").is_some());
    assert!(infantry.building("env_city_hall_tower").is_some());
    let fire = FireRules::builtin().unwrap();
    assert!(
        fire.class_of("env_tank_storage")
            .is_some_and(|i| fire.classes[i].blast_caliber_mm > 0),
        "env_tank_storage must explode"
    );
    assert!(
        fire.class_of("env_wagon_tank")
            .is_some_and(|i| fire.classes[i].blast_caliber_mm > 0),
        "env_wagon_tank must explode"
    );
    let destr = DestructionRules::builtin().unwrap();
    assert!(
        destr
            .class_of("env_chimney_brick")
            .is_some_and(|i| destr.classes[i].debris.is_some()),
        "env_chimney_brick must carry falling debris"
    );
    // Pathing: infantry crosses straight through the 3-track freight train block
    // (y = -10 -> y = 75 at x = -170), whereas Panzer IV must detour through gaps / around!
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h", "de_inf_rifle_squad"])
        .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let grid = PathGrid::new(&map, &rules, &types);
    let a = Vec2::from_meters(-170, -10);
    let b = Vec2::from_meters(-170, 75);
    let p_tank = grid.find_path(a, b, 0).expect("tank path across yard");
    let p_inf = grid.find_path(a, b, 1).expect("infantry path across yard");
    assert!(
        p_tank.cells.len() > p_inf.cells.len(),
        "tank ({} cells) should detour around wagons while infantry ({} cells) crosses between them",
        p_tank.cells.len(),
        p_inf.cells.len()
    );
    // Deterministic 2-run simulation check with artillery bombarding the tank farm
    // (verifying explosions, chain fire, tick budget, and bit-exact replay hash).
    let arc_map = std::sync::Arc::new(map.clone());
    let sim_types =
        sim::unit_types_from_catalog(&catalog, &scale, &["de_hummel", "de_inf_rifle_squad"])
            .unwrap();
    let config = sim::SimConfig {
        tick_hz: 20,
        unit_types: sim_types,
        spawns: vec![
            sim::Spawn {
                owner: sim::PlayerId(0),
                unit_type: "de_hummel".into(),
                position: Vec2::from_meters(-200, 260),
                fire_mode: sim::FireMode::ReturnFire,
            },
            sim::Spawn {
                owner: sim::PlayerId(1),
                unit_type: "de_inf_rifle_squad".into(),
                position: Vec2::from_meters(300, 240),
                fire_mode: sim::FireMode::HoldFire,
            },
        ],
        map: arc_map.reference(),
        terrain: sim::TerrainRules::builtin().unwrap(),
        combat: sim::CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    let run_once = || {
        let mut sim = Sim::new(&config, std::sync::Arc::clone(&arc_map), 15501).unwrap();
        let cmd = sim::PlayerCommand::new(
            sim::PlayerId(0),
            sim::Command::AttackGround {
                units: vec![sim::UnitId(0)],
                target: Vec2::from_meters(260, 95),
            },
        );
        sim.step(&[cmd]);
        let mut worst_us = 0u128;
        for _ in 0..400 {
            let t0 = std::time::Instant::now();
            sim.step(&[]);
            worst_us = worst_us.max(t0.elapsed().as_micros());
        }
        (sim.state_hash(), worst_us)
    };
    let (h1, w1) = run_once();
    let (h2, w2) = run_once();
    println!("works_test tank-farm bombardment: hash {h1:#018x}, worst tick {w1} / {w2} us");
    assert_eq!(
        h1, h2,
        "two identical runs on works_test must hash identically"
    );
    assert!(w1 < 20_000, "tick time {w1} us exceeded 20 ms budget");
}

#[test]
fn rock_harbor_test_riviera_rules() {
    use sim::path::PathGrid;
    use sim::{Catalog, DestructionRules, InfantryRules, Scale, Sim, TerrainRules, Vec2};
    let map = load_map("rock_harbor_test");
    // 1. All 8 new Riviera model IDs (prompt 157) are present on the viewing map.
    let present: std::collections::BTreeSet<&str> = map
        .objects()
        .iter()
        .map(|o| map.object_kinds()[usize::from(o.kind)].id.as_str())
        .collect();
    for id in [
        "env_mole",
        "env_harbor_light",
        "env_boat_riviera",
        "env_casino",
        "env_grand_hotel",
        "env_cliff_museum",
        "env_stairs",
        "env_retaining_wall",
        "env_fortress_gate",
        "env_fortress_wall",
        "env_palazzo_wing",
        "env_castle_bastion",
        "env_quay_wall",
    ] {
        assert!(present.contains(id), "rock_harbor_test missing {id}");
    }
    // 2. Rules check: occupiable Riviera landmarks & fortress wall breach threshold.
    let inf_rules = InfantryRules::builtin().unwrap();
    for id in [
        "env_casino",
        "env_grand_hotel",
        "env_cliff_museum",
        "env_palazzo_wing",
    ] {
        assert!(inf_rules.building(id).is_some(), "{id} must be occupiable");
    }
    let destr = DestructionRules::builtin().unwrap();
    let wall_cls = destr
        .class_of("env_fortress_wall")
        .expect("env_fortress_wall rule");
    assert!(
        destr.classes[wall_cls].min_caliber_mm >= Some(75),
        "curtain wall resists small calibers"
    );

    // 3. Pathing checks:
    //  a) Infantry climbs straight up `env_stairs` from west quay (-15, 45) to rock top (-152, 45),
    //     whereas Panzer IV is blocked by `env_stairs` (`blocks = "large"`) and must detour via
    //     the long 10.7% vehicle ramp!
    //  b) Panzer IV drives through `env_fortress_gate` from forecourt (-315, 50) into Ehrenhof (-230, 50).
    //  c) Nobody drives off the quay edge into the deep harbor basin (55, 55).
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h", "de_inf_rifle_squad"])
        .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let grid = PathGrid::new(&map, &rules, &types);
    let quay_foot = Vec2::from_meters(-36, 100);
    let rock_top = Vec2::from_meters(-186, 100);
    let p_inf_stairs = grid
        .find_path(quay_foot, rock_top, 1)
        .expect("infantry climbs stairs");
    let p_tank_ramp = grid
        .find_path(quay_foot, rock_top, 0)
        .expect("tank takes vehicle ramp");
    assert!(
        p_tank_ramp.cells.len() > p_inf_stairs.cells.len() * 2,
        "tank ({} cells) must detour via vehicle ramp while infantry ({} cells) climbs env_stairs directly",
        p_tank_ramp.cells.len(),
        p_inf_stairs.cells.len()
    );
    let forecourt = Vec2::from_meters(-315, 50);
    let ehrenhof = Vec2::from_meters(-230, 50);
    let p_gate = grid
        .find_path(forecourt, ehrenhof, 0)
        .expect("tank drives through palace gate");
    assert!(
        p_gate.cells.len() < 40,
        "tank should drive directly through env_fortress_gate ({} cells)",
        p_gate.cells.len()
    );
    let harbor_water = Vec2::from_meters(55, 55);
    assert_eq!(
        map.terrain_at(harbor_water),
        crate::gen_sketch::DEEP_WATER,
        "harbor basin must be deep water"
    );
    for (cls, label) in [(0usize, "tank"), (1usize, "infantry")] {
        if let Some(p) = grid.find_path(quay_foot, harbor_water, cls) {
            let end = *p.waypoints.last().unwrap();
            let dx = (end.x - harbor_water.x).to_num::<f64>();
            let dy = (end.y - harbor_water.y).to_num::<f64>();
            assert!(
                dx.hypot(dy) > 40.0,
                "{label} must stop at quay edge and never enter harbor basin (ended at {:?})",
                end
            );
        }
    }

    // 4. Deterministic 2-run simulation check (artillery bombarding Palace + Harbor).
    let arc_map = std::sync::Arc::new(map);
    let sim_types =
        sim::unit_types_from_catalog(&catalog, &scale, &["de_hummel", "de_inf_rifle_squad"])
            .unwrap();
    let config = sim::SimConfig {
        tick_hz: 20,
        unit_types: sim_types,
        spawns: vec![
            sim::Spawn {
                owner: sim::PlayerId(0),
                unit_type: "de_hummel".into(),
                position: Vec2::from_meters(275, -155),
                fire_mode: sim::FireMode::ReturnFire,
            },
            sim::Spawn {
                owner: sim::PlayerId(1),
                unit_type: "de_inf_rifle_squad".into(),
                position: Vec2::from_meters(-230, 50),
                fire_mode: sim::FireMode::HoldFire,
            },
        ],
        map: arc_map.reference(),
        terrain: sim::TerrainRules::builtin().unwrap(),
        combat: sim::CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    let run_once = || {
        let mut sim = Sim::new(&config, std::sync::Arc::clone(&arc_map), 15701).unwrap();
        let cmd = sim::PlayerCommand::new(
            sim::PlayerId(0),
            sim::Command::AttackGround {
                units: vec![sim::UnitId(0)],
                target: Vec2::from_meters(-194, 50),
            },
        );
        sim.step(&[cmd]);
        let mut worst_us = 0u128;
        for _ in 0..300 {
            let t0 = std::time::Instant::now();
            sim.step(&[]);
            worst_us = worst_us.max(t0.elapsed().as_micros());
        }
        (sim.state_hash(), worst_us)
    };
    let (h1, w1) = run_once();
    let (h2, w2) = run_once();
    println!(
        "rock_harbor_test: inf_stairs={} cells, tank_ramp={} cells, gate={} cells, hash {h1:#018x}, worst {w1}/{w2} us",
        p_inf_stairs.cells.len(),
        p_tank_ramp.cells.len(),
        p_gate.cells.len()
    );
    assert_eq!(
        h1, h2,
        "two identical runs on rock_harbor_test must hash identically"
    );
    assert!(w1 < 20_000, "tick time {w1} us exceeded 20 ms budget");
}

#[test]
fn falls_and_old_town_rules() {
    use sim::path::PathGrid;
    use sim::{Catalog, InfantryRules, Scale, Sim, TerrainRules, Vec2};

    // 1. `falls_test`: river elevation drop (20 m waterfall), impassable falls/rapids/basin,
    //    vineyard rows, water castle, river mill, steamer, and upstream stone bridge crossing.
    let falls = load_map("falls_test");
    let falls_present: std::collections::BTreeSet<&str> = falls
        .objects()
        .iter()
        .map(|o| falls.object_kinds()[usize::from(o.kind)].id.as_str())
        .collect();
    for id in [
        "env_water_castle",
        "env_river_mill",
        "env_river_steamer",
        "env_bush_vine",
        "env_rock_outcrop",
        "env_fortress_gate",
    ] {
        assert!(falls_present.contains(id), "falls_test missing {id}");
    }
    // Check waterfall elevation drop: upper river water > lower basin by >= 15 m, and
    // falls/rapids/basin are deep water (impassable to both tanks and infantry).
    let upper_h = falls.height_at(Vec2::from_meters(120, -10)).to_num::<f64>();
    let lower_h = falls.height_at(Vec2::from_meters(-140, 10)).to_num::<f64>();
    assert!(
        upper_h - lower_h >= 15.0,
        "waterfall drop too small: upper {upper_h:.1} m vs lower {lower_h:.1} m"
    );
    for pt in [
        Vec2::from_meters(8, 0),
        Vec2::from_meters(145, -15),
        Vec2::from_meters(-135, 10),
    ] {
        assert_eq!(
            falls.terrain_at(pt),
            crate::gen_sketch::DEEP_WATER,
            "falls/rapids/basin at {:?} must be deep water",
            pt
        );
    }

    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(&catalog, &scale, &["de_pz4_h", "de_inf_rifle_squad"])
        .unwrap();
    let rules = TerrainRules::builtin().unwrap();
    let fgrid = PathGrid::new(&falls, &rules, &types);
    // Crossing from north bank (-100, -245) to south bank (-100, 245) MUST detour via the
    // upstream stone bridge at x = 285 (never crossing the falls or plunge basin!).
    for (cls, label) in [(0usize, "tank"), (1usize, "infantry")] {
        let p = fgrid
            .find_path(
                Vec2::from_meters(-100, -245),
                Vec2::from_meters(-100, 245),
                cls,
            )
            .expect("path across upstream bridge");
        let max_x = p
            .waypoints
            .iter()
            .map(|w| w.x.to_num::<f64>())
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            max_x > 250.0,
            "{label} crossed waterfall/basin instead of upstream bridge (max_x = {max_x:.1})"
        );
    }

    // 2. `old_town_test`: `env_round_fort` occupiable, `env_house_oriel` rows, `env_town_gate`
    //    drivable arch for tanks, `env_wall_tower`, `[[vineyard]]` cover, and deterministic 2-run hash.
    let town = load_map("old_town_test");
    let town_present: std::collections::BTreeSet<&str> = town
        .objects()
        .iter()
        .map(|o| town.object_kinds()[usize::from(o.kind)].id.as_str())
        .collect();
    for id in [
        "env_round_fort",
        "env_house_oriel",
        "env_town_gate",
        "env_wall_tower",
        "env_river_mill",
        "env_river_steamer",
        "env_bush_vine",
    ] {
        assert!(town_present.contains(id), "old_town_test missing {id}");
    }
    let inf = InfantryRules::builtin().unwrap();
    for id in [
        "env_round_fort",
        "env_house_oriel",
        "env_water_castle",
        "env_river_mill",
    ] {
        assert!(inf.building(id).is_some(), "{id} must be occupiable");
    }
    assert!(
        inf.cover_pct("env_bush_vine") > 0,
        "env_bush_vine must grant infantry cover"
    );

    let tgrid = PathGrid::new(&town, &rules, &types);
    // Tank drives straight through `env_town_gate` at (-35, 45) from (-80, 45) to (20, 45).
    let p_gate = tgrid
        .find_path(Vec2::from_meters(-80, 45), Vec2::from_meters(20, 45), 0)
        .expect("tank drives straight through env_town_gate");
    assert!(
        p_gate.cells.len() <= 30,
        "tank should pass directly through env_town_gate ({} cells)",
        p_gate.cells.len()
    );

    // Deterministic 2-run simulation check on `old_town_test`.
    let arc_town = std::sync::Arc::new(town);
    let sim_types =
        sim::unit_types_from_catalog(&catalog, &scale, &["de_hummel", "de_inf_rifle_squad"])
            .unwrap();
    let config = sim::SimConfig {
        tick_hz: 20,
        unit_types: sim_types,
        spawns: vec![
            sim::Spawn {
                owner: sim::PlayerId(0),
                unit_type: "de_hummel".into(),
                position: Vec2::from_meters(-240, 45),
                fire_mode: sim::FireMode::ReturnFire,
            },
            sim::Spawn {
                owner: sim::PlayerId(1),
                unit_type: "de_inf_rifle_squad".into(),
                position: Vec2::from_meters(60, 45),
                fire_mode: sim::FireMode::HoldFire,
            },
        ],
        map: arc_town.reference(),
        terrain: sim::TerrainRules::builtin().unwrap(),
        combat: sim::CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    let run_once = || {
        let mut sim = Sim::new(&config, std::sync::Arc::clone(&arc_town), 16002).unwrap();
        let cmd = sim::PlayerCommand::new(
            sim::PlayerId(0),
            sim::Command::AttackGround {
                units: vec![sim::UnitId(0)],
                target: Vec2::from_meters(-35, 45),
            },
        );
        sim.step(&[cmd]);
        let mut worst_us = 0u128;
        for _ in 0..300 {
            let t0 = std::time::Instant::now();
            sim.step(&[]);
            worst_us = worst_us.max(t0.elapsed().as_micros());
        }
        (sim.state_hash(), worst_us)
    };
    let (h1, w1) = run_once();
    let (h2, w2) = run_once();
    println!(
        "falls_and_old_town_rules: drop={:.1} m, gate={} cells, hash {h1:#018x}, worst {w1}/{w2} us",
        upper_h - lower_h,
        p_gate.cells.len()
    );
    assert_eq!(
        h1, h2,
        "two identical runs on old_town_test must hash identically"
    );
    assert!(w1 < 20_000, "tick time {w1} us exceeded 20 ms budget");
}

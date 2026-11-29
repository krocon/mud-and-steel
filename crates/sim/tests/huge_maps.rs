//! Very large maps (prompt 143): the size limit of 6 km × 4 km, and the
//! fixed-point arithmetic at the corners of the largest map. Distances and
//! squares of distances across 7.2 km must not overflow `sim::Fixed` (Q32.32,
//! about ±2.1 million m, so squares only to about 46 km); the test runs in
//! the debug build of the tests, where every overflow panics.

use sim::map::{MAX_AREA_M2, MAX_SIDE_M, MapLayout, check_extent};
use sim::{
    AirMission, Catalog, CombatRules, Command, FireMode, Fixed, Map, PlayerCommand, PlayerId,
    Scale, Sim, SimConfig, Spawn, TerrainRules, UnitId, UnitType, Vec2,
};
use std::sync::Arc;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const WIDTH_M: i32 = 6000;
const DEPTH_M: i32 = 4000;

/// A flat map of the largest size, 2 m samples, a gentle slope so heights
/// differ from corner to corner.
fn largest_map() -> Arc<Map> {
    let (sx, sy) = (WIDTH_M as u32 / 2 + 1, DEPTH_M as u32 / 2 + 1);
    let layout = MapLayout {
        name: "largest".into(),
        samples_x: sx,
        samples_y: sy,
        cell_size_mm: 2000,
        starts: Vec::new(),
        markers: Vec::new(),
    };
    let count = (sx * sy) as usize;
    // 1 mm per sample to the east: 3 m from the west to the east edge.
    let heights: Vec<i32> = (0..count).map(|k| (k as u32 % sx) as i32).collect();
    Arc::new(Map::from_rasters(layout, heights, vec![0; count]).unwrap())
}

fn unit_type(catalog: &Catalog, scale: &Scale, id: &str) -> UnitType {
    let entry = catalog.get(id).unwrap();
    UnitType::from_catalog(entry, scale)
        .unwrap_or_else(|| UnitType::fixed_from_catalog(entry, scale, 0))
}

#[test]
fn the_size_limit_is_six_by_four_kilometers() {
    assert_eq!(MAX_SIDE_M, 6000);
    assert_eq!(MAX_AREA_M2, 24_000_000);
    for (w, d) in [
        (6000, 4000),
        (4000, 6000),
        (4800, 5000),
        (4000, 4000),
        (500, 500),
    ] {
        assert!(check_extent(w, d).is_ok(), "{w} x {d}");
    }
    for (w, d) in [
        (6004, 4000),
        (6000, 4004),
        (5000, 5000),
        (8000, 2000),
        (2000, 6400),
    ] {
        assert!(check_extent(w, d).is_err(), "{w} x {d}");
    }
    // The map itself refuses anything larger.
    let layout = |sx: u32, sy: u32| MapLayout {
        name: "big".into(),
        samples_x: sx,
        samples_y: sy,
        cell_size_mm: 2000,
        starts: Vec::new(),
        markers: Vec::new(),
    };
    let too_large = (3003 * 2001) as usize;
    let error = Map::from_rasters(layout(3003, 2001), vec![0; too_large], vec![0; too_large])
        .unwrap_err()
        .to_string();
    assert!(error.contains("at most 6000 m"), "{error}");
    let map = largest_map();
    assert_eq!(map.size(), Vec2::from_meters(WIDTH_M, DEPTH_M));
}

#[test]
fn distances_across_the_largest_map_are_exact() {
    let map = largest_map();
    let half = map.size().scale(Fixed::from_num(1) / 2);
    let corners = [
        Vec2::new(-half.x, -half.y),
        Vec2::new(half.x, -half.y),
        Vec2::new(-half.x, half.y),
        Vec2::new(half.x, half.y),
    ];
    for &a in &corners {
        for &b in &corners {
            let d = b - a;
            // Squares of the longest distance: 6000² + 4000² = 52 000 000 m².
            let squared = d.x * d.x + d.y * d.y;
            assert!(squared <= Fixed::from_num(52_000_000));
            let length = d.length();
            assert!(length * length <= squared);
            assert!(squared - length * length < Fixed::from_num(1) / 100);
        }
        // Heights at and beyond the corners use the edge.
        let h = map.height_at(a);
        assert!(h.abs() < Fixed::from_num(4));
        assert_eq!(map.height_at(a.scale(Fixed::from_num(2))), h);
    }
    let diagonal = (corners[3] - corners[0]).length();
    assert_eq!(diagonal.to_num::<i32>(), 7211);
}

/// Tanks, infantry, a mortar and a self-propelled howitzer of two players
/// in opposite corners: they drive across the whole map, fire at each other
/// from afar, call aircraft and barrages at the far corner. Nothing may
/// overflow (debug build: an overflow panics).
#[test]
fn units_in_the_corners_of_the_largest_map_cross_it() {
    let map = largest_map();
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let names = [
        "de_pz4_h",
        "de_inf_rifle_squad",
        "de_inf_mortar_medium",
        "de_wespe",
        "su_t34_76_1943",
        "su_inf_rifle_squad",
    ];
    let unit_types: Vec<UnitType> = names
        .iter()
        .map(|id| unit_type(&catalog, &scale, id))
        .collect();
    let (hx, hy) = (WIDTH_M / 2 - 20, DEPTH_M / 2 - 20);
    let spawn = |owner, unit: &str, x: i32, y: i32| Spawn {
        owner,
        unit_type: unit.into(),
        position: Vec2::from_meters(x, y),
        fire_mode: FireMode::default(),
    };
    let spawns = vec![
        spawn(P0, "de_pz4_h", -hx, -hy),
        spawn(P0, "de_inf_rifle_squad", -hx + 10, -hy),
        spawn(P0, "de_inf_mortar_medium", -hx, -hy + 10),
        spawn(P0, "de_wespe", -hx + 10, -hy + 10),
        spawn(P0, "de_pz4_h", hx, -hy),
        spawn(P1, "su_t34_76_1943", hx, hy),
        spawn(P1, "su_inf_rifle_squad", hx - 10, hy),
        spawn(P1, "su_t34_76_1943", -hx, hy),
    ];
    let config = SimConfig {
        tick_hz: 20,
        unit_types,
        spawns,
        map: map.reference(),
        terrain: TerrainRules::builtin().unwrap(),
        combat: CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    let mut sim = Sim::new(&config, Arc::clone(&map), 3).unwrap();
    let ids = |k: &[u32]| k.iter().map(|&i| UnitId(i)).collect::<Vec<_>>();
    let far = Vec2::from_meters(hx, hy);
    let orders = vec![
        PlayerCommand::new(
            P0,
            Command::MoveTo {
                units: ids(&[0, 1]),
                target: far,
            },
        ),
        PlayerCommand::new(
            P0,
            Command::Attack {
                units: ids(&[4]),
                target: UnitId(7),
            },
        ),
        PlayerCommand::new(
            P0,
            Command::Barrage {
                units: ids(&[2, 3]),
                target: far,
                radius_m: 50,
                salvos: 2,
                smoke: false,
            },
        ),
        PlayerCommand::new(
            P0,
            Command::CallAir {
                mission: AirMission::Strafe,
                target: far,
            },
        ),
        PlayerCommand::new(
            P1,
            Command::MoveTo {
                units: ids(&[5, 6]),
                target: Vec2::from_meters(-hx, -hy),
            },
        ),
        PlayerCommand::new(
            P1,
            Command::AttackGround {
                units: ids(&[7]),
                target: Vec2::from_meters(hx, -hy),
            },
        ),
    ];
    sim.step(&orders);
    let start: Vec<Vec2> = sim.snapshot().units.iter().map(|u| u.position).collect();
    for _ in 0..1200 {
        sim.step(&[]);
    }
    let end = sim.snapshot();
    // The units ordered across the map are on their way.
    for i in [0usize, 5] {
        let moved = (end.units[i].position - start[i]).length();
        assert!(moved > Fixed::from_num(100), "unit {i} moved {moved} m");
    }
    // Every unit is still on the map.
    let half = map.size().scale(Fixed::from_num(1) / 2);
    for u in &end.units {
        assert!(u.position.x.abs() <= half.x && u.position.y.abs() <= half.y);
    }
}

#[test]
fn every_map_of_the_game_stays_within_the_limit() {
    let maps = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/maps");
    let mut checked = 0;
    for entry in std::fs::read_dir(&maps).unwrap() {
        let dir = entry.unwrap().path();
        let Ok(toml) = std::fs::read_to_string(dir.join("map.toml")) else {
            continue;
        };
        let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
        let map = Map::load(&toml, &read("height.png"), &read("terrain.png"))
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        let size = map.size();
        check_extent(size.x.to_num::<u64>(), size.y.to_num::<u64>()).unwrap();
        checked += 1;
    }
    assert!(checked > 40, "{checked} maps");
}

//! The city landmarks of prompt 137 on hand-made maps: the tall chimney
//! (and the clock tower, the same rule) falls in the direction of the last
//! hit (eight directions) and leaves a band as long as it is high that
//! stops vehicles and strikes what stands in it; a band that reaches the
//! river ends there, a bridge under it goes down; vehicles drive through a
//! train shed from end to end between its walls; the big wheel blocks only
//! with its frames and hides nothing; infantry occupies the council hall.

use sim::map::MapLayout;
use sim::path::SizeClass;
use sim::{
    Catalog, CombatRules, Command, FireMode, Fixed, Map, ObjectStage, PlayerCommand, PlayerId,
    Scale, Sim, SimConfig, Spawn, TerrainRules, UnitId, Vec2, VisionRules, unit_types_from_catalog,
};
use std::sync::Arc;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const HOLD: FireMode = FireMode::HoldFire;
const TANK: &str = "de_pz4_h";
const ENEMY: &str = "su_t34_76_1943";
const SQUAD: &str = "de_inf_rifle_squad";
const DEEP: u8 = 7;

/// `rows` (CSV rows without header) on a flat 600 m × 600 m map around
/// the origin.
fn flat_map(rows: &[&str]) -> Arc<Map> {
    map_from(301, |_, _| (0, 0), rows)
}

/// A map of `n` × `n` samples 2 m apart around the origin whose height
/// (mm) and terrain come from `ground(x, y)` (meters).
fn map_from(n: u32, ground: impl Fn(i32, i32) -> (i32, u8), rows: &[&str]) -> Arc<Map> {
    let layout = MapLayout {
        name: "city_landmarks_test".into(),
        samples_x: n,
        samples_y: n,
        cell_size_mm: 2000,
        starts: Vec::new(),
        markers: Vec::new(),
    };
    let half = (n as i32 - 1) / 2;
    let (mut heights, mut terrain) = (Vec::new(), Vec::new());
    for j in 0..n as i32 {
        for i in 0..n as i32 {
            let (h, t) = ground(2 * (i - half), 2 * (j - half));
            heights.push(h);
            terrain.push(t);
        }
    }
    let mut map = Map::from_rasters(layout, heights, terrain).unwrap();
    map.add_objects(&format!(
        "{}\n{}\n",
        sim::objects::CSV_HEADER,
        rows.join("\n")
    ))
    .unwrap();
    Arc::new(map)
}

fn sim_with(map: Arc<Map>, spawns: &[(PlayerId, &str, i32, i32)]) -> Sim {
    let catalog = Catalog::builtin().unwrap();
    let scale = Scale::builtin().unwrap();
    let mut names: Vec<&str> = spawns.iter().map(|s| s.1).collect();
    names.sort_unstable();
    names.dedup();
    let mut combat = CombatRules::builtin().unwrap();
    combat.dispersion.mrad_x10 = 0;
    combat.penetration.spread_pct = 0;
    let config = SimConfig {
        tick_hz: 20,
        unit_types: unit_types_from_catalog(&catalog, &scale, &names).unwrap(),
        spawns: spawns
            .iter()
            .map(|&(owner, unit, x, y)| Spawn {
                owner,
                unit_type: unit.into(),
                position: Vec2::from_meters(x, y),
                fire_mode: HOLD,
            })
            .collect(),
        map: map.reference(),
        terrain: TerrainRules::builtin().unwrap(),
        combat,
        vision: VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    Sim::new(&config, map, 13).unwrap()
}

fn run(sim: &mut Sim, ticks: u32) {
    for _ in 0..ticks {
        sim.step(&[]);
    }
}

fn move_to(sim: &mut Sim, unit: u32, x: i32, y: i32) {
    sim.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(unit)],
            target: Vec2::from_meters(x, y),
        },
    )]);
}

fn position(sim: &Sim, unit: usize) -> Vec2 {
    sim.snapshot().units[unit].position
}

fn m(v: i32) -> Fixed {
    Fixed::from_num(v)
}

/// Unit vector of a heading (0 = north = -y, clockwise).
fn towards(deg: u16) -> Vec2 {
    let (sin, cos) = sim::objects::sin_cos_deg(deg);
    Vec2::new(sin, -cos)
}

/// 15 cm rockets from unit `shooter` at object `object` (standing at
/// `at`) until it is destroyed (at most 40).
fn bring_down(sim: &mut Sim, shooter: u32, object: u32, at: Vec2) {
    for _ in 0..40 {
        assert!(sim.debug_rocket(UnitId(shooter), at, 1500));
    }
    let end = sim.tick() + 2000;
    while sim.tick() < end && sim.object_stage(object) != Some(ObjectStage::Destroyed) {
        sim.step(&[]);
    }
    assert_eq!(
        sim.object_stage(object),
        Some(ObjectStage::Destroyed),
        "object {object} stands"
    );
    sim.step(&[]);
}

#[test]
fn the_chimney_falls_in_each_of_eight_directions_its_own_length() {
    for (from, expect) in [
        (0, 0),
        (45, 45),
        (90, 90),
        (135, 135),
        (180, 180),
        (225, 225),
        (270, 270),
        (315, 315),
        (25, 45),
        (160, 180),
    ] {
        // The shooter stands 220 m behind the chimney: the rockets fly
        // along `from`.
        let back = towards(from).scale(m(-220));
        let mut sim = sim_with(
            flat_map(&["env_chimney_tall,Intact,0,0,0"]),
            &[(P0, TANK, back.x.to_num(), back.y.to_num())],
        );
        assert_eq!(sim.object_hp(0), Some((6000, 6000)));
        bring_down(&mut sim, 0, 0, Vec2::ZERO);
        let state = sim.object_state(0).unwrap();
        assert_eq!(state.fall_deg, expect, "from {from}");
        let bands = sim.debris_bands();
        assert_eq!(bands.len(), 1, "from {from}");
        let band = bands[0];
        assert_eq!(band.heading_deg, expect, "from {from}");
        // 95 m long (the chimney's height), 20 m wide
        assert!(band.contains(towards(expect).scale(m(90))), "from {from}");
        assert!(!band.contains(towards(expect).scale(m(99))), "from {from}");
        assert!(!band.contains(towards(expect).scale(m(-8))), "from {from}");
        // its cells stop vehicles, not infantry; the stump stops everybody
        let grid = sim.path_grid();
        let p = towards(expect).scale(m(60));
        assert!(!grid.passable_at(SizeClass::Large, p), "from {from}");
        assert!(grid.passable_at(SizeClass::Small, p), "from {from}");
        assert!(
            !grid.passable_at(SizeClass::Small, Vec2::ZERO),
            "from {from}"
        );
    }
}

#[test]
fn the_clock_tower_falls_the_same_way() {
    let mut sim = sim_with(
        flat_map(&["env_clock_tower,Intact,0,0,0"]),
        &[(P0, TANK, 0, 220)],
    );
    bring_down(&mut sim, 0, 0, Vec2::ZERO);
    let band = sim.debris_bands()[0];
    assert_eq!(band.heading_deg, 0);
    // 96 m north, 24 m wide
    assert!(band.contains(Vec2::from_meters(10, -90)));
    assert!(!band.contains(Vec2::from_meters(0, -100)));
    assert!(!band.contains(Vec2::from_meters(14, -50)));
}

#[test]
fn what_stands_under_the_falling_chimney_is_struck() {
    // Falling east: a farmhouse and an oak in the band, a farmhouse beside
    // it; a squad and a tank in the band, a tank beside it.
    let map = flat_map(&[
        "env_chimney_tall,Intact,0,0,0",
        "env_house_farm,Intact,60000,0,0",
        "env_tree_deciduous,Oak,35000,5000,0",
        "env_house_farm,Intact,60000,40000,0",
    ]);
    let run_it = || {
        let mut sim = sim_with(
            Arc::clone(&map),
            &[
                (P0, TANK, -220, 0),
                (P0, SQUAD, 80, 2),
                (P0, TANK, 45, -6),
                (P0, TANK, 45, 40),
            ],
        );
        let squad = sim.unit_hp(UnitId(1)).unwrap();
        bring_down(&mut sim, 0, 0, Vec2::ZERO);
        (sim, squad)
    };
    let (sim, squad_before) = run_it();
    assert_eq!(sim.debris_bands()[0].heading_deg, 90);
    assert_eq!(
        sim.object_stage(1),
        Some(ObjectStage::Destroyed),
        "house in the band"
    );
    assert_eq!(
        sim.object_stage(2),
        Some(ObjectStage::Destroyed),
        "oak in the band"
    );
    assert_eq!(
        sim.object_stage(3),
        Some(ObjectStage::Intact),
        "house beside it"
    );
    assert_eq!(
        sim.unit_hp(UnitId(1)),
        Some(squad_before / 100 * 30),
        "squad in the band"
    );
    assert_eq!(sim.unit_hp(UnitId(2)), Some(300), "tank in the band");
    assert_eq!(sim.unit_hp(UnitId(3)), Some(1000), "tank beside the band");
    // The same run gives the same state.
    let (again, _) = run_it();
    assert_eq!(sim.state_hash(), again.state_hash());
}

/// 400 m × 200 m: a river of deep water for |x| <= 6 m (its bed 2 m down)
/// with a stone bridge across it on y = 1 m; `rows` beside it.
fn river_map(rows: &[&str]) -> Arc<Map> {
    let mut all = vec!["env_bridge_stone,Arch1,0,1000,90"];
    all.extend_from_slice(rows);
    map_from(
        201,
        |x, _y| {
            if x.abs() <= 6 { (-2000, DEEP) } else { (0, 0) }
        },
        &all,
    )
}

#[test]
fn a_chimney_falling_into_the_river_lies_under_water() {
    // 40 m west of the river, 60 m north of the bridge, falling east: the
    // band ends at the water.
    let map = river_map(&["env_chimney_tall,Intact,-40000,-60000,0"]);
    let mut sim = sim_with(map, &[(P0, TANK, -180, -60)]);
    bring_down(&mut sim, 0, 1, Vec2::from_meters(-40, -60));
    let band = sim.debris_bands()[0];
    assert_eq!(band.heading_deg, 90);
    assert!(band.contains(Vec2::from_meters(-20, -60)), "on the bank");
    assert!(!band.contains(Vec2::from_meters(0, -60)), "in the river");
    assert!(
        !band.contains(Vec2::from_meters(30, -60)),
        "across the river"
    );
    // the far bank stays open, the bridge stands
    let grid = sim.path_grid();
    assert!(grid.passable_at(SizeClass::Large, Vec2::from_meters(30, -60)));
    assert!(sim.map().bridges()[0].intact, "the bridge fell");
}

#[test]
fn a_chimney_falling_onto_a_bridge_brings_it_down() {
    // 40 m west of the river on the bridge's axis, falling east along it.
    let map = river_map(&["env_chimney_tall,Intact,-40000,1000,0"]);
    let mut sim = sim_with(map, &[(P0, TANK, -180, 1)]);
    assert!(sim.map().bridges()[0].intact);
    bring_down(&mut sim, 0, 1, Vec2::from_meters(-40, 1));
    run(&mut sim, 20);
    assert!(!sim.map().bridges()[0].intact, "the bridge stands");
    // the band reaches over the river onto the far bank
    let band = sim.debris_bands()[0];
    assert!(band.contains(Vec2::from_meters(30, 1)));
}

#[test]
fn vehicles_drive_through_the_train_shed_between_its_walls() {
    // Three bays end to end along y; the walls stand at x = +-32 m.
    let map = flat_map(&[
        "env_station_shed,Intact,0,-40000,0",
        "env_station_shed,Intact,0,0,0",
        "env_station_shed,Intact,0,40000,0",
    ]);
    let mut sim = sim_with(map, &[(P0, TANK, 0, -140), (P0, SQUAD, 10, -140)]);
    let grid = sim.path_grid();
    for y in [-50, -10, 0, 30, 50] {
        assert!(
            grid.passable_at(SizeClass::Large, Vec2::from_meters(0, y)),
            "y {y}"
        );
        assert!(
            grid.passable_at(SizeClass::Large, Vec2::from_meters(20, y)),
            "y {y}"
        );
        assert!(
            !grid.passable_at(SizeClass::Large, Vec2::from_meters(32, y)),
            "wall at y {y}"
        );
        assert!(
            !grid.passable_at(SizeClass::Small, Vec2::from_meters(-32, y)),
            "wall at y {y}"
        );
    }
    move_to(&mut sim, 0, 0, 140);
    move_to(&mut sim, 1, 10, 140);
    let mut inside = [false; 2];
    for _ in 0..3000 {
        sim.step(&[]);
        for (u, seen) in inside.iter_mut().enumerate() {
            let p = position(&sim, u);
            *seen |= p.x.abs() < m(25) && p.y.abs() < m(10);
        }
    }
    for (u, &seen) in inside.iter().enumerate() {
        assert!(position(&sim, u).y > m(120), "unit {u} did not get through");
        assert!(seen, "unit {u} went round the hall");
    }
    // a wall hides what is behind it
    let walls = sim_with(
        flat_map(&["env_station_shed,Intact,0,0,0"]),
        &[(P0, TANK, -100, 0), (P1, ENEMY, 0, 0)],
    );
    assert!(!walls.visible_to(P0, UnitId(1)), "the wall hid nothing");
}

#[test]
fn the_big_wheel_blocks_with_its_frames_only_and_hides_nothing() {
    let map = flat_map(&["env_big_wheel,Intact,0,0,0"]);
    let sim = sim_with(
        Arc::clone(&map),
        &[(P0, TANK, -100, 0), (P1, ENEMY, 100, 0)],
    );
    let grid = sim.path_grid();
    for (x, y) in [(10, 16), (-10, 16), (10, -16), (-10, -16)] {
        assert!(
            !grid.passable_at(SizeClass::Large, Vec2::from_meters(x, y)),
            "pad {x} {y}"
        );
    }
    for (x, y) in [(0, 0), (0, 10), (0, -26), (4, 0)] {
        assert!(
            grid.passable_at(SizeClass::Large, Vec2::from_meters(x, y)),
            "open {x} {y}"
        );
    }
    // the line from west to east runs through the wheel
    assert!(sim.visible_to(P0, UnitId(1)), "the wheel hid the enemy");
}

#[test]
fn squads_occupy_the_council_hall() {
    let map = flat_map(&["env_council_hall,Intact,0,0,0"]);
    let spawns: Vec<_> = (0..4).map(|k| (P0, SQUAD, -30 + k * 20, -40)).collect();
    let mut sim = sim_with(map, &spawns);
    assert_eq!(sim.building_capacity(0), Some(48));
    sim.step(&[PlayerCommand::new(
        P0,
        Command::Garrison {
            units: (0..4).map(UnitId).collect(),
            building: 0,
        },
    )]);
    run(&mut sim, 1500);
    let (owner, men) = sim.building_occupants(0);
    assert_eq!(owner, Some(P0));
    assert!(men >= 30, "only {men} men in the hall");
}

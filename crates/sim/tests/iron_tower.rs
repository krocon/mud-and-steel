//! The iron tower (prompt 135) on a hand-made flat map: four feet block,
//! the ground between and under them is open, the lattice hides nothing,
//! only heavy explosives hurt it, it falls in the direction of the last hit
//! (eight directions) and its band of debris stops vehicles, slows and
//! covers infantry, and strikes what stands in it.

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

/// The tower at the origin; its object index is 0.
const TOWER: &str = "env_tower_iron,Intact,0,0,0";

/// 800 m × 800 m flat map around the origin with the tower and `more`
/// (CSV rows without header).
fn map_with(more: &[&str]) -> Arc<Map> {
    let n = 401;
    let layout = MapLayout {
        name: "iron_tower_test".into(),
        samples_x: n,
        samples_y: n,
        cell_size_mm: 2000,
        starts: Vec::new(),
        markers: Vec::new(),
    };
    let size = (n * n) as usize;
    let mut map = Map::from_rasters(layout, vec![0; size], vec![0; size]).unwrap();
    let mut rows = vec![TOWER];
    rows.extend_from_slice(more);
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
    Sim::new(&config, map, 11).unwrap()
}

fn run(sim: &mut Sim, ticks: u32) {
    for _ in 0..ticks {
        sim.step(&[]);
    }
}

fn move_to(sim: &mut Sim, player: PlayerId, unit: u32, x: i32, y: i32) {
    sim.step(&[PlayerCommand::new(
        player,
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

/// Rockets of 15 cm from `shooter` at a point 40 m inside the tower's square
/// on the far side, until the tower falls (at most 60). Returns the tick it
/// fell in.
fn bring_down(sim: &mut Sim, shooter: u32, from_deg: u16) -> u64 {
    // The rockets fly along `from_deg` (shooter behind the tower).
    let aim = towards(from_deg).scale(m(40));
    for _ in 0..60 {
        assert!(sim.debug_rocket(UnitId(shooter), aim, 1500));
    }
    let end = sim.tick() + 2000;
    while sim.tick() < end && sim.object_stage(0) != Some(ObjectStage::Destroyed) {
        sim.step(&[]);
    }
    assert_eq!(
        sim.object_stage(0),
        Some(ObjectStage::Destroyed),
        "the tower stands"
    );
    sim.tick()
}

#[test]
fn the_feet_block_and_the_ground_under_the_tower_is_open() {
    let sim = sim_with(map_with(&[]), &[(P0, TANK, 0, 200)]);
    let grid = sim.path_grid();
    for (x, y) in [(50, 50), (-50, 50), (50, -50), (-50, -50)] {
        let p = Vec2::from_meters(x, y);
        assert!(!grid.passable_at(SizeClass::Large, p), "foot at {x}, {y}");
        assert!(!grid.passable_at(SizeClass::Small, p), "foot at {x}, {y}");
    }
    for (x, y) in [(0, 0), (0, 55), (55, 0), (-30, -30), (34, 0)] {
        let p = Vec2::from_meters(x, y);
        assert!(grid.passable_at(SizeClass::Large, p), "open at {x}, {y}");
    }
}

#[test]
fn tanks_and_infantry_cross_under_the_tower() {
    let mut sim = sim_with(map_with(&[]), &[(P0, TANK, 0, 160), (P0, SQUAD, 10, 165)]);
    move_to(&mut sim, P0, 0, 0, -160);
    move_to(&mut sim, P0, 1, 10, -160);
    let mut under = [false; 2];
    for _ in 0..2400 {
        sim.step(&[]);
        for (u, seen) in under.iter_mut().enumerate() {
            let p = position(&sim, u);
            *seen |= p.x.abs() < m(30) && p.y.abs() < m(30);
        }
    }
    for (u, &seen) in under.iter().enumerate() {
        let p = position(&sim, u);
        assert!(p.y < m(-140), "unit {u} did not cross ({p:?})");
        assert!(seen, "unit {u} went round the tower");
    }
}

#[test]
fn the_lattice_hides_nothing_and_a_foot_does() {
    // Through the open middle: seen. Along x = -50 m the line runs through
    // the two western feet: hidden.
    let open = sim_with(map_with(&[]), &[(P0, TANK, 0, 110), (P1, ENEMY, 0, -110)]);
    assert!(open.visible_to(P0, UnitId(1)), "the lattice hid the enemy");
    let foot = sim_with(
        map_with(&[]),
        &[(P0, TANK, -50, 110), (P1, ENEMY, -50, -110)],
    );
    assert!(
        !foot.visible_to(P0, UnitId(1)),
        "a foot did not hide the enemy"
    );
}

#[test]
fn small_calibers_do_nothing_and_heavy_ones_count_anywhere_in_the_square() {
    let mut sim = sim_with(map_with(&[]), &[(P0, TANK, 0, 200), (P0, TANK, 200, 0)]);
    let (full, max) = sim.object_hp(0).unwrap();
    assert_eq!((full, max), (90_000, 90_000));
    // The Panzer IV shells a foot and the ground under the tower.
    for (unit, x, y) in [(0, -50, 50), (1, 20, 0)] {
        sim.step(&[PlayerCommand::new(
            P0,
            Command::AttackGround {
                units: vec![UnitId(unit)],
                target: Vec2::from_meters(x, y),
            },
        )]);
    }
    run(&mut sim, 1200);
    assert_eq!(
        sim.object_hp(0),
        Some((full, max)),
        "a 7.5 cm gun hurt the tower"
    );
    // 8.8 cm rockets: nothing; 10.5 cm: the vehicle damage of the round.
    assert!(sim.debug_rocket(UnitId(0), Vec2::from_meters(0, 10), 880));
    run(&mut sim, 400);
    assert_eq!(sim.object_hp(0), Some((full, max)), "8.8 cm hurt the tower");
    assert!(sim.debug_rocket(UnitId(0), Vec2::from_meters(0, 10), 1050));
    run(&mut sim, 400);
    let (hp, _) = sim.object_hp(0).unwrap();
    assert_eq!(full - hp, 1102, "10.5 cm in the open middle");
    // On a foot.
    assert!(sim.debug_rocket(UnitId(0), Vec2::from_meters(50, 50), 1050));
    run(&mut sim, 400);
    assert_eq!(hp - sim.object_hp(0).unwrap().0, 1102, "10.5 cm on a foot");
    // Outside the square: nothing.
    assert!(sim.debug_rocket(UnitId(0), Vec2::from_meters(0, 80), 1500));
    run(&mut sim, 400);
    assert_eq!(
        hp - sim.object_hp(0).unwrap().0,
        1102,
        "15 cm outside the square"
    );
}

#[test]
fn it_is_damaged_at_half_and_falls_in_each_of_eight_directions() {
    for (from, expect) in [
        (0, 0),
        (45, 45),
        (90, 90),
        (135, 135),
        (180, 180),
        (225, 225),
        (270, 270),
        (315, 315),
        (20, 0),
        (70, 90),
        (200, 180),
    ] {
        // The shooter stands 250 m behind the tower, so the rockets fly
        // along `from`.
        let back = towards(from).scale(m(-250));
        let spawn = (back.x.to_num::<i32>(), back.y.to_num::<i32>());
        let mut sim = sim_with(map_with(&[]), &[(P0, TANK, spawn.0, spawn.1)]);
        let mut damaged = false;
        let aim = towards(from).scale(m(40));
        for _ in 0..60 {
            assert!(sim.debug_rocket(UnitId(0), aim, 1500));
        }
        for _ in 0..2000 {
            sim.step(&[]);
            damaged |= sim
                .object_events()
                .iter()
                .any(|e| e.object == 0 && e.stage == ObjectStage::Damaged);
            if sim.object_stage(0) == Some(ObjectStage::Destroyed) {
                break;
            }
        }
        assert!(damaged, "from {from}: never damaged");
        let state = sim.object_state(0).unwrap();
        assert_eq!(state.stage, ObjectStage::Destroyed, "from {from}");
        assert_eq!(state.fall_deg, expect, "from {from}");
        let bands = sim.debris_bands();
        assert_eq!(bands.len(), 1);
        assert_eq!(bands[0].heading_deg, expect);
        assert!(
            bands[0].contains(towards(expect).scale(m(200))),
            "from {from}"
        );
        assert!(
            !bands[0].contains(towards(expect).scale(m(-60))),
            "from {from}"
        );
        // Path cells along the band block vehicles; the stumps everybody.
        let grid = sim.path_grid();
        let p = towards(expect).scale(m(150));
        assert!(!grid.passable_at(SizeClass::Large, p), "from {from}");
        assert!(grid.passable_at(SizeClass::Small, p), "from {from}");
        let stump = Vec2::from_meters(-50, -50);
        assert!(
            !grid.passable_at(SizeClass::Small, stump),
            "from {from}: stump"
        );
    }
}

#[test]
fn the_debris_stops_vehicles_and_slows_infantry() {
    // The tower falls east: the band covers x 0..250 m, y -20..20 m.
    let fallen = || {
        let mut sim = sim_with(
            map_with(&[]),
            &[
                (P0, TANK, -300, 0),
                (P0, TANK, 150, 70),
                (P0, SQUAD, 160, 50),
            ],
        );
        bring_down(&mut sim, 0, 90);
        assert_eq!(sim.debris_bands()[0].heading_deg, 90);
        sim
    };
    // The tank goes round: never in the band, but it arrives.
    let mut sim = fallen();
    move_to(&mut sim, P0, 1, 150, -70);
    let band = sim.debris_bands()[0];
    let mut entered = false;
    for _ in 0..6000 {
        sim.step(&[]);
        entered |= band.contains(position(&sim, 1));
    }
    let p = position(&sim, 1);
    assert!(!entered, "the tank drove into the debris");
    assert!(
        (p - Vec2::from_meters(150, -70)).length() < m(8),
        "the tank did not get round ({p:?})"
    );
    // The squad crosses the band, slower than over open ground.
    let crossing = |sim: &mut Sim| {
        move_to(sim, P0, 2, 160, -50);
        let start = sim.tick();
        while sim.tick() < start + 4000 && position(sim, 2).y > m(-45) {
            sim.step(&[]);
        }
        assert!(position(sim, 2).y <= m(-45), "the squad did not cross");
        sim.tick() - start
    };
    let slow = crossing(&mut fallen());
    let mut open = sim_with(
        map_with(&[]),
        &[
            (P0, TANK, -300, 0),
            (P0, TANK, 150, 70),
            (P0, SQUAD, 160, 50),
        ],
    );
    let quick = crossing(&mut open);
    println!("squad across 100 m: {quick} ticks open, {slow} through the debris");
    assert!(slow * 10 > quick * 13, "the debris did not slow the squad");
}

#[test]
fn what_stands_in_the_band_is_struck() {
    // Falling east: a farmhouse and an oak in the band, a farmhouse beside
    // it; a squad and a tank in the band, a tank beside it.
    let map = map_with(&[
        "env_house_farm,Intact,150000,0,0",
        "env_tree_deciduous,Oak,110000,6000,0",
        "env_house_farm,Intact,150000,60000,0",
    ]);
    let run = || {
        let mut sim = sim_with(
            Arc::clone(&map),
            &[
                (P0, TANK, -300, 0),
                (P0, SQUAD, 200, 0),
                (P0, TANK, 120, -8),
                (P0, TANK, 120, 60),
            ],
        );
        let squad = sim.unit_hp(UnitId(1)).unwrap();
        bring_down(&mut sim, 0, 90);
        sim.step(&[]);
        (sim, squad)
    };
    let (sim, squad_before) = run();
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
        "house beside the band"
    );
    let soldiers = squad_before / 100;
    assert_eq!(
        sim.unit_hp(UnitId(1)),
        Some(soldiers * 30),
        "squad in the band"
    );
    assert_eq!(sim.unit_hp(UnitId(2)), Some(300), "tank in the band");
    assert_eq!(sim.unit_hp(UnitId(3)), Some(1000), "tank beside the band");
    // The same run gives the same state.
    let (again, _) = run();
    assert_eq!(sim.state_hash(), again.state_hash());
}

#[test]
fn a_tower_placed_as_a_ruin_lies_along_its_heading() {
    let n = 401;
    let layout = MapLayout {
        name: "iron_tower_ruin".into(),
        samples_x: n,
        samples_y: n,
        cell_size_mm: 2000,
        starts: Vec::new(),
        markers: Vec::new(),
    };
    let size = (n * n) as usize;
    let mut map = Map::from_rasters(layout, vec![0; size], vec![0; size]).unwrap();
    map.add_objects(&format!(
        "{}\nenv_tower_iron,Ruin,0,0,180\n",
        sim::objects::CSV_HEADER
    ))
    .unwrap();
    let sim = sim_with(Arc::new(map), &[(P0, TANK, -300, 0)]);
    assert_eq!(sim.object_stage(0), Some(ObjectStage::Destroyed));
    let band = sim.debris_bands()[0];
    assert_eq!(band.heading_deg, 180);
    let grid = sim.path_grid();
    assert!(!grid.passable_at(SizeClass::Large, Vec2::from_meters(0, 150)));
}

#[test]
fn a_tank_on_its_way_plans_again_when_the_tower_falls() {
    // Ordered across the ground east of the tower, then the tower falls
    // east before the tank gets there: it plans round the band.
    let mut sim = sim_with(map_with(&[]), &[(P0, TANK, -300, 0), (P0, TANK, 150, 140)]);
    move_to(&mut sim, P0, 1, 150, -140);
    let aim = towards(90).scale(m(40));
    for _ in 0..60 {
        assert!(sim.debug_rocket(UnitId(0), aim, 1500));
    }
    let mut band = None;
    let mut entered = false;
    for _ in 0..8000 {
        sim.step(&[]);
        if band.is_none() {
            band = sim.debris_bands().first().copied();
        }
        if let Some(b) = band {
            entered |= b.contains(position(&sim, 1));
        }
    }
    assert!(band.is_some(), "the tower did not fall");
    assert!(!entered, "the tank drove into the debris");
    let p = position(&sim, 1);
    assert!(
        (p - Vec2::from_meters(150, -140)).length() < m(8),
        "the tank did not arrive ({p:?})"
    );
}

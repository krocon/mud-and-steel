//! The buildings of a southern city of prompt 144 on hand-made maps:
//! infantry occupies the tenements, the palazzina, the palazzo and the
//! hall, not the stands, the gate building or the kiosk; houses and stands
//! go down in stages (also the designs and the bank, placed in a stage);
//! small calibers do nothing to the stands; tanks ordered to attack a
//! stand shell it into rubble; vehicles and infantry get onto a closed
//! field only through the gate building, a destroyed stand opens it to
//! infantry; a ring of curved pieces is closed; the same run gives the same
//! hash.

use sim::map::MapLayout;
use sim::path::SizeClass;
use sim::{
    Catalog, CombatRules, Command, FireMode, Fixed, Map, ObjectStage, PlayerCommand, PlayerId,
    Scale, Sim, SimConfig, Spawn, TerrainRules, UnitId, Vec2, VisionRules, unit_types_from_catalog,
};
use std::sync::Arc;

const P0: PlayerId = PlayerId(0);
const HOLD: FireMode = FireMode::HoldFire;
const TANK: &str = "de_pz4_h";
const SQUAD: &str = "de_inf_rifle_squad";

/// `rows` (CSV rows without header) on a flat 600 m × 600 m map around
/// the origin.
fn flat_map(rows: &[String]) -> Arc<Map> {
    let n = 301;
    let layout = MapLayout {
        name: "south_city_test_rules".into(),
        samples_x: n,
        samples_y: n,
        cell_size_mm: 2000,
        starts: Vec::new(),
        markers: Vec::new(),
    };
    let samples = (n * n) as usize;
    let mut map = Map::from_rasters(layout, vec![0; samples], vec![0; samples]).unwrap();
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
    Sim::new(&config, map, 14).unwrap()
}

fn run(sim: &mut Sim, ticks: u32) {
    for _ in 0..ticks {
        sim.step(&[]);
    }
}

fn move_to(sim: &mut Sim, unit: u32, target: Vec2) {
    sim.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(unit)],
            target,
        },
    )]);
}

fn position(sim: &Sim, unit: usize) -> Vec2 {
    sim.snapshot().units[unit].position
}

fn m(v: i32) -> Fixed {
    Fixed::from_num(v)
}

fn mm(v: Fixed) -> i32 {
    (v * 1000).to_num::<i32>()
}

fn length(v: Vec2) -> Fixed {
    (v.x * v.x + v.y * v.y).sqrt()
}

/// Whether a point lies on the 90 × 90 m field of [`square_ground`].
fn on_field(p: Vec2) -> bool {
    p.x.abs() < m(45) && p.y.abs() < m(45)
}

/// Rockets of `caliber` (mm × 10) from unit `shooter` at the point `at`
/// one by one until object `object` reaches `stage` (at most 60).
fn shell_until(
    sim: &mut Sim,
    shooter: u32,
    object: u32,
    at: Vec2,
    stage: ObjectStage,
    caliber: u32,
) {
    for _ in 0..60 {
        if sim.object_stage(object) == Some(stage) {
            break;
        }
        assert!(sim.debug_rocket(UnitId(shooter), at, caliber));
        let end = sim.tick() + 400;
        while sim.tick() < end && sim.object_stage(object) != Some(stage) {
            sim.step(&[]);
        }
    }
    assert_eq!(sim.object_stage(object), Some(stage), "object {object}");
    sim.step(&[]);
}

/// A closed square of stands round a field of 90 × 90 m at the origin:
/// five straight pieces on the north and south sides, three on the west
/// and east sides; the west side's middle piece (row 0) is `west` (a
/// stand or the gate building).
fn square_ground(west: &str) -> Vec<String> {
    let mut rows = vec![format!("{west},Intact,-55000,0,0")];
    for y in [-30, 30] {
        rows.push(format!("env_stadium_stand,Intact,-55000,{},0", y * 1000));
    }
    for y in [-30, 0, 30] {
        rows.push(format!("env_stadium_stand,Intact,55000,{},180", y * 1000));
    }
    for x in [-60, -30, 0, 30, 60] {
        rows.push(format!("env_stadium_stand,Intact,{},-55000,90", x * 1000));
        rows.push(format!("env_stadium_stand,Intact,{},55000,270", x * 1000));
    }
    rows
}

#[test]
fn squads_occupy_the_tenements_palazzi_and_the_hall() {
    let occupied = [
        ("env_block_south", 30),
        ("env_block_south_b", 30),
        ("env_block_south_c", 16),
        ("env_block_south_corner", 24),
        ("env_block_south_gate", 12),
        ("env_palazzina", 16),
        ("env_palazzo_wing", 40),
        ("env_palazzo_corner", 20),
        ("env_hall_concrete", 40),
    ];
    let rows: Vec<String> = occupied
        .iter()
        .enumerate()
        .map(|(k, (id, _))| {
            format!(
                "{id},Intact,{},{},0",
                (k as i32 % 4 - 2) * 120_000,
                (k as i32 / 4 - 1) * 150_000
            )
        })
        .collect();
    let sim = sim_with(flat_map(&rows), &[]);
    for (k, (id, capacity)) in occupied.iter().enumerate() {
        assert_eq!(sim.building_capacity(k as u32), Some(*capacity), "{id}");
    }
    // not occupied: the stands, the gate building, the kiosk, the fountain
    let rows: Vec<String> = [
        "env_stadium_stand",
        "env_stadium_curve",
        "env_stadium_gate",
        "env_kiosk",
        "env_fountain",
    ]
    .iter()
    .enumerate()
    .map(|(k, id)| format!("{id},Intact,{},0,0", k as i32 * 60_000 - 120_000))
    .collect();
    let sim = sim_with(flat_map(&rows), &[]);
    for k in 0..5 {
        assert_eq!(sim.building_capacity(k), None, "object {k}");
    }
    // three squads take a palazzo wing (the design with the gate)
    let rows = vec!["env_palazzo_wing,Gate,0,0,0".to_string()];
    let spawns: Vec<_> = (0..3).map(|k| (P0, SQUAD, -20 + k * 20, -60)).collect();
    let mut sim = sim_with(flat_map(&rows), &spawns);
    sim.step(&[PlayerCommand::new(
        P0,
        Command::Garrison {
            units: (0..3).map(UnitId).collect(),
            building: 0,
        },
    )]);
    run(&mut sim, 1500);
    let (owner, men) = sim.building_occupants(0);
    assert_eq!(owner, Some(P0));
    assert!(men >= 18, "only {men} men in the palazzo wing");
}

#[test]
fn houses_and_stands_go_down_in_stages() {
    let rows: Vec<String> = [
        "env_block_south,Intact,0,0,0",
        "env_stadium_stand,Intact,150000,0,0",
        "env_palazzina,BDamaged,-150000,0,0",
        "env_palazzina,CRuin,0,150000,0",
        "env_stadium_stand,BankDamaged,0,-150000,0",
        "env_palazzo_wing,GateRuin,-150000,-150000,0",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let mut sim = sim_with(flat_map(&rows), &[(P0, TANK, -200, -250)]);
    // placed stages of the designs and of the bank
    assert_eq!(sim.object_stage(2), Some(ObjectStage::Damaged));
    assert_eq!(sim.object_stage(3), Some(ObjectStage::Destroyed));
    assert_eq!(sim.object_stage(4), Some(ObjectStage::Damaged));
    assert_eq!(sim.object_stage(5), Some(ObjectStage::Destroyed));
    assert_eq!(sim.object_hp(0), Some((7500, 7500)));
    shell_until(&mut sim, 0, 0, Vec2::ZERO, ObjectStage::Damaged, 1500);
    assert!(sim.object_hp(0).unwrap().0 > 0);
    shell_until(&mut sim, 0, 0, Vec2::ZERO, ObjectStage::Destroyed, 1500);
    // the ruin of a house stops vehicles, not infantry
    let grid = sim.path_grid();
    assert!(grid.passable_at(SizeClass::Small, Vec2::ZERO));
    assert!(!grid.passable_at(SizeClass::Large, Vec2::ZERO));
    // the stand is massive concrete: 5 cm rounds do nothing, it takes 12 000
    let stand = Vec2::from_meters(150, 0);
    assert_eq!(sim.object_hp(1), Some((12000, 12000)));
    for _ in 0..4 {
        assert!(sim.debug_rocket(UnitId(0), stand, 500));
    }
    run(&mut sim, 400);
    assert_eq!(sim.object_hp(1), Some((12000, 12000)), "5 cm");
    shell_until(&mut sim, 0, 1, stand, ObjectStage::Damaged, 1500);
    let grid = sim.path_grid();
    assert!(
        !grid.passable_at(SizeClass::Small, stand),
        "a damaged stand still blocks"
    );
}

#[test]
fn vehicles_and_infantry_get_onto_the_field_through_the_gate_only() {
    // with the gate building in the west side
    let rows = square_ground("env_stadium_gate");
    let mut sim = sim_with(
        flat_map(&rows),
        &[(P0, TANK, -130, 0), (P0, SQUAD, -130, 20)],
    );
    let grid = sim.path_grid();
    // the passage is open, the pylons block everybody
    assert!(grid.passable_at(SizeClass::Large, Vec2::from_meters(-55, 0)));
    assert!(!grid.passable_at(SizeClass::Small, Vec2::from_meters(-55, 10)));
    assert!(!grid.passable_at(SizeClass::Small, Vec2::from_meters(-55, -10)));
    for u in 0..2 {
        move_to(&mut sim, u, Vec2::from_meters(0, 5 * u as i32));
    }
    run(&mut sim, 2500);
    for u in 0..2 {
        assert!(
            length(position(&sim, u)) < m(25),
            "unit {u} did not get onto the field"
        );
    }
    // without it the field is closed
    let rows = square_ground("env_stadium_stand");
    let mut sim = sim_with(
        flat_map(&rows),
        &[(P0, TANK, -130, 0), (P0, SQUAD, -130, 20)],
    );
    for u in 0..2 {
        move_to(&mut sim, u, Vec2::from_meters(0, 5 * u as i32));
    }
    run(&mut sim, 2500);
    for u in 0..2 {
        assert!(
            !on_field(position(&sim, u)),
            "unit {u} got onto the closed field"
        );
    }
}

#[test]
fn a_breach_in_a_stand_opens_the_field_to_infantry() {
    let rows = square_ground("env_stadium_stand");
    let mut sim = sim_with(
        flat_map(&rows),
        &[(P0, TANK, -130, 0), (P0, SQUAD, -130, 20)],
    );
    shell_until(
        &mut sim,
        0,
        0,
        Vec2::from_meters(-55, 0),
        ObjectStage::Destroyed,
        1500,
    );
    let grid = sim.path_grid();
    // the rubble bank: infantry climbs over it, vehicles do not
    assert!(grid.passable_at(SizeClass::Small, Vec2::from_meters(-55, 0)));
    assert!(!grid.passable_at(SizeClass::Large, Vec2::from_meters(-55, 0)));
    // the neighbours stand
    for k in [1, 2] {
        assert_eq!(sim.object_stage(k), Some(ObjectStage::Intact), "stand {k}");
    }
    for u in 0..2 {
        move_to(&mut sim, u, Vec2::from_meters(0, 5 * u as i32));
    }
    run(&mut sim, 2500);
    assert!(
        length(position(&sim, 1)) < m(25),
        "the squad did not get through the breach: {:?}",
        position(&sim, 1)
    );
    assert!(!on_field(position(&sim, 0)), "the tank got over the rubble");
}

#[test]
fn a_ring_of_curved_pieces_is_closed() {
    // twenty pieces of 18 degrees round a center (the outer face at 80 m,
    // the center of the curve 69.63 m along each piece's +X), as the map
    // generator lays the corners: headings of whole degrees
    let mut rows = Vec::new();
    for k in 0..20u16 {
        let phi = 9 + 18 * k;
        let (sin, cos) = sim::objects::sin_cos_deg(phi % 360);
        // the direction at phi (0: east, 90: south in map coordinates)
        let d = Vec2::new(cos, sin);
        let p = d.scale(Fixed::from_num(69.63));
        rows.push(format!(
            "env_stadium_curve,Intact,{},{},{}",
            mm(p.x),
            mm(p.y),
            (phi + 180) % 360
        ));
    }
    let mut sim = sim_with(flat_map(&rows), &[(P0, SQUAD, 0, 0), (P0, TANK, 10, 10)]);
    let grid = sim.path_grid();
    for k in 0..20u16 {
        let phi = 9 + 18 * k;
        let (sin, cos) = sim::objects::sin_cos_deg(phi % 360);
        assert!(
            !grid.passable_at(SizeClass::Small, Vec2::new(cos, sin).scale(m(70))),
            "piece {k}"
        );
        // and the joints between the pieces
        let (sin, cos) = sim::objects::sin_cos_deg((18 * k) % 360);
        for r in [62, 70, 78] {
            assert!(
                !grid.passable_at(SizeClass::Small, Vec2::new(cos, sin).scale(m(r))),
                "joint {k} at {r} m"
            );
        }
    }
    for u in 0..2 {
        move_to(&mut sim, u, Vec2::from_meters(150, 0));
    }
    run(&mut sim, 2000);
    for u in 0..2 {
        assert!(length(position(&sim, u)) < m(62), "unit {u} left the ring");
    }
}

#[test]
fn a_stand_destroyed_twice_gives_the_same_hash() {
    let run_it = || {
        let rows = square_ground("env_stadium_gate");
        let mut sim = sim_with(
            flat_map(&rows),
            &[(P0, TANK, -130, 0), (P0, SQUAD, -130, 20)],
        );
        shell_until(
            &mut sim,
            0,
            3,
            Vec2::from_meters(55, -30),
            ObjectStage::Destroyed,
            1500,
        );
        move_to(&mut sim, 1, Vec2::from_meters(0, 0));
        run(&mut sim, 600);
        sim
    };
    let a = run_it();
    let b = run_it();
    assert_eq!(a.state_hash(), b.state_hash());
}

#[test]
fn tanks_shell_a_stand_into_a_breach() {
    // two tanks 70 m outside the west side of the closed ground shell its
    // middle stand (an order to attack the object) until it is rubble
    let rows = square_ground("env_stadium_stand");
    let mut sim = sim_with(
        flat_map(&rows),
        &[(P0, TANK, -125, -10), (P0, TANK, -125, 10)],
    );
    sim.step(&[PlayerCommand::new(
        P0,
        Command::AttackObject {
            units: vec![UnitId(0), UnitId(1)],
            object: 0,
        },
    )]);
    let mut ticks = 0;
    while sim.object_stage(0) != Some(ObjectStage::Destroyed) && ticks < 12_000 {
        sim.step(&[]);
        ticks += 1;
    }
    assert_eq!(
        sim.object_stage(0),
        Some(ObjectStage::Destroyed),
        "after {ticks} ticks"
    );
    // the neighbours stand, the rubble lets infantry through
    for k in [1, 2] {
        assert_eq!(sim.object_stage(k), Some(ObjectStage::Intact), "stand {k}");
    }
    assert!(
        sim.path_grid()
            .passable_at(SizeClass::Small, Vec2::from_meters(-55, 0))
    );
}

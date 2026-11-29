//! The buildings of a small spa town of prompt 139 on hand-made maps: a
//! curtain wall of the castle ruin blocks everybody, a fresh breach lets
//! infantry through but not vehicles, the bank of rubble of a destroyed
//! piece stops vehicles; small calibers do nothing to castle masonry;
//! vehicles drive through the gate's passage at any heading; half-timbered
//! houses burn down while stone houses keep their walls; infantry occupies
//! the shell of the great hall and the round bastion; the keep falls and
//! leaves its band; the same run gives the same hash.

use sim::map::MapLayout;
use sim::path::SizeClass;
use sim::{
    Catalog, CombatRules, Command, FireMode, FireRules, Fixed, Map, ObjectStage, PlayerCommand,
    PlayerId, Scale, Sim, SimConfig, Spawn, TerrainRules, UnitId, Vec2, VisionRules,
    unit_types_from_catalog,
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
        name: "spa_town_test_rules".into(),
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

fn dot(a: Vec2, b: Vec2) -> Fixed {
    a.x * b.x + a.y * b.y
}

/// A curtain wall along x = 0 from y = -290 m to 290 m (29 pieces of
/// 20 m, piece `k` at y = -280 + 20 k); the middle piece (index 14, at
/// y = 0) is placed as `middle`.
fn wall_line(middle: &str) -> Vec<String> {
    let mut rows: Vec<String> = (0..29)
        .map(|k| {
            let variant = if k == 14 { middle } else { "Intact" };
            format!("env_ruin_wall,{variant},0,{},0", (-280 + 20 * k) * 1000)
        })
        .collect();
    // closing pieces at both map edges
    rows.push("env_ruin_wall,Intact,0,-292000,0".into());
    rows.push("env_ruin_wall,Intact,0,292000,0".into());
    rows
}

/// 15 cm rockets from unit `shooter` at the point `at` one by one until
/// object `object` reaches `stage` (at most 40).
fn shell_until(sim: &mut Sim, shooter: u32, object: u32, at: Vec2, stage: ObjectStage) {
    for _ in 0..40 {
        if sim.object_stage(object) == Some(stage) {
            break;
        }
        assert!(sim.debug_rocket(UnitId(shooter), at, 1500));
        let end = sim.tick() + 400;
        while sim.tick() < end && sim.object_stage(object) != Some(stage) {
            sim.step(&[]);
        }
    }
    assert_eq!(sim.object_stage(object), Some(stage), "object {object}");
    sim.step(&[]);
}

#[test]
fn a_breach_opens_the_wall_for_infantry_and_its_rubble_stops_vehicles() {
    let mut sim = sim_with(
        flat_map(&wall_line("Intact")),
        &[
            (P0, TANK, -150, 0),
            (P0, SQUAD, -40, 0),
            (P0, TANK, -40, 20),
        ],
    );
    assert_eq!(sim.object_hp(14), Some((6000, 6000)));
    let grid = sim.path_grid();
    for p in [Vec2::ZERO, Vec2::from_meters(0, 6)] {
        assert!(!grid.passable_at(SizeClass::Small, p), "intact wall");
        assert!(!grid.passable_at(SizeClass::Large, p), "intact wall");
    }
    // the squad cannot get across while the wall stands
    move_to(&mut sim, 1, 40, 0);
    run(&mut sim, 1200);
    assert!(position(&sim, 1).x < m(0), "the squad crossed the wall");
    // a fresh breach: infantry through, vehicles not
    shell_until(&mut sim, 0, 14, Vec2::ZERO, ObjectStage::Damaged);
    let grid = sim.path_grid();
    assert!(grid.passable_at(SizeClass::Small, Vec2::ZERO), "breach");
    assert!(!grid.passable_at(SizeClass::Large, Vec2::ZERO), "breach");
    assert!(
        !grid.passable_at(SizeClass::Small, Vec2::from_meters(0, 40)),
        "the next piece"
    );
    move_to(&mut sim, 1, 40, 0);
    move_to(&mut sim, 2, 40, 20);
    run(&mut sim, 2000);
    assert!(
        position(&sim, 1).x > m(20),
        "the squad did not climb through"
    );
    assert!(
        position(&sim, 2).x < m(0),
        "the tank drove through the breach"
    );
    // the bank of rubble: still no way for vehicles
    shell_until(&mut sim, 0, 14, Vec2::ZERO, ObjectStage::Destroyed);
    let grid = sim.path_grid();
    assert!(
        grid.passable_at(SizeClass::Small, Vec2::ZERO),
        "rubble bank"
    );
    assert!(
        !grid.passable_at(SizeClass::Large, Vec2::ZERO),
        "rubble bank"
    );
}

#[test]
fn old_breaches_and_placed_damage_let_infantry_through() {
    for variant in ["Breach", "BreachSide", "Damaged", "Ruin"] {
        let sim = sim_with(flat_map(&wall_line(variant)), &[(P0, SQUAD, -40, 0)]);
        let grid = sim.path_grid();
        assert!(
            grid.passable_at(SizeClass::Small, Vec2::ZERO),
            "{variant}: infantry"
        );
        assert!(
            !grid.passable_at(SizeClass::Large, Vec2::ZERO),
            "{variant}: vehicles"
        );
    }
}

#[test]
fn small_calibers_do_nothing_to_castle_masonry() {
    let rows: Vec<String> = [
        "env_ruin_wall,Intact,0,0,0",
        "env_ruin_bastion,Intact,60000,0,0",
        "env_ruin_keep,Intact,-60000,0,0",
        "env_house_timber,Intact,0,80000,0",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let mut sim = sim_with(flat_map(&rows), &[(P0, TANK, 0, -150)]);
    let targets = [
        (0, Vec2::ZERO),
        (1, Vec2::from_meters(60, 0)),
        (2, Vec2::from_meters(-60, 0)),
        (3, Vec2::from_meters(0, 80)),
    ];
    // 5 cm rounds: the masonry takes nothing, the house does
    for &(_, at) in &targets {
        for _ in 0..3 {
            assert!(sim.debug_rocket(UnitId(0), at, 500));
        }
    }
    run(&mut sim, 600);
    assert_eq!(sim.object_hp(0), Some((6000, 6000)), "wall");
    assert_eq!(sim.object_hp(1), Some((9000, 9000)), "bastion");
    assert_eq!(sim.object_hp(2), Some((12000, 12000)), "keep");
    let (hp, max) = sim.object_hp(3).unwrap();
    assert!(hp < max, "the timber house took nothing");
    // a 15 cm rocket hurts the wall
    assert!(sim.debug_rocket(UnitId(0), Vec2::ZERO, 1500));
    run(&mut sim, 400);
    assert!(sim.object_hp(0).unwrap().0 < 6000, "15 cm did nothing");
}

#[test]
fn vehicles_drive_through_the_gate_at_any_heading() {
    for heading in [0u16, 30, 45] {
        let (sin, cos) = sim::objects::sin_cos_deg(heading);
        // along the passage (the gate's heading) and across it
        let along = Vec2::new(sin, -cos);
        let across = Vec2::new(cos, sin);
        let at = |a: i32, c: i32| along.scale(m(a)) + across.scale(m(c));
        let mm = |v: Fixed| (v * 1000).to_num::<i32>();
        // the gate in a wall line across the map, the walls turned across
        let mut rows = vec![format!("env_ruin_gate,Intact,0,0,{heading}")];
        for k in 0..22 {
            for s in [-1, 1] {
                let p = at(0, s * (19 + 20 * k));
                if p.x.abs() < m(299) && p.y.abs() < m(299) {
                    rows.push(format!(
                        "env_ruin_wall,Intact,{},{},{}",
                        mm(p.x),
                        mm(p.y),
                        (heading + 90) % 360
                    ));
                }
            }
        }
        let start = |c: i32| at(-80, c);
        let (t, q) = (start(8), start(-8));
        let mut sim = sim_with(
            flat_map(&rows),
            &[
                (P0, TANK, t.x.to_num(), t.y.to_num()),
                (P0, SQUAD, q.x.to_num(), q.y.to_num()),
            ],
        );
        let grid = sim.path_grid();
        for s in [-1, 1] {
            assert!(
                !grid.passable_at(SizeClass::Small, at(0, 8 * s)),
                "heading {heading}: tower"
            );
        }
        for (u, c) in [(0, 8), (1, -8)] {
            let goal = at(80, c);
            move_to(&mut sim, u, goal.x.to_num(), goal.y.to_num());
        }
        let mut through = [false; 2];
        for _ in 0..3000 {
            sim.step(&[]);
            for (u, seen) in through.iter_mut().enumerate() {
                let p = position(&sim, u);
                let (a, c) = (dot(p, along), dot(p, across));
                *seen |= c.abs() < m(6) && a.abs() < m(6);
            }
        }
        for (u, &seen) in through.iter().enumerate() {
            assert!(
                dot(position(&sim, u), along) > m(60),
                "heading {heading}: unit {u} did not get through"
            );
            assert!(seen, "heading {heading}: unit {u} did not use the gate");
        }
    }
}

#[test]
fn half_timbered_houses_burn_down_and_stone_houses_keep_their_walls() {
    let rows: Vec<String> = [
        "env_house_timber,Intact,0,0,0",
        "env_house_timber_c,Intact,0,13000,0",
        "env_villa,Intact,150000,0,0",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let mut sim = sim_with(flat_map(&rows), &[(P0, TANK, -200, -200)]);
    assert!(sim.ignite_object(0, UnitId(0)));
    assert!(sim.ignite_object(2, UnitId(0)));
    run(&mut sim, 14_000);
    assert!(sim.object_burnt(0));
    assert_eq!(sim.object_stage(0), Some(ObjectStage::Destroyed), "timber");
    assert!(
        sim.object_burnt(1) || sim.object_burning(1),
        "the neighbor did not catch"
    );
    assert!(sim.object_burnt(2));
    assert_eq!(sim.object_stage(2), Some(ObjectStage::Damaged), "villa");
    // the half-timbered house is the easiest building to set on fire
    let fire = FireRules::builtin().unwrap();
    let timber = fire
        .classes
        .iter()
        .find(|c| c.ids.iter().any(|i| i == "env_house_timber"))
        .unwrap();
    for c in &fire.classes {
        if c.ids.iter().any(|i| i.starts_with("env_house")) {
            assert!(c.hit_pct <= timber.hit_pct && c.catch_pct <= timber.catch_pct);
        }
    }
}

#[test]
fn squads_occupy_the_great_hall_and_the_bastion() {
    for (id, capacity) in [("env_ruin_palas", 30), ("env_ruin_bastion", 20)] {
        let rows = vec![format!("{id},Intact,0,0,0")];
        let spawns: Vec<_> = (0..3).map(|k| (P0, SQUAD, -20 + k * 20, -40)).collect();
        let mut sim = sim_with(flat_map(&rows), &spawns);
        assert_eq!(sim.building_capacity(0), Some(capacity), "{id}");
        sim.step(&[PlayerCommand::new(
            P0,
            Command::Garrison {
                units: (0..3).map(UnitId).collect(),
                building: 0,
            },
        )]);
        run(&mut sim, 1500);
        let (owner, men) = sim.building_occupants(0);
        assert_eq!(owner, Some(P0), "{id}");
        assert!(men >= 18, "only {men} men in {id}");
    }
    // the keep, the gate and the lookout tower are not occupied
    let rows: Vec<String> = ["env_ruin_keep", "env_ruin_gate", "env_lookout_tower"]
        .iter()
        .enumerate()
        .map(|(k, id)| format!("{id},Intact,{},0,0", k as i32 * 60_000))
        .collect();
    let sim = sim_with(flat_map(&rows), &[]);
    for k in 0..3 {
        assert_eq!(sim.building_capacity(k), None, "object {k}");
    }
}

#[test]
fn the_keep_falls_its_own_height_and_runs_repeat() {
    let run_it = || {
        let rows = vec![
            "env_ruin_keep,Intact,0,0,0".to_string(),
            "env_house_timber,Intact,0,-20000,0".to_string(),
        ];
        // the shooter stands south: the keep falls north onto the house
        let mut sim = sim_with(flat_map(&rows), &[(P0, TANK, 0, 220)]);
        shell_until(&mut sim, 0, 0, Vec2::ZERO, ObjectStage::Destroyed);
        run(&mut sim, 20);
        sim
    };
    let sim = run_it();
    let band = sim.debris_bands()[0];
    assert_eq!(band.heading_deg, 0);
    // 28 m north, 20 m wide
    assert!(band.contains(Vec2::from_meters(8, -25)));
    assert!(!band.contains(Vec2::from_meters(0, -31)));
    assert!(!band.contains(Vec2::from_meters(12, -15)));
    assert_eq!(
        sim.object_stage(1),
        Some(ObjectStage::Destroyed),
        "house in the band"
    );
    let again = run_it();
    assert_eq!(sim.state_hash(), again.state_hash());
}

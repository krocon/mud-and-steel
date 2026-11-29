//! The buildings of an alpine town of prompt 141 on hand-made maps:
//! infantry occupies the alpine houses, the station's buildings, the
//! fortress hall and its towers, the airfield buildings, not the cathedral
//! towers, the platform canopy or the viaduct; houses go down in stages
//! (also the variants without arcade and the viaduct's heights); vehicles
//! and infantry pass under the arches of a viaduct at any heading, a
//! destroyed span closes the passage under it to vehicles, small calibers
//! do nothing to it; vehicles drive through the fortress gate; a cathedral
//! tower falls its own height and the same run gives the same hash.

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
        name: "alpine_town_test_rules".into(),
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

fn dot(a: Vec2, b: Vec2) -> Fixed {
    a.x * b.x + a.y * b.y
}

fn mm(v: Fixed) -> i32 {
    (v * 1000).to_num::<i32>()
}

/// Rockets of `mm_x10` caliber from unit `shooter` at the point `at` one
/// by one until object `object` reaches `stage` (at most 60).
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

/// A viaduct across the whole map through the origin at `heading` (span
/// `k` centered 20 k m along it, the variant `middle` for the span at the
/// origin); returns the rows and the unit vectors along and across it.
fn viaduct(heading: u16, middle: &str) -> (Vec<String>, Vec2, Vec2) {
    let (sin, cos) = sim::objects::sin_cos_deg(heading);
    let along = Vec2::new(sin, -cos);
    let across = Vec2::new(cos, sin);
    let mut rows = Vec::new();
    for k in -21..=21 {
        let c = along.scale(m(20 * k));
        if c.x.abs() > m(295) || c.y.abs() > m(295) {
            continue;
        }
        let variant = if k == 0 { middle } else { "Intact" };
        rows.push(format!(
            "env_viaduct_arch,{variant},{},{},{heading}",
            mm(c.x),
            mm(c.y)
        ));
    }
    (rows, along, across)
}

#[test]
fn squads_occupy_the_town_station_fortress_and_airfield_buildings() {
    let occupied = [
        ("env_block_alpine", 30),
        ("env_house_arcade", 10),
        ("env_cathedral_nave", 40),
        ("env_fortress_hall", 32),
        ("env_fortress_tower", 12),
        ("env_station_building", 48),
        ("env_signal_box", 6),
        ("env_engine_shed", 30),
        ("env_airfield_tower", 10),
        ("env_hangar", 20),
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
    // not occupied: the cathedral towers, the platform canopy, the viaduct,
    // the fortress wall
    let rows: Vec<String> = [
        "env_cathedral_tower",
        "env_platform_roof",
        "env_viaduct_arch",
        "env_fortress_wall",
    ]
    .iter()
    .enumerate()
    .map(|(k, id)| format!("{id},Intact,{},0,0", k as i32 * 60_000 - 90_000))
    .collect();
    let sim = sim_with(flat_map(&rows), &[]);
    for k in 0..4 {
        assert_eq!(sim.building_capacity(k), None, "object {k}");
    }
    // three squads take the hangar
    let rows = vec!["env_hangar,Open,0,0,0".to_string()];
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
    assert!(men >= 18, "only {men} men in the hangar");
}

#[test]
fn houses_go_down_in_stages_also_without_arcades() {
    let rows: Vec<String> = [
        "env_block_alpine,Plain,0,0,0",
        "env_hangar,Intact,150000,0,0",
        "env_block_alpine_b,PlainDamaged,-150000,0,0",
        "env_house_arcade,PlainRuin,0,150000,0",
        "env_viaduct_arch,H19Damaged,0,-150000,0",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let mut sim = sim_with(flat_map(&rows), &[(P0, TANK, -200, -250)]);
    // placed stages of the variants without arcade and of the viaduct's heights
    assert_eq!(sim.object_stage(2), Some(ObjectStage::Damaged));
    assert_eq!(sim.object_stage(3), Some(ObjectStage::Destroyed));
    assert_eq!(sim.object_stage(4), Some(ObjectStage::Damaged));
    assert_eq!(sim.object_hp(0), Some((7500, 7500)));
    shell_until(&mut sim, 0, 0, Vec2::ZERO, ObjectStage::Damaged, 1500);
    assert!(sim.object_hp(0).unwrap().0 > 0);
    shell_until(&mut sim, 0, 0, Vec2::ZERO, ObjectStage::Destroyed, 1500);
    // the ruin of a house stops vehicles, not infantry
    let grid = sim.path_grid();
    assert!(grid.passable_at(SizeClass::Small, Vec2::ZERO));
    assert!(!grid.passable_at(SizeClass::Large, Vec2::ZERO));
    // the hangar is weak: two heavy rockets damage it
    assert_eq!(sim.object_hp(1), Some((2500, 2500)));
    shell_until(
        &mut sim,
        0,
        1,
        Vec2::from_meters(150, 0),
        ObjectStage::Damaged,
        1500,
    );
}

#[test]
fn vehicles_and_infantry_pass_under_the_viaduct_at_any_heading() {
    for heading in [0u16, 30, 45] {
        let (rows, along, across) = viaduct(heading, "Intact");
        let start = |c: i32| across.scale(m(-80)) + along.scale(m(c));
        let (t, q) = (start(2), start(-2));
        let mut sim = sim_with(
            flat_map(&rows),
            &[
                (P0, TANK, t.x.to_num(), t.y.to_num()),
                (P0, SQUAD, q.x.to_num(), q.y.to_num()),
            ],
        );
        let grid = sim.path_grid();
        // the piers block everybody, the arch is open
        for s in [-1, 1] {
            let pier = along.scale(m(10 * s));
            assert!(
                !grid.passable_at(SizeClass::Small, pier),
                "heading {heading}: pier"
            );
        }
        assert!(
            grid.passable_at(SizeClass::Large, Vec2::ZERO),
            "heading {heading}: arch"
        );
        for (u, c) in [(0, 2), (1, -2)] {
            move_to(&mut sim, u, across.scale(m(80)) + along.scale(m(c)));
        }
        run(&mut sim, 2500);
        // the viaduct runs from map edge to map edge: they went under it
        for u in 0..2 {
            assert!(
                dot(position(&sim, u), across) > m(60),
                "heading {heading}: unit {u} did not get under the viaduct"
            );
        }
    }
}

#[test]
fn a_destroyed_span_closes_its_passage_to_vehicles() {
    let (rows, along, across) = viaduct(0, "H13");
    let mut sim = sim_with(
        flat_map(&rows),
        &[(P0, TANK, -150, -150), (P0, TANK, -40, 0)],
    );
    let middle = rows
        .iter()
        .position(|r| r.starts_with("env_viaduct_arch,H13,"))
        .unwrap() as u32;
    assert_eq!(sim.object_hp(middle), Some((9000, 9000)));
    // 7.5 cm rounds do nothing to the masonry; every burst of 10 cm and
    // more in the span's box counts (the craters at one end of it)
    let impact = along.scale(m(-7));
    for _ in 0..4 {
        assert!(sim.debug_rocket(UnitId(0), impact, 750));
    }
    run(&mut sim, 400);
    assert_eq!(sim.object_hp(middle), Some((9000, 9000)), "7.5 cm");
    shell_until(&mut sim, 0, middle, impact, ObjectStage::Destroyed, 1500);
    let grid = sim.path_grid();
    let rubble = along.scale(m(5));
    assert!(!grid.passable_at(SizeClass::Large, rubble), "rubble");
    assert!(grid.passable_at(SizeClass::Small, rubble), "rubble");
    // the next arch is still open, the neighbours stand
    assert!(grid.passable_at(SizeClass::Large, along.scale(m(20))));
    for k in [middle - 1, middle + 1] {
        assert_eq!(sim.object_stage(k), Some(ObjectStage::Intact), "span {k}");
    }
    // the tank in front of the fallen span takes the next arch
    move_to(&mut sim, 1, across.scale(m(60)));
    run(&mut sim, 2000);
    let p = position(&sim, 1);
    assert!(dot(p, across) > m(40), "the tank did not get through");
}

#[test]
fn vehicles_drive_through_the_fortress_gate() {
    for heading in [0u16, 30] {
        let (sin, cos) = sim::objects::sin_cos_deg(heading);
        let along = Vec2::new(sin, -cos);
        let across = Vec2::new(cos, sin);
        let at = |a: i32, c: i32| along.scale(m(a)) + across.scale(m(c));
        let mut rows = vec![format!("env_fortress_gate,Intact,0,0,{heading}")];
        for k in 0..22 {
            for s in [-1, 1] {
                let p = at(0, s * (19 + 20 * k));
                if p.x.abs() < m(299) && p.y.abs() < m(299) {
                    rows.push(format!(
                        "env_fortress_wall,Intact,{},{},{}",
                        mm(p.x),
                        mm(p.y),
                        (heading + 90) % 360
                    ));
                }
            }
        }
        let t = at(-80, 0);
        let mut sim = sim_with(flat_map(&rows), &[(P0, TANK, t.x.to_num(), t.y.to_num())]);
        move_to(&mut sim, 0, at(80, 0));
        run(&mut sim, 2500);
        assert!(
            dot(position(&sim, 0), along) > m(60),
            "heading {heading}: the tank did not get through the gate"
        );
    }
}

#[test]
fn a_cathedral_tower_falls_its_own_height_and_runs_repeat() {
    let run_it = || {
        let rows = vec![
            "env_cathedral_tower,Intact,0,0,0".to_string(),
            "env_house_arcade,Intact,0,-40000,0".to_string(),
        ];
        // the shooter stands south: the tower falls north onto the house
        let mut sim = sim_with(flat_map(&rows), &[(P0, TANK, 0, 250)]);
        shell_until(&mut sim, 0, 0, Vec2::ZERO, ObjectStage::Destroyed, 1500);
        run(&mut sim, 20);
        sim
    };
    let sim = run_it();
    let band = sim.debris_bands()[0];
    assert_eq!(band.heading_deg, 0);
    // 56 m north, 22 m wide
    assert!(band.contains(Vec2::from_meters(9, -52)));
    assert!(!band.contains(Vec2::from_meters(0, -59)));
    assert!(!band.contains(Vec2::from_meters(13, -30)));
    assert_eq!(
        sim.object_stage(1),
        Some(ObjectStage::Destroyed),
        "house in the band"
    );
    let again = run_it();
    assert_eq!(sim.state_hash(), again.state_hash());
}

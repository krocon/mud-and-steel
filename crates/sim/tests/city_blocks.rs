//! City blocks (prompt 134): a perimeter block of houses around a court on
//! a hand-made map, built like the sketch generator (`[[city_block]]`)
//! builds it. Every house is an object of its own: the gate house lets
//! infantry into the court and stops vehicles, a destroyed house opens the
//! court for infantry and for sight, the houses can be occupied and fall
//! in stages, one by one.

use sim::map::MapLayout;
use sim::{
    BuildingCondition, Catalog, CombatRules, Command, FireMode, Map, ObjectStage, PlayerCommand,
    PlayerId, Scale, Sim, SimConfig, Spawn, TerrainRules, UnitId, Vec2, unit_types_from_catalog,
};
use std::sync::Arc;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const HOLD: FireMode = FireMode::HoldFire;
const SQUAD: &str = "de_inf_rifle_squad";
const TANK: &str = "de_pz4_h";
const ENEMY: &str = "su_t34_76_1943";

/// Street wall lines of the test block at x, y = ±W (decimeters): a
/// 96.4 m square, so that every front holds 64 m of straight pieces between
/// two corner houses (each takes 16.2 m of a front).
const W: i32 = 482;

/// One house: catalog id, variant, center (decimeters), heading (degrees).
type House = (&'static str, &'static str, i32, i32, u16);

/// A straight piece: id, variant, length and street wall from its center
/// (decimeters).
type Piece = (&'static str, &'static str, i32, i32);

/// The houses of the block. `north` lists the straight pieces of the north
/// front from west to east; the other fronts hold 24 + 24 + 16 m.
fn block(north: &[Piece]) -> Vec<House> {
    let mut out = Vec::new();
    // corners: the model's wall corner (7.7 m, 7.7 m) on the block corner
    let c = W - 77;
    out.push(("env_block_city_corner", "Intact", c, -c, 0));
    out.push(("env_block_city_corner", "Intact", c, c, 90));
    out.push(("env_block_city_corner", "Intact", -c, c, 180));
    out.push(("env_block_city_corner", "Intact", -c, -c, 270));
    let plain: [Piece; 3] = [
        ("env_block_city", "Intact", 240, 62),
        ("env_block_city", "Intact", 240, 62),
        ("env_block_city_c", "Intact", 160, 57),
    ];
    // (heading, outward normal) of the fronts: north, east, south, west
    for (front, heading, n) in [
        (north, 270u16, (0, -1)),
        (&plain[..], 0, (1, 0)),
        (&plain[..], 90, (0, 1)),
        (&plain[..], 180, (-1, 0)),
    ] {
        let along: (i32, i32) = (-n.1, n.0);
        let mut u = -W + 162;
        for &(id, variant, length, wall) in front {
            let mid = u + length / 2;
            let x = n.0 * (W - wall) + along.0 * mid;
            let y = n.1 * (W - wall) + along.1 * mid;
            out.push((id, variant, x, y, heading));
            u += length;
        }
    }
    out
}

/// The north front with a gate house: 16 + 12 + 20 + 16 m.
fn with_gate() -> Vec<House> {
    block(&[
        ("env_block_city_c", "Intact", 160, 57),
        ("env_block_city_gate", "Intact", 120, 62),
        ("env_block_city_b", "Intact", 200, 57),
        ("env_block_city_c", "Intact", 160, 57),
    ])
}

/// The north front without a gate; `middle` is the variant of its middle
/// house (24 m, in front of the court's middle).
fn closed(middle: &'static str) -> Vec<House> {
    block(&[
        ("env_block_city_c", "Intact", 160, 57),
        ("env_block_city", middle, 240, 62),
        ("env_block_city", "Intact", 240, 62),
    ])
}

/// 600 m × 600 m flat map with the houses.
fn map_with(houses: &[House]) -> Arc<Map> {
    let n = 301;
    let layout = MapLayout {
        name: "city_block_test".into(),
        samples_x: n,
        samples_y: n,
        cell_size_mm: 2000,
        starts: Vec::new(),
        markers: Vec::new(),
    };
    let size = (n * n) as usize;
    let mut map = Map::from_rasters(layout, vec![0; size], vec![0; size]).unwrap();
    let rows: Vec<String> = houses
        .iter()
        .map(|&(id, v, x, y, h)| format!("{id},{v},{},{},{h}", x * 100, y * 100))
        .collect();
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
        combat: CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    Sim::new(&config, map, 7).unwrap()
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

/// Distance (m) of a unit from the court's middle.
fn from_middle(sim: &Sim, unit: usize) -> sim::Fixed {
    sim.snapshot().units[unit].position.length()
}

fn m(v: i32) -> sim::Fixed {
    sim::Fixed::from_num(v)
}

/// The object index of the house standing at `(x, y)` m.
fn house_at(sim: &Sim, x: i32, y: i32) -> u32 {
    sim.building_at(Vec2::from_meters(x, y))
        .expect("a house there")
}

#[test]
fn infantry_walks_through_the_gate_house_into_the_court_and_tanks_stay_out() {
    let map = map_with(&with_gate());
    let mut sim = sim_with(map, &[(P0, SQUAD, -10, -120), (P0, TANK, 30, -120)]);
    move_to(&mut sim, P0, 0, 0, 0);
    move_to(&mut sim, P0, 1, 0, 0);
    run(&mut sim, 2400);
    let squad = from_middle(&sim, 0);
    let tank = from_middle(&sim, 1);
    println!("squad {squad} m, tank {tank} m from the court's middle");
    assert!(
        squad < m(12),
        "the squad did not get into the court ({squad} m)"
    );
    assert!(tank > m(40), "the tank got into the court ({tank} m)");
}

#[test]
fn a_closed_block_keeps_infantry_out_of_its_court() {
    let mut sim = sim_with(map_with(&closed("Intact")), &[(P0, SQUAD, -10, -120)]);
    move_to(&mut sim, P0, 0, 0, 0);
    run(&mut sim, 2400);
    let d = from_middle(&sim, 0);
    assert!(d > m(40), "the squad got into a closed court ({d} m)");
}

#[test]
fn a_house_placed_as_a_ruin_opens_the_court_for_infantry_only() {
    // Prompt 134: maps place houses that start destroyed (variant `Ruin`);
    // the ruin of one piece is a way into the court for infantry.
    let map = map_with(&closed("Ruin"));
    let mut sim = sim_with(map, &[(P0, SQUAD, -10, -120), (P0, TANK, 30, -120)]);
    let ruin = house_at(&sim, -4, -42);
    assert_eq!(sim.object_stage(ruin), Some(ObjectStage::Destroyed));
    assert_eq!(sim.building_condition(ruin), BuildingCondition::Ruin);
    move_to(&mut sim, P0, 0, 0, 0);
    move_to(&mut sim, P0, 1, 0, 0);
    run(&mut sim, 2400);
    assert!(from_middle(&sim, 0) < m(12), "the squad did not get in");
    assert!(from_middle(&sim, 1) > m(40), "the tank got in");
}

/// Whether a P0 tank on the street north of the block sees a P1 tank in
/// the court.
fn street_sees_court(houses: &[House]) -> bool {
    let sim = sim_with(
        map_with(houses),
        &[(P0, TANK, -4, -110), (P1, ENEMY, -4, 5)],
    );
    sim.visible_to(P0, UnitId(1))
}

#[test]
fn the_houses_hide_the_court_and_a_ruin_opens_the_view() {
    assert!(!street_sees_court(&closed("Intact")));
    assert!(street_sees_court(&closed("Ruin")));
}

#[test]
fn four_squads_occupy_a_city_house() {
    let houses = closed("Intact");
    let spawns: Vec<_> = (0..5).map(|k| (P0, SQUAD, -60 + k * 20, -90)).collect();
    let mut sim = sim_with(map_with(&houses), &spawns);
    let house = house_at(&sim, -4, -42);
    assert_eq!(sim.building_capacity(house), Some(36));
    let garrison = |units: &[u32]| {
        PlayerCommand::new(
            P0,
            Command::Garrison {
                units: units.iter().copied().map(UnitId).collect(),
                building: house,
            },
        )
    };
    sim.step(&[garrison(&[0, 1, 2, 3])]);
    run(&mut sim, 1200);
    assert_eq!(sim.building_occupants(house), (Some(P0), 36));
    sim.step(&[garrison(&[4])]);
    run(&mut sim, 600);
    assert_eq!(sim.snapshot().units[4].garrison, None);
    assert_eq!(sim.building_occupants(house), (Some(P0), 36));
}

#[test]
fn a_shelled_house_falls_in_stages_and_alone() {
    // A tank shells the middle house of the north front: it is damaged,
    // then a ruin; its neighbours on the front stay intact, and the ruin
    // lets infantry into the court.
    let mut sim = sim_with(
        map_with(&closed("Intact")),
        &[(P1, TANK, -4, -130), (P0, SQUAD, -40, -110)],
    );
    let target = house_at(&sim, -4, -42);
    let neighbours = [house_at(&sim, -24, -42), house_at(&sim, 20, -42)];
    sim.step(&[PlayerCommand::new(
        P1,
        Command::AttackGround {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(-4, -42),
        },
    )]);
    let mut seen_damaged = false;
    let mut ticks = 0;
    while sim.object_stage(target) != Some(ObjectStage::Destroyed) && ticks < 20_000 {
        sim.step(&[]);
        seen_damaged |= sim.object_stage(target) == Some(ObjectStage::Damaged);
        ticks += 1;
    }
    println!("ruin after {ticks} ticks");
    assert!(seen_damaged, "never damaged");
    assert_eq!(sim.object_stage(target), Some(ObjectStage::Destroyed));
    for n in neighbours {
        assert_ne!(
            sim.object_stage(n),
            Some(ObjectStage::Destroyed),
            "a neighbour fell too"
        );
    }
    sim.step(&[PlayerCommand::new(
        P1,
        Command::Stop {
            units: vec![UnitId(0)],
        },
    )]);
    move_to(&mut sim, P0, 1, 0, 0);
    run(&mut sim, 2400);
    assert!(
        from_middle(&sim, 1) < m(12),
        "the squad did not get in through the ruin"
    );
}

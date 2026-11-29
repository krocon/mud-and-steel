//! The hedgerow bank of prompt 147 (`env_hedge_bank`) on hand-made maps: no
//! vehicle passes it, heavy tanks neither (they take the gap), infantry
//! clambers over it slowly, it ends sight (also a tank commander's), an
//! engineer's charge and two heavy shells tear a gap a tank drives
//! through while tank rounds do nothing, and a wreck in a sunken lane
//! between two banks closes the lane.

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
const TIGER: &str = "de_tiger1_e";
const SQUAD: &str = "de_inf_rifle_squad";
const ENGINEERS: &str = "de_inf_engineer";
/// Length of a bank piece and the step between their middles (m).
const PIECE_M: f64 = 8.0;
const STEP_M: f64 = 7.6;

/// Rows of bank pieces (heading 90: along x) on the line y = `y` from
/// `x0` to `x1` (the outer ends of the first and last piece), evenly
/// spread with the pieces overlapping.
fn bank_run(x0: f64, x1: f64, y: f64) -> Vec<String> {
    let inner = x1 - x0 - PIECE_M;
    let n = (inner / STEP_M).ceil() as usize + 1;
    let step = if n > 1 { inner / (n - 1) as f64 } else { 0.0 };
    (0..n)
        .map(|k| {
            let x = x0 + PIECE_M / 2.0 + step * k as f64;
            format!(
                "env_hedge_bank,Segment,{},{},90",
                (x * 1000.0).round() as i64,
                (y * 1000.0).round() as i64
            )
        })
        .collect()
}

/// Bank pieces from the west to the east edge of the 600 m map on y =
/// `y`, the middle of the piece `k` from x = 1 at 1 + 7.6 k (x = 1 is the
/// middle of a path cell) and one more at the east edge, optionally with a
/// gap over the path cell at x = 101 (99..103 m).
fn bank_line(y: f64, gap: bool) -> Vec<String> {
    let mut rows = Vec::new();
    let mut x = 1.0 - 39.0 * STEP_M;
    while x <= 296.0 {
        let (west, east) = (x - PIECE_M / 2.0, x + PIECE_M / 2.0);
        if !gap || east <= 98.5 || west >= 103.5 {
            rows.push(format!(
                "env_hedge_bank,Segment,{},{},90",
                (x * 1000.0).round() as i64,
                (y * 1000.0).round() as i64
            ));
        }
        x += STEP_M;
    }
    // The last piece reaches the east edge (the path cells there reach
    // 3 m beyond it).
    rows.push(format!(
        "env_hedge_bank,Segment,296000,{},90",
        (y * 1000.0).round() as i64
    ));
    if gap {
        // Close the run up to the gap edges.
        rows.extend(bank_run(90.0, 98.5, y));
        rows.extend(bank_run(103.5, 112.0, y));
    }
    rows
}

/// `rows` (CSV rows without header) on a flat 600 m × 600 m map.
fn flat_map(rows: &[String]) -> Arc<Map> {
    let n = 301;
    let layout = MapLayout {
        name: "hedgerow_rules".into(),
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

fn order(sim: &mut Sim, player: PlayerId, command: Command) {
    sim.step(&[PlayerCommand::new(player, command)]);
}

fn move_to(sim: &mut Sim, unit: u32, target: Vec2) {
    order(
        sim,
        P0,
        Command::MoveTo {
            units: vec![UnitId(unit)],
            target,
        },
    );
}

fn position(sim: &Sim, unit: usize) -> Vec2 {
    sim.snapshot().units[unit].position
}

fn m(v: f64) -> Fixed {
    Fixed::from_num(v)
}

/// The bank piece of the map nearest to `p`.
fn piece_at(map: &Map, p: Vec2) -> u32 {
    (0u32..)
        .zip(map.objects())
        .min_by_key(|(_, o)| (o.position - p).length())
        .unwrap()
        .0
}

/// Length of the path of unit type `profile` from `a` to `b`, `None`
/// without one (the path must end at `b`).
fn path_length(sim: &Sim, profile: usize, a: Vec2, b: Vec2) -> Option<Fixed> {
    let path = sim.path_grid().find_path(a, b, profile)?;
    if (path.goal - b).length() > m(4.0) {
        return None;
    }
    Some(
        path.waypoints
            .windows(2)
            .map(|w| (w[1] - w[0]).length())
            .fold(Fixed::ZERO, |s, l| s + l),
    )
}

/// No vehicle passes the bank, heavy tanks neither: the Panzer IV and the
/// Tiger I drive round through the gap 100 m east, the pieces stay intact;
/// without the gap neither finds a way.
#[test]
fn tanks_take_the_gap_and_never_break_through() {
    let map = flat_map(&bank_line(1.0, true));
    let mut sim = sim_with(
        Arc::clone(&map),
        &[(P0, TANK, 0, -30), (P0, TIGER, -6, -30)],
    );
    let (a, b) = (Vec2::from_meters(0, -30), Vec2::from_meters(0, 30));
    // Profiles are sorted by name: Panzer IV, then Tiger.
    for profile in 0..2 {
        let len = path_length(&sim, profile, a, b).expect("a way through the gap");
        assert!(len > m(190.0), "profile {profile}: {len} m, not through the gap");
    }
    move_to(&mut sim, 1, Vec2::from_meters(-6, 30));
    let mut crossed_at = None;
    for _ in 0..3000 {
        let before = position(&sim, 1);
        sim.step(&[]);
        let after = position(&sim, 1);
        if before.y < m(1.0) && after.y >= m(1.0) {
            crossed_at = Some(after.x);
        }
        if (after - Vec2::from_meters(-6, 30)).length() < m(4.0) {
            break;
        }
    }
    let x = crossed_at.expect("the Tiger crossed the line");
    assert!((x - m(101.0)).abs() < m(3.0), "crossed at x = {x}");
    for i in 0..map.objects().len() as u32 {
        assert_eq!(sim.object_stage(i), Some(ObjectStage::Intact), "piece {i}");
    }
    let closed = sim_with(flat_map(&bank_line(1.0, false)), &[(P0, TANK, 0, -30), (P0, TIGER, -6, -30)]);
    for profile in 0..2 {
        assert!(!closed.path_grid().reachable(profile, a, b), "profile {profile}");
    }
    assert!(!closed.path_grid().passable_at(SizeClass::Large, Vec2::from_meters(1, 1)));
    assert!(closed.path_grid().passable_at(SizeClass::Small, Vec2::from_meters(1, 1)));
}

/// Ticks a squad needs from y = -12 to y = 14 straight across the line.
fn crossing_ticks(rows: &[String]) -> u32 {
    let mut sim = sim_with(flat_map(rows), &[(P0, SQUAD, 1, -12)]);
    move_to(&mut sim, 0, Vec2::from_meters(1, 16));
    for t in 1..2000 {
        sim.step(&[]);
        if position(&sim, 0).y >= m(14.0) {
            return t;
        }
    }
    panic!("the squad did not cross");
}

/// Infantry crosses the closed bank straight on and clambers over it at
/// 15 % of its speed; the plain hedge does not slow it.
#[test]
fn infantry_crosses_the_bank_slowly() {
    let open = crossing_ticks(&[]);
    let hedge: Vec<String> = bank_line(1.0, false)
        .iter()
        .map(|r| r.replace("env_hedge_bank,Segment", "env_hedge,Bocage"))
        .collect();
    let plain = crossing_ticks(&hedge);
    let bank = crossing_ticks(&bank_line(1.0, false));
    assert!(plain <= open + 2, "plain hedge {plain} ticks, open {open}");
    assert!(
        bank >= open + 40,
        "bank {bank} ticks, open {open}: not clearly slower"
    );
}

/// The bank ends sight, a tank commander's too: an enemy tank right behind
/// a 40 m piece of bank stays hidden from a squad and a tank in front of
/// it, while one beside the bank's end is seen.
#[test]
fn the_bank_ends_sight() {
    let rows = bank_run(-20.0, 20.0, 1.0);
    let mut sim = sim_with(
        flat_map(&rows),
        &[
            (P0, SQUAD, 0, -12),
            (P1, TANK, 0, 12),
            (P1, TANK, 120, 12),
        ],
    );
    for _ in 0..40 {
        sim.step(&[]);
    }
    assert!(!sim.visible_to(P0, UnitId(1)), "seen through the bank");
    assert!(sim.visible_to(P0, UnitId(2)), "not seen beside the bank");
    let mut tanks = sim_with(
        flat_map(&rows),
        &[(P0, TANK, 0, -12), (P1, TANK, 0, 12), (P1, TANK, 120, 12)],
    );
    for _ in 0..40 {
        tanks.step(&[]);
    }
    assert!(!tanks.visible_to(P0, UnitId(1)), "a commander sees over it");
    assert!(tanks.visible_to(P0, UnitId(2)));
}

/// Engineers lay a charge at the closed bank, run back out of the
/// fragments and the charge tears out the piece (about 7 m between its
/// overlapping neighbours): a tank drives straight through the gap; the
/// squad is unhurt.
#[test]
fn an_engineers_charge_tears_a_gap() {
    let map = flat_map(&bank_line(1.0, false));
    let mut sim = sim_with(
        Arc::clone(&map),
        &[(P0, TANK, 0, -40), (P0, ENGINEERS, 2, -12)],
    );
    // Profiles are sorted by name: engineers 0, Panzer IV 1.
    let (a, b) = (Vec2::from_meters(0, -40), Vec2::from_meters(0, 40));
    assert!(!sim.path_grid().reachable(1, a, b));
    let piece = piece_at(&map, Vec2::from_meters(1, 1));
    let hp = sim.snapshot().units[1].hp;
    order(
        &mut sim,
        P0,
        Command::DemolishObject {
            units: vec![UnitId(1)],
            object: piece,
        },
    );
    for _ in 0..2400 {
        sim.step(&[]);
        if sim.object_stage(piece) == Some(ObjectStage::Destroyed) {
            break;
        }
    }
    assert_eq!(sim.object_stage(piece), Some(ObjectStage::Destroyed));
    sim.step(&[]);
    let gone = (0..map.objects().len() as u32)
        .filter(|&i| sim.object_stage(i) == Some(ObjectStage::Destroyed))
        .count();
    assert_eq!(gone, 1, "the piece alone");
    let len = path_length(&sim, 1, a, b).expect("a way through the new gap");
    assert!(len < m(90.0), "{len} m: not straight through the gap");
    assert_eq!(sim.snapshot().units[1].hp, hp, "the engineers were hurt");
    // A destroyed piece cannot be blown again.
    assert!(sim.barrier_at(Vec2::from_meters(1, 1), m(1.0)).is_none());
}

/// Tank rounds (7.5 cm) do nothing to the bank; a 15 cm shell that bursts
/// on a piece takes three quarters of it, the second tears it out and
/// leaves a gap a tank drives through.
#[test]
fn heavy_shells_tear_a_gap_tank_rounds_do_not() {
    let map = flat_map(&bank_line(1.0, false));
    let mut sim = sim_with(Arc::clone(&map), &[(P0, TANK, 0, -200)]);
    let piece = piece_at(&map, Vec2::from_meters(1, 1));
    let at = Vec2::from_meters(1, 1);
    let burst = |sim: &mut Sim, caliber: u32| {
        assert!(sim.debug_rocket(UnitId(0), at, caliber));
        for _ in 0..400 {
            sim.step(&[]);
        }
    };
    burst(&mut sim, 750);
    assert_eq!(sim.object_hp(piece), Some((3000, 3000)));
    burst(&mut sim, 1500);
    assert_eq!(sim.object_hp(piece), Some((750, 3000)));
    assert_eq!(sim.object_stage(piece), Some(ObjectStage::Intact));
    burst(&mut sim, 1500);
    assert_eq!(sim.object_stage(piece), Some(ObjectStage::Destroyed));
    let (a, b) = (Vec2::from_meters(0, -40), Vec2::from_meters(0, 40));
    let len = path_length(&sim, 0, a, b).expect("a way through the gap");
    assert!(len < m(90.0), "{len} m");
}

/// A sunken lane between two banks from edge to edge: a tank drives along
/// it; a wreck in it closes it for tanks, not for infantry, which climbs
/// over the banks.
#[test]
fn a_wreck_closes_a_sunken_lane() {
    let mut rows = bank_line(-3.0, false);
    rows.extend(bank_line(5.0, false));
    let mut sim = sim_with(
        flat_map(&rows),
        &[(P0, TANK, -150, 1), (P1, TANK, 0, 1), (P0, SQUAD, -150, -30)],
    );
    // Profiles are sorted by name: rifle squad 0, Panzer IV 1.
    let (a, b) = (Vec2::from_meters(-150, 1), Vec2::from_meters(150, 1));
    assert!(sim.path_grid().reachable(1, a, b), "the lane is open");
    for _ in 0..40 {
        if sim.alive_units(P1) == 0 {
            break;
        }
        assert!(sim.debug_rocket(UnitId(0), Vec2::from_meters(0, 1), 3000));
        for _ in 0..300 {
            sim.step(&[]);
        }
    }
    assert_eq!(sim.alive_units(P1), 0);
    sim.step(&[]);
    assert!(!sim.path_grid().reachable(1, a, b), "the wreck closes it");
    assert!(sim.path_grid().reachable(
        0,
        Vec2::from_meters(-150, -30),
        Vec2::from_meters(150, 1)
    ));
}

//! Prompt 151: bridges as choke points on `canal_test` (a main canal of
//! 36 m with stone bridge A at x = -199 m, the lock at x = 1 m and stone
//! bridge B at x = 201 m; a side canal of 16 m with a weir; a wetering of
//! 8 m). What happens to a column when a bridge falls before it, to
//! vehicles on a falling bridge, repairs, load limits, the lock and the
//! weir, bridge-laying tanks and heavy fire.

use sim::{
    Command, FireMode, Fixed, Map, PlayerCommand, PlayerId, RouteView, Sim, SimConfig, Spawn,
    UnitId, Vec2,
};
use std::sync::{Arc, OnceLock};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
/// Terrain id of deep water (`data/terrain.toml`).
const DEEP_WATER: u8 = 7;
const TYPES: [&str; 11] = [
    "de_pz4_h",
    "de_tiger1_e",
    "de_pz2_c",
    "de_sdkfz251_1",
    "de_opel_blitz",
    "de_inf_rifle_squad",
    "de_inf_engineer",
    "de_brueckenleger4",
    "de_hummel",
    "de_lefh18_39h",
    "su_inf_rifle_squad",
];

fn map() -> Arc<Map> {
    static MAP: OnceLock<Arc<Map>> = OnceLock::new();
    Arc::clone(MAP.get_or_init(|| {
        let dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps"))
            .join("canal_test");
        let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
        let toml = String::from_utf8(read("map.toml")).unwrap();
        let mut map = Map::load(&toml, &read("height.png"), &read("terrain.png")).unwrap();
        map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
            .unwrap();
        Arc::new(map)
    }))
}

fn at(x: i32, y: i32) -> Vec2 {
    Vec2::from_meters(x, y)
}

fn sim_with(spawns: &[(PlayerId, &str, Vec2)], seed: u64) -> Sim {
    let map = map();
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let mut list: Vec<Spawn> = spawns
        .iter()
        .map(|&(owner, t, position)| Spawn {
            owner,
            unit_type: t.into(),
            position,
            fire_mode: FireMode::HoldFire,
        })
        .collect();
    // Both players need a unit; the enemy waits in the far south-east.
    if !spawns.iter().any(|s| s.0 == P1) {
        list.push(Spawn {
            owner: P1,
            unit_type: "su_inf_rifle_squad".into(),
            position: at(380, 230),
            fire_mode: FireMode::HoldFire,
        });
    }
    let config = SimConfig {
        tick_hz: 20,
        unit_types: sim::unit_types_from_catalog(&catalog, &scale, &TYPES).unwrap(),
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
    Sim::new(&config, map, seed).unwrap()
}

/// Index of the bridge whose middle lies within 4 m of `p`.
fn bridge_at(sim: &Sim, p: Vec2) -> usize {
    sim.map()
        .bridges()
        .iter()
        .position(|b| (b.center - p).length() < Fixed::from_num(4))
        .unwrap_or_else(|| panic!("no bridge at {p:?}"))
}

fn pos(sim: &Sim, id: u32) -> Vec2 {
    sim.unit_position(UnitId(id)).unwrap()
}

fn move_to(units: &[u32], target: Vec2) -> PlayerCommand {
    PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: units.iter().map(|&u| UnitId(u)).collect(),
            target,
        },
    )
}

fn idle(sim: &Sim, id: u32) -> bool {
    matches!(sim.route_of(UnitId(id)), Some(RouteView::Idle) | None)
}

/// A column of twelve Panzer IV (25 t) north of bridge A, three abreast.
fn column() -> Vec<(PlayerId, &'static str, Vec2)> {
    (0..12)
        .map(|k| (P0, "de_pz4_h", at(-211 + 12 * (k % 3), -238 + 12 * (k / 3))))
        .collect()
}

/// Drives the column to the target south of bridge A; when the head comes
/// within 70 m of the bridge, `fall` bridges go down. Returns the ticks
/// until every tank stood still (or `limit`), the tanks' end positions,
/// the farthest east any tank drove and the stuck events.
fn drive_column(fall: &[Vec2], limit: u32) -> (u32, Vec<Vec2>, Fixed, usize, Sim) {
    let mut sim = sim_with(&column(), 151);
    let units: Vec<u32> = (0..12).collect();
    let target = at(-199, 205);
    sim.step(&[move_to(&units, target)]);
    let a = bridge_at(&sim, at(-199, 0));
    let mut fallen = false;
    let mut east = Fixed::from_num(-1000);
    let mut stuck = 0;
    let mut ticks = 0;
    for t in 0..limit {
        sim.step(&[]);
        stuck += sim.move_events().len();
        ticks = t;
        let head = units
            .iter()
            .map(|&u| pos(&sim, u).y)
            .max()
            .unwrap_or(Fixed::ZERO);
        if !fallen && head > Fixed::from_num(-70) {
            assert!(
                sim.map().bridges()[a].intact,
                "the bridge stands until the head comes near"
            );
            for &p in fall {
                let b = bridge_at(&sim, p);
                sim.set_bridge_intact(b, false);
            }
            fallen = true;
        }
        for &u in &units {
            east = east.max(pos(&sim, u).x);
        }
        if fallen && t > 200 && units.iter().all(|&u| idle(&sim, u)) {
            break;
        }
    }
    assert!(fallen, "the head never came near the bridge");
    let ends = units.iter().map(|&u| pos(&sim, u)).collect();
    (ticks, ends, east, stuck, sim)
}

/// Prompt 151: bridge A falls before the head of a column of twelve tanks
/// reaches it: the tanks plan again over bridge B 400 m to the east (the
/// lock carries 10 t, not 25) and every one reaches the target south of
/// the canal, none drives into the water and none gets stuck.
#[test]
fn canal_test_column_plans_again_over_the_other_bridge() {
    let (ticks, ends, east, stuck, sim) = drive_column(&[at(-199, 0)], 20 * 600);
    let target = at(-199, 205);
    for (k, p) in ends.iter().enumerate() {
        assert_eq!(sim.unit_hp(UnitId(k as u32)).map(|h| h > 0), Some(true));
        assert_ne!(
            sim.map().terrain_at(*p),
            DEEP_WATER,
            "tank {k} in the water"
        );
        assert!(
            (*p - target).length() < Fixed::from_num(45),
            "tank {k} ended at {p:?}, not at the target"
        );
    }
    assert!(east > Fixed::from_num(180), "the column went over bridge B");
    assert_eq!(stuck, 0, "no tank got stuck");
    eprintln!(
        "column over bridge B: {:.0} s (game) after the order",
        f64::from(ticks) / 20.0
    );
}

/// Prompt 151: with both stone bridges down no way is left for tanks:
/// they stop at the nearest point they reach on the north bank, out of
/// the water, and the point each still reaches lies far from its target
/// (what the HUD reports as "Route cut", `bridge/src/move_funcs.rs`).
#[test]
fn canal_test_column_stops_when_no_way_is_left() {
    let (_, ends, _, _, sim) = drive_column(&[at(-199, 0), at(201, 0)], 20 * 300);
    let target = at(-199, 205);
    for (k, p) in ends.iter().enumerate() {
        assert_eq!(sim.unit_hp(UnitId(k as u32)).map(|h| h > 0), Some(true));
        assert_ne!(
            sim.map().terrain_at(*p),
            DEEP_WATER,
            "tank {k} in the water"
        );
        assert!(
            p.y < Fixed::from_num(-8),
            "tank {k} crossed the canal: {p:?}"
        );
        assert!(idle(&sim, k as u32), "tank {k} still drives");
        let reach = sim.reachable_point(UnitId(k as u32), target).unwrap();
        assert!(
            (reach - target).length() > Fixed::from_num(6),
            "tank {k} still reaches its target"
        );
    }
}

/// Prompt 151 (the rule of prompt 055, read and kept): a vehicle standing
/// on a bridge when engineers blow it up falls with it and is lost; a
/// squad on it falls into the water (some men lost at once) and swims to
/// the bank.
#[test]
fn canal_test_what_stands_on_a_falling_bridge_falls() {
    let mut sim = sim_with(
        &[
            (P0, "de_pz4_h", at(-199, -3)),
            (P0, "de_inf_rifle_squad", at(-199, 6)),
            (P1, "de_inf_engineer", at(-199, 40)),
        ],
        3,
    );
    let a = bridge_at(&sim, at(-199, 0));
    sim.step(&[PlayerCommand::new(
        P1,
        Command::DemolishBridge {
            units: vec![UnitId(2)],
            bridge: a as u32,
        },
    )]);
    for _ in 0..20 * 300 {
        if !sim.map().bridges()[a].intact {
            break;
        }
        sim.step(&[]);
    }
    assert!(
        !sim.map().bridges()[a].intact,
        "the engineers blew bridge A"
    );
    assert_eq!(
        sim.unit_hp(UnitId(0)),
        Some(0),
        "the tank fell with the deck"
    );
    for _ in 0..20 * 120 {
        sim.step(&[]);
    }
    let hp = sim.unit_hp(UnitId(1)).unwrap();
    let p = pos(&sim, 1);
    assert!(
        hp == 0 || sim.map().terrain_at(p) != DEEP_WATER,
        "the squad swam ashore or drowned"
    );
}

/// Prompt 151: engineers repair a blown stone bridge in `repair_s` (90 s
/// of game time, data/works.toml) plus their walk; then tanks cross again.
#[test]
fn canal_test_engineers_repair_a_bridge() {
    let mut sim = sim_with(
        &[
            (P0, "de_inf_engineer", at(-199, -40)),
            (P0, "de_pz4_h", at(-199, -90)),
        ],
        4,
    );
    let a = bridge_at(&sim, at(-199, 0));
    sim.set_bridge_intact(a, false);
    sim.step(&[PlayerCommand::new(
        P0,
        Command::RepairBridge {
            units: vec![UnitId(0)],
            bridge: a as u32,
        },
    )]);
    let mut ticks = 0;
    while ticks < 20 * 400 && !sim.map().bridges()[a].intact {
        sim.step(&[]);
        ticks += 1;
    }
    assert!(sim.map().bridges()[a].intact, "repaired");
    let seconds = ticks / 20;
    assert!(
        (90..150).contains(&seconds),
        "repair took {seconds} s, expected 90 s and the walk"
    );
    let target = at(-199, 120);
    sim.step(&[move_to(&[1], target)]);
    for _ in 0..20 * 120 {
        sim.step(&[]);
    }
    assert!((pos(&sim, 1) - target).length() < Fixed::from_num(15));
    eprintln!("repair of bridge A: {seconds} s (game) with the walk");
}

/// Prompt 151: load limits. With both stone bridges standing every
/// vehicle crosses the main canal; heavy and medium tanks only over the
/// stone bridges. With both down, the lock (10 t, one lane) carries
/// infantry, trucks, half-tracks and the Panzer II C (8.9 t), not the
/// Panzer IV (25 t) or the Tiger (57 t): they stay on the north bank.
/// The weir on the side canal carries the light ones too.
#[test]
fn canal_test_load_limits_lock_and_weir() {
    let north = at(-120, -150);
    let south = at(-120, 150);
    let kinds = [
        ("de_tiger1_e", true),
        ("de_pz4_h", true),
        ("de_pz2_c", false),
        ("de_sdkfz251_1", false),
        ("de_opel_blitz", false),
        ("de_inf_rifle_squad", false),
    ];
    let spawns: Vec<(PlayerId, &str, Vec2)> = kinds
        .iter()
        .enumerate()
        .map(|(k, &(t, _))| (P0, t, north + at(12 * k as i32, 0)))
        .collect();
    let mut sim = sim_with(&spawns, 5);
    let reaches = |sim: &Sim, k: usize, goal: Vec2| {
        let r = sim.reachable_point(UnitId(k as u32), goal).unwrap();
        (r - goal).length() < Fixed::from_num(6)
    };
    for (k, (t, _)) in kinds.iter().enumerate() {
        assert!(reaches(&sim, k, south), "{t} crosses over the bridges");
    }
    let lock = bridge_at(&sim, at(1, 0));
    assert_eq!(sim.map().bridges()[lock].max_load_kg, 10_000);
    sim.set_bridge_intact(bridge_at(&sim, at(-199, 0)), false);
    sim.set_bridge_intact(bridge_at(&sim, at(201, 0)), false);
    sim.step(&[]);
    for (k, &(t, heavy)) in kinds.iter().enumerate() {
        assert_eq!(
            reaches(&sim, k, south),
            !heavy,
            "{t}: over the lock only up to 10 t"
        );
    }
    // The half-track drives over the lock to the south bank.
    sim.step(&[move_to(&[3], south)]);
    let lock_at = at(1, 0);
    let mut over = false;
    for _ in 0..20 * 200 {
        sim.step(&[]);
        over |= (pos(&sim, 3) - lock_at).length() < Fixed::from_num(4);
    }
    assert!(over, "the half-track drove over the lock");
    assert!((pos(&sim, 3) - south).length() < Fixed::from_num(15));
    // The weir: from the side canal's west bank to its east bank the
    // half-track drives over the weir, the Panzer IV round the side
    // canal's north end.
    let (west, east) = (at(-370, 199), at(-230, 199));
    let weir = at(-300, 199);
    let mut sim = sim_with(
        &[
            (P0, "de_sdkfz251_1", west),
            (P0, "de_pz4_h", west + at(0, 14)),
        ],
        6,
    );
    assert_eq!(
        sim.map().bridges()[bridge_at(&sim, weir)].max_load_kg,
        10_000
    );
    sim.step(&[move_to(&[0], east)]);
    sim.step(&[move_to(&[1], east)]);
    let mut near = [Fixed::from_num(1000); 2];
    for _ in 0..20 * 150 {
        sim.step(&[]);
        for (k, n) in near.iter_mut().enumerate() {
            *n = (*n).min((pos(&sim, k as u32) - weir).length());
        }
    }
    assert!(
        near[0] < Fixed::from_num(4),
        "the half-track crossed the weir"
    );
    assert!(
        near[1] > Fixed::from_num(10),
        "the Panzer IV kept off the weir"
    );
    for k in 0..2 {
        assert!(
            (pos(&sim, k) - east).length() < Fixed::from_num(15),
            "unit {k} got across: {:?}",
            pos(&sim, k)
        );
    }
}

/// Prompt 151: lock and weir are massive: engineers ordered to blow them
/// up do nothing, and they cannot be shot down.
#[test]
fn canal_test_lock_and_weir_stand() {
    let mut sim = sim_with(&[(P0, "de_inf_engineer", at(1, -30))], 7);
    let lock = bridge_at(&sim, at(1, 0));
    let weir = bridge_at(&sim, at(-300, 199));
    for b in [lock, weir] {
        sim.step(&[PlayerCommand::new(
            P0,
            Command::DemolishBridge {
                units: vec![UnitId(0)],
                bridge: b as u32,
            },
        )]);
        for _ in 0..20 * 90 {
            sim.step(&[]);
        }
        assert!(sim.map().bridges()[b].intact, "bridge {b} stands");
        assert!(sim.map().bridges()[b].massive);
        assert_eq!(sim.bridge_hp(b), None, "cannot be shot down");
    }
}

/// Prompt 151: the bridge-laying tank (11 m) spans the wetering (8 m), but
/// neither the side canal (16 m) nor the main canal (36 m).
#[test]
fn canal_test_bridge_layers_span_only_the_wetering() {
    let sim = sim_with(&[(P0, "de_brueckenleger4", at(300, -100))], 8);
    let t = sim.type_of_unit(UnitId(0)).unwrap();
    assert!(sim.find_gap(t, at(300, -160)).is_some(), "the wetering");
    assert!(sim.find_gap(t, at(-320, 100)).is_none(), "the side canal");
    assert!(sim.find_gap(t, at(-100, 0)).is_none(), "the main canal");
}

/// Prompt 151: heavy fire. Six 15 cm self-propelled howitzers (Hummel,
/// 18 rounds each) shelling bridge B bring it down after about twenty hits; a 10.5 cm one
/// shelling bridge A does it no harm (stone bridges from 15 cm,
/// data/crossings.toml).
#[test]
fn canal_test_heavy_fire_brings_down_a_stone_bridge() {
    let mut sim = sim_with(
        &[
            (P0, "de_hummel", at(60, -235)),
            (P0, "de_hummel", at(80, -235)),
            (P0, "de_hummel", at(100, -235)),
            (P0, "de_hummel", at(120, -235)),
            (P0, "de_hummel", at(140, -235)),
            (P0, "de_hummel", at(160, -235)),
            (P0, "de_lefh18_39h", at(-60, -235)),
        ],
        9,
    );
    let a = bridge_at(&sim, at(-199, 0));
    let b = bridge_at(&sim, at(201, 0));
    let full_a = sim.bridge_hp(a).unwrap();
    for _ in 0..40 {
        sim.step(&[]);
    }
    let barrage = |unit: u32, target: Vec2| {
        PlayerCommand::new(
            P0,
            Command::Barrage {
                units: vec![UnitId(unit)],
                target,
                radius_m: 0,
                salvos: 60,
                smoke: false,
            },
        )
    };
    let mut ticks = 0;
    let mut hits = 0;
    let mut last = sim.bridge_hp(b).unwrap();
    while ticks < 20 * 1800 && sim.map().bridges()[b].intact {
        if ticks % (20 * 240) == 0 {
            sim.step(&[
                barrage(0, at(201, 0)),
                barrage(1, at(201, 0)),
                barrage(2, at(201, 0)),
                barrage(3, at(201, 0)),
                barrage(4, at(201, 0)),
                barrage(5, at(201, 0)),
                barrage(6, at(-199, 0)),
            ]);
        } else {
            sim.step(&[]);
        }
        if let Some(hp) = sim.bridge_hp(b)
            && hp < last
        {
            hits += 1;
            last = hp;
        }
        ticks += 1;
    }
    assert!(
        !sim.map().bridges()[b].intact,
        "bridge B was shot down ({hits} hits, {:?} hit points left)",
        sim.bridge_hp(b)
    );
    assert_eq!(sim.bridge_hp(a), Some(full_a), "10.5 cm did nothing to A");
    eprintln!(
        "bridge B down after {hits} hits of 15 cm in {:.0} s (game)",
        f64::from(ticks) / 20.0
    );
}

// --- polder_small ------------------------------------------------------------------

fn load(name: &str) -> Map {
    let dir =
        std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/maps")).join(name);
    let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
    let toml = String::from_utf8(read("map.toml")).unwrap();
    let mut map = Map::load(&toml, &read("height.png"), &read("terrain.png")).unwrap();
    map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
        .unwrap();
    map
}

fn marker(map: &Map, name: &str) -> Vec2 {
    map.markers()
        .iter()
        .find(|m| m.name == name)
        .unwrap_or_else(|| panic!("{name}"))
        .position
}

/// Prompt 151: the ways of `polder_small` on the path grid of a Tiger
/// (57 t), a Panzer II C (8.9 t) and a rifle squad. With every crossing
/// standing every start reaches every supply point (within 25 m, the lock
/// and weir points on their 10 t decks), and the Tiger's way from the west
/// to the east windmill runs through the town (over both stone bridges;
/// lock and weir carry 10 t). With both stone bridges down nobody reaches
/// the church square (the island has no other way), the Tiger reaches no
/// target of the other side, the Panzer II and the infantry reach every
/// other supply point over lock and weir.
#[test]
fn polder_small_ways() {
    use sim::path::PathGrid;
    let map = load("polder_small");
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(
        &catalog,
        &scale,
        &["de_tiger1_e", "de_pz2_c", "de_inf_rifle_squad"],
    )
    .unwrap();
    let rules = sim::TerrainRules::builtin().unwrap();
    let near = Fixed::from_num(25);
    let reaches = |grid: &PathGrid, a: Vec2, b: Vec2, profile: usize| {
        grid.find_path(a, b, profile)
            .is_some_and(|p| (p.goal - b).length() < near)
    };
    let supplies: Vec<(String, Vec2)> = map
        .markers()
        .iter()
        .filter(|m| m.name.starts_with("supply_"))
        .map(|m| (m.name.clone(), m.position))
        .collect();
    assert_eq!(supplies.len(), 5);
    let starts: Vec<Vec2> = map.starts().iter().map(|s| s.position).collect();
    assert_eq!(starts.len(), 4);
    let grid = PathGrid::new(&map, &rules, &types);
    for (k, &s) in starts.iter().enumerate() {
        for (name, p) in &supplies {
            for profile in 0..3 {
                assert!(
                    reaches(&grid, s, *p, profile),
                    "start {k} reaches {name} ({})",
                    ["Tiger", "Panzer II", "squad"][profile]
                );
            }
        }
    }
    // The Tiger from the west camp to the east windmill: through the town.
    let mill_e = marker(&map, "supply_mill_e");
    let path = grid.find_path(starts[0], mill_e, 0).unwrap();
    assert!(
        path.waypoints
            .iter()
            .any(|w| (*w - Vec2::from_meters(1, 1)).length() < Fixed::from_num(60)),
        "the Tiger drives through the town square"
    );
    // Both stone bridges down.
    let mut cut = map.clone();
    let bridges: Vec<usize> = cut
        .bridges()
        .iter()
        .enumerate()
        .filter(|(_, b)| !b.massive)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(bridges.len(), 2, "two stone bridges onto the island");
    for b in bridges {
        cut.set_bridge_intact(b, false);
    }
    let grid = PathGrid::new(&cut, &rules, &types);
    let church = marker(&cut, "supply_church");
    for (k, &s) in starts.iter().enumerate() {
        let west = s.x < Fixed::ZERO;
        for profile in 0..3 {
            assert!(!reaches(&grid, s, church, profile), "the island is cut off");
        }
        for (name, p) in supplies.iter().filter(|(n, _)| n != "supply_church") {
            let own = name.ends_with(if west { "_w" } else { "_e" });
            let other = name.ends_with(if west { "_e" } else { "_w" });
            if own {
                assert!(reaches(&grid, s, *p, 0), "start {k}: Tiger to {name}");
            }
            if other {
                assert!(!reaches(&grid, s, *p, 0), "start {k}: no Tiger to {name}");
            }
            for profile in 1..3 {
                assert!(
                    reaches(&grid, s, *p, profile),
                    "start {k} reaches {name} over lock and weir ({})",
                    ["Tiger", "Panzer II", "squad"][profile]
                );
            }
        }
    }
}

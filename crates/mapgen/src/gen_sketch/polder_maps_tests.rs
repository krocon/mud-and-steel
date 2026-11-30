//! Prompt 152: the medium and the large polder map. The bridge probe (every
//! single bridge blown, every polder's crossings, every stone bridge
//! blown), the drive times of the camps and a column before a blown bridge.

use sim::path::PathGrid;
use sim::{
    Command, FireMode, Fixed, Map, PlayerCommand, PlayerId, Sim, SimConfig, Spawn, UnitId, Vec2,
};
use std::sync::Arc;

/// The path grid's profiles: a Tiger (57 t: heavy tanks), a Panzer II C
/// (8.9 t: light vehicles over timber bridges, locks and weirs) and a
/// rifle squad.
const PROFILES: [&str; 3] = ["de_tiger1_e", "de_pz2_c", "de_inf_rifle_squad"];
const TIGER: usize = 0;
const LIGHT: usize = 1;
const SQUAD: usize = 2;
const NAMES: [&str; 3] = ["Tiger", "Panzer II", "squad"];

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

fn grid(map: &Map) -> PathGrid {
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let types = sim::unit_types_from_catalog(&catalog, &scale, &PROFILES).unwrap();
    PathGrid::new(map, &sim::TerrainRules::builtin().unwrap(), &types)
}

/// The map with only the bridges `keep` says yes to.
fn with_bridges(map: &Map, keep: &dyn Fn(usize) -> bool) -> Map {
    let mut m = map.clone();
    for b in 0..m.bridges().len() {
        if !keep(b) {
            m.set_bridge_intact(b, false);
        }
    }
    m
}

/// Within 25 m of `goal` from `from` (a lock's or weir's point lies on a
/// 10 t deck: a heavier unit's way ends at its nearer end).
fn reaches(grid: &PathGrid, profile: usize, from: Vec2, goal: Vec2) -> bool {
    (grid.reachable_point(profile, from, goal) - goal).length() < Fixed::from_num(25)
}

/// The crossings of a map: its bridges, the pieces of a long bridge (their
/// ends meet) as one.
fn chains(map: &Map) -> Vec<Vec<usize>> {
    let bridges = map.bridges();
    let ends = |b: &sim::bridges::Bridge| {
        [
            b.center - b.forward.scale(b.half_length),
            b.center + b.forward.scale(b.half_length),
        ]
    };
    let mut group: Vec<usize> = (0..bridges.len()).collect();
    fn root(g: &mut [usize], i: usize) -> usize {
        let mut i = i;
        while g[i] != i {
            i = g[i];
        }
        i
    }
    for i in 0..bridges.len() {
        for j in i + 1..bridges.len() {
            let meet = ends(&bridges[i]).iter().any(|a| {
                ends(&bridges[j])
                    .iter()
                    .any(|b| (*a - *b).length() < Fixed::from_num(1))
            });
            if meet {
                let (a, b) = (root(&mut group, i), root(&mut group, j));
                group[a] = b;
            }
        }
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut roots: Vec<usize> = Vec::new();
    for i in 0..bridges.len() {
        let r = root(&mut group, i);
        if let Some(k) = roots.iter().position(|&x| x == r) {
            out[k].push(i);
        } else {
            roots.push(r);
            out.push(vec![i]);
        }
    }
    out
}

/// The two points 10 m beyond the outer ends of a crossing.
fn chain_ends(map: &Map, chain: &[usize]) -> (Vec2, Vec2) {
    let bridges = map.bridges();
    let forward = bridges[chain[0]].forward;
    let along = |p: Vec2| p.x * forward.x + p.y * forward.y;
    let mut lo = (Fixed::MAX, Vec2::ZERO);
    let mut hi = (Fixed::MIN, Vec2::ZERO);
    for &b in chain {
        let br = &bridges[b];
        for p in [
            br.center - br.forward.scale(br.half_length),
            br.center + br.forward.scale(br.half_length),
        ] {
            let a = along(p);
            if a < lo.0 {
                lo = (a, p);
            }
            if a > hi.0 {
                hi = (a, p);
            }
        }
    }
    let ten = Fixed::from_num(10);
    (lo.1 - forward.scale(ten), hi.1 + forward.scale(ten))
}

fn kind_of(map: &Map, chain: &[usize]) -> &'static str {
    let b = &map.bridges()[chain[0]];
    match (b.massive, b.max_load_kg) {
        (true, _) => "lock/weir",
        (false, l) if l >= 50_000 && chain.len() > 1 => "long stone",
        (false, l) if l >= 50_000 => "stone",
        _ => "timber",
    }
}

fn label(p: Vec2) -> String {
    format!("({:.0}, {:.0})", p.x.to_num::<f64>(), p.y.to_num::<f64>())
}

/// What a crossing joins and for whom.
struct Crossing {
    chain: Vec<usize>,
    kind: &'static str,
    ends: (Vec2, Vec2),
    regions: (Option<usize>, Option<usize>),
    /// Tiger, Panzer II, squad get across with only this crossing standing.
    carries: [bool; 3],
}

/// The bridge probe of a polder map: with every crossing standing every
/// start reaches every supply point (all three profiles); with any single
/// bridge blown every start still reaches every supply point with a heavy
/// tank (over another crossing); every region of the map (the parts left
/// for a Tiger with every bridge down, named by `regions`) has at least two
/// crossings for heavy tanks to two other regions, and those in
/// `need_emergency` at least one crossing for light vehicles that heavy
/// tanks cannot take (timber bridge, lock, weir). Returns the crossings.
fn bridge_probe(
    name: &str,
    regions: &[(&str, Vec2)],
    need_emergency: &[&str],
) -> (Map, Vec<Crossing>) {
    let map = load(name);
    let supplies: Vec<(String, Vec2)> = map
        .markers()
        .iter()
        .filter(|m| m.name.starts_with("supply_"))
        .map(|m| (m.name.clone(), m.position))
        .collect();
    let starts: Vec<Vec2> = map.starts().iter().map(|s| s.position).collect();
    let all = grid(&map);
    for (k, &s) in starts.iter().enumerate() {
        for (n, p) in &supplies {
            for profile in [TIGER, LIGHT, SQUAD] {
                assert!(
                    reaches(&all, profile, s, *p),
                    "{name}: start {k} reaches {n} ({})",
                    NAMES[profile]
                );
            }
        }
    }
    // Every single bridge (each piece of a long bridge) blown.
    let bridges = map.bridges().len();
    for b in 0..bridges {
        if map.bridges()[b].massive {
            continue;
        }
        let cut = with_bridges(&map, &|i| i != b);
        let g = grid(&cut);
        for (k, &s) in starts.iter().enumerate() {
            for (n, p) in &supplies {
                assert!(
                    reaches(&g, TIGER, s, *p),
                    "{name}: bridge {b} at {} blown, start {k} reaches {n} with a Tiger",
                    label(map.bridges()[b].center)
                );
            }
        }
    }
    let blowable = map.bridges().iter().filter(|b| !b.massive).count();
    eprintln!(
        "{name}: every one of {blowable} blowable bridges (of {bridges}) blown alone, every start reaches every supply point with a Tiger"
    );
    // The regions with every bridge down.
    let none = grid(&with_bridges(&map, &|_| false));
    let region_of = |p: Vec2| {
        regions
            .iter()
            .position(|(_, r)| none.reachable(TIGER, p, *r) || none.reachable(SQUAD, p, *r))
    };
    let mut crossings = Vec::new();
    for chain in chains(&map) {
        let ends = chain_ends(&map, &chain);
        let only = grid(&with_bridges(&map, &|i| chain.contains(&i)));
        let carries = [TIGER, LIGHT, SQUAD].map(|p| only.reachable(p, ends.0, ends.1));
        crossings.push(Crossing {
            kind: kind_of(&map, &chain),
            regions: (region_of(ends.0), region_of(ends.1)),
            ends,
            carries,
            chain,
        });
    }
    let region_name = |r: Option<usize>| r.map_or("?", |r| regions[r].0);
    for c in &crossings {
        eprintln!(
            "{name}: {} ({} piece(s)) at {} – {}: {} <-> {}, carries {}",
            c.kind,
            c.chain.len(),
            label(c.ends.0),
            label(c.ends.1),
            region_name(c.regions.0),
            region_name(c.regions.1),
            NAMES
                .iter()
                .zip(c.carries)
                .filter(|(_, y)| *y)
                .map(|(n, _)| *n)
                .collect::<Vec<_>>()
                .join(", ")
        );
        assert!(
            c.regions.0.is_some() && c.regions.1.is_some() && c.regions.0 != c.regions.1,
            "{name}: the crossing at {} joins two regions",
            label(c.ends.0)
        );
    }
    for (r, (rname, _)) in regions.iter().enumerate() {
        let other = |c: &Crossing| {
            if c.regions.0 == Some(r) {
                c.regions.1
            } else if c.regions.1 == Some(r) {
                c.regions.0
            } else {
                None
            }
        };
        let mut heavy: Vec<usize> = crossings
            .iter()
            .filter(|c| c.carries[TIGER])
            .filter_map(other)
            .collect();
        let count = heavy.len();
        heavy.sort_unstable();
        heavy.dedup();
        let emergency = crossings
            .iter()
            .filter(|c| !c.carries[TIGER] && c.carries[LIGHT] && other(c).is_some())
            .count();
        let infantry = crossings
            .iter()
            .filter(|c| !c.carries[LIGHT] && c.carries[SQUAD] && other(c).is_some())
            .count();
        eprintln!(
            "{name}: region {rname}: {count} crossings for heavy tanks to {} other regions, {emergency} emergency ways, {infantry} for infantry only",
            heavy.len()
        );
        assert!(
            heavy.len() >= 2,
            "{name}: {rname} has heavy crossings to two regions"
        );
        if need_emergency.contains(rname) {
            assert!(emergency >= 1, "{name}: {rname} has an emergency way");
        }
    }
    (map, crossings)
}

/// With every stone bridge down (also the pieces of long ones) light
/// vehicles and infantry still reach supply points of the other side over
/// locks, weirs and timber bridges; returns how many of the other side's
/// points each start reaches (light, infantry).
fn stone_bridges_down(map: &Map) -> Vec<(usize, usize)> {
    let cut = with_bridges(map, &|b| {
        let br = &map.bridges()[b];
        br.massive || br.max_load_kg < 50_000
    });
    let g = grid(&cut);
    let supplies: Vec<Vec2> = map
        .markers()
        .iter()
        .filter(|m| m.name.starts_with("supply_"))
        .map(|m| m.position)
        .collect();
    map.starts()
        .iter()
        .map(|s| {
            let west = s.position.x < Fixed::ZERO;
            let other: Vec<Vec2> = supplies
                .iter()
                .copied()
                .filter(|p| {
                    if west {
                        p.x > Fixed::from_num(30)
                    } else {
                        p.x < Fixed::from_num(-30)
                    }
                })
                .collect();
            let n = |profile| {
                other
                    .iter()
                    .filter(|&&p| reaches(&g, profile, s.position, p))
                    .count()
            };
            (n(LIGHT), n(SQUAD))
        })
        .collect()
}

fn sim_on(map: &Arc<Map>, spawns: Vec<Spawn>, types: &[&str]) -> Sim {
    let catalog = sim::Catalog::builtin().unwrap();
    let scale = sim::Scale::builtin().unwrap();
    let config = SimConfig {
        tick_hz: 20,
        unit_types: sim::unit_types_from_catalog(&catalog, &scale, types).unwrap(),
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
    Sim::new(&config, Arc::clone(map), 7).unwrap()
}

/// A Panzer IV from every camp at once to a target each (`targets`: per
/// start); the seconds each needs to come within 22 m.
fn drive_times(map: &Arc<Map>, targets: &[Vec2]) -> Vec<u32> {
    let starts: Vec<(u8, Vec2)> = map
        .starts()
        .iter()
        .map(|s| (s.team.unwrap(), s.position))
        .collect();
    let spawns = starts
        .iter()
        .map(|&(team, p)| Spawn {
            owner: PlayerId(team),
            unit_type: "de_pz4_h".into(),
            position: p,
            fire_mode: FireMode::HoldFire,
        })
        .collect();
    let mut sim = sim_on(map, spawns, &["de_pz4_h"]);
    let orders: Vec<PlayerCommand> = targets
        .iter()
        .enumerate()
        .map(|(i, t)| {
            PlayerCommand::new(
                PlayerId(starts[i].0),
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
        for (i, t) in targets.iter().enumerate() {
            let p = sim.unit_position(UnitId(i as u32)).unwrap();
            if arrived[i].is_none() && (p - *t).length() <= Fixed::from_num(22) {
                arrived[i] = Some(((sim.tick() - begin) / 20) as u32);
            }
        }
        assert!(
            sim.tick() - begin < 20 * 60 * 30,
            "not all arrived: {arrived:?}"
        );
        sim.step(&[]);
    }
    arrived.into_iter().map(Option::unwrap).collect()
}

/// The drive times of a polder map: a Panzer IV from every camp to the
/// town's market and to the nearest bridge over the main canal (seconds of
/// game time); within a team the longest is at most twice the shortest.
fn team_drive_times(name: &str, market: &str, bridges: &[&str]) {
    let map = Arc::new(load(name));
    let starts: Vec<(u8, u8, Vec2)> = map
        .starts()
        .iter()
        .map(|s| (s.player, s.team.unwrap(), s.position))
        .collect();
    let all = grid(&map);
    let length = |a: Vec2, b: Vec2| {
        all.find_path(a, b, 0)
            .map_or(f64::MAX, |p| p.length().to_num::<f64>())
    };
    let town: Vec<Vec2> = starts.iter().map(|_| marker(&map, market)).collect();
    let near: Vec<Vec2> = starts
        .iter()
        .map(|&(_, _, p)| {
            bridges
                .iter()
                .map(|b| marker(&map, b))
                .min_by(|a, b| length(p, *a).total_cmp(&length(p, *b)))
                .unwrap()
        })
        .collect();
    for (what, targets) in [("town", town), ("main canal bridge", near)] {
        let times = drive_times(&map, &targets);
        for team in 0..2 {
            let own: Vec<u32> = starts
                .iter()
                .zip(&times)
                .filter(|((_, t, _), _)| *t == team)
                .map(|(_, &s)| s)
                .collect();
            let (lo, hi) = (*own.iter().min().unwrap(), *own.iter().max().unwrap());
            assert!(hi <= 2 * lo, "{name}, team {team} to the {what}: {own:?} s");
        }
        for (i, &(player, team, _)) in starts.iter().enumerate() {
            eprintln!(
                "{name}: Panzer IV camp {player} (team {team}) -> {what} {}: {} s",
                label(targets[i]),
                times[i]
            );
        }
    }
}

/// A column of eight Panzer IV from `from` to `target` over the bridge at
/// `bridge`: the seconds until all stand at the target with the bridge
/// standing and with it blown when the head comes within 80 m of it
/// (all within 45 m of the target; none stuck, none in the water).
fn column_detour(name: &str, from: Vec2, target: Vec2, bridge: Vec2) -> (u32, u32) {
    let map = Arc::new(load(name));
    let run = |blow: bool| {
        let spawns: Vec<Spawn> = (0..8)
            .map(|k| Spawn {
                owner: PlayerId(0),
                unit_type: "de_pz4_h".into(),
                position: from + Vec2::from_meters(12 * (k % 2), 12 * (k / 2)),
                fire_mode: FireMode::HoldFire,
            })
            .chain(std::iter::once(Spawn {
                owner: PlayerId(1),
                unit_type: "su_inf_rifle_squad".into(),
                position: Vec2::from_meters(900, 900),
                fire_mode: FireMode::HoldFire,
            }))
            .collect();
        let mut sim = sim_on(&map, spawns, &["de_pz4_h", "su_inf_rifle_squad"]);
        let units: Vec<UnitId> = (0..8).map(UnitId).collect();
        sim.step(&[PlayerCommand::new(
            PlayerId(0),
            Command::MoveTo {
                units: units.clone(),
                target,
            },
        )]);
        let pieces: Vec<usize> = sim
            .map()
            .bridges()
            .iter()
            .enumerate()
            .filter(|(_, b)| (b.center - bridge).length() < Fixed::from_num(40))
            .map(|(i, _)| i)
            .collect();
        assert!(!pieces.is_empty(), "{name}: no bridge at {}", label(bridge));
        let mut blown = !blow;
        let mut stuck = 0;
        for t in 0..20 * 60 * 20 {
            sim.step(&[]);
            stuck += sim.move_events().len();
            if !blown
                && units.iter().any(|&u| {
                    (sim.unit_position(u).unwrap() - bridge).length() < Fixed::from_num(80)
                })
            {
                for &b in &pieces {
                    sim.set_bridge_intact(b, false);
                }
                blown = true;
            }
            let at = units
                .iter()
                .all(|&u| (sim.unit_position(u).unwrap() - target).length() < Fixed::from_num(45));
            if blown && at {
                assert_eq!(stuck, 0, "{name}: no tank got stuck");
                for &u in &units {
                    assert_ne!(
                        sim.map().terrain_at(sim.unit_position(u).unwrap()),
                        7,
                        "{name}: a tank in the water"
                    );
                }
                return t / 20;
            }
        }
        let ends: Vec<String> = units
            .iter()
            .map(|&u| label(sim.unit_position(u).unwrap()))
            .collect();
        panic!("{name}: the column did not arrive (blown: {blow}): {ends:?}");
    };
    (run(false), run(true))
}

// --- polder_medium ---------------------------------------------------------------

/// The regions of `polder_medium` with every bridge down: four polders
/// (each with two camps) and the island.
fn medium_regions(map: &Map) -> Vec<(&'static str, Vec2)> {
    let start = |p: u8| {
        map.starts()
            .iter()
            .find(|s| s.player == p)
            .unwrap()
            .position
    };
    vec![
        ("north-west polder", start(0)),
        ("south-west polder", start(2)),
        ("north-east polder", start(1)),
        ("south-east polder", start(3)),
        ("island", marker(map, "supply_market")),
    ]
}

/// Prompt 152: the bridge probe of `polder_medium`. Every start reaches
/// every supply point; with any single bridge blown every start still
/// reaches every supply point with a heavy tank; every polder and the
/// island have crossings for heavy tanks to two other regions and an
/// emergency way (timber bridge, lock, weir); with every stone bridge
/// down light vehicles and infantry still reach the other side's points.
#[test]
fn polder_medium_ways() {
    let map = load("polder_medium");
    let regions = medium_regions(&map);
    let (map, crossings) = bridge_probe(
        "polder_medium",
        &regions,
        &[
            "north-west polder",
            "south-west polder",
            "north-east polder",
            "south-east polder",
            "island",
        ],
    );
    assert_eq!(crossings.len(), 14, "fourteen crossings");
    for (k, (light, infantry)) in stone_bridges_down(&map).into_iter().enumerate() {
        eprintln!(
            "polder_medium: every stone bridge down, start {k} reaches {light} supply points of the other side with a Panzer II, {infantry} with infantry"
        );
        assert!(light >= 2 && infantry >= 2, "start {k}");
    }
}

/// Prompt 152: the drive times of `polder_medium` (Panzer IV from every
/// camp to the market and to the nearest bridge over the main canal):
/// within a team at most twice as long.
#[test]
fn polder_medium_drive_times() {
    team_drive_times(
        "polder_medium",
        "supply_market",
        &["supply_bridge_n", "supply_bridge_s"],
    );
}

/// Prompt 152: a column of eight Panzer IV from the north-west polder to
/// the north-east village over the north bridge; the bridge falls before
/// the head: the column drives round (over the island) and arrives,
/// none stuck, none in the water. Prints the detour in seconds.
#[test]
fn polder_medium_column_before_a_blown_bridge() {
    let map = load("polder_medium");
    let from = marker(&map, "village_n_w") + Vec2::from_meters(150, 60);
    let (direct, round) = column_detour(
        "polder_medium",
        from,
        marker(&map, "supply_village_n_e") + Vec2::from_meters(0, 30),
        marker(&map, "bridge_n"),
    );
    eprintln!(
        "polder_medium: column over the north bridge {direct} s, with it blown {round} s (detour {} s)",
        round - direct
    );
    assert!(round > direct);
}

// --- polder_large ----------------------------------------------------------------

/// The regions of `polder_large` with every bridge down: three polders a
/// side (each with two camps) and the fortress.
fn large_regions(map: &Map) -> Vec<(&'static str, Vec2)> {
    let start = |p: u8| {
        map.starts()
            .iter()
            .find(|s| s.player == p)
            .unwrap()
            .position
    };
    vec![
        ("north-west polder", start(2)),
        ("middle-west polder", start(0)),
        ("south-west polder", start(4)),
        ("north-east polder", start(3)),
        ("middle-east polder", start(1)),
        ("south-east polder", start(5)),
        ("fortress", marker(map, "supply_market")),
    ]
}

/// Prompt 152: the bridge probe of `polder_large`. Every start reaches
/// every supply point; with any single bridge blown every start still
/// reaches every supply point with a heavy tank; every polder has
/// crossings for heavy tanks to two other regions and an emergency way
/// (timber bridge, lock, weir), the fortress its two gates (its posterns
/// carry infantry only); with every stone bridge down light vehicles and
/// infantry still reach the other side's points.
#[test]
fn polder_large_ways() {
    let map = load("polder_large");
    let regions = large_regions(&map);
    let (map, crossings) = bridge_probe(
        "polder_large",
        &regions,
        &[
            "north-west polder",
            "middle-west polder",
            "south-west polder",
            "north-east polder",
            "middle-east polder",
            "south-east polder",
        ],
    );
    let posterns = crossings
        .iter()
        .filter(|c| c.carries == [false, false, true])
        .count();
    assert_eq!(posterns, 4, "four posterns for infantry only");
    for (k, (light, infantry)) in stone_bridges_down(&map).into_iter().enumerate() {
        eprintln!(
            "polder_large: every stone bridge down, start {k} reaches {light} supply points of the other side with a Panzer II, {infantry} with infantry"
        );
        assert!(light >= 2 && infantry >= 2, "start {k}");
    }
}

/// Prompt 152: the drive times of `polder_large` (Panzer IV from every
/// camp to the fortress's market and to the nearest bridge over the main
/// canal): within a team at most twice as long.
#[test]
fn polder_large_drive_times() {
    team_drive_times(
        "polder_large",
        "supply_market",
        &[
            "bridge_main_1",
            "bridge_main_2",
            "bridge_main_3",
            "bridge_main_4",
        ],
    );
}

/// Prompt 152: a column of eight Panzer IV from the middle-west polder to
/// the middle-east village over the main canal's second bridge; the bridge
/// falls before the head: the column drives round and arrives, none
/// stuck, none in the water. Prints the detour in seconds.
#[test]
fn polder_large_column_before_a_blown_bridge() {
    let map = load("polder_large");
    let (direct, round) = column_detour(
        "polder_large",
        Vec2::from_meters(-480, -720),
        marker(&map, "supply_village_m_e") + Vec2::from_meters(0, 30),
        marker(&map, "bridge_main_2"),
    );
    eprintln!(
        "polder_large: column over the second main canal bridge {direct} s, with it blown {round} s (detour {} s)",
        round - direct
    );
    assert!(round > direct);
}

/// Prompt 152: the drive probe of `polder_large`'s fortress. A Tiger drives
/// from the market onto every bastion's platform (6 m over the polder,
/// ramps from the town's streets) and out through the west gate; with
/// both gates' bridges blown infantry still gets in over the posterns,
/// tanks do not. A Tiger in the game drives from before the west gate
/// onto the north-west bastion.
#[test]
fn polder_large_drive_probe() {
    let map = load("polder_large");
    let all = grid(&map);
    let market = marker(&map, "supply_market");
    for b in [
        "bastion_nw_w",
        "bastion_nw_e",
        "bastion_sw_w",
        "bastion_sw_e",
        "bastion_n_w",
        "bastion_n_e",
    ] {
        let p = marker(&map, b);
        let h = map.height_at(p).to_num::<f64>();
        assert!(h > 5.0, "{b} lies on a platform ({h:.1} m)");
        let path = all.find_path(market, p, TIGER).expect("a path");
        assert!(
            (path.goal - p).length() < Fixed::from_num(4),
            "a Tiger reaches {b}"
        );
        eprintln!(
            "polder_large: market -> {b}: {:.0} m for a Tiger, platform {h:.1} m",
            path.length().to_num::<f64>()
        );
    }
    let outside = marker(&map, "gate_w") - Vec2::from_meters(90, 0);
    assert!(
        reaches(&all, TIGER, outside, market),
        "through the west gate"
    );
    let gates: Vec<usize> = map
        .bridges()
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            b.center.y.abs() < Fixed::from_num(5)
                && b.center.x.abs() > Fixed::from_num(300)
                && b.center.x.abs() < Fixed::from_num(450)
        })
        .map(|(i, _)| i)
        .collect();
    assert_eq!(gates.len(), 2, "the two gates' bridges");
    let shut = grid(&with_bridges(&map, &|b| !gates.contains(&b)));
    for (who, profile, inside) in [("Tiger", TIGER, false), ("squad", SQUAD, true)] {
        assert_eq!(
            reaches(&shut, profile, outside, market),
            inside,
            "gates blown: the {who} gets in over the posterns: {inside}"
        );
    }
    let map = Arc::new(map);
    let target = marker(&map, "bastion_nw_w");
    let mut sim = sim_on(
        &map,
        vec![
            Spawn {
                owner: PlayerId(0),
                unit_type: "de_tiger1_e".into(),
                position: outside,
                fire_mode: FireMode::HoldFire,
            },
            Spawn {
                owner: PlayerId(1),
                unit_type: "de_tiger1_e".into(),
                position: Vec2::from_meters(1800, 1800),
                fire_mode: FireMode::HoldFire,
            },
        ],
        &["de_tiger1_e"],
    );
    sim.step(&[PlayerCommand::new(
        PlayerId(0),
        Command::MoveTo {
            units: vec![UnitId(0)],
            target,
        },
    )]);
    let mut seconds = None;
    for t in 0..20 * 60 * 10 {
        sim.step(&[]);
        if (sim.unit_position(UnitId(0)).unwrap() - target).length() < Fixed::from_num(15) {
            seconds = Some(t / 20);
            break;
        }
    }
    let seconds = seconds.expect("the Tiger reaches the north-west bastion");
    eprintln!(
        "polder_large: Tiger from before the west gate onto the north-west bastion: {seconds} s"
    );
}

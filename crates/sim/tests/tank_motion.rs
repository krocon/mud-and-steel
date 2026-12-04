//! Realistic tracked armored vehicle movement (`[tank_motion]` in
//! `data/tactics.toml`):
//! - heavy, sluggish acceleration from standstill scaled by combat mass;
//! - damped hull steering with no left-right wobbling or instantaneous snaps;
//! - defensive front-armor angling toward anti-armor fire (ignoring small arms);
//! - slow tactical reversing while keeping front armor pointed at the threat,
//!   respecting obstacles/water/rear enemies and cancelling on player orders.

use sim::map::MapLayout;
use sim::{
    Catalog, CombatEvent, CombatRules, Command, Face, FireMode, Fixed, HitKind, Map, PlayerCommand,
    PlayerId, Scale, Sim, SimConfig, Spawn, TankMotionRules, TerrainRules, UnitId, Vec2,
    unit_types_from_catalog,
};
use std::sync::Arc;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const FIRE: FireMode = FireMode::FireAtWill;
const HOLD: FireMode = FireMode::HoldFire;
const DEEP_WATER: u8 = 7;

const NORTH: Vec2 = Vec2 {
    x: Fixed::ZERO,
    y: Fixed::from_bits(-(1 << 32)),
};
const WEST: Vec2 = Vec2 {
    x: Fixed::from_bits(-(1 << 32)),
    y: Fixed::ZERO,
};

fn dot(a: Vec2, b: Vec2) -> Fixed {
    a.x * b.x + a.y * b.y
}

fn cross(a: Vec2, b: Vec2) -> Fixed {
    a.x * b.y - a.y * b.x
}

fn flat_map_with(terrain: impl Fn(i32, i32) -> u8) -> Arc<Map> {
    let n = 401i32;
    let half = n / 2;
    let layout = MapLayout {
        name: "tank_motion_test".into(),
        samples_x: n as u32,
        samples_y: n as u32,
        cell_size_mm: 2000,
        starts: Vec::new(),
        markers: Vec::new(),
    };
    let mut cells = Vec::with_capacity((n * n) as usize);
    for iy in 0..n {
        let y_m = (iy - half) * 2;
        for ix in 0..n {
            let x_m = (ix - half) * 2;
            cells.push(terrain(x_m, y_m));
        }
    }
    Arc::new(Map::from_rasters(layout, vec![0; (n * n) as usize], cells).unwrap())
}

fn flat_map() -> Arc<Map> {
    flat_map_with(|_, _| 0)
}

fn exact_tough_rules() -> CombatRules {
    let mut rules = CombatRules::builtin().unwrap();
    rules.dispersion.mrad_x10 = 0;
    rules.penetration.spread_pct = 0;
    rules.damage.vehicle_hp = 1_000_000;
    rules
}

fn sim_with(
    map: Arc<Map>,
    combat: CombatRules,
    spawns: &[(PlayerId, &str, i32, i32, FireMode)],
) -> Sim {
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
            .map(|&(owner, unit, x, y, fire_mode)| Spawn {
                owner,
                unit_type: unit.into(),
                position: Vec2::from_meters(x, y),
                fire_mode,
            })
            .collect(),
        map: map.reference(),
        terrain: TerrainRules::builtin().unwrap(),
        combat,
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    Sim::new(&config, map, 7).unwrap()
}

fn unit(sim: &Sim, id: u32) -> sim::UnitSnapshot {
    sim.snapshot()
        .units
        .into_iter()
        .find(|u| u.id == UnitId(id))
        .expect("unit exists")
}

#[test]
fn heavy_startup_is_sluggish_and_scales_with_mass() {
    // Spawn light (M5A1 ~15 t), medium (Pz IV H ~25 t) and heavy (Tiger I ~57 t)
    // south of the origin so all three initially face north (-y).
    let spawns = [
        (P0, "us_m5a1", -20, 60, HOLD),
        (P0, "de_pz4_h", 0, 60, HOLD),
        (P0, "de_tiger1_e", 20, 60, HOLD),
    ];
    let mut sim = sim_with(flat_map(), CombatRules::builtin().unwrap(), &spawns);
    let mut instant = sim_with(flat_map(), CombatRules::builtin().unwrap(), &spawns);
    instant.set_tank_motion_rules(TankMotionRules::OFF);

    // Order each tank straight north (-y), aligned with its initial hull facing.
    let orders = [
        PlayerCommand::new(
            P0,
            Command::MoveTo {
                units: vec![UnitId(0)],
                target: Vec2::from_meters(-20, -100),
            },
        ),
        PlayerCommand::new(
            P0,
            Command::MoveTo {
                units: vec![UnitId(1)],
                target: Vec2::from_meters(0, -100),
            },
        ),
        PlayerCommand::new(
            P0,
            Command::MoveTo {
                units: vec![UnitId(2)],
                target: Vec2::from_meters(20, -100),
            },
        ),
    ];
    sim.step(&orders);
    instant.step(&orders);

    // Step 1 s (20 ticks total, including path plan tick).
    for _ in 0..20 {
        sim.step(&[]);
        instant.step(&[]);
    }
    let moved = |s: &Sim, id: u32| Fixed::from_num(60) - unit(s, id).position.y;
    let d_light = moved(&sim, 0);
    let d_medium = moved(&sim, 1);
    let d_heavy = moved(&sim, 2);
    let d_medium_instant = moved(&instant, 1);

    // Sluggish breakaway: after 1 s, the Pz IV has covered well under half the
    // distance of an instantaneously accelerating tank.
    assert!(
        d_medium > Fixed::ZERO && d_medium * 2 < d_medium_instant,
        "expected sluggish startup: medium={d_medium} vs instant={d_medium_instant}"
    );
    // Heavier tanks pull away noticeably more slowly than lighter tanks.
    assert!(
        d_light > d_medium && d_medium > d_heavy && d_heavy > Fixed::ZERO,
        "expected mass-scaled startup: light={d_light}, medium={d_medium}, heavy={d_heavy}"
    );

    // After another 4 s, every tank has accelerated to brisk cruising speed.
    let before_pz4 = unit(&sim, 1).position.y;
    for _ in 0..80 {
        sim.step(&[]);
    }
    let cruise_pz4 = before_pz4 - unit(&sim, 1).position.y;
    assert!(
        cruise_pz4 > d_medium * 5,
        "expected Pz IV to build speed after startup: first_1s={d_medium}, next_4s={cruise_pz4}"
    );
}

#[test]
fn driving_tanks_do_not_wobble() {
    // Four Panzer IVs driving together diagonally and then turning sharply
    // should never snap their hull or oscillate left-and-right.
    let mut sim = sim_with(
        flat_map(),
        CombatRules::builtin().unwrap(),
        &[
            (P0, "de_pz4_h", -12, 80, HOLD),
            (P0, "de_pz4_h", -4, 80, HOLD),
            (P0, "de_pz4_h", 4, 80, HOLD),
            (P0, "de_pz4_h", 12, 80, HOLD),
        ],
    );
    let ids = vec![UnitId(0), UnitId(1), UnitId(2), UnitId(3)];
    sim.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: ids.clone(),
            target: Vec2::from_meters(60, -20),
        },
    )]);

    let mut prev_facing: Vec<Vec2> = (0..4).map(|i| unit(&sim, i).facing).collect();
    let mut prev_sign = [0i8; 4];
    let mut reversals = [0u32; 4];
    // sin(0.8°) ~ 0.014: ignore sub-degree rounding noise.
    let wobble_sin = Fixed::from_num(14) / 1000;
    // Max possible single-tick rotation (90°/s at 20 Hz = 4.5°, sin ~ 0.079)
    // with small margin.
    let max_step_sin = Fixed::from_num(10) / 100;

    for tick in 0..900 {
        if tick == 160 {
            sim.step(&[PlayerCommand::new(
                P0,
                Command::MoveTo {
                    units: ids.clone(),
                    target: Vec2::from_meters(-40, -80),
                },
            )]);
        } else {
            sim.step(&[]);
        }
        for i in 0..4usize {
            let f = unit(&sim, i as u32).facing;
            let s = cross(prev_facing[i], f);
            assert!(
                s.abs() <= max_step_sin,
                "unit {i} snapped hull at tick {tick}: sin={s}"
            );
            if s.abs() > wobble_sin {
                let sign = if s > Fixed::ZERO { 1 } else { -1 };
                if prev_sign[i] != 0 && prev_sign[i] != sign {
                    reversals[i] += 1;
                }
                prev_sign[i] = sign;
            }
            prev_facing[i] = f;
        }
    }
    for i in 0..4 {
        assert_eq!(unit(&sim, i as u32).target, None, "unit {i} did not arrive");
        assert!(
            reversals[i] <= 3,
            "unit {i} wobbled too often: {reversals:?}"
        );
    }
}

#[test]
fn standing_tank_turns_front_armor_to_bounce_flank_fire() {
    // T-34/76 75 m west of a Tiger I facing north: the first shot penetrates
    // the 80 mm side armor; the Tiger then swings its 100 mm front armor west
    // so later rounds strike the front and bounce.
    let mut combat = CombatRules::builtin().unwrap();
    combat.dispersion.mrad_x10 = 0;
    combat.penetration.spread_pct = 0;
    combat.damage.vehicle_hp = 5000;
    let mut sim = sim_with(
        flat_map(),
        combat,
        &[
            (P0, "de_tiger1_e", 0, 0, HOLD),
            (P1, "su_t34_76_1943", -75, 0, FIRE),
        ],
    );
    let mut hits = Vec::new();
    for _ in 0..600 {
        sim.step(&[]);
        for e in sim.events() {
            if let CombatEvent::Hit {
                kind: HitKind::Unit(UnitId(0)),
                face: Some(face),
                penetrated,
                ..
            } = *e
            {
                hits.push((face, penetrated));
            }
        }
    }
    let tiger = unit(&sim, 0);
    assert!(
        dot(tiger.facing, WEST) > Fixed::from_num(95) / 100,
        "Tiger did not turn front west: {:?}",
        tiger.facing
    );
    assert_eq!(hits.first().copied(), Some((Face::Side, true)));
    assert!(
        hits.contains(&(Face::Front, false)),
        "expected later shots to hit front armor and bounce: {hits:?}"
    );
}

#[test]
fn standing_tank_slowly_reverses_under_flank_fire_and_cancels_on_order() {
    // Standing Panzer IV facing north is hit in its left flank by a T-34 75 m
    // west: it turns its front west, then slowly reverses east while keeping
    // its front armor facing west.
    let mut sim = sim_with(
        flat_map(),
        exact_tough_rules(),
        &[
            (P0, "de_pz4_h", 0, 0, HOLD),
            (P1, "su_t34_76_1943", -75, 0, FIRE),
        ],
    );
    let mut prev_pos = unit(&sim, 0).position;
    let mut max_step = Fixed::ZERO;
    for _ in 0..450 {
        sim.step(&[]);
        let cur = unit(&sim, 0).position;
        let step = (cur - prev_pos).length();
        if step > max_step {
            max_step = step;
        }
        prev_pos = cur;
    }
    let pz4 = unit(&sim, 0);
    assert!(
        dot(pz4.facing, WEST) > Fixed::from_num(94) / 100,
        "front should face shooter west: {:?}",
        pz4.facing
    );
    assert!(
        pz4.position.x > Fixed::from_num(3),
        "expected Panzer IV to slowly reverse east away from shooter: {:?}",
        pz4.position
    );
    // Reverse speed should be slow (<= 2.5 m/s = 0.125 m/tick).
    assert!(
        max_step <= Fixed::from_num(13) / 100,
        "reverse was too fast: max_step={max_step} m/tick"
    );

    // Player Stop immediately cancels any active reverse.
    let mut cancel_sim = sim_with(
        flat_map(),
        exact_tough_rules(),
        &[
            (P0, "de_pz4_h", 0, 0, HOLD),
            (P1, "su_t34_76_1943", -75, 0, FIRE),
        ],
    );
    // Advance until it starts reversing, then issue Stop.
    let mut started = false;
    for _ in 0..400 {
        cancel_sim.step(&[]);
        if unit(&cancel_sim, 0).position.x > Fixed::from_num(1) / 2 {
            started = true;
            break;
        }
    }
    assert!(started, "tank never started reversing");
    cancel_sim.step(&[PlayerCommand::new(
        P0,
        Command::Stop {
            units: vec![UnitId(0)],
        },
    )]);
    let stopped_at = unit(&cancel_sim, 0).position;
    for _ in 0..40 {
        cancel_sim.step(&[]);
    }
    assert_eq!(
        unit(&cancel_sim, 0).position,
        stopped_at,
        "Stop did not cancel defensive reverse"
    );
}

#[test]
fn tank_does_not_reverse_into_deep_water_or_rear_enemies() {
    // Case 1: deep water starts 3 m east (directly behind the tank once it
    // turns its front west toward the shooter).
    let map = flat_map_with(|x_m, _| if x_m >= 3 { DEEP_WATER } else { 0 });
    let mut water_sim = sim_with(
        map.clone(),
        exact_tough_rules(),
        &[
            (P0, "de_pz4_h", 0, 0, HOLD),
            (P1, "su_t34_76_1943", -75, 0, FIRE),
        ],
    );
    for _ in 0..450 {
        water_sim.step(&[]);
        let p = unit(&water_sim, 0).position;
        assert_ne!(
            map.terrain_at(p),
            DEEP_WATER,
            "tank reversed into deep water at {p:?}"
        );
    }
    assert!(
        dot(unit(&water_sim, 0).facing, WEST) > Fixed::from_num(94) / 100,
        "tank still angles front west at water's edge"
    );

    // Case 2: visible armed enemy directly east (behind the tank).
    let mut rear_sim = sim_with(
        flat_map(),
        exact_tough_rules(),
        &[
            (P0, "de_pz4_h", 0, 0, HOLD),
            (P1, "su_t34_76_1943", -70, 0, FIRE),
            (P1, "su_t34_76_1943", 60, 0, HOLD),
        ],
    );
    for _ in 0..450 {
        rear_sim.step(&[]);
    }
    assert!(
        unit(&rear_sim, 0).position.x < Fixed::ONE,
        "tank reversed toward visible rear enemy: {:?}",
        unit(&rear_sim, 0).position
    );
}

#[test]
fn small_arms_do_not_trigger_hull_turn_or_reverse() {
    let mut sim = sim_with(
        flat_map(),
        exact_tough_rules(),
        &[
            (P0, "de_tiger1_e", 0, 0, HOLD),
            (P1, "de_sdkfz251_1", -45, 0, FIRE),
        ],
    );
    sim.step(&[PlayerCommand::new(
        P1,
        Command::AttackGround {
            units: vec![UnitId(1)],
            target: Vec2::ZERO,
        },
    )]);
    for _ in 0..350 {
        sim.step(&[]);
    }
    let tiger = unit(&sim, 0);
    assert!(
        dot(tiger.facing, NORTH) > Fixed::from_num(99) / 100,
        "small arms should not turn Tiger hull: {:?}",
        tiger.facing
    );
    assert_eq!(
        tiger.position,
        Vec2::ZERO,
        "small arms should not trigger reverse"
    );
}

#[test]
fn tank_motion_is_deterministic_across_runs() {
    let run_once = || {
        let mut sim = sim_with(
            flat_map(),
            exact_tough_rules(),
            &[
                (P0, "de_pz4_h", 0, 0, HOLD),
                (P0, "de_tiger1_e", 0, 40, HOLD),
                (P1, "su_t34_76_1943", -75, 0, FIRE),
            ],
        );
        sim.step(&[PlayerCommand::new(
            P0,
            Command::MoveTo {
                units: vec![UnitId(1)],
                target: Vec2::from_meters(60, -40),
            },
        )]);
        for _ in 0..300 {
            sim.step(&[]);
        }
        (sim.state_hash(), sim.snapshot())
    };
    let (h1, s1) = run_once();
    let (h2, s2) = run_once();
    assert_eq!(h1, h2);
    assert_eq!(s1, s2);
}

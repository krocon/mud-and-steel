//! Realistic infantry movement (`[infantry_motion]` in `data/tactics.toml`):
//! - single-file and staggered 2-file column march when no enemy is in sight,
//!   bending smoothly around corners along the squad's trail;
//! - collapsing to single file for small teams and narrow alleys;
//! - breaking out of march column when an enemy comes into sight;
//! - moving behind and along sheltered building walls under fire;
//! - automatically taking shelter inside a nearby safe building under heavy
//!   fire (while ignoring burning/ruined/full/enemy buildings and respecting
//!   player orders to leave);
//! - realistic individual soldier kinematics (staggered start, smooth
//!   acceleration, personal space after exiting a doorway, determinism).

use sim::map::MapLayout;
use sim::{
    Catalog, CombatRules, Command, Engage, FireMode, Fixed, Formation, InfantryMotionRules, Map,
    PlayerCommand, PlayerId, Scale, Sim, SimConfig, Spawn, Stance, StanceOrder, TerrainRules,
    UnitId, Vec2, unit_types_from_catalog,
};
use std::sync::Arc;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);
const FIRE: FireMode = FireMode::FireAtWill;
const HOLD: FireMode = FireMode::HoldFire;
const SQUAD: &str = "de_inf_rifle_squad";
const MG_TEAM: &str = "de_inf_mg42_team";
const ENEMY_HMG: &str = "su_inf_hmg_team";

fn m(v: i32) -> Fixed {
    Fixed::from_num(v)
}

fn dot(a: Vec2, b: Vec2) -> Fixed {
    a.x * b.x + a.y * b.y
}

fn map_with(objects: &[String]) -> Arc<Map> {
    let n = 401;
    let layout = MapLayout {
        name: "infantry_motion_test".into(),
        samples_x: n,
        samples_y: n,
        cell_size_mm: 2000,
        starts: Vec::new(),
        markers: Vec::new(),
    };
    let size = (n * n) as usize;
    let mut map = Map::from_rasters(layout, vec![0; size], vec![0; size]).unwrap();
    if !objects.is_empty() {
        map.add_objects(&format!(
            "{}\n{}\n",
            sim::objects::CSV_HEADER,
            objects.join("\n")
        ))
        .unwrap();
    }
    Arc::new(map)
}

fn sim_with(map: Arc<Map>, seed: u64, spawns: &[(PlayerId, &str, i32, i32, FireMode)]) -> Sim {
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
        combat: CombatRules::builtin().unwrap(),
        vision: sim::VisionRules::builtin().unwrap(),
        infantry: sim::InfantryRules::builtin().unwrap(),
        teams: sim::Teams::default(),
        weather: sim::WeatherSetup::default(),
        mission: None,
        variant: None,
    };
    Sim::new(&config, map, seed).unwrap()
}

fn unit(sim: &Sim, id: u32) -> sim::UnitSnapshot {
    sim.snapshot()
        .units
        .into_iter()
        .find(|u| u.id == UnitId(id))
        .expect("unit exists")
}

fn soldiers(sim: &Sim, id: u32) -> Vec<sim::SoldierSnapshot> {
    sim.snapshot()
        .soldiers
        .into_iter()
        .filter(|s| s.unit == UnitId(id) && s.hp > 0)
        .collect()
}

/// Longitudinal and lateral extent `(along, across)` of living soldiers along `dir`.
fn extents(soldiers: &[sim::SoldierSnapshot], dir: Vec2) -> (Fixed, Fixed) {
    let right = Vec2::new(-dir.y, dir.x);
    let (mut min_a, mut max_a) = (Fixed::MAX, Fixed::MIN);
    let (mut min_r, mut max_r) = (Fixed::MAX, Fixed::MIN);
    for s in soldiers {
        let a = dot(s.position, dir);
        let r = dot(s.position, right);
        min_a = min_a.min(a);
        max_a = max_a.max(a);
        min_r = min_r.min(r);
        max_r = max_r.max(r);
    }
    (max_a - min_a, max_r - min_r)
}

#[test]
fn march_without_enemy_uses_two_file_column_not_wide_line() {
    let east = Vec2::new(Fixed::ONE, Fixed::ZERO);

    // 1. Right-click march (`Engage::Infantry`) with no enemy in sight:
    //    marches smoothly in a staggered 2-file column without bounding.
    let mut sim = sim_with(map_with(&[]), 1, &[(P0, SQUAD, -80, 0, FIRE)]);
    sim.step(&[PlayerCommand::new(
        P0,
        Command::FormationMove {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(80, 0),
            formation: Formation::Auto,
            facing: None,
            engage: Engage::Infantry,
        },
    )]);
    let mut legacy = sim_with(map_with(&[]), 1, &[(P0, SQUAD, -80, 0, FIRE)]);
    legacy.set_infantry_motion_rules(InfantryMotionRules::OFF);
    legacy.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(80, 0),
        },
    )]);

    for _ in 0..160 {
        sim.step(&[]);
        legacy.step(&[]);
        assert!(
            sim.squad_tactics(UnitId(0)).unwrap().bounding.is_none(),
            "right-click march with no enemy in sight must not stop-and-go bound"
        );
    }
    let (along, across) = extents(&soldiers(&sim, 0), east);
    let (leg_along, leg_across) = extents(&soldiers(&legacy, 0), east);
    println!(
        "column march: along={along}, across={across} vs legacy along={leg_along}, across={leg_across}"
    );
    assert!(
        along >= m(6) && across <= m(3),
        "expected 2-file march column (long & narrow), got along={along}, across={across}"
    );
    assert!(
        across * 3 < leg_across,
        "column should be much narrower than legacy skirmish line: {across} vs {leg_across}"
    );
    assert_eq!(unit(&sim, 0).stance, Some(Stance::Stand));

    // 2. Plain `MoveTo` also marches in a column.
    let mut plain = sim_with(map_with(&[]), 2, &[(P0, SQUAD, -80, 0, HOLD)]);
    plain.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(80, 0),
        },
    )]);
    for _ in 0..160 {
        plain.step(&[]);
    }
    let (p_along, p_across) = extents(&soldiers(&plain, 0), east);
    assert!(
        p_along >= m(6) && p_across <= m(3),
        "plain MoveTo should also march in column: along={p_along}, across={p_across}"
    );
}

#[test]
fn small_team_and_narrow_alley_march_in_single_file() {
    let east = Vec2::new(Fixed::ONE, Fixed::ZERO);

    // Small 3-man MG team -> single file (1er-Reihe).
    let mut small = sim_with(map_with(&[]), 3, &[(P0, MG_TEAM, -60, 0, FIRE)]);
    small.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(60, 0),
        },
    )]);
    for _ in 0..120 {
        small.step(&[]);
    }
    let (s_along, s_across) = extents(&soldiers(&small, 0), east);
    println!("small team single file: along={s_along}, across={s_across}");
    assert!(
        s_along >= m(2) && s_across <= m(12) / 10,
        "small team should march in single file: along={s_along}, across={s_across}"
    );

    // 9-man rifle squad through a narrow alley flanked by two rows of walls.
    let mut alley = Vec::new();
    for k in -6..=6 {
        alley.push(format!("env_wall_stone,Segment,{},-3000,90", k * 3000));
        alley.push(format!("env_wall_stone,Segment,{},3000,90", k * 3000));
    }
    let mut narrow = sim_with(map_with(&alley), 4, &[(P0, SQUAD, -40, 0, FIRE)]);
    narrow.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(40, 0),
        },
    )]);
    let mut checked = false;
    for _ in 0..300 {
        narrow.step(&[]);
        let pos = unit(&narrow, 0).position;
        if pos.x > m(-5) && pos.x < m(5) {
            let (a, r) = extents(&soldiers(&narrow, 0), east);
            println!("narrow alley: along={a}, across={r}");
            assert!(
                a >= m(6) && r <= m(2),
                "squad in narrow alley should collapse to single file: along={a}, across={r}"
            );
            checked = true;
            break;
        }
    }
    assert!(checked, "squad never traversed the narrow alley");
}

#[test]
fn spotting_enemy_breaks_out_of_march_column() {
    let east = Vec2::new(Fixed::ONE, Fixed::ZERO);
    let mut sim = sim_with(
        map_with(&[]),
        5,
        &[(P0, SQUAD, -80, 0, FIRE), (P1, SQUAD, 35, 0, HOLD)],
    );
    sim.step(&[PlayerCommand::new(
        P0,
        Command::FormationMove {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(60, 0),
            formation: Formation::Auto,
            facing: None,
            engage: Engage::Infantry,
        },
    )]);
    let mut deployed = false;
    for _ in 0..200 {
        sim.step(&[]);
        let t = sim.squad_tactics(UnitId(0)).unwrap();
        let (_, across) = extents(&soldiers(&sim, 0), east);
        if t.bounding.is_some() || across > m(4) {
            deployed = true;
            break;
        }
    }
    assert!(
        deployed,
        "squad with enemy in sight should deploy out of march column into combat formation"
    );
}

#[test]
fn moving_under_fire_hugs_sheltered_house_wall() {
    // A 30 m x 16 m warehouse runs east-west north of the street at (0, -14)
    // (heading 90°: x in [-15, +15], y in [-22, -6], sheltered south wall at
    // y = -6). An enemy rifle squad firing from the north-west opens fire on
    // our squad marching east along the exposed street at y = +3. Under fire,
    // our squad bends toward and hugs the sheltered south wall of the warehouse.
    let map = map_with(&["env_warehouse,Intact,0,-14000,90".into()]);
    let mut sim = sim_with(
        map.clone(),
        7,
        &[(P0, SQUAD, -28, 3, HOLD), (P1, ENEMY_HMG, -28, -78, FIRE)],
    );
    // Keep auto-shelter disabled here so we isolate wall-hugging behavior.
    let mut rules = *sim.infantry_motion_rules();
    rules.shelter_enabled = 0;
    sim.set_infantry_motion_rules(rules);

    let mut legacy = sim_with(
        map,
        7,
        &[(P0, SQUAD, -28, 3, HOLD), (P1, ENEMY_HMG, -28, -78, FIRE)],
    );
    legacy.set_infantry_motion_rules(InfantryMotionRules::OFF);

    let order = PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(32, 3),
        },
    );
    sim.step(std::slice::from_ref(&order));
    legacy.step(&[order]);

    let mut min_y_hug = Fixed::MAX;
    let mut min_y_legacy = Fixed::MAX;
    let mut saw_crouch = false;
    let mut ever_north_of_building = false;
    for _ in 0..450 {
        sim.step(&[]);
        legacy.step(&[]);
        let u = unit(&sim, 0);
        if u.position.x > m(-14) && u.position.x < m(14) {
            let men = soldiers(&sim, 0);
            let avg_y: Fixed =
                men.iter().map(|s| s.position.y).sum::<Fixed>() / Fixed::from_num(men.len().max(1));
            min_y_hug = min_y_hug.min(avg_y);
            if u.stance == Some(Stance::Kneel) {
                saw_crouch = true;
            }
            for s in &men {
                if s.position.y < m(-18) {
                    ever_north_of_building = true;
                }
            }
        }
        let lu = unit(&legacy, 0);
        if lu.position.x > m(-14) && lu.position.x < m(14) {
            let men = soldiers(&legacy, 0);
            let avg_y: Fixed =
                men.iter().map(|s| s.position.y).sum::<Fixed>() / Fixed::from_num(men.len().max(1));
            min_y_legacy = min_y_legacy.min(avg_y);
        }
    }
    println!(
        "wall-hug avg_y={min_y_hug}, legacy avg_y={min_y_legacy}, crouch={saw_crouch}, sim_hp={}, legacy_hp={}",
        unit(&sim, 0).hp,
        unit(&legacy, 0).hp
    );
    assert!(
        min_y_hug <= m(-2),
        "expected soldiers under fire to pull closely behind the south house wall (y <= -2): hug={min_y_hug}"
    );
    if min_y_legacy < Fixed::MAX {
        assert!(
            min_y_hug < min_y_legacy - m(2),
            "expected wall-hugging squad to stay far closer to the house wall than legacy: hug={min_y_hug}, legacy={min_y_legacy}"
        );
    }
    assert!(
        unit(&sim, 0).hp > unit(&legacy, 0).hp,
        "hugging the sheltered house wall should save soldiers compared to marching down the exposed street"
    );
    assert!(
        !ever_north_of_building,
        "soldiers must never move onto the exposed fire-facing side of the house"
    );
    assert!(
        saw_crouch,
        "moving squad under fire should crouch along the wall"
    );
}

#[test]
fn march_column_curves_smoothly_around_building_corner() {
    // A warehouse sits at (0, 0) (30 m x 16 m, heading 0°: x in [-8, +8],
    // y in [-15, +15]). A squad marches north along the west side, then turns
    // east around the north-west corner: soldiers should curve along the L-path
    // without cutting into the blocked building footprint.
    let map = map_with(&["env_warehouse,Intact,0,0,0".into()]);
    let mut sim = sim_with(map, 21, &[(P0, SQUAD, -16, 20, HOLD)]);
    sim.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(-16, -24),
        },
    )]);
    sim.step(&[PlayerCommand::new(
        P0,
        Command::QueueMove {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(28, -24),
        },
    )]);

    let mut curved_corner = false;
    for _ in 0..450 {
        sim.step(&[]);
        let u = unit(&sim, 0);
        let men = soldiers(&sim, 0);
        // No living soldier may ever penetrate the warehouse interior.
        for s in &men {
            assert!(
                !(s.position.x > m(-7)
                    && s.position.x < m(7)
                    && s.position.y > m(-14)
                    && s.position.y < m(14)),
                "soldier clipped inside warehouse at {:?}",
                s.position
            );
        }
        // Right after the corner, front soldiers head east while rear soldiers
        // are still trailing south along the west leg of the L-turn.
        if u.position.x > m(-15) && u.position.x < m(-6) && u.position.y < m(-20) {
            let min_x = men.iter().map(|s| s.position.x).min().unwrap();
            let max_x = men.iter().map(|s| s.position.x).max().unwrap();
            let max_y = men.iter().map(|s| s.position.y).max().unwrap();
            if max_x - min_x >= m(2) && max_y > m(-22) {
                curved_corner = true;
            }
        }
    }
    assert!(
        curved_corner,
        "marching column should curve smoothly around the 90-degree corner along its trail"
    );
}

#[test]
fn standing_squad_under_fire_reorients_behind_house_wall() {
    // A farmhouse (heading 90°: 14 m east-west, 9 m north-south) sits at (0, -7)
    // (south wall at y = -2.5). Our HoldFire squad stands south of its eastern
    // half at (5, 3) initially facing south (away from incoming fire). An enemy
    // HMG north-northeast at (26, -48) has a clear sightline past the farmhouse
    // corner and opens fire; because our squad is on HoldFire, only
    // `orient_standing_cover_to_fire` turns it north so its soldiers pull behind
    // the sheltered south wall.
    let map = map_with(&["env_house_farm,Intact,0,-7000,90".into()]);
    let mut sim = sim_with(
        map,
        23,
        &[(P0, SQUAD, 5, 0, HOLD), (P1, ENEMY_HMG, 26, -48, HOLD)],
    );
    // Disable auto-shelter so the standing squad stays outside and uses wall cover.
    let mut rules = *sim.infantry_motion_rules();
    rules.shelter_enabled = 0;
    sim.set_infantry_motion_rules(rules);

    // Walk south briefly so the squad stands at (5, 3) naturally facing south
    // (without an explicit player facing lock).
    sim.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(5, 3),
        },
    )]);
    for _ in 0..40 {
        sim.step(&[]);
    }
    let initial_facing = unit(&sim, 0).facing;
    assert!(
        initial_facing.y > Fixed::from_num(5) / 10,
        "precondition: squad initially faces south, got {initial_facing:?}"
    );

    // Enemy opens fire from north-northeast.
    sim.step(&[PlayerCommand::new(
        P1,
        Command::SetFireMode {
            units: vec![UnitId(1)],
            mode: FIRE,
        },
    )]);

    let mut reoriented_north = false;
    let mut sheltered_behind_wall = false;
    for _ in 0..200 {
        sim.step(&[]);
        let u = unit(&sim, 0);
        if u.facing.y < -Fixed::from_num(5) / 10 {
            reoriented_north = true;
            let men = soldiers(&sim, 0);
            let close_to_south_wall = men
                .iter()
                .filter(|s| s.position.y <= m(2) && s.position.y >= m(-3))
                .count();
            if close_to_south_wall * 2 >= men.len() {
                sheltered_behind_wall = true;
            }
        }
    }
    assert!(
        reoriented_north,
        "standing squad under fire from the north should re-orient facing toward the incoming fire"
    );
    assert!(
        sheltered_behind_wall,
        "standing squad re-oriented under fire should pull its soldiers behind the sheltered south house wall"
    );
}

#[test]
fn squad_under_heavy_fire_hides_inside_nearby_building_and_respects_exit() {
    // 1. Standing exposed squad near a farmhouse (14 m x 9 m at (18, 6), outside
    //    initial cover search radius so the squad starts exposed in the open)
    //    takes HMG fire from 70 m north and automatically hides inside the house.
    let map = map_with(&["env_house_farm,Intact,18000,6000,0".into()]);
    let mut sim = sim_with(
        map,
        11,
        &[(P0, SQUAD, 0, 0, HOLD), (P1, ENEMY_HMG, 0, -70, FIRE)],
    );
    let mut sheltered = false;
    for _ in 0..450 {
        sim.step(&[]);
        if unit(&sim, 0).garrison == Some(0) {
            sheltered = true;
            break;
        }
    }
    assert!(
        sheltered,
        "squad under heavy fire near an intact house should automatically take shelter inside"
    );

    // Player orders the squad out of the house: it immediately leaves and does
    // not jump back into the same house during the cooldown.
    sim.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(-40, 20),
        },
    )]);
    assert_eq!(
        unit(&sim, 0).garrison,
        None,
        "MoveTo must immediately leave the shelter building"
    );
    for _ in 0..120 {
        sim.step(&[]);
        assert_ne!(
            unit(&sim, 0).garrison,
            Some(0),
            "squad must not immediately jump back into the building the player ordered it to leave"
        );
    }

    // 2. Moving squad marching past a farmhouse comes under heavy HMG fire and
    //    ducks inside the farmhouse to take shelter.
    let map2 = map_with(&["env_house_farm,Intact,0,12000,90".into()]);
    let mut moving_sim = sim_with(
        map2,
        13,
        &[(P0, SQUAD, -14, 0, HOLD), (P1, ENEMY_HMG, 0, -68, FIRE)],
    );
    moving_sim.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(50, 0),
        },
    )]);
    let mut moving_sheltered = false;
    for _ in 0..450 {
        moving_sim.step(&[]);
        if unit(&moving_sim, 0).garrison == Some(0) {
            moving_sheltered = true;
            break;
        }
    }
    assert!(
        moving_sheltered,
        "moving squad coming under heavy fire beside a house should hide inside it"
    );
}

#[test]
fn auto_shelter_ignores_burning_ruined_or_fixed_stance_squads() {
    // 1. Burning house: squad must never hide inside it.
    let map = map_with(&["env_house_farm,Intact,10000,0,0".into()]);
    let mut burning_sim = sim_with(
        map.clone(),
        12,
        &[(P0, SQUAD, 0, 0, HOLD), (P1, ENEMY_HMG, 0, -70, FIRE)],
    );
    assert!(burning_sim.ignite_object(0, UnitId(1)));
    for _ in 0..300 {
        burning_sim.step(&[]);
        assert_eq!(
            unit(&burning_sim, 0).garrison,
            None,
            "squad must never auto-shelter in a burning building"
        );
    }

    // 2. Fixed stance (player explicitly pinned them prone): respect player stance.
    let mut fixed_sim = sim_with(
        map,
        12,
        &[(P0, SQUAD, 0, 0, HOLD), (P1, ENEMY_HMG, 0, -70, FIRE)],
    );
    fixed_sim.step(&[PlayerCommand::new(
        P0,
        Command::SetStance {
            units: vec![UnitId(0)],
            stance: StanceOrder::Fixed(Stance::Prone),
        },
    )]);
    for _ in 0..300 {
        fixed_sim.step(&[]);
        assert_eq!(
            unit(&fixed_sim, 0).garrison,
            None,
            "fixed stance must prevent automatic building shelter"
        );
    }
}

#[test]
fn individual_soldiers_have_staggered_start_smooth_accel_and_personal_space() {
    // 1. Staggered start & smooth acceleration when starting a march.
    let mut sim = sim_with(map_with(&[]), 15, &[(P0, SQUAD, -60, 0, HOLD)]);
    // Let squad settle first.
    for _ in 0..40 {
        sim.step(&[]);
    }
    let start_pos: Vec<Vec2> = soldiers(&sim, 0).iter().map(|s| s.position).collect();
    sim.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(60, 0),
        },
    )]);
    let mut leader_steps = Vec::new();
    let mut prev_leader = start_pos[0];
    let mut staggered_observed = false;
    for _ in 0..20 {
        sim.step(&[]);
        let now = soldiers(&sim, 0);
        let step0 = (now[0].position - prev_leader).length();
        if step0 > Fixed::ZERO {
            leader_steps.push(step0);
        }
        prev_leader = now[0].position;
        let moved_count = now
            .iter()
            .zip(&start_pos)
            .filter(|(s, p0)| (s.position - **p0).length() > m(1) / 20)
            .count();
        if moved_count >= 1 && moved_count < now.len() {
            staggered_observed = true;
        }
    }
    assert!(
        staggered_observed,
        "soldiers should peel off with staggered start rather than all snapping on the same tick"
    );
    assert!(
        leader_steps.len() >= 4 && leader_steps[0] < leader_steps[leader_steps.len() - 1],
        "individual soldier speed should accelerate smoothly: {leader_steps:?}"
    );

    // 2. Personal space after exiting a building doorway (all 9 start stacked at door).
    let map = map_with(&["env_house_farm,Intact,0,0,0".into()]);
    let mut door_sim = sim_with(map, 16, &[(P0, SQUAD, -12, 0, HOLD)]);
    door_sim.step(&[PlayerCommand::new(
        P0,
        Command::Garrison {
            units: vec![UnitId(0)],
            building: 0,
        },
    )]);
    for _ in 0..100 {
        door_sim.step(&[]);
        if unit(&door_sim, 0).garrison == Some(0) {
            break;
        }
    }
    assert_eq!(unit(&door_sim, 0).garrison, Some(0));
    door_sim.step(&[PlayerCommand::new(
        P0,
        Command::MoveTo {
            units: vec![UnitId(0)],
            target: Vec2::from_meters(-80, 0),
        },
    )]);
    for _ in 0..80 {
        door_sim.step(&[]);
    }
    let men = soldiers(&door_sim, 0);
    let mut min_pair = Fixed::MAX;
    for a in 0..men.len() {
        for b in (a + 1)..men.len() {
            min_pair = min_pair.min((men[a].position - men[b].position).length());
        }
    }
    println!("min pairwise distance after doorway exit: {min_pair}");
    assert!(
        min_pair >= m(7) / 10,
        "soldiers should keep personal space instead of stacking: min_pair={min_pair}"
    );
}

#[test]
fn infantry_motion_is_deterministic() {
    let run_once = || {
        let map = map_with(&[
            "env_warehouse,Intact,0,-10000,0".into(),
            "env_house_farm,Intact,25000,12000,0".into(),
        ]);
        let mut sim = sim_with(
            map,
            42,
            &[
                (P0, SQUAD, -40, 6, FIRE),
                (P0, SQUAD, 18, 12, HOLD),
                (P1, ENEMY_HMG, 5, -75, FIRE),
            ],
        );
        sim.step(&[PlayerCommand::new(
            P0,
            Command::FormationMove {
                units: vec![UnitId(0)],
                target: Vec2::from_meters(45, 6),
                formation: Formation::Auto,
                facing: None,
                engage: Engage::Infantry,
            },
        )]);
        for _ in 0..350 {
            sim.step(&[]);
        }
        (sim.state_hash(), sim.snapshot())
    };
    let (h1, s1) = run_once();
    let (h2, s2) = run_once();
    assert_eq!(h1, h2);
    assert_eq!(s1, s2);
}

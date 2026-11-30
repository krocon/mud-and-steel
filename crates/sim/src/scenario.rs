//! Scenarios (start setups) and a scripted command stream for tests.
//!
//! A scenario file (`data/scenarios/*.toml`) places groups of catalog units
//! for each player. The demo scenario is compiled in and used by the game, the
//! headless CLI, the golden-hash test and the network tests, so all of them
//! exercise exactly the same setup.

use crate::catalog::Catalog;
use crate::combat::CombatRules;
use crate::command::{Command, PlayerCommand, PlayerId, UnitId};
use crate::data::unit_types_from_catalog;
use crate::map::Map;
use crate::math::{Fixed, Vec2};
use crate::rng::Rng;
use crate::scale::Scale;
use crate::sim::{Sim, SimConfig, Spawn};
use crate::terrain::TerrainRules;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, OnceLock};

/// The demo scenario: eight Panzer IV against eight T-34/76.
pub const DEMO_SCENARIO: &str = include_str!("../../../data/scenarios/demo.toml");

/// Name of the map compiled into the simulation.
/// The base-building skirmish (prompt 023): a headquarters, two tanks and
/// two rifle squads per player, with the economy.
pub const SKIRMISH_SCENARIO: &str = include_str!("../../../data/scenarios/skirmish.toml");

pub const BUILTIN_MAP_NAME: &str = "test_small";

/// The files of `data/maps/test_small/`, compiled in (needs Git LFS).
const BUILTIN_MAP_TOML: &str = include_str!("../../../data/maps/test_small/map.toml");
const BUILTIN_MAP_HEIGHT: &[u8] = include_bytes!("../../../data/maps/test_small/height.png");
const BUILTIN_MAP_TERRAIN: &[u8] = include_bytes!("../../../data/maps/test_small/terrain.png");
const BUILTIN_MAP_OBJECTS: &str = include_str!("../../../data/maps/test_small/objects.csv");

/// Ticks between two scripted commands.
pub const COMMAND_INTERVAL: u64 = 40;

/// Scripted targets lie within this distance of the origin per axis (mm).
const SCRIPT_RANGE_MM: i32 = 150_000;

#[derive(Debug, PartialEq, Eq)]
pub struct ScenarioError(pub String);

impl fmt::Display for ScenarioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid scenario: {}", self.0)
    }
}

impl std::error::Error for ScenarioError {}

/// A block of identical units of one player, placed in a grid.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    owner: u8,
    /// Catalog id.
    unit: String,
    count: u32,
    columns: u32,
    spacing_m: u32,
    /// Center of the grid, `[x, y]` in meters.
    center_m: [i32; 2],
    /// What the group is when a player picks another faction: its unit is
    /// replaced from `[faction_units]` (tanks) or `[faction_infantry]`.
    #[serde(default)]
    role: Role,
}

/// Role of a scenario group for the faction swap (prompt 022).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    #[default]
    Tank,
    Infantry,
    /// A building of the economy (prompt 023, `base_*` ids of
    /// `data/economy.toml`): kept for every faction.
    Building,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScenarioFile {
    /// Name of the map the scenario is made for (`data/maps/<map>/`).
    map: String,
    group: Vec<Group>,
    /// Faction id → catalog id that replaces the units of a player who
    /// plays that faction (skirmish setup, prompt 027).
    #[serde(default)]
    faction_units: BTreeMap<String, String>,
    /// Faction id → catalog id for groups with `role = "infantry"`.
    #[serde(default)]
    faction_infantry: BTreeMap<String, String>,
    /// Faction id → size of its tank groups in percent of `count`, applied
    /// together with the faction swap (prompt 045: battle armies of equal
    /// strength instead of equal numbers; the file's own units keep their
    /// counts). Rounded up.
    #[serde(default)]
    faction_count_pct: BTreeMap<String, u32>,
    /// Base building (prompt 023): adds the buildings, fortifications and
    /// production lists of `data/economy.toml` for the players' factions.
    #[serde(default)]
    economy: bool,
    /// Moves every player's groups outwards along the line from the map
    /// center through their start, until the first group stands at this
    /// share (percent) of half the map size from the center (prompt 023:
    /// bases need room; `test_small` has its starts 60 m apart since prompt 097,
    /// `test_large` 120 m).
    #[serde(default)]
    start_distance_pct: Option<u32>,
}

/// The map a scenario file names.
pub fn scenario_map_name(text: &str) -> Result<String, ScenarioError> {
    let file: ScenarioFile = toml::from_str(text).map_err(|e| ScenarioError(e.to_string()))?;
    Ok(file.map)
}

/// Parses a scenario file and resolves its units against the catalog. The
/// match is played on `map` (usually the one [`scenario_map_name`] names;
/// any map large enough for the spawns works).
///
/// Unit ids are assigned in file order: group by group, row by row.
pub fn parse_scenario(
    text: &str,
    catalog: &Catalog,
    scale: &Scale,
    terrain: &TerrainRules,
    map: &Map,
) -> Result<SimConfig, ScenarioError> {
    parse_scenario_with_factions(text, &[], catalog, scale, terrain, map)
}

/// Factions a scenario offers in its `[faction_units]` table, ascending.
pub fn scenario_factions(text: &str) -> Result<Vec<String>, ScenarioError> {
    let file: ScenarioFile = toml::from_str(text).map_err(|e| ScenarioError(e.to_string()))?;
    Ok(file.faction_units.into_keys().collect())
}

/// One player of a match with teams (prompt 037): its team and, if not
/// the scenario's, its faction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotSetup {
    pub player: PlayerId,
    pub team: u8,
    /// Faction id (`"de"`, `"su"`, `"us"`, `"uk"`); `None` keeps the units the
    /// scenario (or its template player) has.
    pub faction: Option<String>,
}

/// Like [`parse_scenario_with_factions`], for the players in `slots` and
/// their teams (prompt 037). Players the scenario has no groups for get
/// the groups of the scenario player whose start is nearest to theirs, on
/// their own start (the map must have one). Groups of players not in
/// `slots` are left out. Every player on a team of their own gives a
/// free-for-all ([`Teams::is_free_for_all`](crate::Teams::is_free_for_all)),
/// so a 1-against-1 matches [`parse_scenario_with_factions`] exactly.
pub fn parse_scenario_for_slots(
    text: &str,
    slots: &[SlotSetup],
    shared_vision: bool,
    catalog: &Catalog,
    scale: &Scale,
    terrain: &TerrainRules,
    map: &Map,
) -> Result<SimConfig, ScenarioError> {
    let factions: Vec<(PlayerId, &str)> = slots
        .iter()
        .filter_map(|s| Some((s.player, s.faction.as_deref()?)))
        .collect();
    let mut config =
        parse_scenario_inner(text, Some(slots), &factions, catalog, scale, terrain, map)?;
    let members: Vec<(PlayerId, u8)> = slots.iter().map(|s| (s.player, s.team)).collect();
    config.teams = crate::teams::Teams::new(&members, shared_vision);
    Ok(config)
}

/// Gives every player of `slots` without groups the groups of the
/// scenario player whose start is nearest to theirs, and drops the groups
/// of players not in `slots`.
fn expand_for_slots(
    groups: &mut Vec<Group>,
    slots: &[SlotSetup],
    map: &Map,
) -> Result<(), ScenarioError> {
    let mut templates: Vec<u8> = groups.iter().map(|g| g.owner).collect();
    templates.sort_unstable();
    templates.dedup();
    let start_of = |player: u8| {
        map.starts()
            .iter()
            .find(|s| s.player == player)
            .map(|s| s.position)
    };
    let anchor_of = |player: u8| {
        groups
            .iter()
            .find(|g| g.owner == player)
            .map(|g| Vec2::from_meters(g.center_m[0], g.center_m[1]))
            .unwrap_or_default()
    };
    let mut extra = Vec::new();
    for slot in slots {
        let player = slot.player.0;
        if templates.contains(&player) {
            continue;
        }
        let start = start_of(player).ok_or_else(|| {
            ScenarioError(format!(
                "map '{}' has no start position for player {player}",
                map.name()
            ))
        })?;
        let distance_bits = |p: Vec2| {
            let d = p - start;
            let (x, y) = (i128::from(d.x.to_bits()), i128::from(d.y.to_bits()));
            x * x + y * y
        };
        let Some(&template) = templates.iter().min_by_key(|&&t| {
            let at = start_of(t).unwrap_or_else(|| anchor_of(t));
            (distance_bits(at), t)
        }) else {
            return Err(ScenarioError("scenario has no groups".into()));
        };
        extra.extend(
            groups
                .iter()
                .filter(|g| g.owner == template)
                .cloned()
                .map(|mut g| {
                    g.owner = player;
                    g
                }),
        );
    }
    groups.retain(|g| slots.iter().any(|s| s.player.0 == g.owner));
    groups.extend(extra);
    Ok(())
}

/// Like [`parse_scenario`], but every group of a player listed in
/// `factions` uses the unit the scenario's `[faction_units]` table names for
/// that player's faction. Positions and counts stay as in the file.
pub fn parse_scenario_with_factions(
    text: &str,
    factions: &[(PlayerId, &str)],
    catalog: &Catalog,
    scale: &Scale,
    terrain: &TerrainRules,
    map: &Map,
) -> Result<SimConfig, ScenarioError> {
    parse_scenario_inner(text, None, factions, catalog, scale, terrain, map)
}

fn parse_scenario_inner(
    text: &str,
    slots: Option<&[SlotSetup]>,
    factions: &[(PlayerId, &str)],
    catalog: &Catalog,
    scale: &Scale,
    terrain: &TerrainRules,
    map: &Map,
) -> Result<SimConfig, ScenarioError> {
    let mut file: ScenarioFile = toml::from_str(text).map_err(|e| ScenarioError(e.to_string()))?;
    if let Some(slots) = slots {
        expand_for_slots(&mut file.group, slots, map)?;
    }
    for &(player, faction) in factions {
        for group in file.group.iter_mut().filter(|g| g.owner == player.0) {
            let table = match group.role {
                Role::Tank => &file.faction_units,
                Role::Infantry => &file.faction_infantry,
                Role::Building => continue,
            };
            let unit = table.get(faction).ok_or_else(|| {
                ScenarioError(format!("scenario has no units for faction '{faction}'"))
            })?;
            group.unit.clone_from(unit);
            if group.role == Role::Tank
                && let Some(&pct) = file.faction_count_pct.get(faction)
            {
                group.count = (group.count * pct).div_ceil(100);
            }
        }
    }

    let mut names: Vec<&str> = Vec::new();
    for group in file.group.iter().filter(|g| g.role != Role::Building) {
        if !names.contains(&group.unit.as_str()) {
            names.push(&group.unit);
        }
    }
    let mut unit_types =
        unit_types_from_catalog(catalog, scale, &names).map_err(|e| ScenarioError(e.0))?;
    if file.economy {
        let mut factions: Vec<&str> = file
            .group
            .iter()
            .filter_map(|g| crate::economy::faction_of(&g.unit))
            .collect();
        factions.sort_unstable();
        factions.dedup();
        let rules = crate::economy::EconomyRules::builtin().map_err(|e| ScenarioError(e.0))?;
        let more = rules
            .unit_types(catalog, scale, &factions, &unit_types)
            .map_err(|e| ScenarioError(e.0))?;
        unit_types.extend(more);
    }
    // Crews of destroyed vehicles bail out as squads (prompt 049).
    let crews =
        crate::care::crew_types(catalog, scale, &unit_types).map_err(|e| ScenarioError(e.0))?;
    unit_types.extend(crews);
    if let Some(g) = file
        .group
        .iter()
        .find(|g| !unit_types.iter().any(|t| t.name == g.unit))
    {
        return Err(ScenarioError(format!(
            "unknown unit '{}' (buildings need `economy = true`)",
            g.unit
        )));
    }

    move_groups_to_starts(&mut file.group, map);
    if let Some(pct) = file.start_distance_pct {
        if pct > 95 {
            return Err(ScenarioError(
                "start_distance_pct must be at most 95".into(),
            ));
        }
        spread_starts(&mut file.group, map, terrain, pct);
    }
    let mut spawns = Vec::new();
    for group in &file.group {
        if group.columns == 0 {
            return Err(ScenarioError(format!(
                "group '{}' has no columns",
                group.unit
            )));
        }
        spawns.extend(grid(group)?.into_iter().map(|position| Spawn {
            owner: PlayerId(group.owner),
            unit_type: group.unit.clone(),
            position,
            fire_mode: crate::combat::FireMode::default(),
        }));
    }
    Ok(SimConfig {
        tick_hz: SimConfig::DEFAULT_TICK_HZ,
        unit_types,
        spawns,
        map: map.reference(),
        terrain: terrain.clone(),
        combat: CombatRules::builtin().map_err(|e| ScenarioError(e.to_string()))?,
        vision: crate::vision::VisionRules::builtin().map_err(|e| ScenarioError(e.to_string()))?,
        infantry: crate::infantry::InfantryRules::builtin()
            .map_err(|e| ScenarioError(e.to_string()))?,
        teams: crate::teams::Teams::default(),
        // The map's default weather (prompt 040); the setup may override it.
        weather: map.weather(),
        mission: None,
        variant: None,
    })
}

/// Places the groups of every player for whom `map` has a start position
/// there (prompt 028): all groups of the player move by the offset between
/// the start and the center of the player's first group, so their layout
/// stays as in the scenario. Start positions are whole meters, like group
/// centers. Maps whose starts equal the scenario's centers (`test_small`,
/// `test_large`) are unaffected.
/// See `ScenarioFile::start_distance_pct`. Whole meters. If the groups of
/// a player would stand on blocking map objects or impassable terrain there,
/// the distance shrinks in steps of 5 % until they stand clear (at worst
/// they stay at their start); players without a direction (first group on
/// the center) stay.
fn spread_starts(groups: &mut [Group], map: &Map, terrain: &TerrainRules, pct: u32) {
    let size = map.size();
    let half = size.x.min(size.y) / 2;
    let mut players: Vec<u8> = groups.iter().map(|g| g.owner).collect();
    players.sort_unstable();
    players.dedup();
    for player in players {
        let Some(anchor) = groups
            .iter()
            .find(|g| g.owner == player)
            .map(|g| g.center_m)
        else {
            continue;
        };
        let at = Vec2::from_meters(anchor[0], anchor[1]);
        let length = at.length();
        if length == Fixed::ZERO {
            continue;
        }
        let centers: Vec<Vec2> = groups
            .iter()
            .filter(|g| g.owner == player)
            .map(|g| Vec2::from_meters(g.center_m[0], g.center_m[1]))
            .collect();
        let mut shift = [0, 0];
        let mut step = pct;
        loop {
            let distance = (half * Fixed::from_num(step) / 100).max(length);
            let target = at.scale(distance / length);
            let candidate = [
                target.x.round().to_num::<i32>() - anchor[0],
                target.y.round().to_num::<i32>() - anchor[1],
            ];
            let offset = Vec2::from_meters(candidate[0], candidate[1]);
            if centers
                .iter()
                .all(|&c| clear_ground(map, terrain, c + offset))
            {
                shift = candidate;
                break;
            }
            if step < 5 {
                break;
            }
            step -= 5;
        }
        for group in groups.iter_mut().filter(|g| g.owner == player) {
            for axis in 0..2 {
                group.center_m[axis] = group.center_m[axis].saturating_add(shift[axis]);
            }
        }
    }
}

/// No map object that blocks units within 20 m of `p`, and passable
/// terrain on a 10 m grid around it.
fn clear_ground(map: &Map, terrain: &TerrainRules, p: Vec2) -> bool {
    let reach = Fixed::from_num(20);
    let blocked = map.objects().iter().any(|o| {
        let kind = &map.object_kinds()[usize::from(o.kind)];
        let d = o.position - p;
        kind.blocks != crate::objects::Blocks::None && d.x.abs() <= reach && d.y.abs() <= reach
    });
    if blocked {
        return false;
    }
    (-3..=3).all(|dy| {
        (-3..=3).all(|dx| {
            let q = p + Vec2::from_meters(dx * 10, dy * 10);
            map.contains(q)
                && terrain
                    .types
                    .get(usize::from(map.terrain_at(q)))
                    .is_some_and(|t| t.passable)
        })
    })
}

fn move_groups_to_starts(groups: &mut [Group], map: &Map) {
    for start in map.starts() {
        let Some(anchor) = groups
            .iter()
            .find(|g| g.owner == start.player)
            .map(|g| g.center_m)
        else {
            continue;
        };
        // `map.toml` stores whole meters, so this is exact.
        let target = [
            start.position.x.round().to_num::<i32>(),
            start.position.y.round().to_num::<i32>(),
        ];
        for group in groups.iter_mut().filter(|g| g.owner == start.player) {
            for axis in 0..2 {
                group.center_m[axis] =
                    group.center_m[axis].saturating_add(target[axis].saturating_sub(anchor[axis]));
            }
        }
    }
}

/// Grid positions of a group, row by row, every row centered.
fn grid(group: &Group) -> Result<Vec<Vec2>, ScenarioError> {
    let too_large = || ScenarioError(format!("group '{}' is too large", group.unit));
    let half_mm = i64::from(group.spacing_m) * 500;
    // Offset in mm of slot `index` in a line of `len` slots.
    let offset = |index: u32, len: u32| (2 * i64::from(index) - i64::from(len) + 1) * half_mm;
    let to_mm = |center_m: i32, offset_mm: i64| {
        i32::try_from(i64::from(center_m) * 1000 + offset_mm).map_err(|_| too_large())
    };

    let rows = group.count.div_ceil(group.columns);
    let mut positions = Vec::new();
    for row in 0..rows {
        let in_row = group.columns.min(group.count - row * group.columns);
        let y = to_mm(group.center_m[1], offset(row, rows))?;
        for column in 0..in_row {
            let x = to_mm(group.center_m[0], offset(column, in_row))?;
            positions.push(Vec2::from_millimeters(x, y));
        }
    }
    Ok(positions)
}

/// The map compiled into the simulation (`data/maps/test_small/`),
/// decoded once.
pub fn builtin_map() -> Arc<Map> {
    static MAP: OnceLock<Arc<Map>> = OnceLock::new();
    MAP.get_or_init(|| {
        const HINT: &str =
            "built-in map data/maps/test_small is valid (is Git LFS installed and pulled?)";
        let mut map =
            Map::load(BUILTIN_MAP_TOML, BUILTIN_MAP_HEIGHT, BUILTIN_MAP_TERRAIN).expect(HINT);
        map.add_objects(BUILTIN_MAP_OBJECTS).expect(HINT);
        Arc::new(map)
    })
    .clone()
}

/// The demo scenario with the built-in catalog, scale, terrain and map.
pub fn demo_config() -> SimConfig {
    let catalog = Catalog::builtin().expect("built-in catalog is valid");
    let scale = Scale::builtin().expect("built-in scale is valid");
    let terrain = TerrainRules::builtin().expect("built-in terrain rules are valid");
    parse_scenario(DEMO_SCENARIO, &catalog, &scale, &terrain, &builtin_map())
        .expect("demo scenario is valid")
}

/// Deterministic command generator for one player.
///
/// Every [`COMMAND_INTERVAL`] ticks (except tick 0) it picks a random group of
/// the player's units and sends it to a random point, or every fifth time
/// stops it. Unit lists are deliberately unsorted and may repeat units, to
/// exercise the simulation's order independence.
///
/// Because tick 0 never has commands, a lockstep peer with an input delay
/// below [`COMMAND_INTERVAL`] that asks for the commands of the tick it
/// schedules reproduces [`run_demo`] exactly.
/// The skirmish scenario (prompt 023) on the built-in map, with the given
/// factions per player (empty: the file's units).
pub fn skirmish_config(factions: &[(PlayerId, &str)]) -> SimConfig {
    let catalog = Catalog::builtin().expect("built-in catalog is valid");
    let scale = Scale::builtin().expect("built-in scale is valid");
    let terrain = TerrainRules::builtin().expect("built-in terrain rules are valid");
    parse_scenario_with_factions(
        SKIRMISH_SCENARIO,
        factions,
        &catalog,
        &scale,
        &terrain,
        &builtin_map(),
    )
    .expect("skirmish scenario is valid")
}

#[derive(Clone, Debug)]
pub struct CommandScript {
    rng: Rng,
    units: Vec<UnitId>,
}

impl CommandScript {
    /// The script uses its own generator, derived from `seed` and `player`,
    /// so it never disturbs the simulation's generator.
    pub fn new(seed: u64, player: PlayerId, config: &SimConfig) -> Self {
        let units = (0u32..)
            .zip(&config.spawns)
            .filter(|(_, spawn)| spawn.owner == player)
            .map(|(index, _)| UnitId(index))
            .collect();
        let salt = 0xC0FF_EE00_5C21_4700 ^ (u64::from(player.0) << 56);
        Self {
            rng: Rng::new(seed ^ salt),
            units,
        }
    }

    /// Commands of this player for `tick`. Must be called for consecutive
    /// ticks (gaps are fine as long as no command tick is skipped).
    pub fn commands_for_tick(&mut self, tick: u64) -> Vec<Command> {
        let count = u32::try_from(self.units.len()).unwrap_or(u32::MAX);
        if count == 0 || tick == 0 || !tick.is_multiple_of(COMMAND_INTERVAL) {
            return Vec::new();
        }
        let size = 1 + self.rng.below(count);
        let first = self.rng.below(count);
        // Consecutive units (wrapping), listed backwards, plus the first one
        // again as a duplicate.
        let mut units: Vec<UnitId> = (0..size)
            .rev()
            .map(|i| self.units[usize::try_from((first + i) % count).expect("small")])
            .collect();
        units.push(units[units.len() - 1]);

        if (tick / COMMAND_INTERVAL).is_multiple_of(5) {
            return vec![Command::Stop { units }];
        }
        let target = Vec2::from_millimeters(
            self.rng.range_i32(-SCRIPT_RANGE_MM, SCRIPT_RANGE_MM),
            self.rng.range_i32(-SCRIPT_RANGE_MM, SCRIPT_RANGE_MM),
        );
        vec![Command::MoveTo { units, target }]
    }
}

/// One script per player of `config`, in ascending player order.
pub fn demo_scripts(seed: u64, config: &SimConfig) -> Vec<(PlayerId, CommandScript)> {
    config
        .players()
        .into_iter()
        .map(|player| (player, CommandScript::new(seed, player, config)))
        .collect()
}

/// Runs the demo scenario for `ticks` ticks with every player's script and
/// returns the final simulation.
pub fn run_demo(seed: u64, ticks: u64) -> Sim {
    run_demo_with(seed, ticks, |_, _| {})
}

/// Like [`run_demo`], but calls `observe(tick, commands)` before every step.
pub fn run_demo_with(seed: u64, ticks: u64, mut observe: impl FnMut(u64, &[PlayerCommand])) -> Sim {
    let config = demo_config();
    let mut sim = Sim::new(&config, builtin_map(), seed).expect("demo config is valid");
    let mut scripts = demo_scripts(seed, &config);
    for tick in 0..ticks {
        let commands: Vec<PlayerCommand> = scripts
            .iter_mut()
            .flat_map(|(player, script)| {
                let player = *player;
                script
                    .commands_for_tick(tick)
                    .into_iter()
                    .map(move |command| PlayerCommand::new(player, command))
            })
            .collect();
        observe(tick, &commands);
        sim.step(&commands);
    }
    sim
}

/// Scripted base building for tests (prompt 023): every player builds a
/// barracks and a depot next to their headquarters, then a vehicle works;
/// the barracks makes infantry for the first 30 s, the vehicle works
/// vehicles until tick 6000, all sent to the map center. The
/// commands depend only on the (shared) simulation state, so every peer
/// derives the same ones.
pub fn economy_commands(sim: &Sim) -> Vec<PlayerCommand> {
    let tick = sim.tick();
    if tick == 0 || !tick.is_multiple_of(20) {
        return Vec::new();
    }
    let type_of = |name: &str| sim.unit_type_index(name);
    let mut out = Vec::new();
    for standing in sim.standings() {
        let player = standing.player;
        let structures: Vec<_> = sim
            .structures()
            .into_iter()
            .filter(|s| s.owner == player)
            .collect();
        let Some(hq) = structures
            .iter()
            .find(|s| Some(s.unit_type) == type_of("base_hq"))
        else {
            continue;
        };
        let Some(hq_pos) = sim.unit_position(hq.unit) else {
            continue;
        };
        let has = |name: &str| {
            structures
                .iter()
                .find(|s| Some(s.unit_type) == type_of(name))
        };
        for name in ["base_barracks", "base_depot", "base_factory"] {
            if has(name).is_none()
                && let Some(t) = type_of(name)
                && let Some(spot) = sim.find_site(player, t, hq_pos)
            {
                out.push(PlayerCommand::new(
                    player,
                    Command::Build {
                        unit_type: t,
                        position: spot,
                    },
                ));
                break;
            }
        }
        // One order at a time, while the script still wants units.
        for (building, until) in [("base_barracks", 600u64), ("base_factory", 6000)] {
            let Some(b) = has(building).filter(|b| b.completed()) else {
                continue;
            };
            if b.rally != Vec2::ZERO {
                out.push(PlayerCommand::new(
                    player,
                    Command::SetRallyPoint {
                        building: b.unit,
                        point: Vec2::ZERO,
                    },
                ));
            }
            if tick < until
                && b.queue.is_empty()
                && let Some(option) = sim
                    .production_options(b.unit)
                    .into_iter()
                    .find(|o| o.blocked.is_none())
            {
                out.push(PlayerCommand::new(
                    player,
                    Command::Produce {
                        building: b.unit,
                        unit_type: option.unit_type,
                    },
                ));
            }
        }
    }
    out
}

/// Plays the skirmish with [`economy_commands`] for `ticks` ticks. The
/// starting units hold fire; produced units fire at will and meet at the
/// map center.
pub fn run_economy(seed: u64, ticks: u64) -> Sim {
    let mut config = skirmish_config(&[]);
    for spawn in &mut config.spawns {
        spawn.fire_mode = crate::combat::FireMode::HoldFire;
    }
    let mut sim = Sim::new(&config, builtin_map(), seed).expect("skirmish config is valid");
    for _ in 0..ticks {
        let commands = economy_commands(&sim);
        sim.step(&commands);
    }
    sim
}

/// Builds a match on `map` in the start layout `choice` (prompt 182:
/// `""`/`"standard"`, `"random"` picked from `seed`, or a `[[variant]]`
/// name): `build` gets the map with that layout's starts, and the
/// config records the layout ([`crate::SimConfig::variant`]).
pub fn build_in_variant<E: std::fmt::Display>(
    map: &Map,
    choice: &str,
    seed: u64,
    build: impl FnOnce(&Map) -> Result<crate::SimConfig, E>,
) -> Result<crate::SimConfig, String> {
    let variant = map
        .choose_variant(choice, seed)
        .map_err(|e| e.to_string())?;
    let mut config = match variant {
        Some(v) => build(&map.with_variant(v)),
        None => build(map),
    }
    .map_err(|e| e.to_string())?;
    config.variant = variant.map(crate::VariantSetup::of);
    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_has_two_players_with_eight_tanks_and_two_squads() {
        let config = demo_config();
        assert_eq!(config.players(), vec![PlayerId(0), PlayerId(1)]);
        for (player, unit, squad) in [
            (0, "de_pz4_h", "de_inf_rifle_squad"),
            (1, "su_t34_76_1943", "su_inf_rifle_squad"),
        ] {
            let spawns: Vec<&Spawn> = config
                .spawns
                .iter()
                .filter(|s| s.owner == PlayerId(player))
                .collect();
            assert_eq!(spawns.len(), 10);
            assert!(spawns[..8].iter().all(|s| s.unit_type == unit));
            assert!(spawns[8..].iter().all(|s| s.unit_type == squad));
        }
        // First row of player 0: four tanks 12 m apart, centered on the
        // start (0, 30), two rows 12 m apart: y = 30 - 6 = 24 m.
        let first: Vec<(i32, i32)> = config.spawns[..4]
            .iter()
            .map(|s| (s.position.x.to_num(), s.position.y.to_num()))
            .collect();
        assert_eq!(first, vec![(-18, 24), (-6, 24), (6, 24), (18, 24)]);
    }

    #[test]
    fn demo_names_the_builtin_map() {
        assert_eq!(scenario_map_name(DEMO_SCENARIO).unwrap(), BUILTIN_MAP_NAME);
        assert_eq!(builtin_map().name(), BUILTIN_MAP_NAME);
    }

    #[test]
    fn biome_is_read_but_not_hashed() {
        use crate::map::Biome;
        let load = |toml: &str| Map::load(toml, BUILTIN_MAP_HEIGHT, BUILTIN_MAP_TERRAIN);
        let without: String = BUILTIN_MAP_TOML
            .lines()
            .filter(|l| !l.starts_with("biome"))
            .map(|l| format!("{l}\n"))
            .collect();
        let base = load(&without).unwrap();
        assert_eq!(base.biome(), Biome::Forest);
        assert_eq!(builtin_map().biome(), Biome::Forest);
        for biome in Biome::ALL {
            let toml = without.replacen(
                "cell_size_mm",
                &format!("biome = \"{}\"\ncell_size_mm", biome.name()),
                1,
            );
            let map = load(&toml).unwrap();
            assert_eq!(map.biome(), biome);
            assert_eq!(map.hash(), base.hash());
        }
        let bad = without.replacen("cell_size_mm", "biome = \"jungle\"\ncell_size_mm", 1);
        assert!(load(&bad).is_err());
    }

    /// Prompt 122: the look on top of the biome is checked and kept, but
    /// like the biome not hashed.
    #[test]
    fn look_is_read_but_not_hashed() {
        use crate::map::Look;
        let load = |toml: &str| Map::load(toml, BUILTIN_MAP_HEIGHT, BUILTIN_MAP_TERRAIN);
        let base = load(BUILTIN_MAP_TOML).unwrap();
        assert_eq!(base.look(), Look::Plain);
        assert_eq!(builtin_map().look(), Look::Plain);
        let vivid = BUILTIN_MAP_TOML.replacen("cell_size_mm", "look = \"vivid\"\ncell_size_mm", 1);
        let map = load(&vivid).unwrap();
        assert_eq!(map.look(), Look::Vivid);
        assert_eq!(map.hash(), base.hash());
        let bad = BUILTIN_MAP_TOML.replacen("cell_size_mm", "look = \"neon\"\ncell_size_mm", 1);
        assert!(load(&bad).is_err());
    }

    /// Prompt 247: the tags (purpose of a map) are checked and kept, but
    /// like the biome not hashed; a map without tags gets the default.
    #[test]
    fn tags_are_read_but_not_hashed() {
        use crate::map::{MapHeader, MapTag};
        let load = |toml: &str| Map::load(toml, BUILTIN_MAP_HEIGHT, BUILTIN_MAP_TERRAIN);
        let without: String = BUILTIN_MAP_TOML
            .lines()
            .filter(|l| !l.starts_with("tags"))
            .map(|l| format!("{l}\n"))
            .collect();
        let base = load(&without).unwrap();
        assert!(!base.has_tags());
        assert_eq!(base.tags(), MapTag::DEFAULT);
        assert_eq!(
            builtin_map().tags(),
            [MapTag::Mission, MapTag::Learning],
            "data/maps/test_small/map.toml"
        );
        assert!(builtin_map().has_tags());
        let with = |tags: &str| {
            without.replacen("cell_size_mm", &format!("tags = {tags}\ncell_size_mm"), 1)
        };
        let map = load(&with("[\"demo\", \"test\"]")).unwrap();
        assert_eq!(map.tags(), [MapTag::Demo, MapTag::Test]);
        assert_eq!(map.hash(), base.hash());
        assert_eq!(
            MapHeader::parse(&with("[\"multiplayer\", \"demo\"]"))
                .unwrap()
                .tags,
            [MapTag::Multiplayer, MapTag::Demo]
        );
        assert_eq!(MapHeader::parse(&without).unwrap().tags, MapTag::DEFAULT);
        for bad in ["[\"campaign\"]", "[]", "[\"demo\", \"demo\"]", "\"demo\""] {
            assert!(load(&with(bad)).is_err(), "{bad}");
            assert!(MapHeader::parse(&with(bad)).is_err(), "{bad}");
        }
        for tag in MapTag::ALL {
            assert_eq!(MapTag::from_name(tag.name()), Some(tag));
            let line = MapTag::toml_line(&[tag]);
            assert_eq!(
                load(&with(line.trim_start_matches("tags = ")))
                    .unwrap()
                    .tags(),
                [tag]
            );
        }
    }

    /// Prompt 124: prepared field works and craters are read and part of
    /// the map hash; puddles and the water of craters are not; the tables
    /// written back read the same.
    #[test]
    fn prepared_ground_is_read_and_hashed() {
        let load = |toml: &str| Map::load(toml, BUILTIN_MAP_HEIGHT, BUILTIN_MAP_TERRAIN);
        let base = load(BUILTIN_MAP_TOML).unwrap();
        assert!(!base.prepared().has_ground());
        let puddles = format!("{BUILTIN_MAP_TOML}\n[[puddle]]\nradius_m = 3\nat_m = [[0, 0]]\n");
        assert_eq!(load(&puddles).unwrap().hash(), base.hash());
        let tables = "\n[[field_work]]\nkind = \"trench\"\npoints_m = [[-20, 0], [20, 0]]\n\
                      \n[[crater]]\ncaliber_mm = 105\nwater = true\nat_m = [[5, 30], [9, 33]]\n";
        let map = load(&format!("{BUILTIN_MAP_TOML}{tables}")).unwrap();
        assert_ne!(map.hash(), base.hash());
        assert_eq!(map.prepared().works.len(), 1);
        assert_eq!(map.prepared().craters.len(), 2);
        let dry = tables.replace("water = true", "water = false");
        assert_eq!(
            load(&format!("{BUILTIN_MAP_TOML}{dry}")).unwrap().hash(),
            map.hash()
        );
        let again = load(&format!("{BUILTIN_MAP_TOML}{}", map.prepared().to_toml())).unwrap();
        assert_eq!(again.prepared(), map.prepared());
        assert_eq!(again.hash(), map.hash());
        let bad =
            format!("{BUILTIN_MAP_TOML}\n[[field_work]]\nkind = \"trench\"\npoints_m = [[0, 0]]\n");
        assert!(load(&bad).is_err());
    }

    #[test]
    fn builtin_map_has_objects_but_keeps_the_demo_area_open() {
        use crate::path::{PathGrid, SizeClass};
        let map = builtin_map();
        assert!(map.objects().len() > 500, "{} objects", map.objects().len());
        let config = demo_config();
        let grid = PathGrid::new(&map, &config.terrain, &config.unit_types);
        let open = |p: Vec2| grid.passable_at(SizeClass::Large, p);
        // Spawns, the scripted command area of the demo (the meadow), the
        // hill top of the self-test and the demo reel.
        assert!(config.spawns.iter().all(|s| open(s.position)));
        for (x, y) in [(40, -10), (-80, 40), (70, -30), (0, 0)] {
            assert!(open(Vec2::from_meters(x, y)), "({x}, {y})");
        }
        assert!(open(map.marker("hill_top").unwrap()));
    }

    #[test]
    fn groups_stand_at_the_start_positions_of_the_map() {
        let catalog = Catalog::builtin().unwrap();
        let scale = Scale::builtin().unwrap();
        let terrain = TerrainRules::builtin().unwrap();
        let moved = BUILTIN_MAP_TOML
            .replacen("position_m = [0, 30]", "position_m = [-100, 150]", 1)
            .replacen("position_m = [0, -30]", "position_m = [120, -30]", 1);
        let map = Map::load(&moved, BUILTIN_MAP_HEIGHT, BUILTIN_MAP_TERRAIN).unwrap();
        let config = parse_scenario(DEMO_SCENARIO, &catalog, &scale, &terrain, &map).unwrap();
        let demo = demo_config();
        // Every group moves by its player's start shift: (0, 30) -> (-100, 150)
        // and (0, -30) -> (120, -30).
        for (spawn, original) in config.spawns.iter().zip(&demo.spawns) {
            let offset = if spawn.owner == PlayerId(0) {
                Vec2::from_meters(-100, 120)
            } else {
                Vec2::from_meters(120, 0)
            };
            assert_eq!(spawn.position, original.position + offset);
        }
        // The built-in map's starts equal the scenario's centers.
        let same = parse_scenario(DEMO_SCENARIO, &catalog, &scale, &terrain, &builtin_map());
        assert_eq!(same.unwrap().spawns, demo.spawns);
    }

    #[test]
    fn rejects_unknown_fields_and_units() {
        let catalog = Catalog::builtin().unwrap();
        let scale = Scale::builtin().unwrap();
        let terrain = TerrainRules::builtin().unwrap();
        let map = builtin_map();
        let parse = |text: &str| parse_scenario(text, &catalog, &scale, &terrain, &map);
        let bad_field = "map = \"test_small\"\n[[group]]\nowner = 0\nunit = \"de_pz4_h\"\ncount = 1\ncolumns = 1\n\
                         spacing_m = 1\ncenter_m = [0, 0]\ncolour = 1\n";
        assert!(parse(bad_field).is_err());
        let bad_unit = DEMO_SCENARIO.replace("de_pz4_h", "de_nope");
        assert!(parse(&bad_unit).is_err());
        assert!(parse(&DEMO_SCENARIO.replace("map = ", "# map = ")).is_err());
    }

    #[test]
    fn script_only_commands_own_units() {
        let config = demo_config();
        let mut script = CommandScript::new(7, PlayerId(1), &config);
        let mut issued = 0;
        for tick in 0..2000 {
            for command in script.commands_for_tick(tick) {
                issued += 1;
                let units = command.units();
                assert!(
                    units
                        .iter()
                        .all(|u| (8..16).contains(&u.0) || (18..20).contains(&u.0)),
                    "{units:?}"
                );
            }
        }
        assert_eq!(issued, 2000 / 40 - 1);
    }
}

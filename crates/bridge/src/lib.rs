//! Thin GDExtension that hosts the simulation inside Godot.
//!
//! This is the only place where simulation values are converted to and from
//! floating point. Godot never decides anything game-relevant: it sends
//! commands in and draws snapshots that come out.

use godot::classes::{INode, Node};
use godot::prelude::*;
use net::{
    LocalTransport, LockstepConfig, LockstepSession, NetError, Replay, ReplayRecorder, Transport,
    recommended_input_delay,
};
use sim::scenario::{DEMO_SCENARIO, SKIRMISH_SCENARIO, builtin_map, parse_scenario_with_factions};
use sim::{
    Catalog, Command, Fixed, Map, PlayerId, RouteView, Scale, Sim, SimConfig, Snapshot,
    TerrainRules, Vec2,
};
use std::path::Path;
use std::sync::Arc;

mod ai_funcs;
mod air_funcs;
mod artillery_funcs;
mod audio_funcs;
mod boat_funcs;
mod care_funcs;
mod catalog_funcs;
mod combat_funcs;
mod crater_funcs;
mod crew_funcs;
mod crossing_funcs;
mod destruction_funcs;
mod economy_funcs;
mod experience_funcs;
mod feedback_funcs;
mod fire_funcs;
mod helpers;
mod hud_funcs;
mod infantry_funcs;
mod knockdown_funcs;
mod lan;
mod language_funcs;
mod map_editor;
mod match_funcs;
mod mission_funcs;
mod move_funcs;
mod object_funcs;
mod objects;
mod orders_funcs;
mod positions_funcs;
mod preview_funcs;
mod replay_funcs;
mod save_funcs;
mod stats_funcs;
mod steam_lobby;
mod strike_funcs;
mod supply_funcs;
mod tactics_funcs;
mod team_funcs;
mod terrain_layers;
mod transport_funcs;
mod unit_stats_funcs;
mod vehicle_funcs;
mod vision_funcs;
mod water;
mod water_funcs;
mod weather_funcs;
mod works_funcs;

pub(crate) use helpers::{fixed_to_f32, ground_to_godot, meters_to_millimeters, to_unit_ids};
pub use lan::LanLobby;
pub use replay_funcs::ReplayPlayer;
pub use steam_lobby::SteamLobby;

#[allow(unsafe_code)]
mod gdext_entry {
    use godot::prelude::*;

    struct MudAndSteel;

    #[gdextension]
    unsafe impl ExtensionLibrary for MudAndSteel {
        fn on_stage_init(stage: InitStage) {
            if stage == InitStage::Scene {
                // Warm `net::snapshot::rules_hash()` on a background thread so
                // opening the load/replay screen never hitches the main thread
                // (prompt 212).
                let _ = std::thread::Builder::new()
                    .name("rules-hash-warmup".into())
                    .spawn(|| {
                        let _ = net::snapshot::rules_hash();
                    });
            }
        }
    }
}

/// Upper bound of ticks per rendered frame. Prevents a death spiral after a
/// long hitch; the simulation then runs slower than real time instead.
const MAX_TICKS_PER_FRAME: u32 = 5;

/// The player controlled on this machine. With `SimHost.ai_opponent` set,
/// the other players are computer players hosted in the same session
/// (prompt 024, `ai_funcs.rs`).
const LOCAL_PLAYER: PlayerId = PlayerId(0);

/// Hash exchange interval of the lockstep session. Single player has nobody
/// to compare with, but uses the same protocol.
const HASH_INTERVAL: u64 = 20;

/// The input delay of networked games is re-evaluated every this many ticks.
const DELAY_CHECK_INTERVAL: u64 = 20;

/// Checks in a row that must recommend a smaller input delay before it drops.
const LOWER_DELAY_VOTES: u32 = 3;

/// Rays longer than this (meters) do not hit the ground in `ray_pick`.
const MAX_PICK_DISTANCE: f32 = 20_000.0;

/// A running match: simulation plus lockstep session and replay recorder.
struct Game {
    sim: Sim,
    /// The map as loaded, for replays (craters change the simulation's
    /// map during the match, prompt 021; read that one through `map()`).
    loaded_map: Arc<Map>,
    /// Highest point of the map in meters, for ray picking.
    map_top: f32,
    config: SimConfig,
    session: LockstepSession,
    /// `LocalTransport` in single player, a `net::lobby::LobbyNode` over
    /// ENet (LAN) or Steam (online).
    transport: Box<dyn Transport>,
    /// More than one human player: the match runs over the network.
    networked: bool,
    player_count: usize,
    recorder: ReplayRecorder,
    /// Why the match stopped (lost connection, desync); the last state stays
    /// visible and the replay can still be saved.
    halted: Option<String>,
    /// Whether the last frame had to wait for remote command frames.
    waiting: bool,
    /// Consecutive delay checks that recommended a smaller input delay.
    lower_delay_votes: u32,
    /// Largest delay recommended during those checks.
    lower_delay_to: u32,
    /// Presentation-only height offsets in meters (`debug_dent`, for terrain
    /// tests; real craters come from the simulation, prompt 021). Empty
    /// until first used.
    display_offsets: Vec<f32>,
    /// Object-derived rasters for decoration, built on first use.
    deco: std::cell::OnceCell<objects::DecoRasters>,
    /// Water surfaces (prompt 014), built on first use.
    water: std::cell::OnceCell<water::WaterField>,
    /// Computer players hosted in the session (prompt 024).
    ais: Vec<ai::Ai>,
    /// Reused snapshot scratch buffer for AI views (prompt 209).
    ai_snapshot: Snapshot,
    /// A replay playing instead of a match (prompt 038, `replay_funcs`).
    playback: Option<replay_funcs::Playback>,
    /// Pings of the local player and its allies since the last
    /// `take_pings` (prompt 037, `team_funcs`).
    pings: Vec<(PlayerId, Vec2)>,
    /// Post-match statistics (prompt 045, `stats_funcs`).
    stats: sim::stats::MatchStats,
}

impl Game {
    /// The map of the match as the simulation has it now (craters change
    /// it, prompt 021). The simulation copies the loaded map once on the
    /// first crater (copy-on-write); never keep a clone of this `Arc`, or
    /// every crater would copy it again.
    fn map(&self) -> &Arc<Map> {
        self.sim.map()
    }

    fn grid(&self) -> terrain_layers::Grid<'_> {
        terrain_layers::Grid {
            samples: self.map().samples(),
            cell_m: self.map().cell_size_mm() as f32 / 1000.0,
            heights_mm: self.map().heights_mm(),
            ids: self.map().terrain_ids(),
            offsets: &self.display_offsets,
        }
    }
}

impl Game {
    /// Runs one round of the lockstep protocol. Returns whether a tick was
    /// simulated (always true with a single local player). `pending` is only
    /// consumed when a local frame is due, so commands given while waiting
    /// for remote frames are not lost.
    fn step(&mut self, pending: &mut Vec<Command>) -> Result<bool, NetError> {
        if self.playback.is_some() {
            pending.clear();
            return Ok(replay_funcs::step_playback(self));
        }
        // A loop, because a raised input delay asks for several frames; the
        // first one carries the commands.
        while self.session.needs_local_input() {
            self.session
                .submit_local(std::mem::take(pending), &mut self.transport)?;
            ai_funcs::submit(self)?;
        }
        self.session.receive(&mut self.transport)?;
        let Some(commands) = self.session.next_commands() else {
            return Ok(false);
        };
        self.recorder.record(&commands);
        team_funcs::collect_pings(self, &commands);
        self.sim.step(&commands);
        self.stats.observe(&self.sim);
        self.session.record_hash_with(
            self.sim.tick(),
            || self.sim.state_hash(),
            &mut self.transport,
        )?;
        if self.sim.tick().is_multiple_of(DELAY_CHECK_INTERVAL) {
            self.adapt_input_delay();
        }
        Ok(true)
    }

    /// Follows the measured round trip: raises the input delay at once,
    /// lowers it only after several checks in a row (no flapping), then to
    /// the largest value recommended during those checks.
    fn adapt_input_delay(&mut self) {
        let Some((rtt, variance)) = self.transport.round_trip_ms() else {
            return;
        };
        let recommended = recommended_input_delay(rtt, variance, self.config.tick_hz);
        let current = self.session.input_delay();
        if recommended > current {
            self.session.set_input_delay(recommended);
            self.lower_delay_votes = 0;
        } else if recommended < current {
            self.lower_delay_votes += 1;
            self.lower_delay_to = self.lower_delay_to.max(recommended);
            if self.lower_delay_votes >= LOWER_DELAY_VOTES {
                self.session.set_input_delay(self.lower_delay_to);
                self.lower_delay_votes = 0;
                self.lower_delay_to = 0;
            }
        } else {
            self.lower_delay_votes = 0;
            self.lower_delay_to = 0;
        }
    }

    /// Stops the match with `reason`. A desync already found wins: the peer
    /// that found it first disconnects right after, so the disconnect often
    /// arrives together with the hash report that shows the desync.
    fn halt(&mut self, reason: String) {
        let reason = match self.session.desync() {
            Some(d) => format!(
                "desync at tick {}: player {} computed a different state",
                d.tick, d.player.0
            ),
            None => reason,
        };
        if self.halted.is_none() {
            godot_warn!("match stopped: {reason}");
            self.halted = Some(reason);
        }
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        // Tell LAN peers right away instead of letting them time out.
        self.transport.close();
    }
}

/// Runs the simulation at a fixed tick rate and provides snapshots for drawing.
///
/// All input goes through a `net::LockstepSession`, exactly like in
/// multiplayer: commands are scheduled `input_delay` ticks ahead.
///
/// Positions use Godot coordinates: sim `(x, y)` at ground height `h`
/// becomes `(x, h, y)`.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct SimHost {
    /// Ticks between issuing a command and its execution. Read by `start`.
    #[export]
    input_delay: u32,
    game: Option<Game>,
    tick_hz: u32,
    /// Commands collected since the last tick; submitted with the next one.
    pending: Vec<Command>,
    /// Real time not yet consumed by ticks, in seconds.
    accumulator: f64,
    previous: Snapshot,
    current: Snapshot,
    /// Start every unit of the demo with hold fire (self-test). Read by
    /// `start`, `start_on_map`, `start_match`.
    #[export]
    hold_fire_at_start: bool,
    /// Difficulty of the computer opponent (`passive`, `easy`, `normal`,
    /// `hard`; empty: none, the enemy issues no commands). Read by `start`,
    /// `start_on_map`, `start_match`; not used for LAN matches (prompt 024).
    #[export]
    ai_opponent: GString,
    /// Combat events of the ticks since the last `take_combat_events`.
    combat_events: Vec<(u64, sim::CombatEvent)>,
    /// Object stage events since the last `take_object_events` (prompt 020).
    object_events: Vec<(u64, sim::ObjectEvent)>,
    /// Crater events since the last `take_crater_events` (prompt 021).
    crater_events: Vec<(u64, sim::CraterEvent)>,
    /// Air events since the last `take_air_events` (prompt 033).
    air_events: Vec<(u64, sim::AirEvent)>,
    /// Crossing events since the last `take_crossing_events` (prompt 055).
    crossing_events: Vec<(u64, sim::CrossingEvent)>,
    /// Strike events since the last `take_strike_events` (prompt 054).
    strike_events: Vec<(u64, sim::StrikeEvent)>,
    /// Movement events since the last `take_move_events`, and the units
    /// stuck since (prompt 173).
    move_events: Vec<(u64, sim::MoveEvent)>,
    /// Prompt 151: own units whose target a fallen bridge cut off (tick,
    /// unit, the bridge), handed out with the movement events.
    route_cuts: Vec<(u64, sim::UnitId, sim::Vec2)>,
    stuck_units: std::collections::BTreeSet<u32>,
    /// The local player's dropped orders since the last
    /// `take_order_events` (prompt 175).
    order_events: Vec<sim::OrderEvent>,
    /// Debug: draw everything without fog (prompt 018, presentation only).
    reveal_all: bool,
    /// The fog overlay's fading mask (prompt 098, presentation only).
    fog_fade: vision_funcs::FogFade,
    /// Time of the last `process` (ticks, AI, snapshots) in microseconds
    /// and the ticks it ran, for benchmarks (prompt 016).
    process_usec: i64,
    process_ticks: i64,
    /// Scenario of `start_match` (prompt 023): `"battle"` (the demo armies,
    /// default) or `"base"` (base building, `data/scenarios/skirmish.toml`).
    #[export]
    mode: GString,
    /// Start layout of single-player matches (prompt 182): "" /
    /// `standard`, `random` (from the seed) or a variant name.
    #[export]
    variant: GString,
    /// Game time per real time (1 = normal). Only the number of ticks per
    /// frame changes, so a match plays the same at any speed (self-tests).
    #[export]
    speed: f64,
    /// Weather of the next single-player start (prompt 040): `clear`,
    /// `overcast`, `rain`, `snow`, `fog`; empty: the map's default.
    #[export]
    weather: GString,
    /// Time of day of the next single-player start: `morning`, `day`,
    /// `evening`, `night`; empty: the map's default.
    #[export]
    daytime: GString,
    /// Computer players of the next single-player start with their
    /// difficulty (prompt 037, `start_slots`); empty: `ai_opponent` for
    /// every other player.
    computers: Vec<(PlayerId, ai::Difficulty)>,
    /// Why the last `load_game` / `start_replay` failed (prompt 038).
    load_error: String,
    /// Settings saved with the loaded game (prompt 038).
    loaded_settings: Vec<(String, String)>,
    /// Tick and state hash right after `load_game` (prompt 038).
    loaded_state: Option<(u64, u64)>,
    base: Base<Node>,
}

#[godot_api]
impl INode for SimHost {
    fn init(base: Base<Node>) -> Self {
        Self {
            input_delay: 1,
            game: None,
            tick_hz: SimConfig::DEFAULT_TICK_HZ,
            pending: Vec::new(),
            accumulator: 0.0,
            previous: Snapshot::default(),
            current: Snapshot::default(),
            hold_fire_at_start: false,
            ai_opponent: GString::new(),
            combat_events: Vec::new(),
            object_events: Vec::new(),
            crater_events: Vec::new(),
            air_events: Vec::new(),
            crossing_events: Vec::new(),
            strike_events: Vec::new(),
            move_events: Vec::new(),
            route_cuts: Vec::new(),
            stuck_units: std::collections::BTreeSet::new(),
            order_events: Vec::new(),
            reveal_all: false,
            fog_fade: vision_funcs::FogFade::default(),
            process_usec: 0,
            process_ticks: 0,
            mode: GString::new(),
            variant: GString::new(),
            speed: 1.0,
            weather: GString::new(),
            daytime: GString::new(),
            computers: Vec::new(),
            load_error: String::new(),
            loaded_settings: Vec::new(),
            loaded_state: None,
            base,
        }
    }

    fn process(&mut self, delta: f64) {
        let began = std::time::Instant::now();
        let ticks = self.run_ticks(delta);
        self.process_ticks = i64::from(ticks);
        self.process_usec = i64::try_from(began.elapsed().as_micros()).unwrap_or(i64::MAX);
    }
}

impl SimHost {
    /// The body of `process`: runs the ticks due after `delta` seconds and
    /// returns how many ran.
    fn run_ticks(&mut self, delta: f64) -> u32 {
        let Some(game) = self.game.as_mut() else {
            return 0;
        };
        if game.halted.is_some() {
            return 0;
        }
        let tick_seconds = 1.0 / f64::from(self.tick_hz);
        self.accumulator += delta * self.speed.clamp(0.0, 20.0);
        let max_ticks = if game.playback.is_some() {
            replay_funcs::MAX_REPLAY_TICKS_PER_FRAME
        } else {
            MAX_TICKS_PER_FRAME
        };
        let mut ticks = 0;
        // Only the last two ticks of a frame are drawn (interpolated):
        // snapshots of the ticks before them would be thrown away (prompt
        // 016). Events are collected from every tick.
        let due = ((self.accumulator / tick_seconds) as u32).min(max_ticks);
        game.waiting = false;
        while self.accumulator >= tick_seconds {
            if ticks == max_ticks {
                self.accumulator = 0.0;
                break;
            }
            match game.step(&mut self.pending) {
                Ok(true) => {}
                Ok(false) => {
                    game.waiting = true;
                    break;
                }
                Err(e) => {
                    game.halt(format!("lockstep failed: {e}"));
                    break;
                }
            }
            if ticks + 2 >= due {
                std::mem::swap(&mut self.previous, &mut self.current);
                vision_funcs::snapshot_into(
                    &game.sim,
                    game.session.local_player(),
                    self.reveal_all,
                    &mut self.current,
                );
            }
            combat_funcs::collect_events(&mut self.combat_events, &game.sim);
            destruction_funcs::collect_events(&mut self.object_events, &game.sim);
            crater_funcs::collect_events(&mut self.crater_events, &game.sim);
            air_funcs::collect_events(&mut self.air_events, &game.sim);
            crossing_funcs::collect_events(&mut self.crossing_events, &game.sim);
            strike_funcs::collect_events(&mut self.strike_events, &game.sim);
            move_funcs::collect_events(&mut self.move_events, &mut self.stuck_units, &game.sim);
            move_funcs::collect_route_cuts(
                &mut self.route_cuts,
                &game.sim,
                game.session.local_player(),
            );
            feedback_funcs::collect_events(
                &mut self.order_events,
                &game.sim,
                Some(game.session.local_player()),
            );
            self.accumulator -= tick_seconds;
            ticks += 1;
        }
        if self.current.tick != game.sim.tick() {
            // The loop stopped early (waiting for a peer) before the ticks
            // that take snapshots.
            std::mem::swap(&mut self.previous, &mut self.current);
            vision_funcs::snapshot_into(
                &game.sim,
                game.session.local_player(),
                self.reveal_all,
                &mut self.current,
            );
        }
        if ticks == 0 && game.networked && game.halted.is_none() {
            // Keep the connection serviced between ticks.
            if let Err(e) = game.session.receive(&mut game.transport) {
                game.halt(format!("lockstep failed: {e}"));
            }
        }
        if let Some(d) = game.session.desync() {
            game.halt(format!(
                "desync at tick {}: player {} computed a different state",
                d.tick, d.player.0
            ));
        }
        ticks
    }
}

#[godot_api]
impl SimHost {
    /// Microseconds the last frame spent in the simulation (ticks, computer
    /// players, snapshots), for benchmarks (prompt 016).
    #[func]
    fn process_usec(&self) -> i64 {
        self.process_usec
    }

    /// Ticks simulated in the last frame.
    #[func]
    fn process_ticks(&self) -> i64 {
        self.process_ticks
    }

    /// The start layouts of the map in `map_dir` (absolute, "" = the
    /// built-in map), prompt 182: dictionaries with `name`, `title` and
    /// `starts` (number of start positions), the standard layout first.
    #[func]
    fn map_variants(map_dir: GString) -> VarArray {
        let dir = map_dir.to_string();
        let header = if dir.is_empty() {
            let map = builtin_map();
            Ok(sim::MapHeader {
                name: map.name().to_owned(),
                starts: map.starts().to_vec(),
                variants: map.variants().to_vec(),
                tags: map.tags().to_vec(),
            })
        } else {
            load_map_toml_only(Path::new(&dir))
        };
        let mut out = VarArray::new();
        let Ok(header) = header else {
            return out;
        };
        let standard = vdict! {
            "name" => sim::map::STANDARD_VARIANT,
            "title" => "",
            "starts" => header.starts.len() as i64,
        };
        out.push(&standard.to_variant());
        for v in &header.variants {
            let d = vdict! {
                "name" => v.name.as_str(),
                "title" => v.title.as_str(),
                "starts" => v.starts.len() as i64,
            };
            out.push(&d.to_variant());
        }
        out
    }

    /// The variant this match was started in ("" for the standard layout).
    #[func]
    fn match_variant(&self) -> GString {
        self.game
            .as_ref()
            .and_then(|g| g.sim.config_variant())
            .map(GString::from)
            .unwrap_or_default()
    }

    /// Starts the demo scenario (two players, eight tanks each) on the
    /// built-in map `test_small` with the local player in slot 0. Returns
    /// `false` (and logs an error) if the data is invalid.
    #[func]
    fn start(&mut self, seed: i64) -> bool {
        self.start_with(seed, builtin_map(), &[])
    }

    /// Like `start`, but on the map in the folder `map_dir` (absolute path
    /// of a `data/maps/<name>/` folder).
    #[func]
    fn start_on_map(&mut self, seed: i64, map_dir: GString) -> bool {
        match load_map_dir(Path::new(&map_dir.to_string())) {
            Ok(map) => self.start_with(seed, Arc::new(map), &[]),
            Err(e) => {
                godot_error!("{e}");
                false
            }
        }
    }

    /// Starts the demo scenario on `map`; `factions` replaces the units of
    /// the listed players by those of their faction (prompt 027).
    fn start_with(&mut self, seed: i64, map: Arc<Map>, factions: &[(PlayerId, &str)]) -> bool {
        let scenario = if self.mode == "base" {
            SKIRMISH_SCENARIO
        } else {
            DEMO_SCENARIO
        };
        let variant = self.variant.to_string();
        let built = sim::scenario::build_in_variant(&map, &variant, seed.cast_unsigned(), |m| {
            scenario_config(scenario, m, factions)
        });
        let config = match built {
            Ok(config) => config,
            Err(e) => {
                godot_error!("{e}");
                return false;
            }
        };
        self.start_config(seed, map, config)
    }

    /// Starts a single-player match of `config` on `map`.
    fn start_config(&mut self, seed: i64, map: Arc<Map>, mut config: SimConfig) -> bool {
        weather_funcs::apply_choice(self, &mut config);
        if self.hold_fire_at_start {
            for spawn in &mut config.spawns {
                spawn.fire_mode = sim::FireMode::HoldFire;
            }
        }
        // The seed is a bit pattern; reinterpreting the sign is intended.
        let seed = seed.cast_unsigned();
        let sim = match Sim::new(&config, map.clone(), seed) {
            Ok(sim) => sim,
            Err(e) => {
                godot_error!("cannot start simulation: {e}");
                return false;
            }
        };
        let lockstep = LockstepConfig {
            players: ai_funcs::session_players(self, &config, LOCAL_PLAYER),
            input_delay: self.input_delay,
            hash_interval: HASH_INTERVAL,
        };
        self.install(
            sim,
            map,
            config,
            seed,
            LOCAL_PLAYER,
            &lockstep,
            Box::new(LocalTransport),
        );
        ai_funcs::attach(self, seed)
    }

    /// Starts the LAN match that `lobby` (state "started") prepared: the
    /// host's seed and config, the map loaded locally (built-in, or from
    /// `maps_dir/<name>/`). Returns false (and logs why) on failure.
    #[func]
    fn start_lan(&mut self, mut lobby: Gd<LanLobby>, maps_dir: GString) -> bool {
        match lobby.bind_mut().take_started() {
            Ok(node) => self.start_networked(node, &maps_dir.to_string()),
            Err(e) => {
                godot_error!("cannot start the LAN match: {e}");
                false
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn install(
        &mut self,
        sim: Sim,
        map: Arc<Map>,
        config: SimConfig,
        seed: u64,
        local: PlayerId,
        lockstep: &LockstepConfig,
        transport: Box<dyn Transport>,
    ) {
        let session = LockstepSession::new(local, lockstep);
        let players = lockstep.players.clone();
        self.tick_hz = config.tick_hz;
        self.current = vision_funcs::snapshot(&sim, local, self.reveal_all);
        self.previous = self.current.clone();
        self.pending.clear();
        self.combat_events.clear();
        self.object_events.clear();
        self.crater_events.clear();
        self.air_events.clear();
        self.crossing_events.clear();
        self.strike_events.clear();
        self.move_events.clear();
        self.route_cuts.clear();
        self.stuck_units.clear();
        self.order_events.clear();
        self.accumulator = 0.0;
        let mut stats = sim::stats::MatchStats::new(&config);
        stats.observe(&sim);
        self.game = Some(Game {
            stats,
            recorder: ReplayRecorder::new(seed, config.clone(), &players),
            display_offsets: Vec::new(),
            deco: std::cell::OnceCell::new(),
            water: std::cell::OnceCell::new(),
            ais: Vec::new(),
            ai_snapshot: Snapshot::default(),
            playback: None,
            pings: Vec::new(),
            sim,
            map_top: map
                .heights_mm()
                .iter()
                .max()
                .map_or(0.0, |&h| h as f32 / 1000.0),
            loaded_map: map,
            config,
            session,
            transport,
            networked: players.len() > 1,
            player_count: players.len(),
            halted: None,
            waiting: false,
            lower_delay_votes: 0,
            lower_delay_to: 0,
        });
    }

    /// Whether the match runs over the network (LAN).
    #[func]
    fn is_networked(&self) -> bool {
        self.game.as_ref().is_some_and(|g| g.networked)
    }

    /// State of the lockstep match: `state` ("none", "running", "waiting"
    /// for remote frames, "halted"), `message` (why it halted),
    /// `desync` (bool), `players`, `input_delay`, `rtt_ms` (-1 if unknown)
    /// and `verified_tick` (last tick whose hashes all peers confirmed).
    #[func]
    fn net_status(&self) -> VarDictionary {
        let Some(game) = &self.game else {
            return vdict! { "state" => "none" };
        };
        let state = if game.halted.is_some() {
            "halted"
        } else if game.waiting {
            "waiting"
        } else {
            "running"
        };
        let rtt = game
            .transport
            .round_trip_ms()
            .map_or(-1, |(rtt, _)| i64::from(rtt));
        vdict! {
            "state" => state,
            "message" => game.halted.clone().unwrap_or_default(),
            "desync" => game.session.desync().is_some(),
            "players" => i64::try_from(game.player_count).unwrap_or(0),
            "input_delay" => i64::from(game.session.input_delay()),
            "rtt_ms" => rtt,
            "verified_tick" => i64::try_from(game.session.verified_tick()).unwrap_or(i64::MAX),
        }
    }

    /// Name of the loaded map ("" before `start`).
    #[func]
    fn map_name(&self) -> GString {
        self.game
            .as_ref()
            .map_or_else(GString::new, |g| GString::from(g.map().name()))
    }

    /// Biome of the loaded map from `map.toml` (`forest`, `desert`,
    /// `winter`; "" before `start`). Presentation only: lighting, ground
    /// colors, camouflage palettes and environment looks follow it.
    #[func]
    fn map_biome(&self) -> GString {
        self.game
            .as_ref()
            .map_or_else(GString::new, |g| GString::from(g.map().biome().name()))
    }

    /// Look of the loaded map on top of its biome (prompt 122, `map.toml`
    /// `look`): "" for the plain biome, `vivid`. Presentation only.
    #[func]
    fn map_look(&self) -> GString {
        self.game
            .as_ref()
            .map_or_else(GString::new, |g| GString::from(g.map().look().name()))
    }

    /// Width (x) and depth (z) of the map in meters. The map is centered on
    /// the origin. Zero before `start`.
    #[func]
    fn map_size(&self) -> Vector2 {
        self.game.as_ref().map_or(Vector2::ZERO, |g| {
            let size = g.map().size();
            Vector2::new(fixed_to_f32(size.x), fixed_to_f32(size.y))
        })
    }

    /// Ground height at `(x, z)` in meters, exactly as the simulation
    /// computes it (input quantized to millimeters).
    #[func]
    fn height_at(&self, x: f32, z: f32) -> f32 {
        let (Some(game), Some(x), Some(z)) = (
            self.game.as_ref(),
            meters_to_millimeters(x),
            meters_to_millimeters(z),
        ) else {
            return 0.0;
        };
        fixed_to_f32(game.map().height_at(Vec2::from_millimeters(x, z)))
    }

    /// Number of samples per axis of `height_grid(stride)` and
    /// `terrain_grid(stride)`.
    #[func]
    fn grid_samples(&self, stride: i64) -> Vector2i {
        self.game.as_ref().map_or(Vector2i::ZERO, |g| {
            let (sx, sy) = g.map().samples();
            let stride = clamp_stride(stride);
            let count = |n: u32| i32::try_from((n - 1).div_ceil(stride) + 1).unwrap_or(0);
            Vector2i::new(count(sx), count(sy))
        })
    }

    /// Heights in meters of every `stride`-th sample, row by row (z), the
    /// last row and column always included. Sample spacing is `stride`
    /// cells; the map's cell size is `cell_size()`.
    #[func]
    fn height_grid(&self, stride: i64) -> PackedFloat32Array {
        self.game
            .as_ref()
            .map_or_else(PackedFloat32Array::new, |g| {
                grid_indices(g.map(), clamp_stride(stride))
                    .map(|(i, j)| g.map().sample_height_mm(i, j) as f32 / 1000.0)
                    .collect()
            })
    }

    /// Terrain ids of the same samples as `height_grid(stride)`.
    #[func]
    fn terrain_grid(&self, stride: i64) -> PackedByteArray {
        self.game.as_ref().map_or_else(PackedByteArray::new, |g| {
            let (sx, _) = g.map().samples();
            let ids = g.map().terrain_ids();
            grid_indices(g.map(), clamp_stride(stride))
                .map(|(i, j)| ids[j as usize * sx as usize + i as usize])
                .collect()
        })
    }

    /// Number of map samples of terrain id `id` (presentation, prompt 073:
    /// whether a map has tall grass at all).
    #[func]
    fn terrain_count(&self, id: i64) -> i64 {
        self.game.as_ref().map_or(0, |g| {
            g.map()
                .terrain_ids()
                .iter()
                .filter(|&&t| i64::from(t) == id)
                .count() as i64
        })
    }

    /// Terrain id at `(x, z)` (nearest sample, like the simulation).
    #[func]
    fn terrain_at(&self, x: f32, z: f32) -> i64 {
        // Not rounded to millimeters (prompt 174): a unit a fraction of a
        // millimeter before the border of two samples is on the sample the
        // simulation sees it on.
        let (Some(game), Some(x), Some(z)) = (
            self.game.as_ref(),
            Fixed::checked_from_num(x),
            Fixed::checked_from_num(z),
        ) else {
            return -1;
        };
        i64::from(game.map().terrain_at(Vec2::new(x, z)))
    }

    /// Speed of a terrain type in percent of its basis speed (-1 if unknown).
    #[func]
    fn terrain_speed_pct(&self, id: i64) -> i64 {
        self.terrain_type(id).map_or(-1, |t| i64::from(t.speed_pct))
    }

    /// Whether units use their road speed (instead of cross-country) on a
    /// terrain type.
    #[func]
    fn terrain_uses_road(&self, id: i64) -> bool {
        self.terrain_type(id)
            .is_some_and(|t| t.speed == sim::terrain::SpeedBasis::Road)
    }

    /// Distance between neighboring samples in meters.
    #[func]
    fn cell_size(&self) -> f32 {
        self.game
            .as_ref()
            .map_or(0.0, |g| g.map().cell_size_mm() as f32 / 1000.0)
    }

    /// Debug color of every terrain type, indexed by terrain id.
    #[func]
    fn terrain_colors(&self) -> PackedColorArray {
        self.game.as_ref().map_or_else(PackedColorArray::new, |g| {
            g.config
                .terrain
                .types
                .iter()
                .map(|t| {
                    let [_, r, g, b] = t.debug_color.to_be_bytes();
                    Color::from_rgba8(r, g, b, 255)
                })
                .collect()
        })
    }

    /// Ground point (with height) of a marker from `map.toml`, e.g.
    /// "hill_top", or null if the map has no such marker.
    #[func]
    fn map_marker(&self, name: GString) -> Variant {
        self.game
            .as_ref()
            .and_then(|g| {
                let p = g.map().marker(&name.to_string())?;
                Some(ground_to_godot(p, g.map().height_at(p)).to_variant())
            })
            .unwrap_or_default()
    }

    /// First point where the ray from `origin` along `direction` hits the
    /// height field, or null if it misses (sky, beyond 20 km).
    ///
    /// Presentation only (floats): marches along the ray in steps that grow
    /// with the distance, then refines the hit by bisection. Outside the map
    /// the edge heights continue, like in the simulation.
    #[func]
    fn ray_pick(&self, origin: Vector3, direction: Vector3) -> Variant {
        let Some(game) = &self.game else {
            return Variant::nil();
        };
        ray_pick(game.map(), game.map_top, origin, direction)
            .map_or_else(Variant::nil, |p| p.to_variant())
    }

    /// Rasters of the terrain renderer for the samples `i0..i0+w`,
    /// `j0..j0+h` (clipped to the map), row by row: `rect` (Rect2i, the
    /// clipped rectangle), `height` (PackedFloat32Array, meters), `normal`
    /// (RG8), `splat0`/`splat1` (RGBA8 weights of terrain ids 0..=3 and
    /// 4..=7), `track` (RGBA8 track direction and mask) and `field` (RGBA8
    /// field masks and row direction, prompt 088). Format:
    /// `terrain_layers.rs`. Empty dictionary if nothing is left.
    #[func]
    fn terrain_layers(&self, i0: i64, j0: i64, w: i64, h: i64) -> VarDictionary {
        let mut out = VarDictionary::new();
        let Some(game) = &self.game else {
            return out;
        };
        let grid = game.grid();
        let Some(rect) = grid.clip(i0, j0, w, h) else {
            return out;
        };
        let layers = grid.layers(rect);
        let to_i32 = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
        out.set(
            "rect",
            Rect2i::new(
                Vector2i::new(to_i32(rect.i0), to_i32(rect.j0)),
                Vector2i::new(to_i32(rect.w), to_i32(rect.h)),
            ),
        );
        out.set(
            "height",
            &PackedFloat32Array::from(layers.heights.as_slice()),
        );
        out.set("normal", &PackedByteArray::from(layers.normals.as_slice()));
        out.set("splat0", &PackedByteArray::from(layers.splat0.as_slice()));
        out.set("splat1", &PackedByteArray::from(layers.splat1.as_slice()));
        out.set("track", &PackedByteArray::from(layers.track.as_slice()));
        out.set("field", &PackedByteArray::from(layers.field.as_slice()));
        out
    }

    /// Lowest (x) and highest (y) displayed height of every terrain chunk of
    /// `cells` x `cells` cells, chunks along x first.
    #[func]
    fn terrain_chunk_ranges(&self, cells: i64) -> PackedVector2Array {
        self.game
            .as_ref()
            .map_or_else(PackedVector2Array::new, |g| {
                let cells = u32::try_from(cells.clamp(1, 4096)).unwrap_or(1);
                g.grid()
                    .chunk_ranges(cells)
                    .into_iter()
                    .map(|(lo, hi)| Vector2::new(lo, hi))
                    .collect()
            })
    }

    /// Presses a test crater (radius and depth in meters) into the displayed
    /// terrain at `(x, z)` and returns the changed rectangle of samples (empty
    /// if outside). Presentation only (terrain tests and benchmarks): the
    /// simulation, unit heights and mouse picking keep their heights. Real
    /// craters: `debug_crater` (prompt 021).
    #[func]
    fn debug_dent(&mut self, x: f32, z: f32, radius: f32, depth: f32) -> Rect2i {
        let Some(game) = self.game.as_mut() else {
            return Rect2i::default();
        };
        let samples = game.map().samples();
        if game.display_offsets.is_empty() {
            game.display_offsets = vec![0.0; samples.0 as usize * samples.1 as usize];
        }
        let size = game.map().size();
        let cell = game.map().cell_size_mm() as f32 / 1000.0;
        let center = (
            (x + fixed_to_f32(size.x) / 2.0) / cell,
            (z + fixed_to_f32(size.y) / 2.0) / cell,
        );
        let rect = terrain_layers::dent(
            samples,
            &mut game.display_offsets,
            center,
            radius / cell,
            depth,
        );
        rect.map_or_else(Rect2i::default, |r| {
            let to_i32 = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
            Rect2i::new(
                Vector2i::new(to_i32(r.i0), to_i32(r.j0)),
                Vector2i::new(to_i32(r.w), to_i32(r.h)),
            )
        })
    }

    fn terrain_type(&self, id: i64) -> Option<&sim::terrain::TerrainType> {
        let game = self.game.as_ref()?;
        game.config.terrain.types.get(usize::try_from(id).ok()?)
    }

    /// Id of the player controlled on this machine.
    #[func]
    fn local_player(&self) -> i64 {
        let local = self
            .game
            .as_ref()
            .map_or(LOCAL_PLAYER, |g| g.session.local_player());
        i64::from(local.0)
    }

    /// Queues a move of the given units to a formation around the ground
    /// point `(x, z)` in meters. The target is quantized to millimeters before
    /// it enters the simulation. Units of other players are ignored by the
    /// simulation.
    #[func]
    fn move_units(&mut self, unit_ids: PackedInt64Array, x: f32, z: f32) {
        let (Some(x_mm), Some(z_mm)) = (meters_to_millimeters(x), meters_to_millimeters(z)) else {
            godot_warn!("move_units ignored: invalid target ({x}, {z})");
            return;
        };
        let units = to_unit_ids(&unit_ids);
        if units.is_empty() {
            return;
        }
        self.pending.push(Command::MoveTo {
            units,
            target: Vec2::from_millimeters(x_mm, z_mm),
        });
    }

    /// Queues a stop of the given units.
    #[func]
    fn stop_units(&mut self, unit_ids: PackedInt64Array) {
        let units = to_unit_ids(&unit_ids);
        if !units.is_empty() {
            self.pending.push(Command::Stop { units });
        }
    }

    /// Orders infantry squads among `unit_ids` to retreat toward their own
    /// headquarters or rear (prompt 234).
    #[func]
    fn retreat_units(&mut self, unit_ids: PackedInt64Array) {
        let units = to_unit_ids(&unit_ids);
        if !units.is_empty() {
            self.pending.push(Command::Retreat { units });
        }
    }

    #[func]
    fn tick_rate(&self) -> i64 {
        i64::from(self.tick_hz)
    }

    /// Number of simulated ticks.
    #[func]
    fn current_tick(&self) -> i64 {
        i64::try_from(self.current.tick).unwrap_or(i64::MAX)
    }

    /// State hash as hex string, for debugging and desync reports.
    #[func]
    fn state_hash(&self) -> GString {
        let hash = self
            .game
            .as_ref()
            .map(|game| format!("{:#018x}", game.sim.state_hash()))
            .unwrap_or_default();
        GString::from(hash.as_str())
    }

    /// Unit ids of the latest snapshot. All per-unit arrays use this order.
    #[func]
    fn unit_ids(&self) -> PackedInt64Array {
        self.current
            .units
            .iter()
            .map(|u| i64::from(u.id.0))
            .collect()
    }

    /// Owning player of every unit.
    #[func]
    fn unit_owners(&self) -> PackedInt32Array {
        self.current
            .units
            .iter()
            .map(|u| i32::from(u.owner.0))
            .collect()
    }

    /// Unit type index of every unit; equal values mean the same type.
    #[func]
    fn unit_types(&self) -> PackedInt32Array {
        self.current
            .units
            .iter()
            .map(|u| i32::try_from(u.unit_type).unwrap_or(-1))
            .collect()
    }

    /// Catalog id of every unit's type (e.g. `de_pz4_h`), for picking models.
    #[func]
    fn unit_type_ids(&self) -> PackedStringArray {
        let Some(game) = &self.game else {
            return PackedStringArray::new();
        };
        self.current
            .units
            .iter()
            .map(|u| {
                let name = usize::try_from(u.unit_type)
                    .ok()
                    .and_then(|i| game.config.unit_types.get(i))
                    .map_or("", |t| t.name.as_str());
                GString::from(name)
            })
            .collect()
    }

    /// Larger of length and width of every unit, in meters; for infantry
    /// squads the width of their formation (prompt 022).
    #[func]
    fn unit_footprints(&self) -> PackedFloat32Array {
        self.current
            .units
            .iter()
            .map(|u| fixed_to_f32(u.spread))
            .collect()
    }

    /// Whether every unit is moving (has a target).
    #[func]
    fn unit_moving(&self) -> PackedByteArray {
        self.current
            .units
            .iter()
            .map(|u| u8::from(u.target.is_some()))
            .collect()
    }

    /// Whether every unit is idle (prompt 101: no move, waypoint, attack,
    /// target of its own, indirect fire, attack-move, secured area or
    /// engineer job; not riding or towed). Same order as `unit_ids`.
    #[func]
    fn unit_idle(&self) -> PackedByteArray {
        let Some(game) = &self.game else {
            return PackedByteArray::new();
        };
        self.current
            .units
            .iter()
            .map(|u| u8::from(game.sim.unit_idle(u.id)))
            .collect()
    }

    /// Unit positions of the latest snapshot.
    #[func]
    fn current_positions(&self) -> PackedVector3Array {
        positions(&self.current)
    }

    /// Unit positions of the snapshot before the latest one, in the order
    /// of `unit_ids` (units can disappear between ticks; a unit that was not
    /// in the previous snapshot gets its current position).
    #[func]
    fn previous_positions(&self) -> PackedVector3Array {
        previous_unit_positions(&self.previous.units, &self.current.units)
            .into_iter()
            .collect()
    }

    /// How far real time has progressed from the previous towards the latest
    /// snapshot, in `0.0..=1.0`. Used to interpolate positions between ticks.
    #[func]
    fn interpolation_alpha(&self) -> f32 {
        let alpha = self.accumulator * f64::from(self.tick_hz);
        alpha.clamp(0.0, 1.0) as f32
    }

    // --- Pathfinding debug view (prompt 012) ---------------------------

    /// Number of path cells per axis (x, z). Zero before `start`.
    #[func]
    fn path_grid_size(&self) -> Vector2i {
        self.game.as_ref().map_or(Vector2i::ZERO, |g| {
            let (w, h) = g.sim.path_grid().size();
            Vector2i::new(i32::try_from(w).unwrap_or(0), i32::try_from(h).unwrap_or(0))
        })
    }

    /// Edge length of a path cell in meters.
    #[func]
    fn path_cell_size(&self) -> f32 {
        self.game
            .as_ref()
            .map_or(0.0, |g| fixed_to_f32(g.sim.path_grid().cell_size()))
    }

    /// Corner (smallest x, z) of path cell (0, 0) in meters.
    #[func]
    fn path_grid_origin(&self) -> Vector2 {
        self.game.as_ref().map_or(Vector2::ZERO, |g| {
            let o = g.sim.path_grid().origin();
            Vector2::new(fixed_to_f32(o.x), fixed_to_f32(o.y))
        })
    }

    /// The path cost grid of a unit type (index as in `unit_types()`) as
    /// RGBA8 pixels, one per cell, row by row (z): blocked cells red,
    /// cheap cells green, expensive ones yellow to purple. Empty if the
    /// type is unknown.
    #[func]
    fn path_cost_image(&self, unit_type: i64) -> PackedByteArray {
        let Some(game) = &self.game else {
            return PackedByteArray::new();
        };
        let grid = game.sim.path_grid();
        let Some(profile) = usize::try_from(unit_type)
            .ok()
            .filter(|&p| p < grid.profiles())
        else {
            return PackedByteArray::new();
        };
        let min = f32::from(sim::path::MIN_CELL_COST);
        grid.costs(profile)
            .iter()
            .flat_map(|&cost| {
                if cost == 0 {
                    return [200, 30, 30, 170];
                }
                // 0 at the cheapest cell, 1 at ten times its cost.
                let t = ((f32::from(cost) / min).log10()).clamp(0.0, 1.0);
                let color = if t < 0.5 {
                    let u = t * 2.0;
                    Color::from_rgb(0.2 + 0.8 * u, 0.85, 0.2 * (1.0 - u))
                } else {
                    let u = (t - 0.5) * 2.0;
                    Color::from_rgb(1.0 - 0.4 * u, 0.85 * (1.0 - u), 0.6 * u)
                };
                let alpha = (40.0 + 140.0 * t) as u8;
                [color.r8(), color.g8(), color.b8(), alpha]
            })
            .collect()
    }

    /// Remaining waypoints of all units with a route, in the order of
    /// `unit_ids()`, as ground points; `unit_path_counts()` says how many
    /// belong to each unit.
    #[func]
    fn unit_path_points(&self) -> PackedVector3Array {
        let Some(game) = &self.game else {
            return PackedVector3Array::new();
        };
        let mut points = PackedVector3Array::new();
        for unit in &self.current.units {
            if let Some(RouteView::Following(waypoints)) = game.sim.route_of(unit.id) {
                for &w in waypoints {
                    points.push(ground_to_godot(w, game.map().height_at(w)));
                }
            }
        }
        points
    }

    /// Number of waypoints per unit in `unit_path_points()`, in the order of
    /// `unit_ids()`; -1 for units whose path is still being planned.
    #[func]
    fn unit_path_counts(&self) -> PackedInt32Array {
        let Some(game) = &self.game else {
            return PackedInt32Array::new();
        };
        self.current
            .units
            .iter()
            .map(|u| match game.sim.route_of(u.id) {
                Some(RouteView::Following(w)) => i32::try_from(w.len()).unwrap_or(i32::MAX),
                Some(RouteView::Waiting) => -1,
                _ => 0,
            })
            .collect()
    }

    /// Path requests not finished yet.
    #[func]
    fn path_queue_len(&self) -> i64 {
        self.game.as_ref().map_or(0, |g| {
            i64::try_from(g.sim.path_queue_len()).unwrap_or(i64::MAX)
        })
    }

    /// The match so far as replay file contents (see `net::replay`).
    /// Empty if no match is running.
    #[func]
    fn replay_bytes(&self) -> PackedByteArray {
        self.game
            .as_ref()
            .map_or_else(PackedByteArray::new, |game| {
                PackedByteArray::from(game.recorder.finish(&game.sim).encode())
            })
    }

    /// Plays replay file contents headless. Returns an empty string if the
    /// end hash matches, otherwise the reason.
    #[func]
    fn verify_replay(&self, bytes: PackedByteArray) -> GString {
        // The replay names its map by content hash. The running match's map
        // is the usual case; the built-in map covers replays of the demo.
        let running = self.game.as_ref().map(|g| g.loaded_map.clone());
        let result = Replay::decode(bytes.as_slice())
            .and_then(|replay| {
                let map = running
                    .filter(|m| m.reference() == replay.config.map)
                    .unwrap_or_else(builtin_map);
                replay.verify(map)
            })
            .map_err(|e| e.to_string())
            .and_then(|report| {
                if report.matches() {
                    Ok(())
                } else {
                    Err(format!(
                        "end hash mismatch after {} ticks: expected {:#018x}, got {:#018x}",
                        report.ticks, report.expected_hash, report.actual_hash
                    ))
                }
            });
        GString::from(result.err().unwrap_or_default().as_str())
    }
}

/// Matches `current` units against `previous` in a single O(n + m) merge
/// (both slices are sorted ascending by `UnitId`), returning each unit's
/// previous position or its current position when it just appeared (prompt 209).
fn previous_unit_positions(
    previous: &[sim::UnitSnapshot],
    current: &[sim::UnitSnapshot],
) -> Vec<Vector3> {
    let mut out = Vec::with_capacity(current.len());
    let mut j = 0usize;
    for u in current {
        while j < previous.len() && previous[j].id < u.id {
            j += 1;
        }
        let before = if j < previous.len() && previous[j].id == u.id {
            &previous[j]
        } else {
            u
        };
        out.push(ground_to_godot(before.position, before.height));
    }
    out
}

/// `scenario` from the catalog, scale and terrain rules compiled into
/// `sim`, on `map`, with the units of the players in `factions` replaced by
/// those of their faction.
fn scenario_config(
    scenario: &str,
    map: &Map,
    factions: &[(PlayerId, &str)],
) -> Result<SimConfig, Box<dyn std::error::Error>> {
    let catalog = Catalog::builtin_ref().map_err(|e| e.clone())?;
    let scale = Scale::builtin_ref().map_err(|e| e.clone())?;
    let terrain = TerrainRules::builtin_ref().map_err(|e| e.clone())?;
    Ok(parse_scenario_with_factions(
        scenario, factions, catalog, scale, terrain, map,
    )?)
}

/// Metadata parsed from `dir/map.toml` without reading or decoding the PNGs
/// (prompt 209).
fn load_map_toml_only(dir: &Path) -> Result<sim::MapHeader, String> {
    let path = dir.join("map.toml");
    let toml = std::fs::read_to_string(&path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    sim::MapHeader::parse(&toml).map_err(|e| format!("{}: {e}", dir.display()))
}

/// Reads and decodes `dir/map.toml`, `dir/height.png`, `dir/terrain.png`
/// and, if present, `dir/objects.csv`.
fn load_map_dir(dir: &Path) -> Result<Map, String> {
    let read = |file: &str| {
        let path = dir.join(file);
        std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    };
    let toml = String::from_utf8(read("map.toml")?).map_err(|e| e.to_string())?;
    let mut map = Map::load(&toml, &read("height.png")?, &read("terrain.png")?)
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    if dir.join("objects.csv").exists() {
        let csv = String::from_utf8(read("objects.csv")?).map_err(|e| e.to_string())?;
        map.add_objects(&csv)
            .map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Ok(map)
}

fn clamp_stride(stride: i64) -> u32 {
    u32::try_from(stride.clamp(1, 1024)).unwrap_or(1)
}

/// Sample indices `(i, j)` of every `stride`-th sample per axis, row by row,
/// always including the last row and column.
fn grid_indices(map: &Map, stride: u32) -> impl Iterator<Item = (u32, u32)> {
    let (sx, sy) = map.samples();
    let axis =
        move |n: u32| (0..(n - 1).div_ceil(stride) + 1).map(move |k| (k * stride).min(n - 1));
    axis(sy).flat_map(move |j| axis(sx).map(move |i| (i, j)))
}

/// Bilinear height in float, for ray picking. Matches the simulation to
/// well below a millimeter, which is plenty for the mouse.
fn height_f32(map: &Map, x: f32, z: f32) -> f32 {
    let (sx, sy) = map.samples();
    let size = map.size();
    let cell = map.cell_size_mm() as f32 / 1000.0;
    let grid = |v: f32, half: f32, n: u32| ((v + half) / cell).clamp(0.0, (n - 1) as f32);
    let gx = grid(x, fixed_to_f32(size.x) / 2.0, sx);
    let gz = grid(z, fixed_to_f32(size.y) / 2.0, sy);
    let i = (gx as u32).min(sx - 2);
    let j = (gz as u32).min(sy - 2);
    let (fx, fz) = (gx - i as f32, gz - j as f32);
    let h = |i: u32, j: u32| map.sample_height_mm(i, j) as f32;
    let top = h(i, j) + (h(i + 1, j) - h(i, j)) * fx;
    let bottom = h(i, j + 1) + (h(i + 1, j + 1) - h(i, j + 1)) * fx;
    (top + (bottom - top) * fz) / 1000.0
}

fn ray_pick(map: &Map, top: f32, origin: Vector3, direction: Vector3) -> Option<Vector3> {
    let direction = direction.try_normalized()?;
    let above = |t: f32| {
        let p = origin + direction * t;
        p.y - height_f32(map, p.x, p.z)
    };
    // Skip the part of the ray above the highest point of the map.
    let mut t = 0.0;
    if origin.y > top {
        if direction.y >= 0.0 {
            return None;
        }
        t = (origin.y - top) / -direction.y;
    }
    if above(t) <= 0.0 {
        let p = origin + direction * t;
        return Some(Vector3::new(p.x, height_f32(map, p.x, p.z), p.z));
    }
    // March: steps of 0.5 m near the camera, growing to 20 m far away.
    let mut hit = None;
    while t < MAX_PICK_DISTANCE {
        let step = (0.5 + t * 0.01).min(20.0);
        if above(t + step) <= 0.0 {
            hit = Some((t, t + step));
            break;
        }
        t += step;
        let p = origin + direction * t;
        if p.y > top && direction.y >= 0.0 {
            return None;
        }
    }
    let (mut low, mut high) = hit?;
    for _ in 0..24 {
        let mid = 0.5 * (low + high);
        if above(mid) > 0.0 {
            low = mid;
        } else {
            high = mid;
        }
    }
    let p = origin + direction * high;
    Some(Vector3::new(p.x, height_f32(map, p.x, p.z), p.z))
}

fn positions(snapshot: &Snapshot) -> PackedVector3Array {
    snapshot
        .units
        .iter()
        .map(|u| ground_to_godot(u.position, u.height))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_at(id: u32, x: i32, z: i32) -> sim::UnitSnapshot {
        sim::UnitSnapshot {
            id: sim::UnitId(id),
            owner: PlayerId(0),
            unit_type: 0,
            position: Vec2::from_meters(x, z),
            height: Fixed::ZERO,
            target: None,
            facing: Vec2::new(Fixed::ONE, Fixed::ZERO),
            aim: Vec2::new(Fixed::ONE, Fixed::ZERO),
            hp: 100,
            max_hp: 100,
            fire_mode: sim::FireMode::FireAtWill,
            fire_limits: sim::FireLimits::default(),
            stance: None,
            garrison: None,
            changing_stance: false,
            spread: Fixed::ONE,
            carrier: None,
            passengers: 0,
            towing: None,
            loading: false,
            stock: sim::StockView::default(),
            experience: sim::ExperienceView::default(),
            alert: None,
        }
    }

    #[test]
    fn previous_positions_matches_by_id_when_lengths_equal() {
        // Unit 1 disappears into fog while unit 3 appears in the same tick:
        // both snapshots have length 2, so matching by index would teleport
        // unit 2 from unit 1's position and unit 3 from unit 2's position.
        let prev = [unit_at(1, 10, 0), unit_at(2, 20, 0)];
        let curr = [unit_at(2, 22, 0), unit_at(3, 50, 0)];
        let got = previous_unit_positions(&prev, &curr);
        assert_eq!(
            got,
            vec![Vector3::new(20.0, 0.0, 0.0), Vector3::new(50.0, 0.0, 0.0)]
        );
    }

    #[test]
    fn load_map_toml_only_reads_without_pngs() {
        let dir = std::env::temp_dir().join(format!(
            "mud_and_steel_map_header_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("map.toml"),
            r#"
name = "header_only"
cell_size_mm = 2000
samples = [65, 65]
height_base_mm = 0
height_step_mm = 10

[[start]]
player = 0
position_m = [-50, 0]

[[start]]
player = 1
position_m = [50, 0]

[[variant]]
name = "north_south"
title = "North vs South"

[[variant.start]]
player = 0
position_m = [0, -50]

[[variant.start]]
player = 1
position_m = [0, 50]
"#,
        )
        .unwrap();
        let header = load_map_toml_only(&dir).expect("header parses without PNGs");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(header.name, "header_only");
        assert_eq!(header.starts.len(), 2);
        assert_eq!(header.variants.len(), 1);
        assert_eq!(header.variants[0].name, "north_south");
        assert_eq!(header.variants[0].title, "North vs South");
        assert_eq!(header.variants[0].starts.len(), 2);
    }

    #[test]
    fn clamp_stride_bounds_extreme_values() {
        assert_eq!(clamp_stride(-5), 1);
        assert_eq!(clamp_stride(0), 1);
        assert_eq!(clamp_stride(1), 1);
        assert_eq!(clamp_stride(8), 8);
        assert_eq!(clamp_stride(5000), 1024);
    }

    #[test]
    fn grid_indices_always_includes_last_row_and_column() {
        let map = builtin_map();
        let (sx, sy) = map.samples();
        let indices: Vec<(u32, u32)> = grid_indices(&map, 7).collect();
        assert_eq!(indices.first(), Some(&(0, 0)));
        assert_eq!(indices.last(), Some(&(sx - 1, sy - 1)));
        let expected_x = (sx - 1).div_ceil(7) + 1;
        let expected_y = (sy - 1).div_ceil(7) + 1;
        assert_eq!(indices.len(), (expected_x * expected_y) as usize);
    }

    #[test]
    fn height_f32_matches_sim_height_at_within_one_millimeter() {
        let map = builtin_map();
        for &(x, z) in &[(0.0f32, 0.0f32), (-123.4, 87.6), (200.0, -150.25)] {
            let sim_h = fixed_to_f32(map.height_at(helpers::ground_point(x, z).unwrap()));
            let float_h = height_f32(&map, x, z);
            assert!(
                (sim_h - float_h).abs() < 0.002,
                "at ({x}, {z}): sim={sim_h}, float={float_h}"
            );
        }
    }

    #[test]
    fn ray_pick_hits_ground_and_misses_skyward_rays() {
        let map = builtin_map();
        let top = map
            .heights_mm()
            .iter()
            .max()
            .map_or(0.0, |&h| h as f32 / 1000.0);
        let hit = ray_pick(
            &map,
            top,
            Vector3::new(15.0, top + 50.0, -20.0),
            Vector3::new(0.0, -1.0, 0.0),
        )
        .expect("downward ray must hit ground");
        assert!((hit.x - 15.0).abs() < 1e-3);
        assert!((hit.z - (-20.0)).abs() < 1e-3);
        assert!((hit.y - height_f32(&map, 15.0, -20.0)).abs() < 1e-3);

        let miss = ray_pick(
            &map,
            top,
            Vector3::new(0.0, top + 10.0, 0.0),
            Vector3::new(0.0, 1.0, 0.0),
        );
        assert!(miss.is_none());
    }
}

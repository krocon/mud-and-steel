//! Headless runner: simulates the demo scenario without graphics.

mod ai_tournament;
mod balance;
mod bench;
mod catalog_doc;
mod crater_bench;
mod duel;
mod fire_bench;
mod infantry_bench;
mod lan;
mod map_reach;
mod map_sight;
mod mission_po;
mod path_bench;
mod salvo_bench;
mod save_bench;
mod scale_bench;
#[cfg(feature = "steam")]
mod steam;
mod stuck_audit;
mod vision_bench;

use mapgen::{
    gen_blocks, gen_borgo, gen_city, gen_land, gen_map, gen_sketch, gen_textures, gen_town,
    gen_village,
};

use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Directory of the map folders, relative to the repository root (where
/// `just` runs).
const MAPS_DIR: &str = "data/maps";

#[derive(Parser)]
#[command(version, about = "Mud and Steel headless simulation runner")]
struct Cli {
    #[command(subcommand)]
    command: CliCommand,
}

#[derive(Subcommand)]
enum CliCommand {
    /// Runs the scripted demo scenario and prints the final state hash.
    Run {
        /// Number of ticks to simulate.
        #[arg(long, default_value_t = 1000)]
        ticks: u64,
        /// Seed of the simulation and of the command script.
        #[arg(long, default_value_t = 42)]
        seed: u64,
        /// Also print the final position of every unit.
        #[arg(long)]
        verbose: bool,
        /// Write a replay of the run to this file.
        #[arg(long)]
        record: Option<std::path::PathBuf>,
    },
    /// Plays a replay headless and checks its end hash (exit code 1 on mismatch).
    Replay {
        /// Replay file (`.msreplay`).
        file: std::path::PathBuf,
    },
    /// Checks a saved game (prompt 038): restores its snapshot and
    /// re-simulates its replay from tick 0; both must agree.
    SaveCheck {
        /// Saved game (`.mssave`).
        file: std::path::PathBuf,
    },
    /// What loading costs (prompt 038): two computer players play a
    /// scenario, then the match is re-simulated from its replay and saved
    /// and restored as a snapshot; times and sizes.
    SaveBench {
        /// Scenario file; its map is loaded from data/maps/.
        #[arg(long, default_value = "data/scenarios/bench_large.toml")]
        scenario: PathBuf,
        #[arg(long, default_value_t = 6000)]
        ticks: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Difficulty of both computer players.
        #[arg(long, default_value = "hard")]
        ai: ai::Difficulty,
        /// Teams with shared vision as for `bench` (prompt 143).
        #[arg(long, default_value_t = 0)]
        teams: u8,
        /// Keep only this many units of the armies, as for `bench`.
        #[arg(long)]
        units: Option<usize>,
    },
    /// Generates a test map (height field, terrain) from a seed.
    GenMap {
        /// Map name, written into map.toml.
        #[arg(long)]
        name: String,
        /// Width and depth in meters (multiple of 4).
        #[arg(long, default_value_t = 500)]
        size_m: u32,
        /// Depth in meters (prompt 143): keeps only the middle of the
        /// square map, e.g. `--size-m 6000 --depth-m 4000`.
        #[arg(long)]
        depth_m: Option<u32>,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Climate look written into map.toml (presentation only).
        #[arg(long, default_value = "forest", value_parser = ["forest", "desert", "winter", "mediterranean"])]
        biome: String,
        /// Distance between the two starts in meters (120: both in the
        /// central meadow, as on the test maps).
        #[arg(long, default_value_t = gen_map::DEFAULT_START_DISTANCE_M)]
        start_distance_m: u32,
        /// Output folder (default: data/maps/<name>).
        #[arg(long)]
        out: Option<PathBuf>,
        /// Start positions for 2 to 12 players in two teams (prompt 037,
        /// prompt 143; odd numbers round up).
        #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(2..=12))]
        players: u8,
        /// Terrain profile (prompt 060): gentle (the test maps), hilly or
        /// mountains.
        #[arg(long, default_value = "gentle", value_parser = gen_map::Relief::NAMES)]
        relief: String,
        /// Paint tall grass over large parts of the meadows (prompt 073).
        #[arg(long)]
        tall_grass: bool,
        /// Place grown rock: ridges, outcrops and slab fields (prompt 074).
        #[arg(long)]
        rocks: bool,
    },
    /// Generates a landscape map of prompt 056: winter_village, farms or
    /// river_land (two or four players, supply points at real places).
    GenLand {
        /// winter_village, farms, river_land or all; ambush_meadow (prompt
        /// 082) only when named.
        #[arg(long, default_value = "all")]
        map: String,
        /// Seed (default: the one of the committed map).
        #[arg(long)]
        seed: Option<u64>,
        /// Output folder (default: data/maps/<map>).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Generates a map from a picture sketch (prompt 088):
    /// data/map_sketches/<name>.toml -> data/maps/<name>/.
    GenSketch {
        /// Sketch name; without one every map of `gen_sketch::ALL`.
        name: Option<String>,
        /// Output folder (default: data/maps/<name>).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Generates the desert village map (prompt 059): courtyard compounds,
    /// square with mosque and market, oasis, police post; two or four players.
    GenVillage {
        /// Map name, written into map.toml.
        #[arg(long, default_value = "desert_village")]
        name: String,
        #[arg(long, default_value_t = 59)]
        seed: u64,
        /// Output folder (default: data/maps/<name>).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Generates the Mediterranean village test map (prompt 120): church,
    /// town hall, row houses, yards, farmstead, terraced olive hill, pines,
    /// cypresses, macchia, vineyard; two players.
    GenBorgo {
        /// Map name, written into map.toml.
        #[arg(long, default_value = "med_village")]
        name: String,
        #[arg(long, default_value_t = 120)]
        seed: u64,
        /// Output folder (default: data/maps/<name>).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Generates the apartment block quarter (prompt 078): eleven blocks at
    /// three streets with courtyards, a small desert map to look at.
    GenBlocks {
        /// Map name, written into map.toml.
        #[arg(long, default_value = "city_blocks")]
        name: String,
        #[arg(long, default_value_t = 78)]
        seed: u64,
        /// Output folder (default: data/maps/<name>).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Generates the large city map (prompt 079): apartment block quarter
    /// around a square, suburb, open land; four starts in two teams.
    GenCity {
        /// Map name, written into map.toml.
        #[arg(long, default_value = "city_large")]
        name: String,
        #[arg(long, default_value_t = 79)]
        seed: u64,
        /// Climate look (presentation only); winter also sets snow as the
        /// default weather and paints snow drifts instead of mud.
        #[arg(long, default_value = "winter", value_parser = ["forest", "desert", "winter", "mediterranean"])]
        biome: String,
        /// Output folder (default: data/maps/<name>).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Generates the small-town map (prompt 041): market square, terraces,
    /// warehouses, farms, woods and supply dumps.
    GenTown {
        /// Map name, written into map.toml.
        #[arg(long, default_value = "town_small")]
        name: String,
        #[arg(long, default_value_t = 41)]
        seed: u64,
        /// Climate look written into map.toml (presentation only).
        #[arg(long, default_value = "forest", value_parser = ["forest", "desert", "winter", "mediterranean"])]
        biome: String,
        /// Output folder (default: data/maps/<name>).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Loads a map folder and reports load time, memory and height range.
    MapInfo {
        /// Map folder, e.g. data/maps/test_large.
        dir: PathBuf,
    },
    /// Validates a map folder like the map editor: loading, start
    /// positions, room for the units, paths between the starts (exit code 1
    /// on errors).
    MapCheck {
        /// Map folder, e.g. data/maps/test_small.
        dir: PathBuf,
    },
    /// Reachability of a map (prompt 081): shares of the land open to
    /// vehicles, to infantry only and to nobody, connected parts, and the
    /// part every start and marker lies in; optionally a picture (one pixel
    /// per 4 m path cell).
    MapReach {
        /// Map folder, e.g. data/maps/harbor_city.
        dir: PathBuf,
        /// Write the picture here (PNG).
        #[arg(long)]
        png: Option<PathBuf>,
    },
    /// Sight from the heights of a map (prompt 113): what an observer sees
    /// from every supply point and gun position (`height_*` markers) with
    /// the simulation's viewshed, and which gun positions towed guns of
    /// each start reach that look down into a valley towards the enemy;
    /// optionally a picture (one pixel per 8 m vision cell).
    MapSight {
        /// Map folder, e.g. data/maps/coastal_heights.
        dir: PathBuf,
        /// Write the picture here (PNG).
        #[arg(long)]
        png: Option<PathBuf>,
        /// Only these points' sight in the picture: name prefixes, comma
        /// separated (e.g. `battery_n1,supply_n_basin`).
        #[arg(long, value_delimiter = ',')]
        only: Vec<String>,
    },
    /// Benchmarks pathfinding: many units with simultaneous path requests.
    PathBench {
        /// Map folder, e.g. data/maps/test_large.
        #[arg(long, default_value = "data/maps/test_large")]
        map: PathBuf,
        #[arg(long, default_value_t = 200)]
        units: u32,
        /// Units per move order (1 = every unit gets its own path).
        #[arg(long, default_value_t = 1)]
        group: u32,
        /// Upper bound of simulated ticks.
        #[arg(long, default_value_t = 20 * 60 * 20)]
        ticks: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Targets lie within this distance of the map center per axis (m).
        #[arg(long, default_value_t = 1800)]
        range_m: i32,
    },
    /// Stuck units (prompt 173): groups of typical units drive across
    /// every map (over bridges, between starts and supply points), AI
    /// games add real matches; counts units that stall or stop short.
    StuckAudit {
        /// Only this map (folder name in data/maps/).
        #[arg(long)]
        map: Option<String>,
        /// Settings file.
        #[arg(long, default_value = "data/stuck_audit.toml")]
        settings: PathBuf,
        /// Write every case to this CSV file.
        #[arg(long)]
        csv: Option<PathBuf>,
        /// Without the AI games.
        #[arg(long)]
        no_ai: bool,
        /// Groups drive together (attack-move formation order, prompt 187)
        /// instead of the plain move.
        #[arg(long)]
        march: bool,
        /// Maps audited in parallel (default: available cores).
        #[arg(long)]
        jobs: Option<usize>,
    },
    /// Benchmarks craters (prompt 021): many craters in a short time among
    /// moving units of two players, time per tick.
    CraterBench {
        /// Map folder, e.g. data/maps/test_large.
        #[arg(long, default_value = "data/maps/test_large")]
        map: PathBuf,
        /// Units per player.
        #[arg(long, default_value_t = 100)]
        units: u32,
        #[arg(long, default_value_t = 100)]
        craters: u32,
        #[arg(long, default_value_t = 5)]
        per_tick: u32,
        /// Craters land within this distance of the map center per axis (m).
        #[arg(long, default_value_t = 200)]
        range_m: i32,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// A salvo into the densest wood of a map (prompt 085): ticks timed,
    /// trees felled and stripped.
    SalvoBench {
        #[arg(long, default_value = "data/maps/test_large")]
        map: PathBuf,
        /// Units per player.
        #[arg(long, default_value_t = 100)]
        units: u32,
        #[arg(long, default_value_t = 16)]
        rounds: u32,
        /// Caliber in mm × 10 (1320: BM-13 rocket, 1500: 15 cm).
        #[arg(long, default_value_t = 1320)]
        caliber: u32,
        #[arg(long, default_value_t = 35)]
        radius_m: i32,
        #[arg(long, default_value_t = 2)]
        per_tick: u32,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Fire on the town map (prompt 041): ticks timed without and with a
    /// burning wood, terrace and dumps.
    FireBench {
        /// Map folder.
        #[arg(long, default_value = "data/maps/town_small")]
        map: PathBuf,
        /// Units per player.
        #[arg(long, default_value_t = 40)]
        units: u32,
        #[arg(long, default_value_t = 6000)]
        ticks: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// AI tournaments over faction pairings, maps and modes with the match
    /// statistics (prompt 045): prints Markdown tables for docs/BALANCE.md.
    Balance {
        /// Maps in data/maps/ (default: every map).
        #[arg(long, value_delimiter = ',')]
        maps: Vec<String>,
        #[arg(long, value_delimiter = ',', default_value = "battle,base")]
        modes: Vec<String>,
        /// Faction pairings, e.g. `de-su,de-us,su-us` (mirrors: `de-de`).
        #[arg(long, value_delimiter = ',', default_value = "de-su,de-us,su-us")]
        pairs: Vec<String>,
        #[arg(long, default_value = "hard")]
        a: ai::Difficulty,
        #[arg(long, default_value = "hard")]
        b: ai::Difficulty,
        /// Games per row (half with each faction as player 0).
        #[arg(long, default_value_t = 10)]
        games: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Timeout of battle games (default 10 min).
        #[arg(long, default_value_t = 12_000)]
        battle_ticks: u64,
        /// Timeout of base games (default 20 min).
        #[arg(long, default_value_t = 24_000)]
        base_ticks: u64,
        #[arg(long)]
        jobs: Option<usize>,
        /// Also write the report to this file.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// One unit against another on flat open ground over distances and
    /// angles (prompt 045, docs/BALANCE.md): prints a Markdown table.
    Duel {
        /// Catalog id of unit A (stands at the given distance and angle).
        #[arg(long)]
        a: String,
        /// Catalog id of unit B (at the center, hull facing north).
        #[arg(long)]
        b: String,
        /// Distances in meters.
        #[arg(long, value_delimiter = ',', default_value = "100,200,300,400")]
        distances: Vec<u32>,
        /// Where A stands relative to B's hull, in degrees (0 front, 90
        /// side, 180 rear).
        #[arg(long, value_delimiter = ',', default_value = "0,45,90,180")]
        angles: Vec<u32>,
        #[arg(long, default_value_t = 20)]
        runs: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// A duel not decided after this many game seconds is undecided.
        #[arg(long, default_value_t = 120)]
        max_s: u64,
    },
    /// Computer players against each other over many seeds (prompt 024):
    /// sides alternate every game; prints the results and a hash over them.
    AiTournament {
        /// Difficulty of AI A (passive, easy, normal, hard).
        #[arg(long, default_value = "hard")]
        a: ai::Difficulty,
        /// Difficulty of AI B.
        #[arg(long, default_value = "passive")]
        b: ai::Difficulty,
        /// Every difficulty against every lower one instead of A vs B.
        #[arg(long)]
        matrix: bool,
        #[arg(long, default_value_t = 40)]
        games: u64,
        /// Seed of the first game; game i uses seed + i.
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Map name in data/maps/ (default: the built-in test_small; with
        /// `--teams 2v2` twin_meadow, with `3v3` test_large).
        #[arg(long)]
        map: Option<String>,
        /// Factions of player 0 and 1 (with teams: of team 0 and 1), e.g.
        /// `de,su` (default: the scenario's).
        #[arg(long, value_delimiter = ',')]
        factions: Vec<String>,
        /// Team games (prompt 037): `2v2` to `6v6` (prompt 143), or more
        /// teams as `<teams>x<size>`, e.g. `4x3` (four teams of three) or
        /// `3x4`; player p is on team p % teams. A plays every slot of the
        /// team of player 0 (even games) or 1 (odd games), B all the other
        /// teams. Allies share their vision.
        #[arg(long)]
        teams: Option<String>,
        /// `battle` (the demo armies) or `base` (base building, prompt 023).
        #[arg(long, default_value = "battle")]
        mode: String,
        /// A game not decided after this many ticks counts as a timeout.
        #[arg(long, default_value_t = 6000)]
        max_ticks: u64,
        /// Games played at the same time (default: all CPU cores).
        #[arg(long)]
        jobs: Option<usize>,
        /// Print every game.
        #[arg(long)]
        verbose: bool,
        /// Start variant of the map (prompt 182): `standard` or a
        /// `[[variant]]` name.
        #[arg(long, default_value = "")]
        variant: String,
        /// Print the living units every this many ticks (tuning, with
        /// `--games 1`).
        #[arg(long, default_value_t = 0)]
        trace: u64,
        /// Weather of every game (prompt 040); default: the map's.
        #[arg(long)]
        weather: Option<String>,
        /// Time of day of every game; default: the map's.
        #[arg(long)]
        daytime: Option<String>,
    },
    /// Very large maps and many players (prompt 143): loading, memory,
    /// the longest path per size class and after blown bridges, vision of
    /// every player with shared vision.
    ScaleBench {
        /// Map folder, e.g. data/maps/test_huge.
        #[arg(long, default_value = "data/maps/test_huge")]
        map: PathBuf,
        /// Players (the map needs a start for each).
        #[arg(long, default_value_t = 12)]
        players: u8,
        /// Teams: player p is on team p % teams (2: the map's teams).
        #[arg(long, default_value_t = 2)]
        teams: u8,
        /// Moving tanks per player in the vision part.
        #[arg(long, default_value_t = 40)]
        vision_units: u32,
        #[arg(long, default_value_t = 400)]
        vision_ticks: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Benchmarks vision (prompt 018): many moving units of two players.
    VisionBench {
        /// Map folder, e.g. data/maps/test_large.
        #[arg(long, default_value = "data/maps/test_large")]
        map: PathBuf,
        #[arg(long, default_value_t = 500)]
        units: u32,
        #[arg(long, default_value_t = 600)]
        ticks: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Benchmarks infantry (prompt 022): 504 soldiers of two players stand,
    /// march and fight on `test_small`.
    InfantryBench {
        #[arg(long, default_value_t = 1200)]
        ticks: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
    },
    /// Overall benchmark (prompt 016): two computer players play a large
    /// scenario; time per tick of the simulation, the AIs and the snapshot.
    Bench {
        /// Scenario file; its map is loaded from data/maps/.
        #[arg(long, default_value = "data/scenarios/bench_large.toml")]
        scenario: PathBuf,
        #[arg(long, default_value_t = 6000)]
        ticks: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Difficulty of both computer players.
        #[arg(long, default_value = "hard")]
        ai: ai::Difficulty,
        /// Tick windows reported separately.
        #[arg(long, default_value_t = 10)]
        windows: u64,
        /// Play-throughs; the minimum per tick filters out the noise of a
        /// busy machine.
        #[arg(long, default_value_t = 1)]
        runs: u32,
        /// Weather of the match (prompt 040): clear, overcast, rain, snow,
        /// fog; default: the map's.
        #[arg(long)]
        weather: Option<String>,
        /// Time of day: morning, day, evening, night; default: the map's.
        #[arg(long)]
        daytime: Option<String>,
        /// Teams with shared vision (prompt 143): 2 = the teams of the map's
        /// starts, more = player p on team p % N; 0 = every player alone.
        #[arg(long, default_value_t = 0)]
        teams: u8,
        /// Keep only this many units of the armies, an even share of every
        /// player's (prompt 143); the units at the starts stay.
        #[arg(long)]
        units: Option<usize>,
    },
    /// Generates the procedural ground textures of the terrain shader.
    GenTerrainTextures {
        /// Output folder.
        #[arg(long, default_value = "godot/assets/textures/terrain")]
        out: PathBuf,
        /// Pixels per layer tile (power of two).
        #[arg(long, default_value_t = 1024)]
        size: u32,
        #[arg(long, default_value_t = 1)]
        seed: u32,
        /// Also write a lit contact sheet of all layers to this PNG.
        #[arg(long)]
        preview: Option<PathBuf>,
    },
    /// Hosts a LAN game of the demo scenario and plays it headless
    /// (exit code 1 on desync).
    LanHost {
        /// Player name shown to searching clients.
        #[arg(long, default_value = "cli host")]
        name: String,
        #[arg(long, default_value_t = net::lan::DEFAULT_GAME_PORT)]
        port: u16,
        #[arg(long, default_value_t = net::lan::DEFAULT_DISCOVERY_PORT)]
        discovery_port: u16,
        /// Players including the host; the match starts when all joined.
        #[arg(long, default_value_t = 2)]
        players: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        /// Initial input delay in ticks (adapted to the round trip later).
        #[arg(long, default_value_t = 3)]
        input_delay: u32,
        #[command(flatten)]
        play: LanPlayArgs,
    },
    /// Joins a LAN game (by address or the first one found) and plays it
    /// headless (exit code 1 on desync).
    LanJoin {
        #[arg(long, default_value = "cli client")]
        name: String,
        /// Host address, e.g. 192.168.1.20:47810. Searched on the LAN if omitted.
        #[arg(long)]
        address: Option<std::net::SocketAddr>,
        #[arg(long, default_value_t = net::lan::DEFAULT_DISCOVERY_PORT)]
        discovery_port: u16,
        #[command(flatten)]
        play: LanPlayArgs,
    },
    /// Hosts an online game of the demo over Steam (needs a running Steam
    /// client) and plays it headless; prints the lobby code.
    #[cfg(feature = "steam")]
    SteamHost {
        /// Friends only instead of listed for everyone.
        #[arg(long)]
        friends_only: bool,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = 3)]
        input_delay: u32,
        #[command(flatten)]
        play: LanPlayArgs,
    },
    /// Joins an online game over Steam (by lobby code, or the first one
    /// listed) and plays it headless.
    #[cfg(feature = "steam")]
    SteamJoin {
        /// Lobby code shown by the host.
        #[arg(long)]
        code: Option<u64>,
        #[command(flatten)]
        play: LanPlayArgs,
    },
    /// Writes the translations of the mission texts (prompt 043):
    /// `data/maps/*/missions/<id>.<lang>.po`; `--check` only reports.
    MissionPo {
        #[arg(long)]
        check: bool,
    },
    /// Writes docs/UNIT_CATALOG.md (or the given path) from the built-in catalog.
    CatalogDoc {
        #[arg(default_value = catalog_doc::DOC_PATH)]
        out: std::path::PathBuf,
    },
    /// Prints the prices and production times of everything the economy
    /// sells (prompt 023, data/economy.toml) as a Markdown table.
    EconomyTable,
    /// Prints the game values of every catalog entry as JSON (prompt 065,
    /// `sim::unit_stats`): what the unit page and the game display.
    UnitStats,
    /// Validates catalog files (default: the built-in catalog) and prints all errors.
    CatalogCheck {
        /// Catalog TOML files, named `<faction>.toml`.
        files: Vec<std::path::PathBuf>,
    },
}

#[derive(clap::Args)]
struct LanPlayArgs {
    /// Number of ticks to play.
    #[arg(long, default_value_t = 600)]
    ticks: u64,
    /// Write a replay of the match to this file.
    #[arg(long)]
    record: Option<PathBuf>,
    /// Give up after this many seconds (lobby and match).
    #[arg(long, default_value_t = 60)]
    timeout_s: u64,
    /// Testing: apply an extra command locally at this tick to provoke a desync.
    #[arg(long, hide = true)]
    cheat_tick: Option<u64>,
}

impl LanPlayArgs {
    fn options(self) -> lan::MatchOptions {
        lan::MatchOptions {
            ticks: self.ticks,
            record: self.record,
            cheat_tick: self.cheat_tick,
            timeout: std::time::Duration::from_secs(self.timeout_s),
        }
    }
}

fn exit_with(result: Result<i32, String>) -> ! {
    match result {
        Ok(code) => std::process::exit(code),
        // 2, so that errors are told apart from a desync (1).
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2)
        }
    }
}

/// Stack of the thread that runs the command line.
const MAIN_STACK_BYTES: usize = 16 * 1024 * 1024;

/// Runs the command line on its own thread: unoptimized, clap's generated
/// code for the many subcommands needs almost 1 MB of stack in one frame,
/// which is all the main thread has on Windows.
fn main() {
    let thread = std::thread::Builder::new()
        .name("main".into())
        .stack_size(MAIN_STACK_BYTES)
        .spawn(run_cli)
        .expect("cannot start the main thread");
    if thread.join().is_err() {
        // The panic message is already printed; 101 is Rust's panic exit code.
        std::process::exit(101);
    }
}

fn run_cli() {
    match Cli::parse().command {
        CliCommand::MapCheck { dir } => exit_with(map_check(&dir)),
        CliCommand::LanHost {
            name,
            port,
            discovery_port,
            players,
            seed,
            input_delay,
            play,
        } => {
            let options = lan::HostOptions {
                name,
                port,
                discovery_port,
                players: players.max(2),
                seed,
                input_delay,
            };
            exit_with(lan::host(&options, &play.options()));
        }
        CliCommand::LanJoin {
            name,
            address,
            discovery_port,
            play,
        } => {
            let options = lan::JoinOptions {
                name,
                address,
                discovery_port,
            };
            exit_with(lan::join(&options, &play.options()));
        }
        #[cfg(feature = "steam")]
        CliCommand::SteamHost {
            friends_only,
            seed,
            input_delay,
            play,
        } => {
            let options = steam::HostOptions {
                public: !friends_only,
                seed,
                input_delay,
            };
            exit_with(steam::host(&options, &play.options()));
        }
        #[cfg(feature = "steam")]
        CliCommand::SteamJoin { code, play } => exit_with(steam::join(code, &play.options())),
        CliCommand::Run {
            ticks,
            seed,
            verbose,
            record,
        } => {
            let config = sim::scenario::demo_config();
            let mut recorder = net::ReplayRecorder::new(seed, config.clone(), &config.players());
            let sim = sim::scenario::run_demo_with(seed, ticks, |_, commands| {
                recorder.record(commands);
            });
            if let Some(path) = record {
                std::fs::write(&path, recorder.finish(&sim).encode())
                    .unwrap_or_else(|e| fail(&format!("cannot write {}: {e}", path.display())));
                println!("wrote {}", path.display());
            }
            if verbose {
                for unit in sim.snapshot().units {
                    println!(
                        "unit {} of player {} at ({}, {}) target {:?}",
                        unit.id.0,
                        unit.owner.0,
                        unit.position.x,
                        unit.position.y,
                        unit.target.map(|t| (t.x.to_string(), t.y.to_string()))
                    );
                }
            }
            println!(
                "seed={seed} ticks={} hash={:#018x}",
                sim.tick(),
                sim.state_hash()
            );
        }
        CliCommand::Replay { file } => replay(&file),
        CliCommand::SaveCheck { file } => save_check(&file),
        CliCommand::SaveBench {
            scenario,
            ticks,
            seed,
            ai,
            teams,
            units,
        } => {
            let (mut config, map) = bench_config(&scenario).unwrap_or_else(|e| fail(&e));
            set_teams(&mut config, &map, teams);
            if let Some(units) = units {
                thin_units(&mut config, &map, units);
            }
            let options = save_bench::Options { ticks, seed, ai };
            match save_bench::run(&config, map, &options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::GenMap {
            name,
            size_m,
            depth_m,
            seed,
            biome,
            start_distance_m,
            out,
            players,
            relief,
            tall_grass,
            rocks,
        } => {
            let out = out.unwrap_or_else(|| Path::new(MAPS_DIR).join(&name));
            let relief = gen_map::Relief::parse(&relief).unwrap_or_else(|e| fail(&e));
            let options = gen_map::Options {
                name: &name,
                size_m,
                depth_m,
                seed,
                players,
                biome: &biome,
                start_distance_m,
                out: &out,
                relief,
                tall_grass,
                rocks,
            };
            match gen_map::generate(&options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::GenLand { map, seed, out } => {
            let maps = if map == "all" {
                gen_land::LandMap::ALL.to_vec()
            } else {
                vec![gen_land::LandMap::parse(&map).unwrap_or_else(|e| fail(&e))]
            };
            for map in maps {
                let out = out
                    .clone()
                    .unwrap_or_else(|| Path::new(MAPS_DIR).join(map.name()));
                let options = gen_land::Options {
                    map,
                    seed: seed.unwrap_or(map.default_seed()),
                    out: &out,
                };
                match gen_land::generate(&options) {
                    Ok(report) => println!("{report}"),
                    Err(e) => fail(&e),
                }
            }
        }
        CliCommand::GenSketch { name, out } => {
            let names: Vec<String> = match name {
                Some(n) => vec![n],
                None => gen_sketch::ALL.iter().map(|n| (*n).to_string()).collect(),
            };
            for name in names {
                let out = out
                    .clone()
                    .unwrap_or_else(|| Path::new(MAPS_DIR).join(&name));
                let options = gen_sketch::Options {
                    name: &name,
                    sketches: Path::new(gen_sketch::SKETCH_DIR),
                    out: &out,
                };
                match gen_sketch::generate(&options) {
                    Ok(report) => println!("{report}"),
                    Err(e) => fail(&e),
                }
            }
        }
        CliCommand::GenVillage { name, seed, out } => {
            let out = out.unwrap_or_else(|| Path::new(MAPS_DIR).join(&name));
            let options = gen_village::Options {
                name: &name,
                seed,
                out: &out,
            };
            match gen_village::generate(&options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::GenBorgo { name, seed, out } => {
            let out = out.unwrap_or_else(|| Path::new(MAPS_DIR).join(&name));
            let options = gen_borgo::Options {
                name: &name,
                seed,
                out: &out,
            };
            match gen_borgo::generate(&options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::GenBlocks { name, seed, out } => {
            let out = out.unwrap_or_else(|| Path::new(MAPS_DIR).join(&name));
            let options = gen_blocks::Options {
                name: &name,
                seed,
                out: &out,
            };
            match gen_blocks::generate(&options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::GenCity {
            name,
            seed,
            biome,
            out,
        } => {
            let out = out.unwrap_or_else(|| Path::new(MAPS_DIR).join(&name));
            let options = gen_city::Options {
                name: &name,
                seed,
                biome: &biome,
                out: &out,
            };
            match gen_city::generate(&options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::GenTown {
            name,
            seed,
            biome,
            out,
        } => {
            let out = out.unwrap_or_else(|| Path::new(MAPS_DIR).join(&name));
            let options = gen_town::Options {
                name: &name,
                seed,
                biome: &biome,
                out: &out,
            };
            match gen_town::generate(&options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::MapInfo { dir } => map_info(&dir),
        CliCommand::MapReach { dir, png } => {
            let (map, grid) = load_map_dir(&dir)
                .and_then(|m| prepared_ground(m, &map_reach::TYPES))
                .unwrap_or_else(|e| fail(&e));
            match map_reach::run(&dir, &map, grid, png.as_deref()) {
                Ok(report) => print!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::MapSight { dir, png, only } => {
            let map = load_map_dir(&dir)
                .and_then(|m| prepared_ground(m, &map_reach::TYPES))
                .map(|(m, _)| m)
                .unwrap_or_else(|e| fail(&e));
            match map_sight::run(&map, png.as_deref(), &only) {
                Ok(report) => print!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::StuckAudit {
            map,
            settings,
            csv,
            no_ai,
            march,
            jobs,
        } => {
            let mut settings = stuck_audit::Settings::load(&settings).unwrap_or_else(|e| fail(&e));
            if no_ai {
                settings.ai.maps.clear();
            }
            settings.march = march;
            let names = map.map_or_else(all_maps, |m| vec![m]);
            let maps: Vec<(String, Arc<sim::Map>)> = names
                .into_iter()
                .map(|n| (n.clone(), find_map(&n)))
                .collect();
            let jobs = jobs.unwrap_or_else(|| {
                std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
            });
            let start = std::time::Instant::now();
            let results = stuck_audit::run(&settings, &maps, jobs).unwrap_or_else(|e| fail(&e));
            print!("{}", stuck_audit::report(&settings, &results));
            if let Some(path) = csv {
                if let Some(dir) = path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                std::fs::write(&path, stuck_audit::csv(&results))
                    .unwrap_or_else(|e| fail(&format!("cannot write {}: {e}", path.display())));
                println!("cases: {}", path.display());
            }
            println!("{:.1} s", start.elapsed().as_secs_f64());
        }
        CliCommand::PathBench {
            map,
            units,
            group,
            ticks,
            seed,
            range_m,
        } => {
            let map = Arc::new(load_map_dir(&map).unwrap_or_else(|e| fail(&e)));
            let options = path_bench::Options {
                units,
                group,
                ticks,
                seed,
                range_m,
            };
            match path_bench::run(map, &options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::CraterBench {
            map,
            units,
            craters,
            per_tick,
            range_m,
            seed,
        } => {
            let map = Arc::new(load_map_dir(&map).unwrap_or_else(|e| fail(&e)));
            let options = crater_bench::Options {
                units,
                craters,
                per_tick,
                range_m,
                seed,
            };
            match crater_bench::run(map, &options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::SalvoBench {
            map,
            units,
            rounds,
            caliber,
            radius_m,
            per_tick,
            seed,
        } => {
            let map = Arc::new(load_map_dir(&map).unwrap_or_else(|e| fail(&e)));
            let options = salvo_bench::Options {
                units,
                rounds,
                caliber_mm_x10: caliber,
                radius_m,
                per_tick,
                seed,
            };
            match salvo_bench::run(map, &options) {
                Ok(report) => print!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::FireBench {
            map,
            units,
            ticks,
            seed,
        } => {
            let map = Arc::new(load_map_dir(&map).unwrap_or_else(|e| fail(&e)));
            let options = fire_bench::Options { units, ticks, seed };
            match fire_bench::run(map, &options) {
                Ok(report) => print!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::Balance {
            maps,
            modes,
            pairs,
            a,
            b,
            games,
            seed,
            battle_ticks,
            base_ticks,
            jobs,
            out,
        } => {
            let maps = if maps.is_empty() { all_maps() } else { maps };
            let options = balance::BalanceOptions {
                maps,
                modes,
                pairs,
                a,
                b,
                games,
                seed,
                battle_ticks,
                base_ticks,
                jobs: jobs.unwrap_or_else(|| {
                    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
                }),
            };
            let start = std::time::Instant::now();
            let report = balance::run(&options);
            print!("{report}");
            println!("{:.1} s", start.elapsed().as_secs_f64());
            if let Some(path) = out {
                std::fs::write(&path, &report)
                    .unwrap_or_else(|e| fail(&format!("cannot write {}: {e}", path.display())));
            }
        }
        CliCommand::Duel {
            a,
            b,
            distances,
            angles,
            runs,
            seed,
            max_s,
        } => {
            let options = duel::Options {
                a,
                b,
                distances,
                angles,
                runs,
                seed,
                max_s,
            };
            match duel::run(&options) {
                Ok(cells) => print!("{}", duel::table(&options, &cells)),
                Err(e) => fail(&e),
            }
        }
        CliCommand::AiTournament {
            a,
            b,
            matrix,
            games,
            seed,
            map,
            factions,
            teams,
            mode,
            max_ticks,
            jobs,
            verbose,
            variant,
            trace,
            weather,
            daytime,
        } => {
            let (team_count, team_size) =
                parse_teams(teams.as_deref()).unwrap_or_else(|e| fail(&e));
            let players = team_count * team_size;
            let map = find_map(map.as_deref().unwrap_or(match players {
                0..=2 => sim::scenario::BUILTIN_MAP_NAME,
                3..=4 => "twin_meadow",
                5..=6 => "test_large",
                _ => "test_huge",
            }));
            let scenario = match mode.as_str() {
                "battle" => sim::scenario::DEMO_SCENARIO,
                "base" => sim::scenario::SKIRMISH_SCENARIO,
                other => fail(&format!("unknown mode '{other}' (battle, base)")),
            };
            let mut config = sim::scenario::build_in_variant(&map, &variant, seed, |m| {
                if players > 2 {
                    team_tournament_config(m, &factions, scenario, team_count, team_size)
                } else {
                    tournament_config(m, &factions, scenario)
                }
            })
            .unwrap_or_else(|e| fail(&e));
            set_weather(&mut config, weather.as_deref(), daytime.as_deref())
                .unwrap_or_else(|e| fail(&e));
            let options = ai_tournament::Options {
                games,
                seed,
                max_ticks,
                jobs: jobs.unwrap_or_else(|| {
                    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
                }),
                verbose,
                trace,
            };
            let start = std::time::Instant::now();
            if matrix {
                ai_tournament::matrix(&config, &map, &options);
            } else {
                let summary = ai_tournament::series(&config, &map, a, b, &options);
                ai_tournament::print_header();
                ai_tournament::print(&summary);
            }
            println!("{:.1} s", start.elapsed().as_secs_f64());
        }
        CliCommand::ScaleBench {
            map,
            players,
            teams,
            vision_units,
            vision_ticks,
            seed,
        } => {
            let options = scale_bench::Options {
                players,
                teams,
                vision_units,
                vision_ticks,
                seed,
            };
            match scale_bench::run(&map, &options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::VisionBench {
            map,
            units,
            ticks,
            seed,
        } => {
            let map = Arc::new(load_map_dir(&map).unwrap_or_else(|e| fail(&e)));
            let options = vision_bench::Options { units, ticks, seed };
            match vision_bench::run(map, &options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::Bench {
            scenario,
            ticks,
            seed,
            ai,
            windows,
            runs,
            weather,
            daytime,
            teams,
            units,
        } => {
            let (mut config, map) = bench_config(&scenario).unwrap_or_else(|e| fail(&e));
            set_weather(&mut config, weather.as_deref(), daytime.as_deref())
                .unwrap_or_else(|e| fail(&e));
            set_teams(&mut config, &map, teams);
            if let Some(units) = units {
                thin_units(&mut config, &map, units);
            }
            let options = bench::Options {
                ticks,
                seed,
                ai,
                windows,
                runs,
            };
            match bench::run(&config, map, &options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::InfantryBench { ticks, seed } => {
            match infantry_bench::run(&infantry_bench::Options { ticks, seed }) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::GenTerrainTextures {
            out,
            size,
            seed,
            preview,
        } => {
            let options = gen_textures::Options {
                out: &out,
                size,
                seed,
                preview: preview.as_deref(),
            };
            match gen_textures::generate(&options) {
                Ok(report) => println!("{report}"),
                Err(e) => fail(&e),
            }
        }
        CliCommand::CatalogCheck { files } => catalog_check(&files),
        CliCommand::EconomyTable => economy_table(),
        CliCommand::UnitStats => {
            let rules = sim::unit_stats::StatRules::builtin().unwrap_or_else(|e| fail(&e));
            print!("{}", sim::unit_stats::document(&rules).to_json());
        }
        CliCommand::MissionPo { check } => {
            let problems = mission_po::run(
                std::path::Path::new("data/maps"),
                std::path::Path::new("data/campaigns"),
                check,
            );
            for p in &problems {
                eprintln!("{p}");
            }
            if !problems.is_empty() {
                std::process::exit(1);
            }
            println!("mission texts: translations complete");
        }
        CliCommand::CatalogDoc { out } => {
            let catalog = sim::Catalog::builtin().unwrap_or_else(|e| fail(&e.to_string()));
            std::fs::write(&out, catalog_doc::render(&catalog))
                .unwrap_or_else(|e| fail(&format!("cannot write {}: {e}", out.display())));
            println!("wrote {}", out.display());
        }
    }
}

/// `cli economy-table`.
fn economy_table() {
    let rules = sim::EconomyRules::builtin().unwrap_or_else(|e| fail(&e.to_string()));
    let catalog = sim::Catalog::builtin().unwrap_or_else(|e| fail(&e.to_string()));
    let scale = sim::Scale::builtin().unwrap_or_else(|e| fail(&e.to_string()));
    println!("| Built in | Id | Fuel | Ammunition | Manpower | Time (s) |");
    println!("|---|---|---|---|---|---|");
    let row = |place: &str, id: &str, cost: sim::Cost| {
        let [f, a, m] = cost.resources;
        let ms = cost.time_ms;
        println!(
            "| {place} | `{id}` | {f} | {a} | {m} | {}.{} |",
            ms / 1000,
            ms % 1000 / 100
        );
    };
    for b in &rules.buildings {
        row(
            "–",
            &b.id,
            sim::Cost {
                resources: b.cost,
                time_ms: b.build_s * 1000,
            },
        );
    }
    for f in &rules.fortifications {
        for id in &f.ids {
            let Some(entry) = catalog.get(id) else {
                continue;
            };
            let combat = sim::CombatType::from_catalog(entry, &scale);
            if let Some(cost) = rules.structure_cost(id, &catalog, &combat) {
                row("fortification", id, cost);
            }
        }
    }
    for b in rules.buildings.iter().filter(|b| !b.produces.is_empty()) {
        for faction in sim::catalog::PLAYABLE {
            for id in rules.produced(&b.produces, faction) {
                let Some(entry) = catalog.get(id) else {
                    continue;
                };
                let combat = sim::CombatType::from_catalog(entry, &scale);
                row(&b.name, id, rules.unit_cost(entry, &combat));
            }
        }
    }
}

fn replay(path: &std::path::Path) {
    let bytes = std::fs::read(path)
        .unwrap_or_else(|e| fail(&format!("cannot read {}: {e}", path.display())));
    if let Ok(info) = net::Replay::read_info(&bytes) {
        println!(
            "recorded with game version {} on '{}' at {}",
            info.game_version, info.map, info.created
        );
    }
    let replay = net::Replay::decode(&bytes).unwrap_or_else(|e| fail(&e.to_string()));
    let commands: usize = replay.frames.iter().map(|f| f.commands.len()).sum();
    println!(
        "replay: seed={} ticks={} players={} units={} commands={}",
        replay.seed,
        replay.ticks,
        replay.players.len(),
        replay.config.spawns.len(),
        commands
    );
    let map = find_map(&replay.config.map.name);
    let report = replay.verify(map).unwrap_or_else(|e| fail(&e.to_string()));
    if report.matches() {
        println!("end hash OK: {:#018x}", report.actual_hash);
    } else {
        fail(&format!(
            "end hash MISMATCH: expected {:#018x}, got {:#018x}",
            report.expected_hash, report.actual_hash
        ));
    }
}

fn save_check(path: &std::path::Path) {
    let bytes = std::fs::read(path)
        .unwrap_or_else(|e| fail(&format!("cannot read {}: {e}", path.display())));
    let save = net::SaveGame::decode(&bytes).unwrap_or_else(|e| fail(&e.to_string()));
    println!(
        "saved game: map '{}', tick {}, {} computer player(s), game version {}",
        save.info.map,
        save.info.ticks,
        save.hosted.len(),
        save.info.game_version
    );
    let map = find_map(&save.replay.config.map.name);
    match save.verify(map) {
        Ok(()) => println!("snapshot and replay agree: {:#018x}", save.replay.end_hash),
        Err(e) => fail(&e.to_string()),
    }
}

/// Reads and decodes `dir/map.toml`, `dir/height.png`, `dir/terrain.png`
/// and, if present, `dir/objects.csv`.
fn load_map_dir(dir: &Path) -> Result<sim::Map, String> {
    let read = |file: &str| {
        let path = dir.join(file);
        std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))
    };
    let toml = String::from_utf8(read("map.toml")?).map_err(|e| e.to_string())?;
    let mut map = sim::Map::load(&toml, &read("height.png")?, &read("terrain.png")?)
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    if dir.join("objects.csv").exists() {
        let csv = String::from_utf8(read("objects.csv")?).map_err(|e| e.to_string())?;
        map.add_objects(&csv)
            .map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Ok(map)
}

/// The map as a match starts on it: with its prepared trenches and craters
/// dug (prompt 124; `sim::prepared`), and the path grid of a match with the
/// unit types `types` (prepared wire blocks infantry there). Maps without
/// prepared ground come back as they are, without a grid. Tools that read
/// the ground (reach, sight) use it.
pub(crate) use mapgen::prepared_ground;

/// Overrides the weather and time of day of `config` (prompt 040).
fn set_weather(
    config: &mut sim::SimConfig,
    weather: Option<&str>,
    daytime: Option<&str>,
) -> Result<(), String> {
    if let Some(name) = weather {
        config.weather.weather =
            sim::Weather::from_name(name).ok_or_else(|| format!("unknown weather '{name}'"))?;
    }
    if let Some(name) = daytime {
        config.weather.daytime =
            sim::Daytime::from_name(name).ok_or_else(|| format!("unknown daytime '{name}'"))?;
    }
    Ok(())
}

/// A scenario file and its map from `data/maps/`.
fn bench_config(file: &Path) -> Result<(sim::SimConfig, Arc<sim::Map>), String> {
    let text = std::fs::read_to_string(file)
        .map_err(|e| format!("cannot read {}: {e}", file.display()))?;
    let err = |e: &dyn std::fmt::Display| format!("{}: {e}", file.display());
    let name = sim::scenario::scenario_map_name(&text).map_err(|e| err(&e))?;
    let map = Arc::new(load_map_dir(&Path::new(MAPS_DIR).join(&name))?);
    let catalog = sim::Catalog::builtin().map_err(|e| err(&e))?;
    let scale = sim::Scale::builtin().map_err(|e| err(&e))?;
    let terrain = sim::TerrainRules::builtin().map_err(|e| err(&e))?;
    let config = sim::scenario::parse_scenario(&text, &catalog, &scale, &terrain, &map)
        .map_err(|e| err(&e))?;
    Ok((config, map))
}

/// Teams with shared vision for a bench (prompt 143): 2 = the teams of the
/// map's starts (else even against odd players), more = player p on team
/// p % `teams`; 0 or 1 leaves the scenario as it is.
fn set_teams(config: &mut sim::SimConfig, map: &sim::Map, teams: u8) {
    if teams < 2 {
        return;
    }
    let members: Vec<(sim::PlayerId, u8)> = config
        .players()
        .into_iter()
        .map(|p| {
            let start = map.starts().iter().find(|s| s.player == p.0);
            let team = match start.and_then(|s| s.team) {
                Some(t) if teams == 2 => t,
                _ => p.0 % teams,
            };
            (p, team)
        })
        .collect();
    config.teams = sim::Teams::new(&members, true);
}

/// Keeps `units` of the scenario's armies, an even share of every player's
/// units (prompt 143). Units within 60 m of their player's start (the
/// trucks the scenario moves there) always stay.
fn thin_units(config: &mut sim::SimConfig, map: &sim::Map, units: usize) {
    let near_start = |s: &sim::Spawn| {
        map.starts()
            .iter()
            .find(|st| st.player == s.owner.0)
            .is_some_and(|st| (st.position - s.position).length() <= sim::Fixed::from_num(60))
    };
    let players = config.players();
    let per = units / players.len().max(1);
    let mut extra = units % players.len().max(1);
    let mut keep = vec![false; config.spawns.len()];
    for p in players {
        let army: Vec<usize> = (0..config.spawns.len())
            .filter(|&i| config.spawns[i].owner == p)
            .filter(|&i| {
                let stay = near_start(&config.spawns[i]);
                keep[i] |= stay;
                !stay
            })
            .collect();
        let want = per + usize::from(extra > 0);
        extra = extra.saturating_sub(1);
        let n = army.len();
        for (k, &i) in army.iter().enumerate() {
            // Evenly spread: index k is kept when the running share grows.
            if n > 0 && (k + 1) * want / n != k * want / n {
                keep[i] = true;
            }
        }
    }
    let mut k = 0;
    config.spawns.retain(|_| {
        k += 1;
        keep[k - 1]
    });
}

/// The demo scenario on `map`; `factions` (one per player, may be empty)
/// replaces the units like the skirmish setup.
fn tournament_config(
    map: &sim::Map,
    factions: &[String],
    scenario: &str,
) -> Result<sim::SimConfig, String> {
    let overrides: Vec<(sim::PlayerId, &str)> = (0u8..)
        .zip(factions)
        .filter(|(_, f)| !f.is_empty())
        .map(|(p, f)| (sim::PlayerId(p), f.as_str()))
        .collect();
    let err = |e: &dyn std::fmt::Display| e.to_string();
    sim::scenario::parse_scenario_with_factions(
        scenario,
        &overrides,
        &sim::Catalog::builtin().map_err(|e| err(&e))?,
        &sim::Scale::builtin().map_err(|e| err(&e))?,
        &sim::TerrainRules::builtin().map_err(|e| err(&e))?,
        map,
    )
    .map_err(|e| e.0)
}

/// Players `0..2 * team_size`, even ones on team 0, odd ones on team 1
/// (the teams of the maps' starts), with shared vision; `factions` are
/// those of team 0 and team 1.
/// `--teams` of `ai-tournament`: `NvN` (two teams of N) or `TxS` (T teams
/// of S players), at most twelve players (prompt 143); none: 1 against 1.
fn parse_teams(teams: Option<&str>) -> Result<(u8, u8), String> {
    let Some(text) = teams else {
        return Ok((2, 1));
    };
    let bad = || format!("--teams '{text}': use NvN (1v1 to 6v6) or TxS like 4x3");
    let (count, size) = if let Some((a, b)) = text.split_once('v') {
        let (a, b) = (
            a.parse::<u8>().map_err(|_| bad())?,
            b.parse::<u8>().map_err(|_| bad())?,
        );
        if a != b {
            return Err(bad());
        }
        (2, a)
    } else if let Some((t, n)) = text.split_once('x') {
        (
            t.parse::<u8>().map_err(|_| bad())?,
            n.parse::<u8>().map_err(|_| bad())?,
        )
    } else {
        return Err(bad());
    };
    if !(2..=6).contains(&count) || size == 0 || u16::from(count) * u16::from(size) > 12 {
        return Err(bad());
    }
    Ok((count, size))
}

fn team_tournament_config(
    map: &sim::Map,
    factions: &[String],
    scenario: &str,
    team_count: u8,
    team_size: u8,
) -> Result<sim::SimConfig, String> {
    let slots: Vec<sim::scenario::SlotSetup> = (0..team_count * team_size)
        .map(|p| sim::scenario::SlotSetup {
            player: sim::PlayerId(p),
            team: p % team_count,
            faction: factions
                .get(usize::from(p % team_count))
                .filter(|f| !f.is_empty())
                .cloned(),
        })
        .collect();
    let err = |e: &dyn std::fmt::Display| e.to_string();
    sim::scenario::parse_scenario_for_slots(
        scenario,
        &slots,
        true,
        &sim::Catalog::builtin().map_err(|e| err(&e))?,
        &sim::Scale::builtin().map_err(|e| err(&e))?,
        &sim::TerrainRules::builtin().map_err(|e| err(&e))?,
        map,
    )
    .map_err(|e| e.0)
}

/// Names of every map in data/maps/, sorted.
fn all_maps() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(MAPS_DIR)
        .map(|dir| {
            dir.filter_map(Result::ok)
                .filter(|e| e.path().join("map.toml").exists())
                .filter_map(|e| e.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// The map with this name: `data/maps/<name>/` if it exists, else the
/// built-in map if the name matches.
fn find_map(name: &str) -> Arc<sim::Map> {
    let dir = Path::new(MAPS_DIR).join(name);
    if dir.join("map.toml").exists() {
        return Arc::new(load_map_dir(&dir).unwrap_or_else(|e| fail(&e)));
    }
    if name == sim::scenario::BUILTIN_MAP_NAME {
        return sim::scenario::builtin_map();
    }
    fail(&format!("map '{name}' not found in {MAPS_DIR}/"))
}

/// Prints the editor's validation report of a map folder (prompt 028).
fn map_check(dir: &Path) -> Result<i32, String> {
    let start = std::time::Instant::now();
    let report = editor::validate::validate_files(&editor::MapFiles::read_dir(dir)?);
    for error in &report.errors {
        println!("error: {error}");
    }
    for warning in &report.warnings {
        println!("warning: {warning}");
    }
    let hash = report
        .map_hash
        .map_or_else(|| "-".to_string(), |h| format!("{h:#018x}"));
    // Prompt 247: the purpose of the map (the checks it needs: docs/MAPS.md).
    let tags = std::fs::read_to_string(dir.join("map.toml"))
        .ok()
        .and_then(|t| sim::MapHeader::parse(&t).ok())
        .map_or_else(
            || "-".to_string(),
            |h| {
                h.tags
                    .iter()
                    .map(|t| t.name())
                    .collect::<Vec<_>>()
                    .join(", ")
            },
        );
    println!(
        "{}: {} ({} errors, {} warnings), tags {tags}, map hash {hash}, checked in {} ms",
        dir.display(),
        if report.ok() { "ok" } else { "NOT PLAYABLE" },
        report.errors.len(),
        report.warnings.len(),
        start.elapsed().as_millis()
    );
    Ok(i32::from(!report.ok()))
}

fn map_info(dir: &Path) {
    let start = std::time::Instant::now();
    let names = ["map.toml", "height.png", "terrain.png"];
    let files: Vec<Vec<u8>> = names
        .iter()
        .map(|f| std::fs::read(dir.join(f)).unwrap_or_else(|e| fail(&format!("{f}: {e}"))))
        .collect();
    let read = start.elapsed();
    let toml = String::from_utf8_lossy(&files[0]);
    let decode_start = std::time::Instant::now();
    let mut map =
        sim::Map::load(&toml, &files[1], &files[2]).unwrap_or_else(|e| fail(&e.to_string()));
    let decode = decode_start.elapsed();
    let objects_file = std::fs::read_to_string(dir.join("objects.csv")).ok();
    let objects_start = std::time::Instant::now();
    if let Some(csv) = &objects_file {
        map.add_objects(csv)
            .unwrap_or_else(|e| fail(&e.to_string()));
    }
    let objects_time = objects_start.elapsed();

    let (sx, sy) = map.samples();
    let samples = u64::from(sx) * u64::from(sy);
    let bytes = size_of_val(map.heights_mm()) + map.terrain_ids().len();
    let low = map.heights_mm().iter().min().copied().unwrap_or(0);
    let high = map.heights_mm().iter().max().copied().unwrap_or(0);
    let mut counts = [0u64; 256];
    for &id in map.terrain_ids() {
        counts[usize::from(id)] += 1;
    }
    // Speed of the height lookup the simulation uses every tick.
    let lookups = 1_000_000u32;
    let size = map.size();
    let mut rng = sim::Rng::new(1);
    let points: Vec<sim::Vec2> = (0..lookups)
        .map(|_| {
            let half_mm = |v: sim::Fixed| (v * sim::Fixed::from_num(500)).to_num::<i32>();
            sim::Vec2::from_millimeters(
                rng.range_i32(-half_mm(size.x), half_mm(size.x)),
                rng.range_i32(-half_mm(size.y), half_mm(size.y)),
            )
        })
        .collect();
    let lookup_start = std::time::Instant::now();
    let mut sum = sim::Fixed::ZERO;
    for &p in &points {
        sum = sum.wrapping_add(map.height_at(p));
    }
    let lookup = lookup_start.elapsed();
    let file_bytes: usize =
        files.iter().map(Vec::len).sum::<usize>() + objects_file.as_ref().map_or(0, String::len);
    // Steepest grade between neighboring samples.
    let mut steepest = 0i64;
    for j in 0..sy {
        for i in 0..sx {
            let h = i64::from(map.sample_height_mm(i, j));
            let right = i64::from(map.sample_height_mm(i + 1, j));
            let down = i64::from(map.sample_height_mm(i, j + 1));
            steepest = steepest.max((right - h).abs()).max((down - h).abs());
        }
    }

    println!("map '{}' ({})", map.name(), dir.display());
    println!(
        "  size {} x {} m, {sx} x {sy} samples ({samples}), cell {} mm",
        size.x,
        size.y,
        map.cell_size_mm()
    );
    println!(
        "  heights {:.3} .. {:.3} m, hash {:#018x}",
        f64::from(low) / 1000.0,
        f64::from(high) / 1000.0,
        map.hash()
    );
    println!(
        "  steepest grade {:.1} %",
        steepest as f64 * 100.0 / f64::from(map.cell_size_mm())
    );
    println!(
        "  files {:.2} MB, memory {:.2} MB (heights i32 + terrain u8)",
        file_bytes as f64 / 1e6,
        bytes as f64 / 1e6
    );
    let blocking = map
        .objects()
        .iter()
        .filter(|o| map.object_kinds()[usize::from(o.kind)].blocks != sim::Blocks::None)
        .count();
    println!(
        "  objects {} ({} kinds, {blocking} blocking), {:.2} MB in memory, parse + hash {:.1} ms",
        map.objects().len(),
        map.object_kinds().len(),
        size_of_val(map.objects()) as f64 / 1e6,
        objects_time.as_secs_f64() * 1e3
    );
    println!(
        "  read {:.1} ms, decode + validate + hash {:.1} ms",
        read.as_secs_f64() * 1e3,
        decode.as_secs_f64() * 1e3
    );
    println!(
        "  height_at: {:.1} ns per lookup (checksum {sum})",
        lookup.as_secs_f64() * 1e9 / f64::from(lookups)
    );
    let rules = sim::TerrainRules::builtin().unwrap_or_else(|e| fail(&e.to_string()));
    for (id, &count) in counts.iter().enumerate().filter(|(_, c)| **c > 0) {
        let name = rules.types.get(id).map_or("?", |t| t.name.as_str());
        println!(
            "  terrain {id} {name}: {:.1} %",
            count as f64 * 100.0 / samples as f64
        );
    }
}

fn catalog_check(files: &[std::path::PathBuf]) {
    let result = if files.is_empty() {
        sim::Catalog::builtin()
    } else {
        let loaded: Vec<(String, String)> = files
            .iter()
            .map(|path| {
                let name = path
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                let contents = std::fs::read_to_string(path)
                    .unwrap_or_else(|e| fail(&format!("cannot read {}: {e}", path.display())));
                (name, contents)
            })
            .collect();
        let borrowed: Vec<(&str, &str)> = loaded
            .iter()
            .map(|(n, c)| (n.as_str(), c.as_str()))
            .collect();
        sim::Catalog::parse(&borrowed)
    };
    match result {
        Ok(catalog) => println!("catalog ok: {} entries", catalog.entries.len()),
        Err(e) => fail(&e.to_string()),
    }
}

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    std::process::exit(1)
}

//! Maps from picture sketches (prompt 088): `cli gen-sketch <name>`.
//!
//! A sketch (`data/map_sketches/<name>.toml`) holds the layout a template
//! picture gives, simplified to lines and areas in meters: size, biome,
//! weather, seed; rivers with their width, islands, lakes and sea, bridge
//! crossings and fords, roads and field tracks, paved squares and ring
//! roads, woods and scattered trees, fields (grain, green, ploughed), rows
//! and rings of buildings, farmsteads, single buildings, hills, starts,
//! supply points and markers. Everything else (single trees, houses of a
//! row, their gardens) comes from the generator's random stream, so a sketch
//! is short and the map can be made again at any time. A sketch with `base`
//! takes everything from another sketch and changes only what it names
//! (`river_fields_winter`: the same land in winter).
//!
//! Prompt 126 added table mountains (`[[mesa]]`: cliffs, scree, steps,
//! hollows and ramps for vehicles) and dry scrub (`kind = "scrub"`).
//! Prompt 128 added climbs for infantry on mesas (`climbs_m`: steep
//! ramps without a track, closed to vehicles by boulders).
//! Prompt 129 added terraced hills: mesa and tier edges as even slopes
//! (`slope_grade`) with rock bands in sectors (`cliffs_m`), ramps winding
//! along lines (`ramp_paths_m`) and boulder rows that stop vehicles on the
//! open slopes (`stop_vehicles`).
//! Prompt 140 added a wider fade of rock bands into the open slope
//! (`cliff_blend_m`), woods that leave steep ground bare (`max_grade`),
//! orchards (`kind = "orchard"`) and fixed breaches in a castle ruin's
//! walls (`breach_edges`).
//!
//! Prompt 146 added canyons cut into a plain (`[[canyon]]` branches with
//! banded walls and terraces, `[[canyon_ramp]]` ledges down into them),
//! steel arches over a gorge (`kind = "steel_arch"`) and canyon scrub
//! (`kind = "canyon"`).
//!
//! Prompt 150 added a mountain range of rock cones over the canyons'
//! plain (`[range]`; the walls then rise until they meet it), even canyon
//! walls with a gentler foot (`wall_grade`, `lower_wall`), stair paths for
//! infantry cut into canyon walls (`[[canyon_ramp]] climb`), the 120 m
//! steel arch (`variant = "Arch120"`), rivers deep to their edges (`deep`),
//! the tree line and a least grade for woods and scatter (`max_height_m`,
//! `min_grade`), nothing standing over a tunnel's bore and relief up to
//! 500 m.
//!
//! Prompt 151 added canals between steep banks with dikes (`[[canal]]`),
//! earth dikes (`[[dike]]`) and polders in strips between water ditches
//! (`[[polder]]`), `gen_sketch/polder.rs`.
//!
//! Prompt 122 added long stone bridges (`stone_long`: chains of high
//! arches), rock mountains (`[[hill]] kind = "peak"`, coarser height steps
//! above 60 m of relief), islands in bays, crag woods, waterfalls (markers
//! for the presentation), timber piers, rapids stones and the map's `look`.
//!
//! The generator reuses the building blocks of `gen_land` (object placer
//! without overlaps, woods, farmsteads, noise) and the river and bridge
//! rules of `gen_map` (water narrowed at crossings, embankments with 12 %
//! ramps, bridge axes on path cell center lines, fords). Like every
//! generator it uses floats outside the simulation but only basic
//! arithmetic and `sqrt`, so the same sketch gives the same files on every
//! platform. No real place names.

use crate::gen_land::{Garden, Objects, Way, dist, heading_of, noise, smoothstep};
use crate::gen_map::{Random, write_png_rect};
use sim::objects::CSV_HEADER;
use sim::prepared::PreparedWorkKind;
use sim::{ObjectRules, Rng, TerrainRules};
use std::fmt::Write as _;
use std::path::Path;

const CELL_M: f64 = 2.0;
const GRASS: u8 = 0;
const DIRT_TRACK: u8 = 1;
const ROAD: u8 = 2;
const SAND: u8 = 3;
const MUD: u8 = 4;
const SNOW: u8 = 5;
const SHALLOW_WATER: u8 = 6;
const DEEP_WATER: u8 = 7;
/// Fields (prompt 088): terrain ids of `data/terrain.toml`.
pub(crate) const FIELD_GRAIN: u8 = 9;
pub(crate) const FIELD_GREEN: u8 = 10;
pub(crate) const FIELD_PLOUGHED: u8 = 11;

/// Folder of the sketches.
pub const SKETCH_DIR: &str = "data/map_sketches";
/// The maps made from sketches (`just gen-sketch` without a name).
pub const ALL: [&str; 57] = [
    "river_fields",
    "river_fields_winter",
    "river_fork",
    "island_chain",
    "desert_lagoon",
    "winter_town",
    "river_town",
    "valley_fields",
    "river_valley",
    "river_city",
    "archipelago",
    "river_front",
    "trench_line",
    "river_fork_front",
    "battery_heights",
    "meander_valley",
    "desert_plateau",
    "mesa_desert",
    "kessel_lake",
    "pit_hill",
    "omega_bend",
    "bocage_village",
    "bocage_front",
    "autumn_village",
    "city_quarter",
    "iron_tower",
    "city_landmarks",
    "clock_tower",
    "spa_town_test",
    "taunus_fever",
    "alpine_town_test",
    "alpine_city",
    "test_huge_city",
    "south_city_test",
    "red_canyon",
    "bocage_test",
    "hedgerow_coast",
    "ochre_city",
    "height_steps",
    "snow_pass",
    "canal_test",
    "polder_small",
    "polder_medium",
    "polder_large",
    "factory_city",
    "river_spit",
    "skerry_fjord",
    "railway_valley",
    "western_front",
    "four_forts",
    "cliff_island",
    "island_town",
    "rubble_town",
    "works_test",
    "rock_harbor_test",
    "falls_test",
    "old_town_test",
];

const START_CLEAR_M: f64 = 60.0;
/// Flat places blend back into the land over this distance (m).
const FLAT_BLEND_M: f64 = 40.0;
/// River: banks cut below the ground over a valley beside the water.
const BANK_CUT_M: f64 = 3.0;
const RIVER_VALLEY_M: f64 = 40.0;
const WATERLINE_M: f64 = 0.15;
const SHALLOW_DEPTH_M: f64 = 0.5;
const CHANNEL_DEPTH_M: f64 = 1.3;
const FORD_HALF_WIDTH_M: f64 = 7.0;
/// Prompt 136: the bed at the foot of a quay wall below the land (the
/// water stands 0.9 m above it, so the wall shows about 2.6 m).
const QUAY_M: f64 = 3.5;
/// Prompt 136: the bed of a walled basin below its rim.
const BASIN_M: f64 = 1.2;
/// Prompt 136: heights inside an `[[unmirrored]]` area blend into the
/// mirrored ground over this distance from its outline.
const UNMIRRORED_BLEND_M: f64 = 30.0;
/// Water narrowed within this distance of a crossing, tapering out.
const NARROW_M: f64 = 18.0;
const TAPER_M: f64 = 70.0;
const BRIDGE_LAND_M: f64 = 4.0;
const RAMP_GRADE: f64 = 0.12;
const EMBANKMENT_SIDE_GRADE: f64 = 0.5;
/// Fields keep a strip of grass inside their outline (m).
const FIELD_EDGE_M: f64 = 2.5;
/// Railway: half width of the ballast bed and of the embankment (m).
const RAIL_BED_M: f64 = 3.5;
const RAIL_SHOULDER_M: f64 = 12.0;
/// Sea maps: the height land falls to at the coast (m).
const SEA_COAST_M: f64 = 0.35;

mod alpine;
mod bocage;
mod canyon;
mod city;
mod industrial;
mod landmarks;
mod mesa;
mod plan;
mod polder;
#[cfg(test)]
mod polder_maps_tests;
#[cfg(test)]
mod polder_tests;
mod schema;
mod settlements;
mod south;
mod spa_town;
#[cfg(test)]
mod tests;
mod works;

use mesa::*;
use plan::*;
use schema::*;
use settlements::*;
use works::*;

/// Parameters of `cli gen-sketch`.
pub struct Options<'a> {
    pub name: &'a str,
    /// Folder of the sketches (normally `SKETCH_DIR`).
    pub sketches: &'a Path,
    pub out: &'a Path,
}

pub fn generate(options: &Options) -> Result<String, String> {
    generate_with_report(options).map(|(summary, _)| summary)
}

/// [`generate`], also returning what the bocage areas came to (prompt 147:
/// fields, gaps, pieces; empty without `[[bocage]]`).
#[allow(clippy::too_many_lines)]
fn generate_with_report(options: &Options) -> Result<(String, bocage::Report), String> {
    let mut sketch = load(options.sketches, options.name)?;
    // Prompt 137: squares, tracks and ground of the landmarks.
    landmarks::expand(&mut sketch);
    // Prompt 141: runways, aprons, rail yards; viaduct sections out of the rails.
    alpine::expand(&mut sketch);
    let sketch = sketch;
    let terrain_rules = TerrainRules::builtin().map_err(|e| e.to_string())?;
    let object_rules = ObjectRules::builtin().map_err(|e| e.0)?;
    let [width, depth] = sketch.size_m.ok_or("the sketch has no size_m")?;
    if width % 4 != 0 || depth % 4 != 0 {
        return Err("size_m must be multiples of 4 m".into());
    }
    sim::map::check_extent(u64::from(width), u64::from(depth))?;
    let seed = sketch.seed.unwrap_or(88);
    let biome = sketch.biome.clone().unwrap_or_else(|| "forest".into());
    let half = (f64::from(width) / 2.0, f64::from(depth) / 2.0);
    let (sx, sy) = ((width / 2 + 1) as usize, (depth / 2 + 1) as usize);
    let mut random = Random(Rng::new(seed ^ 0x736b_6574));

    // Crossings on path cell center lines (-half + 1 + 4 k).
    let snap = |v: f64, h: f64| -h + 1.0 + 4.0 * ((v + h - 1.0) / 4.0).round();
    let crossings: Vec<Crossing> = sketch
        .crossing
        .iter()
        .map(|c| {
            let ns = c.axis == "ns";
            let kind = match c.kind.as_str() {
                "stone" => CrossingKind::Stone,
                "wood" => CrossingKind::Wood,
                "stone_long" => CrossingKind::StoneLong,
                "steel_arch" => CrossingKind::SteelArch,
                // Prompts 255/256: wide urban stone arch, harbor pier, steel girder & dock bridges.
                "stone_wide" => CrossingKind::StoneWide,
                "harbor_pier" => CrossingKind::HarborPier,
                "steel_girder" => CrossingKind::SteelGirder,
                "dock" => CrossingKind::Dock,
                // Prompt 151: crossings over a lock and a weir.
                "lock" => CrossingKind::Lock,
                "weir" => CrossingKind::Weir,
                _ => CrossingKind::Ford,
            };
            let (x, y) = (c.position_m[0], c.position_m[1]);
            // Prompt 150/156/255/256: single-span bridge variant and total length.
            let arch = match kind {
                CrossingKind::StoneWide => match c.variant.as_deref() {
                    Some("Span44") => ("Span44", 44.0),
                    _ => ("Span56", 56.0),
                },
                CrossingKind::HarborPier => ("Intact", 96.0),
                CrossingKind::SteelGirder => ("Intact", 52.0),
                CrossingKind::Dock => ("Intact", 32.0),
                _ => match c.variant.as_deref() {
                    Some("Arch120") => ("Arch120", STEEL_ARCH_SHORT_M),
                    Some("Arch60") => ("Arch60", 60.0),
                    _ => ("Arch244", STEEL_ARCH_M),
                },
            };
            Crossing {
                arch,
                wide_stone: kind == CrossingKind::StoneLong
                    && c.variant.as_deref() == Some("ArchHighWide"),
                kind,
                x: if c.heading_deg.is_none() && ns {
                    snap(x, half.0)
                } else {
                    x
                },
                y: if c.heading_deg.is_some() || ns {
                    y
                } else {
                    snap(y, half.1)
                },
                ns,
                heading: c.heading_deg,
                rise: c.rise_m.unwrap_or_else(|| kind.rise()),
                reach: c.reach_m.unwrap_or(LONG_REACH_M),
            }
        })
        .collect();

    // Prompt 123: the mirror axis, the path cell center line next to y = 0
    // (it maps path cells, height samples and bridge axes onto themselves).
    // Prompt 124: `point` turns the north half by 180° about the path
    // cell center point next to the origin.
    let mirror = match sketch.mirror.as_deref() {
        None => None,
        Some("north") => Some(Mirror::North(snap(0.0, half.1))),
        Some("point") => Some(Mirror::Point(snap(0.0, half.0), snap(0.0, half.1))),
        // Prompt 130: the path cell center line next to x = 0.
        Some("west") => Some(Mirror::West(snap(0.0, half.0))),
        // Prompt 153: NW–SE diagonal y = x on a square map: (x, y) -> (y, x).
        Some("diag") => {
            if width != depth {
                return Err("mirror = \"diag\" requires a square map".into());
            }
            Some(Mirror::Diag)
        }
        Some(other) => {
            return Err(format!(
                "unknown mirror {other:?} (\"north\", \"point\", \"west\" or \"diag\")"
            ));
        }
    };

    // Ways: the sketch's roads plus straight approaches over each crossing.
    let mut ways: Vec<Way> = Vec::new();
    for c in &crossings {
        // Prompt 146: a steel arch over a gorge: roads up to both ends on
        // the plain, none over the gap below the deck.
        if c.kind == CrossingKind::SteelArch {
            let inset = if c.arch.1 <= 70.0 { 4.0 } else { 16.0 };
            let tail = if c.arch.1 <= 70.0 { 35.0 } else { 70.0 };
            let (inner, outer) = (c.arch.1 / 2.0 - inset, c.arch.1 / 2.0 + tail);
            for sign in [-1.0, 1.0] {
                let (a, b) = (c.world_xy(sign * inner, 0.0), c.world_xy(sign * outer, 0.0));
                ways.push(Way::new(&[a, b], 4.0, ROAD));
            }
            continue;
        }
        let reach = if c.kind == CrossingKind::StoneLong {
            if c.wide_stone {
                (c.reach * 0.50).clamp(24.0, 48.0)
            } else {
                125.0
            }
        } else {
            55.0
        };
        let (a, b) = (c.world_xy(-reach, 0.0), c.world_xy(reach, 0.0));
        let id = if matches!(c.kind, CrossingKind::Stone | CrossingKind::StoneLong) {
            ROAD
        } else {
            DIRT_TRACK
        };
        let hw = if c.wide_stone { 5.8 } else { 4.0 };
        ways.push(Way::new(&[a, b], hw, id));
    }
    for r in &sketch.road {
        let points: Vec<(f64, f64)> = r.points_m.iter().map(|p| (p[0], p[1])).collect();
        let id = if r.class == "road" { ROAD } else { DIRT_TRACK };
        ways.push(Way::new(&points, r.width_m / 2.0, id));
    }
    // Prompt 136: avenues are paved roads (their trees come later).
    let avenue_ways = ways.len();
    for a in &sketch.avenue {
        let points: Vec<(f64, f64)> = a.points_m.iter().map(|p| (p[0], p[1])).collect();
        ways.push(Way::new(&points, a.width_m / 2.0, ROAD));
    }
    // Prompt 148: short approach ways outside each tunnel portal so roads/rails
    // connect cleanly to the portal mouth.
    for tun in &sketch.tunnel {
        if tun.points_m.len() < 2 {
            continue;
        }
        let id = if tun.kind == "rail" { DIRT_TRACK } else { ROAD };
        let hw = if tun.kind == "rail" { 4.0 } else { 3.5 };
        for (p_idx, n_idx) in [(0, 1), (tun.points_m.len() - 1, tun.points_m.len() - 2)] {
            let a = (tun.points_m[p_idx][0], tun.points_m[p_idx][1]);
            let b = (tun.points_m[n_idx][0], tun.points_m[n_idx][1]);
            let l = dist(a, b).max(1.0);
            let out = ((a.0 - b.0) / l, (a.1 - b.1) / l);
            let apron = (a.0 + out.0 * 18.0, a.1 + out.1 * 18.0);
            ways.push(Way::new(&[a, apron], hw, id));
        }
    }

    // Prompt 151: the ways along canals and dikes (none on older maps);
    // the ways before them cross dikes on ramps.
    let ramp_ways = ways.len();
    ways.extend(polder::ways(&sketch)?);
    let land = polder::Land::new(&sketch, &ways[..ramp_ways], seed, half)?;

    // Ground: noise, a few random bumps, the sketch's hills; flat places.
    let bumps = (0..(width as usize * depth as usize / 160_000).max(4))
        .map(|_| {
            (
                random.range(-half.0, half.0),
                random.range(-half.1, half.1),
                random.range(80.0, 200.0),
                random.range(-1.5, 3.5),
            )
        })
        .chain(
            sketch
                .hill
                .iter()
                .filter(|h| h.kind != "peak")
                .map(|h| (h.center_m[0], h.center_m[1], h.radius_m, h.height_m)),
        )
        .collect();
    let peaks = sketch
        .hill
        .iter()
        .filter(|h| h.kind == "peak")
        .map(|h| (h.center_m[0], h.center_m[1], h.radius_m, h.height_m))
        .collect();
    let mut paints = Vec::new();
    for (n, paint) in sketch.paint.iter().enumerate() {
        let id = terrain_rules
            .types
            .iter()
            .position(|t| t.name == paint.terrain)
            .ok_or_else(|| format!("unknown terrain {:?}", paint.terrain))?;
        let blotch = paint.noise_m.map(|m| noise(seed, 80 + n as u64, m));
        // Noise values lie in about 0..1: the threshold that leaves `cover`.
        paints.push((id as u8, blotch, 1.0 - paint.cover.unwrap_or(0.5)));
    }
    let puddles = marsh_puddles(&sketch, seed, &ways, mirror);
    // Prompt 147: sunken lanes (the ways of `[[road]]` with `sunken_m`).
    let sunken: Vec<(usize, f64)> = sketch
        .road
        .iter()
        .enumerate()
        .filter_map(|(k, r)| r.sunken_m.map(|d| (crossings.len() + k, d)))
        .collect();
    // Prompt 147: the fields of the bocage areas and what stays out of them.
    let lattices: Vec<bocage::Lattice> = sketch
        .bocage
        .iter()
        .enumerate()
        .map(|(i, d)| bocage::lattice(d, i, seed))
        .collect::<Result<_, _>>()?;
    let zones = bocage::Zones::of(&sketch);
    let mut plan = Plan {
        sunken,
        sketch: &sketch,
        puddles: puddles.clone(),
        ways,
        paints,
        plots: patchwork_plots(&sketch.patchwork, seed),
        bay_coast: bay_coast(&sketch.bay),
        crossings: crossings.clone(),
        flats: Vec::new(),
        ground: noise(seed, 1, 160.0),
        detail: noise(seed, 2, 35.0),
        bumps,
        peaks,
        crag: noise(seed, 90, 70.0),
        mesas: sketch
            .mesa
            .iter()
            .map(MesaPlan::new)
            .collect::<Result<_, _>>()?,
        fray: [
            noise(seed, 126, 60.0),
            noise(seed, 127, 20.0),
            noise(seed, 128, 7.0),
        ],
        canyon: canyon::CanyonPlan::new(
            &sketch.canyon,
            &sketch.canyon_ramp,
            sketch.range.as_ref(),
            half,
            seed,
        )?,
        land,
    };
    let mut flat_spots: Vec<((f64, f64), f64)> = Vec::new();
    for s in &sketch.start {
        flat_spots.push(((s.position_m[0], s.position_m[1]), START_CLEAR_M));
    }
    for s in &sketch.supply {
        flat_spots.push(((s.position_m[0], s.position_m[1]), 20.0));
    }
    for f in &sketch.farm {
        flat_spots.push(((f.center_m[0], f.center_m[1]), 40.0));
    }
    for m in sketch.marker.iter().chain(&sketch.supply) {
        if let Some(r) = m.flat_m {
            flat_spots.push(((m.position_m[0], m.position_m[1]), r));
        }
    }
    for r in &sketch.ring {
        flat_spots.push((
            (r.center_m[0], r.center_m[1]),
            r.radius_m[0].max(r.radius_m[1]) + 10.0,
        ));
    }
    for r in &sketch.ring_road {
        flat_spots.push(((r.center_m[0], r.center_m[1]), r.radius_m + 6.0));
    }
    // Prompt 149: a start may blend back into the land over less than the
    // usual 40 m (a camp on a rock pulpit); the starts come first.
    let blend = |k: usize| {
        sketch
            .start
            .get(k)
            .and_then(|s| s.blend_m)
            .unwrap_or(FLAT_BLEND_M)
    };
    plan.flats = flat_spots
        .iter()
        .enumerate()
        .map(|(k, &(c, r))| (c, r, plan.natural(c.0, c.1), blend(k)))
        .collect();

    let mut heights = Vec::with_capacity(sx * sy);
    let mut terrain = Vec::with_capacity(sx * sy);
    for j in 0..sy {
        for i in 0..sx {
            let (h, t) = plan.sample(-half.0 + i as f64 * CELL_M, -half.1 + j as f64 * CELL_M);
            heights.push(h);
            terrain.push(t);
        }
    }
    // Prompt 147: the crops of the bocage fields (none without `[[bocage]]`).
    bocage::paint_crops(&lattices, &zones, &mut terrain, sx, half);
    // Prompt 136: samples inside `[[unmirrored]]` areas keep what the
    // sketch draws there; their heights blend into the mirrored ground
    // within `UNMIRRORED_BLEND_M` of the outline.
    let unmirrored: Vec<(usize, f64)> = if mirror.is_some() && !sketch.unmirrored.is_empty() {
        (0..sx * sy)
            .filter_map(|k| {
                let (x, y) = (
                    -half.0 + (k % sx) as f64 * CELL_M,
                    -half.1 + (k / sx) as f64 * CELL_M,
                );
                let depth = sketch.unmirrored_ground_at((x, y));
                (depth > 0.0).then(|| (k, smoothstep(0.0, UNMIRRORED_BLEND_M, depth)))
            })
            .collect()
    } else {
        Vec::new()
    };
    let keep_unmirrored = |heights: &mut [f64], terrain: &mut [u8], own: &(Vec<f64>, Vec<u8>)| {
        for &(k, s) in &unmirrored {
            heights[k] = s * own.0[k] + (1.0 - s) * heights[k];
            terrain[k] = own.1[k];
        }
    };
    let own = if unmirrored.is_empty() {
        (Vec::new(), Vec::new())
    } else {
        (heights.clone(), terrain.clone())
    };
    if let Some(Mirror::Point(cx, cy)) = mirror {
        blend_axis(&mut heights, sx, half, (cx, cy));
    }
    if let Some(m) = mirror {
        mirror_raster(&mut heights, sx, half, m);
        mirror_raster(&mut terrain, sx, half, m);
        keep_unmirrored(&mut heights, &mut terrain, &own);
    }
    let dry_bed = |x: f64, y: f64| sketch.wadi.iter().any(|w| w.in_bed((x, y)));
    let mut bridges = place_bridges(
        &crossings,
        (sx, sy),
        half,
        &mut heights,
        &mut terrain,
        &dry_bed,
    )?;
    if let Some(m) = mirror {
        // Again, for the embankments of the bridges in the north.
        let own = if unmirrored.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            (heights.clone(), terrain.clone())
        };
        mirror_raster(&mut heights, sx, half, m);
        mirror_raster(&mut terrain, sx, half, m);
        keep_unmirrored(&mut heights, &mut terrain, &own);
        bridges = mirror_bridges(bridges, m)?;
        // Prompt 126: under point symmetry the first column has no image;
        // on maps with mesas it would keep the north half's ground beside
        // the image of a mesa (a one-sample wall at the west edge of the
        // south half), so it takes its neighbour's value there. Maps
        // without mesas stay as they were.
        if matches!(m, Mirror::Point(..)) && !plan.mesas.is_empty() {
            for j in 0..sy {
                if -half.1 + j as f64 * CELL_M > m.axis() {
                    heights[j * sx] = heights[j * sx + 1];
                    terrain[j * sx] = terrain[j * sx + 1];
                }
            }
        }
    }
    if biome == "winter" {
        // Open ground drifts a little; fields and ways stay.
        let drift = noise(seed, 4, 55.0);
        for j in 0..sy {
            for i in 0..sx {
                let k = j * sx + i;
                let (x, y) = (-half.0 + i as f64 * CELL_M, -half.1 + j as f64 * CELL_M);
                // Prompt 149: on a mirrored map the drift is read at the
                // image in the source half, so that it is symmetric too.
                let (nx, ny) = match mirror {
                    Some(m) if m.across((x, y)) > m.axis() => m.map((x, y)),
                    _ => (x, y),
                };
                if terrain[k] == GRASS
                    && drift.at(nx, ny) > 0.78
                    && sketch
                        .start
                        .iter()
                        .all(|s| dist((x, y), (s.position_m[0], s.position_m[1])) > START_CLEAR_M)
                {
                    terrain[k] = SNOW;
                }
            }
        }
    }

    // Prompt 148: shape tunnel rock ridges & level portal forecourts before
    // borrowing `terrain` for object placement, and verify one-layer-per-cell.
    let mut tunnel_entries: Vec<sim::TunnelEntry> = Vec::new();
    let mut tunnel_reserved: Vec<((f64, f64), f64)> = Vec::new();
    if !sketch.tunnel.is_empty() {
        let sample_h = |heights: &[f64], x: f64, y: f64| -> f64 {
            let i = ((x + half.0) / CELL_M).round().clamp(0.0, (sx - 1) as f64) as usize;
            let j = ((y + half.1) / CELL_M).round().clamp(0.0, (sy - 1) as f64) as usize;
            heights[j * sx + i]
        };
        for (ti, tun) in sketch.tunnel.iter().enumerate() {
            if tun.points_m.len() < 2 {
                return Err(format!("tunnel {ti}: needs at least 2 points_m"));
            }
            let kind = match tun.kind.as_str() {
                "road" => sim::TunnelKind::Road,
                "rail" => sim::TunnelKind::Rail,
                other => {
                    return Err(format!(
                        "tunnel {ti}: unknown kind {other:?} (\"road\" or \"rail\")"
                    ));
                }
            };
            let p0 = (tun.points_m[0][0], tun.points_m[0][1]);
            let p1 = (
                tun.points_m[tun.points_m.len() - 1][0],
                tun.points_m[tun.points_m.len() - 1][1],
            );
            let h0 = tun
                .portal_heights_m
                .map_or_else(|| sample_h(&heights, p0.0, p0.1), |h| h[0]);
            let h1 = tun
                .portal_heights_m
                .map_or_else(|| sample_h(&heights, p1.0, p1.1), |h| h[1]);
            if let Some(ridge_h) = tun.ridge_m {
                let lat_hw = tun.ridge_width_m.unwrap_or(75.0).max(20.0);
                let crag = noise(seed, 1480 + ti as u64, 18.0);
                let total_len: f64 = tun
                    .points_m
                    .windows(2)
                    .map(|w| dist((w[0][0], w[0][1]), (w[1][0], w[1][1])))
                    .sum::<f64>()
                    .max(1.0);
                let min_x = tun
                    .points_m
                    .iter()
                    .map(|p| p[0])
                    .fold(f64::INFINITY, f64::min)
                    - lat_hw;
                let max_x = tun
                    .points_m
                    .iter()
                    .map(|p| p[0])
                    .fold(f64::NEG_INFINITY, f64::max)
                    + lat_hw;
                let min_y = tun
                    .points_m
                    .iter()
                    .map(|p| p[1])
                    .fold(f64::INFINITY, f64::min)
                    - lat_hw;
                let max_y = tun
                    .points_m
                    .iter()
                    .map(|p| p[1])
                    .fold(f64::NEG_INFINITY, f64::max)
                    + lat_hw;
                let i0 = ((min_x + half.0) / CELL_M).floor().max(0.0) as usize;
                let i1 = ((max_x + half.0) / CELL_M).ceil().min((sx - 1) as f64) as usize;
                let j0 = ((min_y + half.1) / CELL_M).floor().max(0.0) as usize;
                let j1 = ((max_y + half.1) / CELL_M).ceil().min((sy - 1) as f64) as usize;
                for j in j0..=j1 {
                    let y = -half.1 + j as f64 * CELL_M;
                    for i in i0..=i1 {
                        let x = -half.0 + i as f64 * CELL_M;
                        let mut best_d = f64::INFINITY;
                        let mut best_s = 0.0;
                        let mut cum = 0.0;
                        for w in tun.points_m.windows(2) {
                            let (a, b) = ((w[0][0], w[0][1]), (w[1][0], w[1][1]));
                            let sl = dist(a, b).max(0.001);
                            let dx = (b.0 - a.0) / sl;
                            let dy = (b.1 - a.1) / sl;
                            let along = ((x - a.0) * dx + (y - a.1) * dy).clamp(0.0, sl);
                            let qx = a.0 + dx * along;
                            let qy = a.1 + dy * along;
                            let d = dist((x, y), (qx, qy));
                            if d < best_d {
                                best_d = d;
                                best_s = cum + along;
                            }
                            cum += sl;
                        }
                        if best_d >= lat_hw {
                            continue;
                        }
                        let end_dist = best_s.min(total_len - best_s);
                        if end_dist <= 0.5 {
                            continue;
                        }
                        let along_t = (end_dist / (total_len * 0.5)).min(1.0);
                        let lat_t = (1.0 - best_d / lat_hw).max(0.0);
                        let base_z = h0 + (h1 - h0) * (best_s / total_len);
                        let rough = (crag.at(x, y) - 0.5) * 3.0 * along_t * lat_t;
                        let target = base_z + ridge_h * along_t * lat_t + rough;
                        let k = j * sx + i;
                        if target > heights[k] {
                            heights[k] = target;
                            if along_t > 0.08 && lat_t > 0.25 {
                                terrain[k] = GRASS;
                            }
                        }
                    }
                }
            }
            for (p_idx, n_idx, ph) in [
                (0, 1, h0),
                (tun.points_m.len() - 1, tun.points_m.len() - 2, h1),
            ] {
                let a = (tun.points_m[p_idx][0], tun.points_m[p_idx][1]);
                let b = (tun.points_m[n_idx][0], tun.points_m[n_idx][1]);
                let l = dist(a, b).max(1.0);
                let out = ((a.0 - b.0) / l, (a.1 - b.1) / l);
                let right = (-out.1, out.0);
                let forecourt = (a.0 + out.0 * 10.0, a.1 + out.1 * 10.0);
                tunnel_reserved.push((a, 14.0));
                tunnel_reserved.push((forecourt, 16.0));
                let radius = 22.0;
                let i0 = ((a.0 - radius + half.0) / CELL_M).floor().max(0.0) as usize;
                let i1 = ((a.0 + radius + half.0) / CELL_M)
                    .ceil()
                    .min((sx - 1) as f64) as usize;
                let j0 = ((a.1 - radius + half.1) / CELL_M).floor().max(0.0) as usize;
                let j1 = ((a.1 + radius + half.1) / CELL_M)
                    .ceil()
                    .min((sy - 1) as f64) as usize;
                let road_id = if kind == sim::TunnelKind::Rail {
                    DIRT_TRACK
                } else {
                    ROAD
                };
                for j in j0..=j1 {
                    let y = -half.1 + j as f64 * CELL_M;
                    for i in i0..=i1 {
                        let x = -half.0 + i as f64 * CELL_M;
                        let rx = x - a.0;
                        let ry = y - a.1;
                        let along = rx * out.0 + ry * out.1;
                        let across = (rx * right.0 + ry * right.1).abs();
                        if (-1.5..=16.0).contains(&along) && across <= 12.0 {
                            let w_along = 1.0 - crate::gen_land::smoothstep(10.0, 16.0, along);
                            let w_across = 1.0 - crate::gen_land::smoothstep(6.0, 12.0, across);
                            let w = w_along * w_across;
                            let k = j * sx + i;
                            heights[k] = heights[k] + (ph - heights[k]) * w;
                            if along >= -1.0 && across <= 3.5 {
                                terrain[k] = road_id;
                            }
                        }
                    }
                }
            }
            // Prompt 150: nothing stands over the bore (an object on the
            // surface closes the tunnel's cell below it as well).
            for seg in tun.points_m.windows(2) {
                let (a, b) = ((seg[0][0], seg[0][1]), (seg[1][0], seg[1][1]));
                let steps = (dist(a, b) / 4.0).ceil().max(1.0) as usize;
                for s in 0..=steps {
                    let t = s as f64 / steps as f64;
                    tunnel_reserved.push(((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), 7.0));
                }
            }
            let pts_m: Vec<[i32; 2]> = tun
                .points_m
                .iter()
                .map(|p| [p[0].round() as i32, p[1].round() as i32])
                .collect();
            let entry = sim::TunnelEntry {
                kind,
                points_m: pts_m,
                width_mm: tun.width_mm,
                clearance_height_mm: tun.clearance_height_mm,
                clearance_width_mm: tun.clearance_width_mm,
                portal_heights_mm: Some([
                    (h0 * 1000.0).round() as i32,
                    (h1 * 1000.0).round() as i32,
                ]),
            };
            let max_grade = f64::from(terrain_rules.slope.max_grade_pct) / 100.0;
            let mut open_above = 0u32;
            let mut first_open = (0.0, 0.0);
            for seg in tun.points_m.windows(2) {
                let (a, b) = ((seg[0][0], seg[0][1]), (seg[1][0], seg[1][1]));
                let seg_len = dist(a, b);
                let steps = (seg_len / 2.0).ceil() as usize;
                for s in 0..=steps {
                    let t = s as f64 / steps.max(1) as f64;
                    let px = a.0 + (b.0 - a.0) * t;
                    let py = a.1 + (b.1 - a.1) * t;
                    if dist((px, py), p0) < 8.0 || dist((px, py), p1) < 8.0 {
                        continue;
                    }
                    let i = ((px + half.0) / CELL_M).round().clamp(1.0, (sx - 2) as f64) as usize;
                    let j = ((py + half.1) / CELL_M).round().clamp(1.0, (sy - 2) as f64) as usize;
                    let mut max_sum = 0.0f64;
                    for jj in j.saturating_sub(1)..=(j + 1).min(sy - 2) {
                        for ii in i.saturating_sub(1)..=(i + 1).min(sx - 2) {
                            let gx = (heights[jj * sx + ii + 1] - heights[jj * sx + ii])
                                .abs()
                                .max(
                                    (heights[(jj + 1) * sx + ii + 1] - heights[(jj + 1) * sx + ii])
                                        .abs(),
                                );
                            let gy = (heights[(jj + 1) * sx + ii] - heights[jj * sx + ii])
                                .abs()
                                .max(
                                    (heights[(jj + 1) * sx + ii + 1] - heights[jj * sx + ii + 1])
                                        .abs(),
                                );
                            max_sum = max_sum.max((gx + gy) / CELL_M);
                        }
                    }
                    let passable_t = terrain_rules
                        .types
                        .get(usize::from(terrain[j * sx + i]))
                        .is_some_and(|tt| tt.passable);
                    if passable_t && max_sum <= max_grade {
                        open_above += 1;
                        if open_above == 1 {
                            first_open = (px, py);
                        }
                    }
                }
            }
            if open_above > 0 {
                return Err(format!(
                    "tunnel {ti}: {open_above} interior point(s) have passable surface ground \
                     above the bore (e.g. at ({:.0}, {:.0}) m); terrain over a tunnel must be \
                     impassable rock or steeper than {}%",
                    first_open.0, first_open.1, terrain_rules.slope.max_grade_pct
                ));
            }
            tunnel_entries.push(entry);
        }
    }

    // Prompt 141: the ground under the viaduct spans (none on older maps).
    let spans = alpine::ground(&sketch.viaducts, &mut heights, &mut terrain, (sx, sy), half);
    // Prompt 144: the ground of stadiums and sports grounds (none on older maps).
    south::ground(&sketch, &mut heights, &mut terrain, (sx, sy), half)?;

    // Objects.
    let mut objects = Objects::sized_rect(
        &object_rules,
        &terrain,
        Random(Rng::new(seed ^ 0x6f62_6a73)),
        (width, depth),
    );
    for s in &sketch.start {
        objects
            .reserved
            .push(((s.position_m[0], s.position_m[1]), START_CLEAR_M - 5.0));
    }
    for s in &sketch.supply {
        objects
            .reserved
            .push(((s.position_m[0], s.position_m[1]), 6.0));
    }
    for b in &bridges {
        objects.reserved.push(((b.x, b.y), 22.0));
        // Prompt 146/255/256: the whole deck of a single-span bridge stays free.
        if b.kind == "env_bridge_steel_arch" {
            let along = if b.heading % 180 == 0 {
                (0.0, 1.0)
            } else if b.heading % 90 == 0 {
                (1.0, 0.0)
            } else {
                let rad = f64::from(b.heading).to_radians();
                (rad.sin(), -rad.cos())
            };
            // (Prompt 150/156: shorter arches keep less free.)
            let end = match b.variant {
                "Arch60" => 34.0,
                "Arch120" => 65.0,
                _ => 125.0,
            };
            let mut u = -end;
            while u <= end {
                objects
                    .reserved
                    .push(((b.x + along.0 * u, b.y + along.1 * u), 14.0));
                u += 10.0;
            }
        } else if matches!(
            b.kind,
            "env_bridge_stone_wide"
                | "env_bridge_harbor_pier"
                | "env_bridge_steel_girder"
                | "env_bridge_dock"
        ) {
            let rad = f64::from(b.heading).to_radians();
            let along = (rad.sin(), -rad.cos());
            let end = match (b.kind, b.variant) {
                ("env_bridge_harbor_pier", _) => 52.0,
                ("env_bridge_stone_wide", "Span44") => 26.0,
                ("env_bridge_stone_wide", _) => 32.0,
                ("env_bridge_steel_girder", _) => 30.0,
                _ => 20.0,
            };
            let mut u = -end;
            while u <= end {
                objects
                    .reserved
                    .push(((b.x + along.0 * u, b.y + along.1 * u), 13.0));
                u += 8.0;
            }
        }
    }
    objects.reserved.extend(tunnel_reserved);
    // Prompt 146: the beds of the canyon ramps stay free.
    if let Some(c) = &plan.canyon {
        c.reserve(&mut objects);
    }
    let mut works_missing = Vec::new();
    for w in &sketch.works {
        works_missing.append(&mut works(&mut objects, w)?);
    }
    // Prompt 124: trenches, wire and lanes (kept free of objects).
    let field_works = field_works(&sketch, mirror)?;
    for w in &field_works {
        let half_width = match w.kind {
            PreparedWorkKind::Trench => 4.5,
            PreparedWorkKind::CommTrench => 3.0,
            PreparedWorkKind::Wire => 2.0,
            PreparedWorkKind::MgNest | PreparedWorkKind::Dugout => 4.5,
            PreparedWorkKind::Foxhole => 2.5,
        };
        block_line(&mut objects, &w.points, half_width);
    }
    for lane in &sketch.lane {
        let points: Vec<(f64, f64)> = lane.points_m.iter().map(|p| (p[0], p[1])).collect();
        block_line(&mut objects, &points, lane.width_m / 2.0);
    }
    for m in sketch.marker.iter().chain(&sketch.supply) {
        if let Some(r) = m.flat_m {
            objects
                .reserved
                .push(((m.position_m[0], m.position_m[1]), r - 5.0));
        }
    }
    let garden = Garden {
        tree_kind: "env_tree_deciduous",
        trees: if biome == "winter" {
            &["Bare"]
        } else {
            &["OakYoung"]
        },
        fence: "env_fence_wood",
    };
    for b in &sketch.building {
        let variant = b.variant.clone().unwrap_or_else(|| "Intact".into());
        // Prompt 135: the iron tower stands over roads (open between its
        // feet); its whole square stays free of later objects. Prompt 136:
        // also over a supply point between its feet.
        if let Some(sim::objects::Shape::Feet {
            half_length,
            half_width,
            ..
        }) = object_rules.find(&b.kind, &variant).map(|k| k.shape)
        {
            let (x, y) = (b.position_m[0], b.position_m[1]);
            if objects.place_unchecked_on(&b.kind, &variant, (x, y), b.heading_deg, false) {
                let h = half_length.max(half_width).to_num::<f64>() + 2.0;
                objects.block(crate::gen_land::Rect {
                    x0: x - h,
                    y0: y - h,
                    x1: x + h,
                    y1: y + h,
                });
            }
            continue;
        }
        if b.on_water {
            objects.place_row(
                &b.kind,
                &variant,
                (b.position_m[0], b.position_m[1]),
                b.heading_deg,
            );
            continue;
        }
        if b.tight {
            let (x, y) = (b.position_m[0], b.position_m[1]);
            objects.place_row(&b.kind, &variant, (x, y), b.heading_deg);
            if let Some(k) = object_rules.find(&b.kind, &variant) {
                let (hl, hw) = match k.shape {
                    sim::objects::Shape::Box {
                        half_length,
                        half_width,
                    } => (half_length.to_num::<f64>(), half_width.to_num::<f64>()),
                    sim::objects::Shape::Feet {
                        half_length,
                        half_width,
                        ..
                    } => (half_length.to_num::<f64>(), half_width.to_num::<f64>()),
                    sim::objects::Shape::Circle { radius } => {
                        let r = radius.to_num::<f64>();
                        (r, r)
                    }
                };
                // Block trees/props along the actual rotated footprint (small boxes along its major axis)
                let rad = f64::from(b.heading_deg).to_radians();
                let (fx, fy) = (rad.sin(), -rad.cos());
                let (rx, ry) = (rad.cos(), rad.sin());
                let steps_l = ((hl * 2.0) / 8.0).ceil().max(1.0) as i32;
                let steps_w = ((hw * 2.0) / 8.0).ceil().max(1.0) as i32;
                let dl = (hl * 2.0) / f64::from(steps_l);
                let dw = (hw * 2.0) / f64::from(steps_w);
                let pad = (dl.min(dw) * 0.55).max(2.0);
                for il in 0..steps_l {
                    let ul = -hl + (f64::from(il) + 0.5) * dl;
                    for iw in 0..steps_w {
                        let uw = -hw + (f64::from(iw) + 0.5) * dw;
                        let px = x + ul * fx + uw * rx;
                        let py = y + ul * fy + uw * ry;
                        objects.block(crate::gen_land::Rect {
                            x0: px - pad,
                            y0: py - pad,
                            x1: px + pad,
                            y1: py + pad,
                        });
                    }
                }
            }
            continue;
        }
        if b.on_paved {
            objects.place_on_road(
                &b.kind,
                &variant,
                (b.position_m[0], b.position_m[1]),
                b.heading_deg,
                0.5,
            );
            continue;
        }
        objects.place(
            &b.kind,
            &variant,
            (b.position_m[0], b.position_m[1]),
            b.heading_deg,
            0.5,
        );
    }
    // Prompt 141: viaduct spans, churches, rail yards, airfields (none on
    // older maps).
    let alpine_pieces = alpine::place(&mut objects, &sketch, &spans, seed);
    // Prompt 155: factories, freight trains, and harbor quays (none on older maps).
    let _industrial_pieces = industrial::place(&mut objects, &sketch, seed);
    // Prompt 144: stadiums, palazzi and sports grounds (none on older maps).
    let south_pieces = south::place(&mut objects, &sketch, &plan.ways[crossings.len()..], seed);
    // Prompt 134: city blocks, palaces and quadrangles (none on older maps).
    let city_report = city::city(
        &mut objects,
        &sketch.city_block,
        &sketch.city_quarter,
        &sketch.palace,
        &sketch.quad,
        &landmarks::Landmarks {
            halls: &sketch.council_hall,
            palaces: &sketch.city_palace,
            stations: &sketch.station,
            plants: &sketch.power_station,
        },
        &biome,
        seed,
        half,
        (sx, sy),
        &south::keep_out(&sketch),
    )?;
    // Prompt 139: castle ruins (none on older maps).
    let ruin_pieces = spa_town::castle_ruins(&mut objects, &sketch.castle_ruin, seed);
    // Prompt 136: the trees of the avenues.
    for (a, way) in sketch.avenue.iter().zip(&plan.ways[avenue_ways..]) {
        avenue_trees(&mut objects, a, way, &plan.ways, &sketch, &biome);
    }
    for f in &sketch.farm {
        objects.farmstead((f.center_m[0], f.center_m[1]), &garden, &f.house, false);
    }
    // Prompt 151: rows of gabled houses (none on older maps).
    let gable_houses = polder::gable_rows(&mut objects, &object_rules, &sketch.gable_row, seed)?;
    for r in &sketch.row {
        let (a, b) = ((r.from_m[0], r.from_m[1]), (r.to_m[0], r.to_m[1]));
        let len = dist(a, b);
        let (dx, dy) = ((b.0 - a.0) / len, (b.1 - a.1) / len);
        // Long sides across the row (staggered huts and barracks).
        let heading = (heading_of(dx, dy) + 90) % 360;
        let mut t = 0.0;
        let mut k = 0;
        while t <= len {
            let kind = &r.kinds[k % r.kinds.len()];
            let variant = match &r.variant {
                Some(v) => v.as_str(),
                None => variant_of(&mut objects, r.damaged),
            };
            objects.place(kind, variant, (a.0 + dx * t, a.1 + dy * t), heading, 0.5);
            t += r.gap_m + 8.0;
            k += 1;
        }
    }
    for r in &sketch.ring {
        for k in 0..r.count {
            // Angle by a polynomial-free walk: points on the ellipse from the
            // unit circle by rotation steps (no trigonometry).
            let (c, s) = unit_circle(k, r.count);
            let p = (
                r.center_m[0] + c * r.radius_m[0],
                r.center_m[1] + s * r.radius_m[1],
            );
            let heading = heading_of(-s * r.radius_m[0], c * r.radius_m[1]);
            let kind = &r.kinds[k as usize % r.kinds.len()];
            // Walls, fences and hedges (a walled height, stage 3) are
            // segments that touch.
            let segment = ["env_wall", "env_fence", "env_hedge"]
                .iter()
                .any(|w| kind.starts_with(w));
            let (variant, margin) = if segment {
                ("Segment", -0.05)
            } else {
                (variant_of(&mut objects, r.damaged), 0.4)
            };
            objects.place(kind, variant, p, heading, margin);
        }
    }
    let mut terrace_houses = 0;
    for t in &sketch.town {
        if t.terrace {
            // Prompt 139: closed rows of the old town.
            terrace_houses += spa_town::terrace(
                &mut objects,
                &object_rules,
                t,
                &plan.ways[crossings.len()..],
                seed,
            );
            continue;
        }
        town(
            &mut objects,
            &object_rules,
            t,
            &plan.ways[crossings.len()..],
        );
    }
    for v in &sketch.village {
        village(&mut objects, v, &plan.ways);
    }
    // Prompt 139: villa quarters.
    let villa_count = spa_town::villas(
        &mut objects,
        &object_rules,
        &sketch.villas,
        &plan.ways[crossings.len()..],
        &biome,
        seed,
    )?;
    // Prompt 144: palazzine quarters (none on older maps).
    let palazzine = south::palazzine(
        &mut objects,
        &object_rules,
        &sketch.palazzine,
        &plan.ways[crossings.len()..],
        &biome,
        seed,
    );
    for c in &sketch.camp {
        camp(&mut objects, c, &plan.ways);
    }
    for pl in &sketch.plank {
        plank_road(&mut objects, pl);
    }
    for h in &sketch.hedge {
        hedge_line(&mut objects, h, &plan.ways);
    }
    for f in &sketch.fence {
        fence_line(&mut objects, f, &plan.ways);
    }
    for g in &sketch.garden {
        garden_beds(&mut objects, g, &plan.ways);
    }
    // Prompt 151: willows, cattle fences and canal tree rows (none on
    // older maps).
    if let Some(land) = &plan.land {
        polder::place(&mut objects, land, &sketch, &biome, seed);
    }
    cliff_lines(
        &mut objects,
        &sketch,
        &plan.ways,
        &bridges,
        &plan.mesas,
        &biome,
        seed,
    );
    // Prompt 147: hedgerow banks, gaps, gates and field objects of the
    // bocage areas (none on older maps).
    let bocage_report = bocage::place(
        &mut objects,
        &lattices,
        &zones,
        &plan.ways,
        &|x, y| {
            let i = ((x + half.0) / CELL_M).round().clamp(0.0, (sx - 1) as f64) as usize;
            let j = ((y + half.1) / CELL_M).round().clamp(0.0, (sy - 1) as f64) as usize;
            terrain[j * sx + i]
        },
        half,
        &biome,
    );
    // Prompt 128: boulders that stop vehicles on the climbs for infantry
    // (none on maps without climbs).
    wadi_stoppers(&mut objects, &sketch.wadi, &bridges);
    let stoppers = climb_stoppers(&mut objects, &plan.mesas)
        + slope_stoppers(&mut objects, &plan.mesas, &plan.fray)
        // Prompt 150: the climbs of canyons.
        + plan
            .canyon
            .as_ref()
            .map_or(0, |c| c.climb_stoppers(&mut objects));
    let boulders = mesa_boulders(&mut objects, &plan.mesas, &plan.fray, seed) + stoppers;
    for r in &sketch.rail {
        let points: Vec<(f64, f64)> = r.points_m.iter().map(|p| (p[0], p[1])).collect();
        objects.poles(&Way::new(&points, RAIL_BED_M, DIRT_TRACK), 7.0);
    }
    // Prompt 149: stepping stones (fords for infantry only; none before).
    let stepping = ford_stops(&mut objects, &crossings, &sketch.crossing, &|x, y| {
        let i = ((x + half.0) / CELL_M).round().clamp(0.0, (sx - 1) as f64) as usize;
        let j = ((y + half.1) / CELL_M).round().clamp(0.0, (sy - 1) as f64) as usize;
        matches!(terrain[j * sx + i], SHALLOW_WATER | DEEP_WATER)
    });
    let field_at = |x: f64, y: f64, terrain: &[u8]| {
        let i = ((x + half.0) / CELL_M).round().clamp(0.0, (sx - 1) as f64) as usize;
        let j = ((y + half.1) / CELL_M).round().clamp(0.0, (sy - 1) as f64) as usize;
        matches!(
            terrain[j * sx + i],
            FIELD_GRAIN | FIELD_GREEN | FIELD_PLOUGHED | SAND | SHALLOW_WATER | DEEP_WATER
        )
    };
    // Prompt 140: the steepest grade of the ground around a point (largest
    // of the differences to the four neighbour samples over 2 m).
    let grade_at = |x: f64, y: f64| {
        let i = ((x + half.0) / CELL_M).round().clamp(1.0, (sx - 2) as f64) as usize;
        let j = ((y + half.1) / CELL_M).round().clamp(1.0, (sy - 2) as f64) as usize;
        let h = heights[j * sx + i];
        [
            heights[j * sx + i - 1],
            heights[j * sx + i + 1],
            heights[(j - 1) * sx + i],
            heights[(j + 1) * sx + i],
        ]
        .iter()
        .map(|o| (o - h).abs() / CELL_M)
        .fold(0.0, f64::max)
    };
    let height_at = |x: f64, y: f64| {
        let i = ((x + half.0) / CELL_M).round().clamp(0.0, (sx - 1) as f64) as usize;
        let j = ((y + half.1) / CELL_M).round().clamp(0.0, (sy - 1) as f64) as usize;
        heights[j * sx + i]
    };
    for (n, w) in sketch.wood.iter().enumerate() {
        let list = stands(&w.kind, &biome);
        let polygon = w.polygon_m.clone();
        let stand_noise = noise(seed, 10 + n as u64, 60.0);
        let area = bounds(&polygon);
        let max_grade = w.max_grade.unwrap_or(f64::INFINITY);
        // Prompt 150: the tree line; forest only on the mountain sides.
        let max_height = w.max_height_m.unwrap_or(f64::INFINITY);
        let min_grade = w.min_grade.unwrap_or(0.0);
        objects.wood(
            &list,
            w.spacing_m.unwrap_or(6.5),
            area,
            &|x, y| {
                inside((x, y), &polygon)
                    && !field_at(x, y, &terrain)
                    && (max_grade.is_infinite() || grade_at(x, y) <= max_grade)
                    && (max_height.is_infinite() || height_at(x, y) <= max_height)
                    && (min_grade <= 0.0 || grade_at(x, y) >= min_grade)
            },
            &stand_noise,
        );
    }
    for (n, w) in sketch.scatter.iter().enumerate() {
        let list = stands(&w.kind, &biome);
        let polygon = w.polygon_m.clone();
        let stand_noise = noise(seed, 40 + n as u64, 60.0);
        let clump = noise(seed, 60 + n as u64, 70.0);
        let area = bounds(&polygon);
        // Prompt 150: the tree line and the steepness limits of woods.
        let max_grade = w.max_grade.unwrap_or(f64::INFINITY);
        let max_height = w.max_height_m.unwrap_or(f64::INFINITY);
        objects.wood(
            &list,
            w.spacing_m.unwrap_or(30.0),
            area,
            &|x, y| {
                inside((x, y), &polygon)
                    && !field_at(x, y, &terrain)
                    && clump.at(x, y) > 0.45
                    && (max_grade.is_infinite() || grade_at(x, y) <= max_grade)
                    && (max_height.is_infinite() || height_at(x, y) <= max_height)
            },
            &stand_noise,
        );
    }
    let mut summary = format!(
        "{} buildings, {} trees, {} other objects, {} bridges",
        objects.buildings,
        objects.trees,
        objects.other,
        bridges.len()
    );
    if stepping > 0 {
        summary.push_str(&format!(
            ", {stepping} boulders and stones at stepping stones"
        ));
    }
    if gable_houses > 0 {
        summary.push_str(&format!(", {gable_houses} gabled houses in rows"));
    }
    if alpine_pieces > 0 {
        summary.push_str(&format!(
            ", {alpine_pieces} pieces of viaducts, churches, rail yards and airfields"
        ));
    }
    if ruin_pieces + terrace_houses + villa_count > 0 {
        summary.push_str(&format!(
            ", {ruin_pieces} castle ruin pieces, {terrace_houses} terrace houses, {villa_count} villas"
        ));
    }
    if !bocage_report.fields.is_empty() {
        let mut per = [0usize; 5];
        for f in &bocage_report.fields {
            per[(f.2 as usize).min(4)] += 1;
        }
        summary.push_str(&format!(
            ", bocage: {} fields (gaps 0/1/2/3/4+: {}/{}/{}/{}/{}), {} bank pieces, {} gaps ({} wider than 9 m)",
            bocage_report.fields.len(),
            per[0],
            per[1],
            per[2],
            per[3],
            per[4],
            bocage_report.pieces,
            bocage_report.gaps.len(),
            bocage_report.wide_gaps
        ));
        if std::env::var_os("BOCAGE_DEBUG").is_some() {
            for f in &bocage_report.fields {
                eprintln!(
                    "field ({:.0}, {:.0}) {:.0} m2 {} gaps",
                    f.0.0, f.0.1, f.1, f.2
                );
            }
            for g in &bocage_report.gaps {
                eprintln!(
                    "gap ({:.0}, {:.0}) {} {} {:.1} m",
                    g.0.0, g.0.1, g.1 as i64, g.2 as i64, g.3
                );
            }
        }
    }
    if south_pieces + palazzine > 0 {
        summary.push_str(&format!(
            ", {south_pieces} pieces of stadiums, palazzi and sports grounds, {palazzine} palazzine"
        ));
    }
    if city_report.blocks > 0 || city_report.houses > 0 {
        summary.push_str(&format!(
            ", {} city blocks with {} houses ({} pieces left out on roads or water)",
            city_report.blocks, city_report.houses, city_report.left_out
        ));
    }
    let mut rows = vec![
        format!(
            "# Generated by `cli gen-sketch {}` from data/map_sketches (prompt 088, docs/MAPS.md). Rules: data/objects.toml.",
            options.name
        ),
        CSV_HEADER.to_string(),
    ];
    for b in &bridges {
        rows.push(format!(
            "{},{},{},{},{}",
            b.kind,
            b.variant,
            (b.x * 1000.0).round() as i64,
            (b.y * 1000.0).round() as i64,
            b.heading
        ));
    }
    rows.extend(footbridge_stops(
        &bridges,
        &crossings,
        &sketch.crossing,
        mirror,
    )?);
    let mut object_rows = std::mem::take(&mut objects.rows);
    drop(objects);
    let scenery = scenery_rows(&sketch, seed, &bridges, &|x, y| {
        let i = ((x + half.0) / CELL_M).round().clamp(0.0, (sx - 1) as f64) as usize;
        let j = ((y + half.1) / CELL_M).round().clamp(0.0, (sy - 1) as f64) as usize;
        matches!(terrain[j * sx + i], SHALLOW_WATER | DEEP_WATER)
    });
    let mut summary = if scenery.is_empty() {
        summary
    } else {
        format!("{summary}, {} piers and stones", scenery.len())
    };
    object_rows.extend(scenery);
    // Prompt 126: ramp markers (with their images on symmetric maps).
    let mut mesa_markers: Vec<(String, (f64, f64))> = Vec::new();
    if !plan.mesas.is_empty() {
        let mut ramps = Vec::new();
        for m in &plan.mesas {
            for e in &m.edges {
                for r in &e.ramps {
                    let (t, f) = (r.top(0.0), r.foot());
                    ramps.push(format!(
                        "({:.0}, {:.0})->({:.0}, {:.0})",
                        t.0, t.1, f.0, f.1
                    ));
                }
                // Prompt 129: ramps along lines with their length and grade.
                for r in &e.paths {
                    let (f, t) = (r.points[0], r.top(0.0));
                    ramps.push(format!(
                        "({:.0}, {:.0})->({:.0}, {:.0}) along {:.0} m at {:.1} %",
                        t.0,
                        t.1,
                        f.0,
                        f.1,
                        r.len,
                        (e.hi - e.lo) / r.len * 100.0
                    ));
                }
            }
            mesa_markers.extend(m.markers());
        }
        if let Some(mirror) = mirror {
            let images: Vec<(String, (f64, f64))> = mesa_markers
                .iter()
                .map(|(n, p)| (format!("{n}_image"), mirror.map(*p)))
                .collect();
            mesa_markers.extend(images);
        }
        summary = format!(
            "{summary}; {} mesas, {boulders} boulders, ramps top->foot: {}",
            plan.mesas.len(),
            ramps.join(" ")
        );
    }
    // Prompt 146: markers at the foot and the top of every canyon ramp.
    if let Some(c) = &plan.canyon {
        mesa_markers.extend(c.markers());
        if !c.ramps.is_empty() {
            summary = format!("{summary}; canyon ramps: {}", c.report());
        }
    }
    if let Some(m) = mirror {
        object_rows = mirror_rows(object_rows, &object_rules, m, &|p| {
            sketch.unmirrored_at(p) > 0.0
        })?;
        summary = format!(
            "{summary} (objects in the {} half), {} object rows after mirroring",
            m.half_name(),
            object_rows.len()
        );
    }
    if !works_missing.is_empty() {
        summary = format!(
            "{summary}; field works that did not fit: {}",
            works_missing.join(", ")
        );
    }
    rows.extend(object_rows);

    // Prompt 124: craters (on the final ground and terrain) and the
    // prepared ground of map.toml.
    let craters = crater_fields(
        &sketch,
        seed,
        mirror,
        &CraterKeepOut {
            works: &field_works,
            bridges: &bridges,
            flats: &flat_spots,
            terrain: &|x, y| {
                let i = ((x + half.0) / CELL_M).round().clamp(0.0, (sx - 1) as f64) as usize;
                let j = ((y + half.1) / CELL_M).round().clamp(0.0, (sy - 1) as f64) as usize;
                terrain[j * sx + i]
            },
        },
    );
    let prepared = prepared_ground(&field_works, &craters, &puddles);
    if prepared.has_ground() || !prepared.puddles.is_empty() {
        summary = format!(
            "{summary}; prepared: {} field works, {} craters ({} with water), {} puddles",
            prepared.works.len(),
            prepared.craters.len(),
            prepared.craters.iter().filter(|c| c.water).count(),
            prepared.puddles.len()
        );
    }

    // Files.
    let low = heights.iter().copied().fold(f64::MAX, f64::min);
    let high = heights.iter().copied().fold(f64::MIN, f64::max);
    // Prompt 142: up to 300 m (alpine_city: snow summits over 200 m
    // mountains; 4.6 mm height steps); 250 m before. Prompt 150: up to
    // 500 m (snow_pass: a gorge under 400 m summits; 7.7 mm steps).
    if high - low > 500.0 {
        return Err(format!("relief of {:.1} m is too high", high - low));
    }
    // 1 mm steps up to 60 m of relief (every sketch map before prompt 122),
    // coarser above (16-bit PNG).
    let step_mm: u32 = if high - low > 60.0 {
        ((high - low + 2.0) * 1000.0 / 65535.0).ceil() as u32
    } else {
        1
    };
    let base_mm = ((low - 1.0).floor() * 1000.0) as i32;
    let encoded: Vec<u8> = heights
        .iter()
        .flat_map(|h| {
            let value = ((h * 1000.0 - f64::from(base_mm)) / f64::from(step_mm)).round();
            (value.clamp(0.0, 65535.0) as u16).to_be_bytes()
        })
        .collect();
    std::fs::create_dir_all(options.out).map_err(|e| e.to_string())?;
    let size = (sx as u32, sy as u32);
    write_png_rect(&options.out.join("height.png"), size, &encoded, None)?;
    let palette: Vec<u8> = terrain_rules
        .types
        .iter()
        .flat_map(|t| {
            [
                (t.debug_color >> 16) as u8,
                (t.debug_color >> 8) as u8,
                t.debug_color as u8,
            ]
        })
        .collect();
    write_png_rect(
        &options.out.join("terrain.png"),
        size,
        &terrain,
        Some(palette),
    )?;
    let mut csv = rows.join("\n");
    csv.push('\n');
    std::fs::write(options.out.join("objects.csv"), csv).map_err(|e| e.to_string())?;

    let name = options.name;
    // Prompt 247: the purpose of the map, passed through from the sketch.
    let tags = sketch.tags.as_deref().map_or(String::new(), |t| {
        format!("{}\n", sim::MapTag::toml_line(t))
    });
    let mut toml = String::new();
    let _ = write!(
        toml,
        "# Generated by `cli gen-sketch {name}` from data/map_sketches/ (prompt 088);\n\
         # change the sketch and generate again (docs/MAPS.md).\n\
         name = \"{name}\"\n\
         generator = \"cli gen-sketch {name}\"\n\
         {tags}\
         cell_size_mm = 2000\n\
         samples = [{}, {}]\n\
         height_base_mm = {base_mm}\n\
         height_step_mm = {step_mm}\n\
         biome = \"{biome}\"\n",
        sx, sy,
    );
    if let Some(look) = &sketch.look {
        let _ = writeln!(toml, "look = \"{look}\"");
    }
    let _ = writeln!(
        toml,
        "water_flow_deg = {}",
        sketch.water_flow_deg.unwrap_or(180)
    );
    if let Some(weather) = &sketch.weather {
        let _ = writeln!(toml, "weather = \"{weather}\"");
    }
    for s in &sketch.start {
        let _ = write!(
            toml,
            "\n[[start]]\nplayer = {}\nteam = {}\nposition_m = [{}, {}]\n",
            s.player,
            s.team,
            s.position_m[0].round() as i32,
            s.position_m[1].round() as i32
        );
    }
    for m in sketch.supply.iter().chain(&sketch.marker) {
        let _ = write!(
            toml,
            "\n[[marker]]\nname = \"{}\"\nposition_m = [{}, {}]\n",
            m.name,
            m.position_m[0].round() as i32,
            m.position_m[1].round() as i32
        );
    }
    for (n, w) in sketch.waterfall.iter().enumerate() {
        for (end, p) in [("top", w.top_m), ("foot", w.foot_m)] {
            let _ = write!(
                toml,
                "\n[[marker]]\nname = \"waterfall_{}_{end}\"\nposition_m = [{}, {}]\n",
                n + 1,
                p[0].round() as i32,
                p[1].round() as i32
            );
        }
    }
    for (name, p) in &mesa_markers {
        let _ = write!(
            toml,
            "\n[[marker]]\nname = \"{name}\"\nposition_m = [{}, {}]\n",
            p.0.round() as i32,
            p.1.round() as i32
        );
    }
    for te in &tunnel_entries {
        let pts: Vec<String> = te
            .points_m
            .iter()
            .map(|p| format!("[{}, {}]", p[0], p[1]))
            .collect();
        let _ = write!(
            toml,
            "\n[[tunnel]]\nkind = \"{}\"\npoints_m = [{}]\n",
            te.kind.name(),
            pts.join(", ")
        );
        if let Some(w) = te.width_mm {
            let _ = writeln!(toml, "width_mm = {w}");
        }
        if let Some(ch) = te.clearance_height_mm {
            let _ = writeln!(toml, "clearance_height_mm = {ch}");
        }
        if let Some(cw) = te.clearance_width_mm {
            let _ = writeln!(toml, "clearance_width_mm = {cw}");
        }
        if let Some([h0, h1]) = te.portal_heights_mm {
            let _ = writeln!(toml, "portal_heights_mm = [{h0}, {h1}]");
        }
    }
    toml.push_str(&prepared.to_toml());
    std::fs::write(options.out.join("map.toml"), toml).map_err(|e| e.to_string())?;
    Ok((
        format!(
            "wrote {}: {sx} x {sy} samples, heights {low:.2} .. {high:.2} m, {summary}",
            options.out.display(),
        ),
        bocage_report,
    ))
}

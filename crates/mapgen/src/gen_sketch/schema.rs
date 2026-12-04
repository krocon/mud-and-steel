//! Sketch TOML schema and loader (prompt 088).

use super::mesa::MesaDef;
use super::plan::{edge_distance, inside, polyline_distance};
use crate::gen_land::{dist, smoothstep};
use serde::Deserialize;
use std::path::Path;

// --- The sketch -----------------------------------------------------------

pub(super) type P = [f64; 2];

#[derive(Deserialize, Default, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Sketch {
    #[serde(default)]
    pub(super) name: String,
    /// Another sketch this one changes (only the fields named here).
    #[serde(default)]
    pub(super) base: Option<String>,
    #[serde(default)]
    pub(super) size_m: Option<[u32; 2]>,
    #[serde(default)]
    pub(super) biome: Option<String>,
    #[serde(default)]
    pub(super) weather: Option<String>,
    /// Purpose of the map (prompt 247), written to `map.toml` as it is.
    #[serde(default)]
    pub(super) tags: Option<Vec<sim::MapTag>>,
    #[serde(default)]
    pub(super) seed: Option<u64>,
    #[serde(default)]
    pub(super) water_flow_deg: Option<u32>,
    #[serde(default)]
    pub(super) start: Vec<StartDef>,
    #[serde(default)]
    pub(super) supply: Vec<Named>,
    #[serde(default)]
    pub(super) marker: Vec<Named>,
    #[serde(default)]
    pub(super) river: Vec<RiverDef>,
    #[serde(default)]
    pub(super) island: Vec<Island>,
    #[serde(default)]
    pub(super) lake: Vec<Area>,
    #[serde(default)]
    pub(super) crossing: Vec<CrossingDef>,
    #[serde(default)]
    pub(super) road: Vec<RoadDef>,
    #[serde(default)]
    pub(super) ring_road: Vec<RingRoad>,
    #[serde(default)]
    pub(super) square: Vec<Area>,
    #[serde(default)]
    pub(super) wood: Vec<Area>,
    #[serde(default)]
    pub(super) scatter: Vec<Area>,
    #[serde(default)]
    pub(super) field: Vec<Area>,
    #[serde(default)]
    pub(super) row: Vec<Row>,
    #[serde(default)]
    pub(super) ring: Vec<Ring>,
    #[serde(default)]
    pub(super) farm: Vec<Farm>,
    #[serde(default)]
    pub(super) building: Vec<Building>,
    #[serde(default)]
    pub(super) hill: Vec<Hill>,
    #[serde(default)]
    pub(super) rail: Vec<Rail>,
    #[serde(default)]
    pub(super) paint: Vec<Paint>,
    #[serde(default)]
    pub(super) village: Vec<Village>,
    /// True: everything outside the `land` polygons is sea (stage 2).
    #[serde(default)]
    pub(super) sea: bool,
    #[serde(default)]
    pub(super) land: Vec<Area>,
    #[serde(default)]
    pub(super) causeway: Vec<Strip>,
    #[serde(default)]
    pub(super) shoal: Vec<Strip>,
    /// Sea maps: water inside the land that belongs to the sea (lagoons,
    /// inlets), at the same level; polygons may overlap.
    #[serde(default)]
    pub(super) bay: Vec<Area>,
    #[serde(default)]
    pub(super) town: Vec<Town>,
    #[serde(default)]
    pub(super) patchwork: Vec<Patchwork>,
    /// Look on top of the biome (prompt 122): written to `map.toml`.
    #[serde(default)]
    pub(super) look: Option<String>,
    /// Waterfalls (prompt 122): presentation only, two markers each.
    #[serde(default)]
    pub(super) waterfall: Vec<Waterfall>,
    /// Timber piers into the water (prompt 122): scenery, block nothing.
    #[serde(default)]
    pub(super) pier: Vec<Pier>,
    /// Rapids (prompt 122): stones in the water along a line.
    #[serde(default)]
    pub(super) rapids: Vec<Rapids>,
    /// Prompt 123: `"north"` makes the map mirror-symmetric: the north half
    /// (up to the path cell center line next to y = 0) is generated and
    /// copied, mirrored, onto the south half (ground, terrain, objects).
    /// Prompt 124: `"point"` turns the north half by 180°. Prompt 130:
    /// `"west"` mirrors the west half onto the east half (west against
    /// east).
    #[serde(default)]
    pub(super) mirror: Option<String>,
    /// Prompt 123: prepared positions of field works (gun pits, bunkers,
    /// trenches) facing the enemy.
    #[serde(default)]
    pub(super) works: Vec<Works>,
    /// Prompt 124: trench lines (prepared field works of the map).
    #[serde(default)]
    pub(super) trench: Vec<TrenchDef>,
    /// Prompt 124: barbed wire along lines, with gaps.
    #[serde(default)]
    pub(super) wire: Vec<WireDef>,
    /// Prompt 248: foxholes at points (prepared field works of the map).
    #[serde(default)]
    pub(super) foxholes: Vec<FoxholesDef>,
    /// Prompt 124: lanes kept free of craters, wire and objects (ways for
    /// vehicles through a crater field).
    #[serde(default)]
    pub(super) lane: Vec<Strip>,
    /// Prompt 124: shell crater fields (prepared craters of the map).
    #[serde(default)]
    pub(super) crater_field: Vec<CraterField>,
    /// Prompt 124: wet hollows with puddles.
    #[serde(default)]
    pub(super) marsh: Vec<Marsh>,
    /// Prompt 124: camps of tents, dumps and stores.
    #[serde(default)]
    pub(super) camp: Vec<Camp>,
    /// Prompt 202: plank roads over mud (pieces of `env_plank_road` end to
    /// end along the line; pieces that would overlap something are left out).
    #[serde(default)]
    pub(super) plank: Vec<PlankDef>,
    /// Prompt 221: continuous Bocage hedgerows (`env_hedge` pieces end to end
    /// along polylines, breaking automatically where ways cross).
    #[serde(default)]
    pub(super) hedge: Vec<HedgeDef>,
    /// Prompt 226: wooden fence or pasture-post polylines (`env_fence_wood` or
    /// `env_fence_picket` pieces along polylines, breaking where ways cross).
    #[serde(default)]
    pub(super) fence: Vec<FenceDef>,
    /// Prompt 241: compact rural vegetable garden beds (parallel green crop rows
    /// over dark ploughed soil, optionally enclosed by a picket fence).
    #[serde(default)]
    pub(super) garden: Vec<GardenDef>,
    /// Prompt 133: dry river beds (wadis), see [`WadiDef`].
    #[serde(default)]
    pub(super) wadi: Vec<WadiDef>,
    /// Prompt 126: table mountains with steps, hollows and ramps.
    #[serde(default)]
    pub(super) mesa: Vec<MesaDef>,
    /// Prompt 146: canyons cut into a plain (branches with terraces).
    #[serde(default)]
    pub(super) canyon: Vec<super::canyon::CanyonDef>,
    /// Prompt 146: ramps from a canyon's floor or terraces to a higher level.
    #[serde(default)]
    pub(super) canyon_ramp: Vec<super::canyon::CanyonRampDef>,
    /// Prompt 150: a mountain range of rock cones over the canyons' plain.
    #[serde(default)]
    pub(super) range: Option<super::canyon::RangeDef>,
    /// Prompt 243: modular rock cliff walls (`env_rock_cliff`) along polylines.
    #[serde(default)]
    pub(super) cliff: Vec<CliffDef>,
    /// Prompt 148: tunnels through rock massifs (`[[tunnel]]`).
    #[serde(default)]
    pub(super) tunnel: Vec<TunnelDef>,
    /// Prompt 134: street blocks of city houses around a court.
    #[serde(default)]
    pub(super) city_block: Vec<super::city::CityBlockDef>,
    /// Prompt 134: quarters whose blocks are found between the roads.
    #[serde(default)]
    pub(super) city_quarter: Vec<super::city::CityQuarterDef>,
    /// Prompt 134: palaces of two curved wings with pavilions.
    #[serde(default)]
    pub(super) palace: Vec<super::city::PalaceDef>,
    /// Prompt 134: quadrangles of wings and corner pieces.
    #[serde(default)]
    pub(super) quad: Vec<super::city::QuadDef>,
    /// Prompt 136: roads with rows of trees on them (boulevards, quays).
    #[serde(default)]
    pub(super) avenue: Vec<AvenueDef>,
    /// Prompt 137: a neo-gothic council hall on a quay with its clock tower.
    #[serde(default)]
    pub(super) council_hall: Vec<super::landmarks::CouncilHallDef>,
    /// Prompt 137: a classicist city palace behind a forecourt.
    #[serde(default)]
    pub(super) city_palace: Vec<super::landmarks::CityPalaceDef>,
    /// Prompt 137: a terminal station (head building, train shed, tracks).
    #[serde(default)]
    pub(super) station: Vec<super::landmarks::StationDef>,
    /// Prompt 137: a power station with its chimney and coal yard.
    #[serde(default)]
    pub(super) power_station: Vec<super::landmarks::PowerStationDef>,
    /// Prompt 136: areas a symmetric map leaves as drawn (landmarks that
    /// differ between the halves), see [`Self::unmirrored_at`].
    #[serde(default)]
    pub(super) unmirrored: Vec<Area>,
    /// Prompt 139: castle ruins from a ring wall outline.
    #[serde(default)]
    pub(super) castle_ruin: Vec<super::spa_town::CastleRuinDef>,
    /// Prompt 139: villa quarters: plots along the roads, a villa with a
    /// garden, a fence, hedge or wall and trees on each.
    #[serde(default)]
    pub(super) villas: Vec<super::spa_town::VillasDef>,
    /// Prompt 141: airfields (runway, apron, hangars, control building).
    #[serde(default)]
    pub(super) airfield: Vec<super::alpine::AirfieldDef>,
    /// Prompt 141: rail yards (tracks, platforms, station, engine shed).
    #[serde(default)]
    pub(super) rail_yard: Vec<super::alpine::RailYardDef>,
    /// Prompt 141: the baroque church in its pieces.
    #[serde(default)]
    pub(super) cathedral: Vec<super::alpine::CathedralDef>,
    /// Prompt 141: the viaduct sections cut out of the rails (not read).
    #[serde(skip)]
    pub(super) viaducts: Vec<super::alpine::ViaductRun>,
    /// Prompt 144: open stadiums of stand pieces round a field and track.
    #[serde(default)]
    pub(super) stadium: Vec<super::south::StadiumDef>,
    /// Prompt 144: palazzi: wings and corner pieces round a court.
    #[serde(default)]
    pub(super) palazzo: Vec<super::south::PalazzoDef>,
    /// Prompt 144: quarters of palazzine on plots along the roads.
    #[serde(default)]
    pub(super) palazzine: Vec<super::south::PalazzineDef>,
    /// Prompt 144: football fields, tennis courts and running tracks.
    #[serde(default)]
    pub(super) sports_ground: Vec<super::south::SportsGroundDef>,
    /// Prompt 147: bocage: small fields enclosed by hedgerow banks.
    #[serde(default)]
    pub(super) bocage: Vec<BocageDef>,
    /// Prompt 151: canals between steep banks, with dikes.
    #[serde(default)]
    pub(super) canal: Vec<super::polder::CanalDef>,
    /// Prompt 155: industrial factory compounds (`[[factory]]`).
    #[serde(default)]
    pub(super) factory: Vec<super::industrial::FactoryDef>,
    /// Prompt 155: standing freight trains along tracks (`[[train]]`).
    #[serde(default)]
    pub(super) train: Vec<super::industrial::TrainDef>,
    /// Prompt 155: harbor quays with cranes, rail, sheds, and freighters (`[[harbor]]`).
    #[serde(default)]
    pub(super) harbor: Vec<super::industrial::HarborDef>,
    /// Prompt 160: hillside vineyards (`[[vineyard]]`) with staked vine rows and optional hut.
    #[serde(default)]
    pub(super) vineyard: Vec<super::industrial::VineyardDef>,
    /// Prompt 151: earth dikes along lines.
    #[serde(default)]
    pub(super) dike: Vec<super::polder::DikeDef>,
    /// Prompt 151: polders: low land in strips between ditches.
    #[serde(default)]
    pub(super) polder: Vec<super::polder::PolderDef>,
    /// Prompt 151: closed rows of narrow gabled houses along streets.
    #[serde(default)]
    pub(super) gable_row: Vec<super::polder::GableRowDef>,
}

/// Prompt 147: bocage inside `polygon_m`: a lattice of irregular four-sided
/// fields of `size_m` (shortest, longest edge; default 120-280 m) turned
/// along `axis` (default east), hedgerow banks (`env_hedge_bank`) on every
/// field border, along both sides of every way through the area (lanes
/// between banks) and along the outline (`edge`, default true); every
/// field gets `gaps` (min, max; default 1, 2) gaps of one path cell for
/// vehicles, a share `three` (default 0.06) a third, placed so that a way
/// across several fields zigzags; a share `open` of the border runs stays
/// without bank (a low balk). Each field gets a crop from `kinds` (`grain`,
/// `green`, `ploughed`, `stubble` (grain with haystacks), `meadow`,
/// `orchard`; default grain, green, stubble, meadow, ploughed); `trees`
/// (default 0.25) and `thin` (default 0.05): shares of bank pieces with a
/// tree or a gap in the growth. Villages, towns, woods, fields, farms,
/// squares, lakes, camps, castle ruins, starts, supply points, crossings
/// and `exclude_m` polygons stay out. Own random stream (seed and index).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct BocageDef {
    pub(super) polygon_m: Vec<P>,
    #[serde(default)]
    pub(super) size_m: Option<P>,
    #[serde(default)]
    pub(super) gaps: Option<[u32; 2]>,
    #[serde(default)]
    pub(super) three: Option<f64>,
    #[serde(default)]
    pub(super) open: f64,
    #[serde(default)]
    pub(super) axis: Option<P>,
    #[serde(default)]
    pub(super) kinds: Vec<String>,
    #[serde(default)]
    pub(super) trees: Option<f64>,
    #[serde(default)]
    pub(super) thin: Option<f64>,
    #[serde(default)]
    pub(super) edge: Option<bool>,
    #[serde(default)]
    pub(super) exclude_m: Vec<Vec<P>>,
}

impl Sketch {
    /// Prompt 136: how far `p` lies inside an `[[unmirrored]]` area (m);
    /// negative outside every one (`NEG_INFINITY` without any).
    pub(super) fn unmirrored_at(&self, p: (f64, f64)) -> f64 {
        self.unmirrored_areas_at(p, true)
    }

    /// Prompt 149: as [`Self::unmirrored_at`], but over the areas whose
    /// ground (heights, terrain) stays as drawn: an area with
    /// `kind = "objects"` keeps only its objects and is mirrored like the
    /// rest of the ground (a church on one bank, a town hall on the other).
    pub(super) fn unmirrored_ground_at(&self, p: (f64, f64)) -> f64 {
        self.unmirrored_areas_at(p, false)
    }

    fn unmirrored_areas_at(&self, p: (f64, f64), objects: bool) -> f64 {
        self.unmirrored
            .iter()
            .filter(|a| objects || a.kind != "objects")
            .map(|a| {
                if inside(p, &a.polygon_m) {
                    edge_distance(p, &a.polygon_m)
                } else {
                    -edge_distance(p, &a.polygon_m)
                }
            })
            .fold(f64::NEG_INFINITY, f64::max)
    }
}

/// Prompt 136: a road (`width_m`, `points_m`, always paved) with rows of
/// trees at `rows_m` (offsets across the line, positive to the right of
/// its direction), `spacing_m` apart along it (default 12 m). Trees stand
/// on the road's own surface (a boulevard's sidewalks) or beside it, but
/// not within 3 m of another way, on water or on squares.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct AvenueDef {
    pub(super) width_m: f64,
    pub(super) points_m: Vec<P>,
    #[serde(default)]
    pub(super) rows_m: Vec<f64>,
    #[serde(default)]
    pub(super) spacing_m: Option<f64>,
}

/// A tunnel through an impassable mountain ridge (prompt 148).
/// First and last points are the two portals; intermediate points curve the bore.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct TunnelDef {
    /// `"road"` (default) or `"rail"`.
    #[serde(default = "default_tunnel_kind")]
    pub(super) kind: String,
    pub(super) points_m: Vec<P>,
    #[serde(default)]
    pub(super) width_mm: Option<u32>,
    #[serde(default)]
    pub(super) clearance_height_mm: Option<u32>,
    #[serde(default)]
    pub(super) clearance_width_mm: Option<u32>,
    /// Optional explicit sole heights `[portal 0, portal 1]` in meters.
    #[serde(default)]
    pub(super) portal_heights_m: Option<[f64; 2]>,
    /// Optional knife-edge rock ridge height (m) sculpted directly over the
    /// tunnel bore (leaving the portal forecourts level), ensuring the ground
    /// above the bore is steep impassable rock (one layer per cell).
    #[serde(default)]
    pub(super) ridge_m: Option<f64>,
    /// Optional lateral half-width (m, default 70) of the sculpted ridge across the bore.
    #[serde(default)]
    pub(super) ridge_width_m: Option<f64>,
}

fn default_tunnel_kind() -> String {
    "road".into()
}

const fn default_true() -> bool {
    true
}

/// A modular cliff wall (`env_rock_cliff`) along a polyline (prompt 243).
/// `facing_m` is a direction vector `[fx, fy]` (x east, y south) toward the
/// valley side so each module's steep `+X` showcase front faces the valley.
/// When `height_m > 0.0`, the generator shapes an upper slope/ledge behind
/// the wall (`-facing` side) with a clean foot on the valley side.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct CliffDef {
    pub(super) points_m: Vec<P>,
    pub(super) facing_m: P,
    #[serde(default)]
    pub(super) height_m: f64,
    #[serde(default = "default_true")]
    pub(super) boulders: bool,
    #[serde(default = "default_true")]
    pub(super) forest_top: bool,
}

/// A trench line (prompt 124). `fire`: the line becomes a zigzag trace of
/// teeth `tooth_m` long, every tooth a fire bay pushed `depth_m` towards
/// `facing_m` (a direction) over the middle of the tooth, with MG nests in
/// every `nest_every`-th bay and dugouts behind every `dugout_every`-th
/// tooth (0: none); the simulation digs it as a fire trench (which adds its
/// own small zigzag). `line`: a fire trench exactly along the points (a
/// hand-drawn trace of large jags, redans and closed works), with MG nests
/// at `nests_m` and dugouts at `dugouts_m`. `comm`: a straight
/// communication trench along the points. Both become prepared field works of the map (`map.toml`
/// `[[field_work]]`), dug before the first tick like an engineer's trench.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct TrenchDef {
    pub(super) kind: String,
    pub(super) points_m: Vec<P>,
    #[serde(default)]
    pub(super) tooth_m: Option<f64>,
    #[serde(default)]
    pub(super) depth_m: Option<f64>,
    #[serde(default)]
    pub(super) facing_m: Option<P>,
    #[serde(default)]
    pub(super) nest_every: u32,
    #[serde(default)]
    pub(super) dugout_every: u32,
    /// `line`: MG nests and dugouts at these points.
    #[serde(default)]
    pub(super) nests_m: Vec<P>,
    #[serde(default)]
    pub(super) dugouts_m: Vec<P>,
}

/// Foxholes (prompt 248): one prepared foxhole at every point, dug before
/// the first tick like the hole engineers dig with `Dig` `Foxhole`.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct FoxholesDef {
    pub(super) points_m: Vec<P>,
}

/// Barbed wire along a line (prompt 124): prepared wire works of the map,
/// cut open `gap_m` wide (default 16) at the points of `gaps_m` and where a
/// lane crosses.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct WireDef {
    pub(super) points_m: Vec<P>,
    #[serde(default)]
    pub(super) gaps_m: Vec<P>,
    #[serde(default)]
    pub(super) gap_m: Option<f64>,
}

/// A field of shell craters (prompt 124): about `density_ha` craters per
/// hectare inside the polygon (thinning out over `edge_m` towards the
/// outline), calibers drawn from `calibers` (`[mm, weight]`), a share
/// `water` with rain water in the bowl. They become prepared craters of
/// the map (`map.toml` `[[crater]]`), made before the first tick like
/// craters of shells. None on lanes, ways, water, near trenches, wire,
/// bridges, starts and supply points. Own random stream.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct CraterField {
    pub(super) polygon_m: Vec<P>,
    pub(super) density_ha: f64,
    pub(super) calibers: Vec<P>,
    #[serde(default)]
    pub(super) water: f64,
    #[serde(default)]
    pub(super) edge_m: Option<f64>,
}

/// Wet hollows (prompt 124): `count` puddles of `radius_m` (min, max)
/// inside the polygon: a shallow dip of mud with standing water (the water
/// is presentation only, `map.toml` `[[puddle]]`). Own random stream.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Marsh {
    pub(super) polygon_m: Vec<P>,
    pub(super) count: u32,
    pub(super) radius_m: P,
}

/// A camp (prompt 124): `count` objects of each item placed loosely inside
/// the polygon, turned along the nearest way.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Camp {
    pub(super) polygon_m: Vec<P>,
    pub(super) items: Vec<CampItem>,
}

/// A dry river bed (prompt 133): a gravel bed (dirt-track ground) `width_m` wide, `depth_m`
/// (default 3.5) below the ground, its rims falling over `WADI_RIM_M` (under
/// 60 % also on a slant to the path grid: infantry crosses everywhere);
/// rows of large boulders along both rims stop vehicles except at the fords
/// (`fords_m`: within `ford_m`, default 40 m, of the point the rims run out
/// over `WADI_FORD_RIM_M`) and at the bridges (a `[[crossing]]` on a wadi
/// spans its bed like water). No water.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct WadiDef {
    pub(super) width_m: f64,
    #[serde(default)]
    pub(super) depth_m: Option<f64>,
    pub(super) points_m: Vec<P>,
    #[serde(default)]
    pub(super) fords_m: Vec<P>,
    #[serde(default)]
    pub(super) ford_m: Option<f64>,
}

impl WadiDef {
    pub(super) const RIM_M: f64 = 14.0;
    pub(super) const FORD_RIM_M: f64 = 32.0;

    /// Width of the rim at `p`: long ramps at the fords.
    pub(super) fn rim(&self, p: (f64, f64)) -> f64 {
        let r = self.ford_m.unwrap_or(40.0);
        let fd = self
            .fords_m
            .iter()
            .map(|f| dist(p, (f[0], f[1])))
            .fold(f64::INFINITY, f64::min);
        Self::RIM_M + (Self::FORD_RIM_M - Self::RIM_M) * (1.0 - smoothstep(r * 0.6, r, fd))
    }

    /// Whether `p` lies in the bed (bridges span it).
    pub(super) fn in_bed(&self, p: (f64, f64)) -> bool {
        polyline_distance(p, &self.points_m) < self.width_m / 2.0
    }
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct PlankDef {
    pub(super) points_m: Vec<P>,
}

/// A hedgerow polyline (prompt 221): `env_hedge` segments (default `Bocage`)
/// placed end to end with gentle overlap; automatically omitted on ways.
/// Prompt 249: `bank = true` lays hedgerow banks (`env_hedge_bank`) along
/// it instead, every `trees_every`-th piece with an oak (0: none).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct HedgeDef {
    pub(super) points_m: Vec<P>,
    #[serde(default)]
    pub(super) variant: Option<String>,
    #[serde(default)]
    pub(super) bank: bool,
    #[serde(default)]
    pub(super) trees_every: u32,
}

/// A wooden fence or pasture-post polyline (prompts 226, 241): `env_fence_wood`
/// (default) or `env_fence_picket` (`kind = "picket"`) pieces placed along the
/// polyline, automatically omitted on ways.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct FenceDef {
    pub(super) points_m: Vec<P>,
    #[serde(default)]
    pub(super) kind: Option<String>,
    #[serde(default)]
    pub(super) variant: Option<String>,
    #[serde(default)]
    pub(super) spacing_m: Option<f64>,
}

/// Compact rural vegetable garden (prompt 241): places tight parallel crop rows
/// (`env_bush:Round` / `env_sunflowers`) inside the polygon (pair with a
/// `[[field]] kind = "ploughed"` for dark tilled soil) and optionally frames
/// the perimeter with `env_fence_picket`.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct GardenDef {
    pub(super) polygon_m: Vec<P>,
    #[serde(default)]
    pub(super) angle_deg: f64,
    #[serde(default)]
    pub(super) row_spacing_m: Option<f64>,
    #[serde(default)]
    pub(super) plant_spacing_m: Option<f64>,
    #[serde(default)]
    pub(super) fenced: bool,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct CampItem {
    pub(super) kind: String,
    pub(super) variant: String,
    pub(super) count: u32,
}

/// Prepared field works (prompt 123), placed as a group facing `facing_m`
/// (a direction, x east and y south): `battery`: four sandbag gun pits
/// 15 m apart in a line across the facing, a parked gun behind each (prompt
/// 202) and a trench section on each flank (a way in from behind stays free); `bridgehead`: an MG bunker,
/// three trench sections in a line beside it and a sandbag position.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Works {
    pub(super) kind: String,
    pub(super) position_m: P,
    pub(super) facing_m: P,
}

/// A waterfall (prompt 122): presentation only. The generator writes the
/// markers `waterfall_<n>_top` (the rock edge it falls from) and
/// `waterfall_<n>_foot` (where it meets the water); Godot draws the falling
/// water, spray and sound between them. No rule reads them.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Waterfall {
    pub(super) top_m: P,
    pub(super) foot_m: P,
}

/// A timber pier (prompt 122): `env_pier_wood` segments of 10 m from the
/// first point (on the shore) along the line into the water; `boat`
/// (default true) moors a small boat at the last segment. Scenery: the
/// pier blocks nothing and stands on the water level.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Pier {
    pub(super) points_m: [P; 2],
    #[serde(default)]
    pub(super) boat: Option<bool>,
}

/// Rapids (prompt 122): `count` stones (`env_rock`, small and medium: they
/// block nothing) in the water within `width_m` of the line, so the water
/// foams around them. Deep water stays deep (no ford).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Rapids {
    pub(super) points_m: Vec<P>,
    pub(super) width_m: f64,
    pub(super) count: u32,
}

/// A patchwork of fields (stage 3): inside the polygon, plots of `size_m`
/// (length, width; each varied by up to a third) in a grid turned along
/// `axis` (a direction, x east and y south), separated by 6 m of grass;
/// the kind of each plot is drawn from `kinds`, and a share `meadow` stays
/// grass. Plots whose middle lies outside the polygon are left out.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Patchwork {
    pub(super) polygon_m: Vec<P>,
    #[serde(default)]
    pub(super) axis: Option<P>,
    pub(super) size_m: P,
    pub(super) kinds: Vec<String>,
    #[serde(default)]
    pub(super) meadow: f64,
}

/// Street building (stage 2): inside the polygon, buildings of `kinds`
/// line both sides of every road and track of the sketch, long side along
/// the street, `setback_m` (default 3) behind its edge, `gap_m` (default
/// 4) apart on average; a share `damaged` damaged or ruined. Prompt 139:
/// `terrace = true` builds closed rows instead (old town): the houses
/// stand side by side without gaps (`gap_m` default 0) on one line
/// `setback_m` (default 1) behind the street, turned houses at bends and
/// corners kept out of each other and of objects placed before.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Town {
    pub(super) polygon_m: Vec<P>,
    pub(super) kinds: Vec<String>,
    #[serde(default)]
    pub(super) setback_m: Option<f64>,
    #[serde(default)]
    pub(super) gap_m: Option<f64>,
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) terrace: bool,
}

/// A strip along a line: a causeway (land across the sea, open under the
/// bridges of its crossings) or a shoal (shallow water, a ford for tanks).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Strip {
    pub(super) width_m: f64,
    pub(super) points_m: Vec<P>,
}

/// A railway line (stage 2): a 7 m ballast bed (terrain like a field
/// track, open to everybody) on a low embankment with telegraph poles
/// beside it. Only presentation: no rails yet, no trains.
#[derive(Deserialize, Clone, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Rail {
    pub(super) points_m: Vec<P>,
    #[serde(default)]
    pub(super) embankment_m: Option<f64>,
    /// Prompt 141: the section between these two points (on or near the
    /// line) runs on arch spans of a viaduct (`env_viaduct_arch`), the
    /// track straight between the ground at its ends.
    #[serde(default)]
    pub(super) viaduct_m: Option<[P; 2]>,
    /// Prompt 141: points where a road passes under the viaduct: the
    /// first lies under the middle of a span.
    #[serde(default)]
    pub(super) passages_m: Vec<P>,
}

/// Ground painted with a terrain type of `data/terrain.toml` (e.g. `sand`,
/// `mud`, `dirt_track`) inside a polygon; with `noise_m` only in blotches
/// covering about `cover` of it (trampled sand between ruins).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Paint {
    pub(super) terrain: String,
    pub(super) polygon_m: Vec<P>,
    #[serde(default)]
    pub(super) noise_m: Option<f64>,
    #[serde(default)]
    pub(super) cover: Option<f64>,
}

/// Loose houses inside a polygon: `count` buildings of `kinds`, turned
/// along the nearest way, a share `damaged` of them damaged or ruined, and
/// `walls` short runs of broken walls between them.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Village {
    pub(super) polygon_m: Vec<P>,
    pub(super) kinds: Vec<String>,
    pub(super) count: u32,
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) walls: u32,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct StartDef {
    pub(super) player: u8,
    pub(super) team: u8,
    pub(super) position_m: P,
    /// Prompt 149: the ground beyond the 60 m kept flat blends back into
    /// the land over this distance (default 40 m); short on a rock pulpit,
    /// so that its walls stay walls.
    #[serde(default)]
    pub(super) blend_m: Option<f64>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Named {
    pub(super) name: String,
    pub(super) position_m: P,
    /// Prompt 123: radius kept flat and free of objects around the point
    /// (gun positions); supply points are kept flat over 20 m anyway.
    #[serde(default)]
    pub(super) flat_m: Option<f64>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct RiverDef {
    pub(super) width_m: f64,
    pub(super) points_m: Vec<P>,
    /// Prompt 124: a brook, shallow over its whole width (no deep channel).
    #[serde(default)]
    pub(super) shallow: bool,
    /// Prompt 125: the river cuts through hills: its water follows the
    /// plain ground (the ground noise without bumps and hills, like a
    /// `[[lake]] kind = "river"`) and the banks fall to it over `valley_m`
    /// (default 40 m) instead of the water climbing over the hills.
    #[serde(default)]
    pub(super) through_hills: bool,
    /// Width of the bank valley beside the water (m); default 40.
    #[serde(default)]
    pub(super) valley_m: Option<f64>,
    /// Second layout of `river_fork_front`: a tributary that keeps its own
    /// bed where it runs into a river listed before it. Without this the
    /// first river's shallow margin lies across the mouth as a bar at the
    /// waterline (a ford nobody drew).
    #[serde(default)]
    pub(super) joins: bool,
    /// Prompt 136: the width at each point of `points_m` (interpolated
    /// along the line); empty: `width_m` everywhere (then the widest).
    #[serde(default)]
    pub(super) widths_m: Vec<f64>,
    /// Prompt 136: quay walls instead of sloping banks: the land keeps its
    /// height up to the water, which is deep to the wall (no beach, no
    /// shallow margin); islands in it get walls too.
    #[serde(default)]
    pub(super) quay: bool,
    /// Prompt 149: the water level at each point of `points_m` (m, in the
    /// heights of the map; interpolated along the line), so a brook falls
    /// in steps: two points a few meters apart with different levels are a
    /// waterfall. The water never stands higher than 0.3 m below the
    /// ground beside it, and the banks fall to it over `valley_m` (default
    /// 40 m). Empty: the water follows the ground as before.
    #[serde(default)]
    pub(super) levels_m: Vec<f64>,
    /// Prompt 150: deep water over the whole width (a river in a gorge:
    /// no shallow margin to wade along). Fords stay shallow.
    #[serde(default)]
    pub(super) deep: bool,
}

impl RiverDef {
    /// The widest the river gets (m).
    pub(super) fn max_width(&self) -> f64 {
        self.widths_m.iter().copied().fold(self.width_m, f64::max)
    }

    /// Prompt 149: the water level at `p` (`levels_m` interpolated along
    /// the line at its nearest point), or `None` without `levels_m`.
    pub(super) fn level_at(&self, p: (f64, f64)) -> Option<f64> {
        if self.levels_m.len() != self.points_m.len() || self.levels_m.is_empty() {
            return None;
        }
        Some(along_line(&self.points_m, &self.levels_m, p))
    }

    /// Prompt 136: the width at `p` (m): `widths_m` interpolated along the
    /// line at its nearest point to `p`, or `width_m`.
    pub(super) fn width_at(&self, p: (f64, f64)) -> f64 {
        if self.widths_m.len() != self.points_m.len() {
            return self.width_m;
        }
        let mut best = (f64::INFINITY, self.width_m);
        for (k, s) in self.points_m.windows(2).enumerate() {
            let (a, b) = ((s[0][0], s[0][1]), (s[1][0], s[1][1]));
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len2 = dx * dx + dy * dy;
            let t = if len2 > 0.0 {
                (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = dist(p, (a.0 + t * dx, a.1 + t * dy));
            if d < best.0 {
                best = (
                    d,
                    self.widths_m[k] + (self.widths_m[k + 1] - self.widths_m[k]) * t,
                );
            }
        }
        best.1
    }
}

/// A value given at every point of a line, interpolated along it at the
/// line's nearest point to `p` (prompt 149; the widths of prompt 136 work
/// the same way).
pub(super) fn along_line(points: &[P], values: &[f64], p: (f64, f64)) -> f64 {
    let mut best = (f64::INFINITY, values[0]);
    for (k, s) in points.windows(2).enumerate() {
        let (a, b) = ((s[0][0], s[0][1]), (s[1][0], s[1][1]));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        let t = if len2 > 0.0 {
            (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let d = dist(p, (a.0 + t * dx, a.1 + t * dy));
        if d < best.0 {
            best = (d, values[k] + (values[k + 1] - values[k]) * t);
        }
    }
    best.1
}

/// An island: a circle (`center_m`, `radius_m`) or (prompt 123) a polygon.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Island {
    #[serde(default)]
    pub(super) center_m: P,
    #[serde(default)]
    pub(super) radius_m: f64,
    #[serde(default)]
    pub(super) polygon_m: Vec<P>,
}

impl Island {
    /// How far `p` lies inside the island (m); negative outside.
    pub(super) fn depth(&self, p: (f64, f64)) -> f64 {
        if self.polygon_m.is_empty() {
            self.radius_m - dist(p, (self.center_m[0], self.center_m[1]))
        } else if inside(p, &self.polygon_m) {
            edge_distance(p, &self.polygon_m)
        } else {
            -edge_distance(p, &self.polygon_m)
        }
    }
}

/// An area: a polygon with an optional kind (wood: `mixed`, `deciduous`,
/// `conifer`, `birch`, `palm`; field: `grain`, `green`, `ploughed`; lake:
/// `deep`, `shallow`) and spacing (woods, scattered trees).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Area {
    #[serde(default)]
    pub(super) kind: String,
    #[serde(default)]
    pub(super) spacing_m: Option<f64>,
    pub(super) polygon_m: Vec<P>,
    /// Prompt 140 (woods): no trees where the ground is steeper than this
    /// grade (rock bands stay bare); none: everywhere as before.
    #[serde(default)]
    pub(super) max_grade: Option<f64>,
    /// Prompt 150 (woods): no trees above this height of the map (m, the
    /// tree line); none: at every height as before.
    #[serde(default)]
    pub(super) max_height_m: Option<f64>,
    /// Prompt 150 (woods): trees only where the ground is at least this
    /// steep (forest on the lower mountain sides, none on the valley
    /// floors); none: everywhere as before.
    #[serde(default)]
    pub(super) min_grade: Option<f64>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct CrossingDef {
    /// `stone`, `wood`, `ford` or `stone_long` (prompt 122: a chain of
    /// high stone arches over the whole width of the water, 60-120 m).
    pub(super) kind: String,
    pub(super) position_m: P,
    /// `ns`: the way crosses north–south (the bridge axis runs along y),
    /// `we`: west–east. Optional when `heading_deg` is set.
    #[serde(default)]
    pub(super) axis: String,
    /// Optional explicit bridge heading in degrees (0 = NS, 90 = WE, clockwise;
    /// matches `sim::MapObject::axes`) for diagonal canal/river crossings (prompt 156).
    #[serde(default)]
    pub(super) heading_deg: Option<u16>,
    /// Deck height above the bank (m); default 3 (stone), 1.5 (timber), 6
    /// (long stone bridge).
    #[serde(default)]
    pub(super) rise_m: Option<f64>,
    /// Long stone bridges: how far along the way from the point water
    /// counts for the bridge (default 150 m). A shorter reach keeps a
    /// bridge to its own channel where a small island carries the road on
    /// to the next bridge (`river_front`).
    #[serde(default)]
    pub(super) reach_m: Option<f64>,
    /// Prompt 136: a footbridge: a Czech hedgehog (`fort_hedgehog`) on the
    /// axis beyond each end of the deck stops vehicles, not infantry.
    #[serde(default)]
    pub(super) infantry_only: bool,
    /// Prompt 150 (`steel_arch`): the arch, `Arch244` (default) or the
    /// 120 m `Arch120`.
    #[serde(default)]
    pub(super) variant: Option<String>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct RoadDef {
    /// `road` or `track`.
    pub(super) class: String,
    pub(super) width_m: f64,
    pub(super) points_m: Vec<P>,
    /// Prompt 147: a sunken lane: the way and its verges lie this much
    /// below the ground (the banks fall to it gently enough for infantry).
    #[serde(default)]
    pub(super) sunken_m: Option<f64>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct RingRoad {
    pub(super) center_m: P,
    pub(super) radius_m: f64,
    pub(super) width_m: f64,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Row {
    pub(super) kinds: Vec<String>,
    pub(super) from_m: P,
    pub(super) to_m: P,
    pub(super) gap_m: f64,
    #[serde(default)]
    pub(super) damaged: f64,
    /// Prompt 147: the model variant of every object of the row (beach
    /// obstacles: `Hedgehog`, `Tooth`) instead of an intact, damaged or
    /// ruined building.
    #[serde(default)]
    pub(super) variant: Option<String>,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Ring {
    pub(super) kinds: Vec<String>,
    pub(super) center_m: P,
    pub(super) radius_m: P,
    pub(super) count: u32,
    #[serde(default)]
    pub(super) damaged: f64,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Farm {
    pub(super) center_m: P,
    pub(super) house: String,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Building {
    pub(super) kind: String,
    #[serde(default)]
    pub(super) variant: Option<String>,
    pub(super) position_m: P,
    pub(super) heading_deg: u16,
    /// Allow placement on paved/track/rail terrain (`ROAD`/`DIRT_TRACK`), e.g.
    /// freight wagons on tracks or cranes/warehouses on paved harbor quays (prompt 156).
    #[serde(default)]
    pub(super) on_paved: bool,
    /// Allow placement on water (e.g. a moored `env_freighter` in a harbor basin, prompt 156).
    #[serde(default)]
    pub(super) on_water: bool,
    /// Place rotated/adjacent buildings without axis-aligned overlap rejection
    /// (still blocks trees/props along its oriented footprint, like `city_block`, prompt 156).
    #[serde(default)]
    pub(super) tight: bool,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct Hill {
    pub(super) center_m: P,
    pub(super) radius_m: f64,
    pub(super) height_m: f64,
    /// `""`: a smooth bump; `peak` (prompt 122): a rock mountain with a
    /// pointed top, steep upper flanks and crags (ridged noise), gentle at
    /// the foot.
    #[serde(default)]
    pub(super) kind: String,
}

/// Reads a sketch from `dir`, resolving `base`.
pub(super) fn load(dir: &Path, name: &str) -> Result<Sketch, String> {
    let path = dir.join(format!("{name}.toml"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let sketch: Sketch = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    if let Some(base) = sketch.base.clone() {
        let mut full = load(dir, &base)?;
        full.name = name.into();
        full.base = None;
        if sketch.size_m.is_some() {
            full.size_m = sketch.size_m;
        }
        if sketch.biome.is_some() {
            full.biome = sketch.biome;
        }
        if sketch.weather.is_some() {
            full.weather = sketch.weather;
        }
        if sketch.tags.is_some() {
            full.tags = sketch.tags;
        }
        if sketch.seed.is_some() {
            full.seed = sketch.seed;
        }
        if sketch.look.is_some() {
            full.look = sketch.look;
        }
        return Ok(full);
    }
    if sketch.name != name {
        return Err(format!("{}: name is {:?}", path.display(), sketch.name));
    }
    Ok(sketch)
}

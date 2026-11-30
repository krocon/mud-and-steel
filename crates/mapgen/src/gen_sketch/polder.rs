//! Prompt 151: the polder land: canals (`[[canal]]`), dikes (`[[dike]]`)
//! and polders (`[[polder]]`).
//!
//! - A **canal** is water of an even width between steep fortified banks:
//!   deep from wall to wall (closed to vehicles and infantry), its surface
//!   at `level_m`, the bed 0.82 m below it at the walls (so the presentation
//!   puts the water at `level_m`, see `crates/bridge/src/water.rs`) and
//!   2.6 m in the middle. A berm runs along each wall 0.6 m above the
//!   water (a towpath on it if asked for); on the sides with a dike the
//!   bank rises from the berm at 1 : 3 to the crown at `dike_top_m`, which
//!   falls at 1 : 3 to the ground behind it. Crossings narrow it like a
//!   river.
//! - A **dike** is an earth bank along a line: a crown `crest_m` wide at
//!   `top_m`, flanks of 1 : `slope`. Both are made of the height raster,
//!   not of objects. Where a road or track of the sketch (or a crossing's
//!   approach) crosses a dike, its flanks fall at 12 % along the way (a
//!   ramp) instead of 1 : 3.
//! - A **polder** sets the ground of its polygon to `level_m` (a little
//!   noise), below the canals' water, and fills it with long narrow strips
//!   of meadow, grain, beet, fallow and ploughed land between water ditches
//!   (shallow water, 2-4 m) on their long sides and grass balks at their
//!   ends; willows along the ditches, cattle fences along some meadows.
//!
//! Maps without these tables stay bit for bit the same (the plan is `None`).

use super::plan::{Crossing, edge_distance, inside, polyline_distance};
use super::schema::{P, Sketch};
use super::{
    DEEP_WATER, DIRT_TRACK, FIELD_EDGE_M, FIELD_GRAIN, FIELD_GREEN, FIELD_PLOUGHED, GRASS, MUD,
    NARROW_M, ROAD, SHALLOW_WATER, TAPER_M,
};
use crate::gen_land::{Noise, Objects, Way, dist, heading_of, noise, smoothstep};
use crate::gen_map::Random;
use serde::Deserialize;
use sim::Rng;

/// Terrain id of tall grass (`data/terrain.toml`).
const TALL_GRASS: u8 = 8;
/// The berm along a canal wall lies this far above the water (m).
const BERM_ABOVE_M: f64 = 0.6;
/// The bed at a canal wall below the water (m): the presentation puts the
/// water 0.82 m above the bed at the bank (`MAX_BANK_ABOVE_BED_M` 0.9 less
/// `LEVEL_BELOW_BANK_M` 0.08), so the surface lies at the canal's level.
const WALL_BED_M: f64 = 0.82;
/// The bed in the middle of a canal below the water (m).
const CANAL_DEPTH_M: f64 = 2.6;
/// Grade of a dike's flank along a road that crosses it (a ramp).
const RAMP_GRADE: f64 = 0.12;
/// Depth of a polder ditch's bed below the polder (m).
const DITCH_DEPTH_M: f64 = 0.6;
/// Grass balk between the strips of a row (m).
const BALK_M: f64 = 6.0;

/// `[[canal]]`: water `width_m` wide along `points_m` (straight legs with
/// soft bends; a ring repeats its first point at the end). `level_m`
/// (default 1.0): the water surface; `dikes` (`both`, the default, `left`,
/// `right` of the line's direction, `none`), `dike_top_m` (default
/// `level_m` + 3), `crest_m` (default 6), `berm_m` (default 3, 5 with a
/// towpath); `crest_way` (`track` or `road`) on the dikes' crowns;
/// `towpath`, `trees` (a row of trees at the dike's foot, or on the berm
/// without a dike) and `reeds` (a strip of reed at the wall): `left`,
/// `right` or `both`.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct CanalDef {
    pub(super) points_m: Vec<P>,
    pub(super) width_m: f64,
    #[serde(default)]
    pub(super) level_m: Option<f64>,
    #[serde(default)]
    pub(super) dikes: Option<String>,
    #[serde(default)]
    pub(super) dike_top_m: Option<f64>,
    #[serde(default)]
    pub(super) crest_m: Option<f64>,
    #[serde(default)]
    pub(super) berm_m: Option<f64>,
    #[serde(default)]
    pub(super) crest_way: Option<String>,
    #[serde(default)]
    pub(super) towpath: Option<String>,
    #[serde(default)]
    pub(super) trees: Option<String>,
    #[serde(default)]
    pub(super) reeds: Option<String>,
}

/// `[[dike]]`: an earth bank along `points_m`, its crown `crest_m` wide
/// (default 6) at `top_m`, flanks of 1 : `slope` (default 3), `way`
/// (`track` or `road`) along the crown.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct DikeDef {
    pub(super) points_m: Vec<P>,
    pub(super) top_m: f64,
    #[serde(default)]
    pub(super) crest_m: Option<f64>,
    #[serde(default)]
    pub(super) slope: Option<f64>,
    #[serde(default)]
    pub(super) way: Option<String>,
}

/// `[[polder]]`: the ground inside `polygon_m` at `level_m` (default 0);
/// with `fields` (default true) strips `strip_m` wide (default 30-60 m)
/// and `length_m` long (default 200-400 m) along `axis` (default east) of
/// `kinds` (`meadow`, `grain`, `beet`, `fallow`, `ploughed`; default
/// a quarter meadow, the rest crops), water ditches `ditch_m` wide (default 2-4 m) between
/// the rows, `willows` per 100 m of ditch (default 0.5), a share `fences`
/// of the meadows with a cattle fence along one long side (default 0.3).
/// No strips, ditches, willows or fences within `exclude_m` polygons (open
/// fields, farmyards: draw them with `[[field]]`); no ditch within 14 m of
/// the map's edge.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct PolderDef {
    pub(super) polygon_m: Vec<P>,
    #[serde(default)]
    pub(super) level_m: Option<f64>,
    #[serde(default)]
    pub(super) fields: Option<bool>,
    #[serde(default)]
    pub(super) axis: Option<P>,
    #[serde(default)]
    pub(super) strip_m: Option<P>,
    #[serde(default)]
    pub(super) length_m: Option<P>,
    #[serde(default)]
    pub(super) ditch_m: Option<P>,
    #[serde(default)]
    pub(super) kinds: Vec<String>,
    #[serde(default)]
    pub(super) willows: Option<f64>,
    #[serde(default)]
    pub(super) fences: Option<f64>,
    #[serde(default)]
    pub(super) exclude_m: Vec<Vec<P>>,
}

/// `left` / `right` / `both` / `none` as (left, right).
fn sides(spec: Option<&str>, default: (bool, bool)) -> Result<(bool, bool), String> {
    match spec {
        None => Ok(default),
        Some("both") => Ok((true, true)),
        Some("left") => Ok((true, false)),
        Some("right") => Ok((false, true)),
        Some("none") => Ok((false, false)),
        Some(other) => Err(format!(
            "unknown side {other:?} (\"left\", \"right\", \"both\" or \"none\")"
        )),
    }
}

fn way_id(spec: Option<&str>) -> Result<Option<(u8, f64)>, String> {
    match spec {
        None => Ok(None),
        Some("track") => Ok(Some((DIRT_TRACK, 1.75))),
        Some("road") => Ok(Some((ROAD, 2.5))),
        Some(other) => Err(format!("unknown way {other:?} (\"track\" or \"road\")")),
    }
}

/// The nearest point of a polyline: distance, signed side (positive to
/// the right of the line's direction) and whether it is an end of the
/// line (the line's caps).
fn nearest(p: (f64, f64), points: &[(f64, f64)]) -> (f64, f64, bool) {
    let mut best = (f64::INFINITY, 1.0, false);
    let last = points.len().saturating_sub(2);
    // A ring (first point repeated at the end) has no caps.
    let closed = points.len() > 2 && dist(points[0], points[points.len() - 1]) < 0.01;
    for (k, s) in points.windows(2).enumerate() {
        let (a, b) = (s[0], s[1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        let t = if len2 > 0.0 {
            ((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2
        } else {
            0.0
        };
        let tc = t.clamp(0.0, 1.0);
        let d = dist(p, (a.0 + tc * dx, a.1 + tc * dy));
        if d < best.0 {
            let cross = dx * (p.1 - a.1) - dy * (p.0 - a.0);
            let cap = !closed && ((k == 0 && t < 0.0) || (k == last && t > 1.0));
            best = (d, if cross >= 0.0 { 1.0 } else { -1.0 }, cap);
        }
    }
    best
}

/// `points` moved sideways by `offset` (positive to the right of the
/// direction), each vertex along the mean normal of its legs.
fn offset_line(points: &[(f64, f64)], offset: f64) -> Vec<(f64, f64)> {
    let n = points.len();
    let closed = n > 2 && dist(points[0], points[n - 1]) < 0.01;
    let normal = |a: (f64, f64), b: (f64, f64)| {
        let l = dist(a, b).max(1e-9);
        // Right of the direction (x east, y south): (-dy, dx).
        (-(b.1 - a.1) / l, (b.0 - a.0) / l)
    };
    (0..n)
        .map(|k| {
            let prev = if k > 0 {
                Some(normal(points[k - 1], points[k]))
            } else if closed {
                Some(normal(points[n - 2], points[0]))
            } else {
                None
            };
            let next = if k + 1 < n {
                Some(normal(points[k], points[k + 1]))
            } else if closed {
                Some(normal(points[0], points[1]))
            } else {
                None
            };
            let m = match (prev, next) {
                (Some(a), Some(b)) => {
                    let (x, y) = (a.0 + b.0, a.1 + b.1);
                    let l = (x * x + y * y).sqrt().max(1e-9);
                    // Keep the offset of both legs at a bend.
                    let cos = (a.0 * x + a.1 * y) / l;
                    let s = 1.0 / cos.max(0.5);
                    (x / l * s, y / l * s)
                }
                (Some(a), None) | (None, Some(a)) => a,
                (None, None) => (0.0, 0.0),
            };
            (points[k].0 + m.0 * offset, points[k].1 + m.1 * offset)
        })
        .collect()
}

fn line_of(points: &[P]) -> Vec<(f64, f64)> {
    points.iter().map(|p| (p[0], p[1])).collect()
}

struct CanalPlan {
    points: Vec<(f64, f64)>,
    half: f64,
    level: f64,
    top: f64,
    crest: f64,
    berm: f64,
    /// Dike on the (left, right) side.
    dike: (bool, bool),
    reeds: (bool, bool),
    /// Bounding box grown by the reach of the profile.
    bounds: (f64, f64, f64, f64),
}

impl CanalPlan {
    /// Distance from the wall to the inner edge of the crown.
    fn inner(&self) -> f64 {
        self.berm + (self.top - self.level - BERM_ABOVE_M).max(0.0) * 3.0
    }

    /// How far from the line the profile reaches (the outer flank along
    /// a crossing way falls at 12 %).
    fn reach(&self) -> f64 {
        self.half + self.inner() + self.crest + (self.top - self.level + 3.0) / RAMP_GRADE + 5.0
    }
}

struct DikePlan {
    points: Vec<(f64, f64)>,
    top: f64,
    crest: f64,
    slope: f64,
    bounds: (f64, f64, f64, f64),
}

struct Strips {
    center: (f64, f64),
    a: (f64, f64),
    b: (f64, f64),
    /// Ditch lines across `b` (sorted) and each ditch's half width.
    lines: Vec<f64>,
    ditch_half: Vec<f64>,
    /// Per row (between lines k and k + 1): strip ends along `a` (the
    /// middles of the balks, sorted) and each strip's terrain.
    rows: Vec<(Vec<f64>, Vec<u8>)>,
}

struct PolderPlan {
    polygon: Vec<P>,
    level: f64,
    strips: Option<Strips>,
    exclude: Vec<Vec<P>>,
    willows: f64,
    fences: f64,
}

/// What the polder tables of a sketch make of the ground (prompt 151).
pub(super) struct Land {
    canals: Vec<CanalPlan>,
    dikes: Vec<DikePlan>,
    polders: Vec<PolderPlan>,
    /// Small noise on the polder ground.
    ground: Noise,
    /// Ways that cross dikes on ramps (the sketch's roads and the
    /// crossings' approaches).
    ramps: Vec<Way>,
    /// Half the map's width and depth: ditches keep off its edges.
    half: (f64, f64),
}

/// Ditches keep this far off the map's edges (m): the presentation takes
/// land at the edge beside water for a flooded border.
const EDGE_DRY_M: f64 = 14.0;

/// Prompt 151: the ways along the canals and dikes (towpaths, ways on the
/// crowns), appended after the sketch's own ways.
pub(super) fn ways(sketch: &Sketch) -> Result<Vec<Way>, String> {
    let mut out = Vec::new();
    for c in &sketch.canal {
        let line = line_of(&c.points_m);
        let plan = canal_plan(c)?;
        if let Some((id, half)) = way_id(c.crest_way.as_deref())? {
            let off = plan.half + plan.inner() + plan.crest / 2.0;
            for (on, sign) in [(plan.dike.0, -1.0), (plan.dike.1, 1.0)] {
                if on {
                    out.push(Way::new(&offset_line(&line, sign * off), half, id));
                }
            }
        }
        let tow = sides(c.towpath.as_deref(), (false, false))?;
        for (on, sign) in [(tow.0, -1.0), (tow.1, 1.0)] {
            if on {
                let off = plan.half + plan.berm / 2.0 + 0.3;
                out.push(Way::new(
                    &offset_line(&line, sign * off),
                    (plan.berm / 2.0 - 0.6).max(1.2),
                    DIRT_TRACK,
                ));
            }
        }
    }
    for d in &sketch.dike {
        if let Some((id, half)) = way_id(d.way.as_deref())? {
            out.push(Way::new(&line_of(&d.points_m), half, id));
        }
    }
    Ok(out)
}

fn canal_plan(c: &CanalDef) -> Result<CanalPlan, String> {
    if c.points_m.len() < 2 || c.width_m <= 2.0 {
        return Err("a canal needs two points and a width over 2 m".into());
    }
    let level = c.level_m.unwrap_or(1.0);
    let towpath = sides(c.towpath.as_deref(), (false, false))?;
    let mut plan = CanalPlan {
        points: line_of(&c.points_m),
        half: c.width_m / 2.0,
        level,
        top: c.dike_top_m.unwrap_or(level + 3.0),
        crest: c.crest_m.unwrap_or(6.0),
        berm: c
            .berm_m
            .unwrap_or(if towpath.0 || towpath.1 { 5.0 } else { 3.0 }),
        dike: sides(c.dikes.as_deref(), (true, true))?,
        reeds: sides(c.reeds.as_deref(), (false, false))?,
        bounds: (0.0, 0.0, 0.0, 0.0),
    };
    let r = plan.reach();
    plan.bounds = bounds_of(&plan.points, r);
    Ok(plan)
}

fn bounds_of(points: &[(f64, f64)], r: f64) -> (f64, f64, f64, f64) {
    points.iter().fold(
        (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ),
        |b, p| {
            (
                b.0.min(p.0 - r),
                b.1.min(p.1 - r),
                b.2.max(p.0 + r),
                b.3.max(p.1 + r),
            )
        },
    )
}

fn within(b: (f64, f64, f64, f64), p: (f64, f64)) -> bool {
    p.0 >= b.0 && p.0 <= b.2 && p.1 >= b.1 && p.1 <= b.3
}

fn terrain_of(kind: &str) -> Result<u8, String> {
    Ok(match kind {
        "meadow" => GRASS,
        "grain" => FIELD_GRAIN,
        "beet" => FIELD_GREEN,
        "fallow" => TALL_GRASS,
        "ploughed" => FIELD_PLOUGHED,
        other => {
            return Err(format!(
                "unknown polder kind {other:?} (meadow, grain, beet, fallow, ploughed)"
            ));
        }
    })
}

fn strips(d: &PolderDef, index: usize, seed: u64) -> Result<Strips, String> {
    let mut random = Random(Rng::new(seed ^ 0x706f_6c64 ^ ((index as u64) << 20)));
    let kinds: Vec<u8> = if d.kinds.is_empty() {
        [
            "meadow", "grain", "beet", "meadow", "fallow", "ploughed", "grain", "beet",
        ]
        .iter()
        .map(|k| terrain_of(k))
        .collect::<Result<_, _>>()?
    } else {
        d.kinds
            .iter()
            .map(|k| terrain_of(k))
            .collect::<Result<_, _>>()?
    };
    let [ax, ay] = d.axis.unwrap_or([1.0, 0.0]);
    let n = (ax * ax + ay * ay).sqrt();
    let (a, b) = ((ax / n, ay / n), (-ay / n, ax / n));
    let r = super::plan::bounds(&d.polygon_m);
    let center = ((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0);
    let reach = dist((r.x0, r.y0), (r.x1, r.y1)) / 2.0 + 10.0;
    let [w0, w1] = d.strip_m.unwrap_or([30.0, 60.0]);
    let [l0, l1] = d.length_m.unwrap_or([200.0, 400.0]);
    let [d0, d1] = d.ditch_m.unwrap_or([2.0, 4.0]);
    let mut lines = Vec::new();
    let mut ditch_half = Vec::new();
    let mut rows = Vec::new();
    let mut v = -reach + random.range(0.0, w1);
    lines.push(v - w0);
    ditch_half.push(random.range(d0, d1) / 2.0);
    while v < reach {
        lines.push(v);
        ditch_half.push(random.range(d0, d1) / 2.0);
        v += random.range(w0, w1);
    }
    lines.push(v);
    ditch_half.push(random.range(d0, d1) / 2.0);
    for _ in 0..lines.len() - 1 {
        let mut ends = Vec::new();
        let mut row_kinds = Vec::new();
        let mut u = -reach - random.range(0.0, l1);
        ends.push(u);
        while u < reach {
            u += random.range(l0, l1);
            ends.push(u);
            row_kinds
                .push(kinds[((random.unit() * kinds.len() as f64) as usize).min(kinds.len() - 1)]);
        }
        rows.push((ends, row_kinds));
    }
    Ok(Strips {
        center,
        a,
        b,
        lines,
        ditch_half,
        rows,
    })
}

impl Strips {
    fn local(&self, p: (f64, f64)) -> (f64, f64) {
        let (x, y) = (p.0 - self.center.0, p.1 - self.center.1);
        (x * self.a.0 + y * self.a.1, x * self.b.0 + y * self.b.1)
    }

    fn point(&self, u: f64, v: f64) -> (f64, f64) {
        (
            self.center.0 + self.a.0 * u + self.b.0 * v,
            self.center.1 + self.a.1 * u + self.b.1 * v,
        )
    }

    /// The row holding `v` and the distance to its nearest ditch line, or
    /// `None` outside the rows.
    fn row(&self, v: f64) -> Option<(usize, f64, f64)> {
        let k = self.lines.partition_point(|&l| l <= v);
        if k == 0 || k >= self.lines.len() {
            return None;
        }
        let (lo, hi) = (v - self.lines[k - 1], self.lines[k] - v);
        Some(if lo <= hi {
            (k - 1, lo, self.ditch_half[k - 1])
        } else {
            (k - 1, hi, self.ditch_half[k])
        })
    }
}

impl Land {
    /// The plan of a sketch's canals, dikes and polders, `None` without
    /// any (older maps stay as they were).
    pub(super) fn new(
        sketch: &Sketch,
        ramps: &[Way],
        seed: u64,
        half: (f64, f64),
    ) -> Result<Option<Self>, String> {
        if sketch.canal.is_empty() && sketch.dike.is_empty() && sketch.polder.is_empty() {
            return Ok(None);
        }
        let canals = sketch
            .canal
            .iter()
            .map(canal_plan)
            .collect::<Result<Vec<_>, _>>()?;
        let dikes = sketch
            .dike
            .iter()
            .map(|d| {
                let points = line_of(&d.points_m);
                let slope = d.slope.unwrap_or(3.0);
                let crest = d.crest_m.unwrap_or(6.0);
                let r = crest / 2.0 + (d.top_m + 4.0) / RAMP_GRADE + 10.0;
                DikePlan {
                    bounds: bounds_of(&points, r),
                    points,
                    top: d.top_m,
                    crest,
                    slope,
                }
            })
            .collect();
        let polders = sketch
            .polder
            .iter()
            .enumerate()
            .map(|(k, d)| {
                Ok(PolderPlan {
                    polygon: d.polygon_m.clone(),
                    level: d.level_m.unwrap_or(0.0),
                    strips: if d.fields.unwrap_or(true) {
                        Some(strips(d, k, seed)?)
                    } else {
                        None
                    },
                    exclude: d.exclude_m.clone(),
                    willows: d.willows.unwrap_or(0.5),
                    fences: d.fences.unwrap_or(0.3),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Some(Self {
            canals,
            dikes,
            polders,
            ground: noise(seed, 151, 45.0),
            ramps: ramps
                .iter()
                .map(|w| Way::new(&w.points, w.half, w.id))
                .collect(),
            half,
        }))
    }

    /// The natural ground inside the polders: their level with a little
    /// noise, blended into the ground outside over 15 m of the outline.
    pub(super) fn natural(&self, p: (f64, f64), h: f64) -> f64 {
        let mut h = h;
        for pl in &self.polders {
            if !inside(p, &pl.polygon) {
                continue;
            }
            let e = edge_distance(p, &pl.polygon);
            let level = pl.level + 0.3 * (self.ground.at(p.0, p.1) - 0.5);
            h += (level - h) * smoothstep(0.0, 15.0, e);
        }
        h
    }

    /// The strips and ditches of the polders: terrain of the strip, or a
    /// ditch (shallow water, its bed below the polder). Ditches keep off
    /// ways, flat places and `exclude_m`.
    pub(super) fn fields(
        &self,
        p: (f64, f64),
        h: f64,
        terrain: u8,
        ways: &[Way],
        flats: &[((f64, f64), f64, f64, f64)],
    ) -> (f64, u8) {
        for pl in &self.polders {
            let Some(s) = &pl.strips else {
                continue;
            };
            if !inside(p, &pl.polygon) || pl.exclude.iter().any(|x| inside(p, x)) {
                continue;
            }
            let e = edge_distance(p, &pl.polygon);
            let (u, v) = s.local(p);
            let Some((row, to_line, half)) = s.row(v) else {
                continue;
            };
            let free = || {
                e > 3.0
                    && p.0.abs() < self.half.0 - EDGE_DRY_M
                    && p.1.abs() < self.half.1 - EDGE_DRY_M
                    && flats.iter().all(|&(c, r, _, _)| dist(p, c) > r + 4.0)
                    && ways.iter().all(|w| w.distance(p.0, p.1) > w.half + 1.5)
            };
            if to_line < half + 0.6 && free() {
                // A ditch: water within its half width, a soft edge.
                let bed = h - DITCH_DEPTH_M * (1.0 - smoothstep(half - 0.6, half + 0.6, to_line));
                if to_line < half {
                    return (bed, SHALLOW_WATER);
                }
                return (bed, terrain);
            }
            let (ends, kinds) = &s.rows[row];
            let k = ends.partition_point(|&x| x <= u);
            if k == 0 || k >= ends.len() {
                continue;
            }
            let to_end = (u - ends[k - 1]).min(ends[k] - u);
            if to_end < BALK_M / 2.0 || e < FIELD_EDGE_M + 1.0 {
                continue;
            }
            if to_line - half < FIELD_EDGE_M || to_end - BALK_M / 2.0 < FIELD_EDGE_M {
                continue;
            }
            if terrain == GRASS {
                return (h, kinds[k - 1]);
            }
        }
        (h, terrain)
    }

    /// Half width of canal `c` at `p`, narrowed at crossings like a river.
    fn half_at(c: &CanalPlan, p: (f64, f64), crossings: &[Crossing]) -> f64 {
        crossings.iter().fold(c.half, |acc, x| {
            let hw = x.kind.half_water();
            if hw >= c.half {
                return acc;
            }
            let blend = smoothstep(NARROW_M, TAPER_M, dist(p, (x.x, x.y)));
            acc.min(hw + (c.half - hw) * blend)
        })
    }

    /// The grade of a dike's flank at `p`: 1 : `slope`, falling to 12 %
    /// along the ways that cross it.
    fn flank(&self, p: (f64, f64), slope: f64) -> f64 {
        let steep = 1.0 / slope;
        let near = self
            .ramps
            .iter()
            .map(|w| w.distance(p.0, p.1) - w.half)
            .fold(f64::INFINITY, f64::min);
        if near > 9.0 {
            return steep;
        }
        RAMP_GRADE + (steep - RAMP_GRADE) * smoothstep(1.0, 9.0, near)
    }

    /// Canals and dikes at `p`: `Err` with height and terrain on canal
    /// water, else the height and terrain of the land (the dikes and
    /// berms raised over the ground).
    pub(super) fn water_and_dikes(
        &self,
        p: (f64, f64),
        h: f64,
        terrain: u8,
        crossings: &[Crossing],
    ) -> Result<(f64, u8), (f64, u8)> {
        let ground = h;
        let mut top = f64::NEG_INFINITY;
        let mut reed = false;
        for c in &self.canals {
            if !within(c.bounds, p) {
                continue;
            }
            let (d, side, cap) = nearest(p, &c.points);
            if d > c.reach() {
                continue;
            }
            let half = Self::half_at(c, p, crossings);
            if d < half {
                let bed = c.level
                    - WALL_BED_M
                    - (CANAL_DEPTH_M - WALL_BED_M) * smoothstep(half, half * 0.5, d);
                return Err((bed, DEEP_WATER));
            }
            if cap {
                continue;
            }
            // The dikes keep their line where a crossing narrows the
            // water: the land won from the canal lies at the berm's level
            // (an abutment), measured from the canal's own wall.
            let u = d - c.half;
            let (dike, reeds) = if side < 0.0 {
                (c.dike.0, c.reeds.0)
            } else {
                (c.dike.1, c.reeds.1)
            };
            let berm = c.level + BERM_ABOVE_M;
            if reeds && d - half < 1.8 {
                reed = true;
            }
            let profile = if u < c.berm {
                berm
            } else if dike {
                let g = self.flank(p, 3.0);
                let inner = c.inner();
                if u < inner {
                    // The inner flank rises from the berm at 1 : 3.
                    (berm + (u - c.berm) / 3.0).min(c.top)
                } else if u < inner + c.crest {
                    c.top
                } else {
                    c.top - (u - inner - c.crest) * g
                }
            } else {
                berm - (u - c.berm) * 0.4
            };
            top = top.max(profile);
        }
        for d in &self.dikes {
            if !within(d.bounds, p) {
                continue;
            }
            let dd = polyline_distance(p, &line_points(&d.points));
            let out = dd - d.crest / 2.0;
            let profile = if out <= 0.0 {
                d.top
            } else {
                d.top - out * self.flank(p, d.slope)
            };
            top = top.max(profile);
        }
        let mut terrain = terrain;
        let mut h = ground;
        if top > ground {
            h = top;
            if top > ground + 0.05
                && matches!(
                    terrain,
                    FIELD_GRAIN | FIELD_GREEN | FIELD_PLOUGHED | TALL_GRASS | SHALLOW_WATER | MUD
                )
            {
                terrain = GRASS;
            }
        }
        if reed && matches!(terrain, GRASS | TALL_GRASS) {
            terrain = MUD;
        }
        Ok((h, terrain))
    }
}

fn line_points(points: &[(f64, f64)]) -> Vec<P> {
    points.iter().map(|p| [p.0, p.1]).collect()
}

/// Willows along the ditches, cattle fences along some meadows and the
/// tree rows of the canals (own random stream).
pub(super) fn place(objects: &mut Objects, land: &Land, sketch: &Sketch, biome: &str, seed: u64) {
    let mut random = Random(Rng::new(seed ^ 0x7769_6c6c));
    let willow = (
        "env_tree_deciduous",
        if biome == "winter" { "Bare" } else { WILLOW },
    );
    for pl in &land.polders {
        let Some(s) = &pl.strips else {
            continue;
        };
        // Willows on the banks of the ditches.
        for (k, &v) in s.lines.iter().enumerate() {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let off = s.ditch_half[k] + 1.6;
            let mut u = -2000.0;
            while u < 2000.0 {
                u += 20.0;
                if random.unit() >= pl.willows * 0.2 {
                    continue;
                }
                let q = s.point(u + random.range(-6.0, 6.0), v + side * off);
                if !inside(q, &pl.polygon) || edge_distance(q, &pl.polygon) < 8.0 {
                    continue;
                }
                if pl.exclude.iter().any(|x| inside(q, x)) {
                    continue;
                }
                let h = (random.unit() * 360.0) as u16 % 360;
                objects.place(willow.0, willow.1, q, h, 0.5);
            }
        }
        // Cattle fences along one long side of some meadows.
        for (row, (ends, kinds)) in s.rows.iter().enumerate() {
            for (k, &t) in kinds.iter().enumerate() {
                if t != GRASS || random.unit() >= pl.fences {
                    continue;
                }
                let v = s.lines[row + 1] - s.ditch_half[row + 1] - 1.0;
                let (u0, u1) = (ends[k] + BALK_M, ends[k + 1] - BALK_M);
                let (a, b) = (s.point(u0, v), s.point(u1, v));
                let len = dist(a, b);
                if len < 10.0 {
                    continue;
                }
                let heading = heading_of(b.0 - a.0, b.1 - a.1);
                let n = (len / 2.45).round().max(1.0) as usize;
                for i in 0..n {
                    let t = (i as f64 + 0.5) / n as f64;
                    let q = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                    if !inside(q, &pl.polygon) || edge_distance(q, &pl.polygon) < 4.0 {
                        continue;
                    }
                    objects.place("env_fence_wood", "Segment", q, heading, -0.12);
                }
            }
        }
    }
    // Tree rows along the canals.
    for (c, def) in land.canals.iter().zip(&sketch.canal) {
        let Ok(rows) = sides(def.trees.as_deref(), (false, false)) else {
            continue;
        };
        for (on, dike, sign) in [(rows.0, c.dike.0, -1.0), (rows.1, c.dike.1, 1.0)] {
            if !on {
                continue;
            }
            let off = if dike {
                // The outer foot, the polder about 1 m below the water.
                c.half + c.inner() + c.crest + (c.top - c.level + 1.0) * 3.0 + 3.0
            } else {
                c.half + c.berm - 1.2
            };
            let line = offset_line(&c.points, sign * off);
            for w in line.windows(2) {
                let len = dist(w[0], w[1]);
                let n = (len / 11.0).floor() as usize;
                for i in 0..n {
                    let t = (i as f64 + 0.5) / n.max(1) as f64;
                    let q = (
                        w[0].0 + (w[1].0 - w[0].0) * t,
                        w[0].1 + (w[1].1 - w[0].1) * t,
                    );
                    let variant = if biome == "winter" {
                        "Bare"
                    } else if random.unit() < 0.5 {
                        "Oak"
                    } else {
                        "Beech"
                    };
                    let h = (random.unit() * 360.0) as u16 % 360;
                    objects.place("env_tree_deciduous", variant, q, h, 0.5);
                }
            }
        }
    }
}

/// The tree variant of the pollard willows along the ditches.
const WILLOW: &str = "Willow";

/// `[[gable_row]]`: a closed row of narrow gabled houses
/// (`env_house_gable`) along `points_m` (a street's middle line) on its
/// `side` (`left` or `right` of the line's direction), their fronts
/// `setback_m` (default 3.5) off the line, turned to it, side by side
/// (`gap_m`, default 0.3) in the designs `designs` (default `Intact`, `B`,
/// `C`, drawn per house), a corner house (`env_house_gable_corner`) at
/// both ends with `corners` (default true); a share `damaged` damaged or
/// ruined. Houses that would stand on a way, water or another object are
/// left out (a gap). Its own random stream.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct GableRowDef {
    pub(super) points_m: Vec<P>,
    pub(super) side: String,
    #[serde(default)]
    pub(super) setback_m: Option<f64>,
    #[serde(default)]
    pub(super) gap_m: Option<f64>,
    #[serde(default)]
    pub(super) designs: Vec<String>,
    #[serde(default)]
    pub(super) corners: Option<bool>,
    #[serde(default)]
    pub(super) damaged: f64,
}

/// Point and unit direction at arc length `s` along a polyline.
fn along(line: &[(f64, f64)], s: f64) -> ((f64, f64), (f64, f64)) {
    let mut left = s;
    for w in line.windows(2) {
        let len = dist(w[0], w[1]);
        if len <= 0.0 {
            continue;
        }
        let d = ((w[1].0 - w[0].0) / len, (w[1].1 - w[0].1) / len);
        if left <= len {
            return ((w[0].0 + d.0 * left, w[0].1 + d.1 * left), d);
        }
        left -= len;
    }
    let n = line.len();
    let len = dist(line[n - 2], line[n - 1]).max(1e-9);
    let d = (
        (line[n - 1].0 - line[n - 2].0) / len,
        (line[n - 1].1 - line[n - 2].1) / len,
    );
    (line[n - 1], d)
}

/// The rows of gabled houses (prompt 151); returns how many stand.
pub(super) fn gable_rows(
    objects: &mut Objects,
    rules: &sim::ObjectRules,
    rows: &[GableRowDef],
    seed: u64,
) -> Result<usize, String> {
    let mut random = Random(Rng::new(seed ^ 0x6761_626c));
    let mut placed = 0;
    let size = |id: &str, variant: &str| -> (f64, f64) {
        rules
            .find(id, variant)
            .map_or((6.5, 12.0), |k| match k.shape {
                sim::objects::Shape::Box {
                    half_length,
                    half_width,
                } => (
                    half_width.to_num::<f64>() * 2.0,
                    half_length.to_num::<f64>() * 2.0,
                ),
                _ => (6.5, 12.0),
            })
    };
    for row in rows {
        let line = line_of(&row.points_m);
        if line.len() < 2 {
            return Err("a gable row needs two points".into());
        }
        let sign = match row.side.as_str() {
            "right" => 1.0,
            "left" => -1.0,
            other => return Err(format!("gable row side {other:?} (\"left\" or \"right\")")),
        };
        let total: f64 = line.windows(2).map(|w| dist(w[0], w[1])).sum();
        let setback = row.setback_m.unwrap_or(3.5);
        let gap = row.gap_m.unwrap_or(0.3);
        let designs: Vec<String> = if row.designs.is_empty() {
            vec!["Intact".into(), "B".into(), "C".into()]
        } else {
            row.designs.clone()
        };
        let corners = row.corners.unwrap_or(true);
        let mut s = 0.0;
        let mut first = true;
        loop {
            let design = designs
                [((random.unit() * designs.len() as f64) as usize).min(designs.len() - 1)]
            .clone();
            let roll = random.unit();
            let stage = if roll < row.damaged * 0.35 {
                "Ruin"
            } else if roll < row.damaged {
                "Damaged"
            } else {
                ""
            };
            // A corner house at the ends of the row (the last one when the
            // next ordinary house would not fit).
            let (w_plain, _) = size("env_house_gable", &design);
            let (w_corner, _) = size("env_house_gable_corner", "Intact");
            let last = s + w_plain + gap + w_corner > total;
            let corner = corners && (first || last);
            let (kind, variant) = if corner {
                (
                    "env_house_gable_corner",
                    if stage.is_empty() {
                        "Intact".to_string()
                    } else {
                        stage.to_string()
                    },
                )
            } else if design == "Intact" {
                (
                    "env_house_gable",
                    if stage.is_empty() {
                        "Intact".to_string()
                    } else {
                        stage.to_string()
                    },
                )
            } else {
                ("env_house_gable", format!("{design}{stage}"))
            };
            let (w, depth) = size(kind, &variant);
            if s + w > total + 0.5 {
                break;
            }
            let (p, d) = along(&line, s + w / 2.0);
            // Right of the direction (x east, y south): (-dy, dx).
            let n = (-d.1 * sign, d.0 * sign);
            let c = (
                p.0 + n.0 * (setback + depth / 2.0),
                p.1 + n.1 * (setback + depth / 2.0),
            );
            // The house's +Y (its street front) turned to the line.
            let heading = heading_of(-n.0, -n.1);
            // The placer tests the bounds of a turned box (too much on a
            // curve): test the house's own corners for ways and water, and
            // block its bounds for later objects (houses of a row touch).
            let corners = [
                (-0.5, -0.5),
                (0.5, -0.5),
                (0.5, 0.5),
                (-0.5, 0.5),
                (0.0, 0.0),
            ]
            .map(|(a, b): (f64, f64)| {
                // a along the street (d), b across it (n).
                (
                    c.0 + d.0 * a * (w - 0.6) + n.0 * b * (depth - 0.6),
                    c.1 + d.1 * a * (w - 0.6) + n.1 * b * (depth - 0.6),
                )
            });
            let free = corners.iter().all(|&(x, y)| {
                !matches!(
                    objects.terrain_at(x, y),
                    DEEP_WATER | SHALLOW_WATER | ROAD | DIRT_TRACK
                )
            });
            if free && objects.place_unchecked(kind, &variant, c, heading) {
                let (x0, x1) = corners
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| {
                        (a.0.min(p.0), a.1.max(p.0))
                    });
                let (y0, y1) = corners
                    .iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| {
                        (a.0.min(p.1), a.1.max(p.1))
                    });
                objects.block(crate::gen_land::Rect { x0, y0, x1, y1 });
                placed += 1;
            }
            s += w + gap;
            first = false;
            if last {
                break;
            }
        }
    }
    Ok(placed)
}

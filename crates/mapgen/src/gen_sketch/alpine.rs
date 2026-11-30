//! The compositions of a town in an alpine valley (prompt 141) as one
//! table each in a sketch:
//!
//! - `[[airfield]]`: a paved runway of a given width between two points
//!   on the grass, an apron with a taxiway to the runway, hangars (half of
//!   them with their doors open), the control building, a row of barracks,
//!   a fuel dump and a fence round the field;
//! - `[[rail_yard]]`: a field of parallel tracks between two points, island
//!   platforms under canopies, the station building with its forecourt on
//!   one side, the engine shed with its spur tracks, the signal box and a
//!   goods shed with a loading ramp;
//! - `[[cathedral]]`: the baroque church in its pieces (two towers, nave
//!   with the crossing dome, choir) from its middle and the direction its
//!   front faces;
//! - `[[rail]] viaduct_m`: a section of a railway on arch spans
//!   (`env_viaduct_arch`) whose track runs straight between the heights of
//!   the ground at the section's ends; passages (`passages_m`) lie under the
//!   middle of a span.
//!
//! [`expand`] adds the ground these need (runway, taxiway and apron, the
//! tracks, the forecourt) to the sketch and cuts the viaduct sections out of
//! their rails before the terrain is drawn; [`ground`] lays the ground under
//! the spans so that their track runs straight; [`place`] puts the objects.
//! Sketches without these tables are made exactly as before.

use super::CELL_M;
use super::city::{Placer, V, add, dot, heading_for_right, len, mul, norm, sub};
use super::schema::{Area, FenceDef, P, Rail, RoadDef, Sketch};
use super::works::fence_line;
use crate::gen_land::{Objects, Rect, heading_of};
use serde::Deserialize;

/// An airfield (`[[airfield]]`): the runway's center line `runway_m`
/// (`width_m`, default 50 m), the middle of the apron `apron_m` beside it
/// (`apron_size_m` along and across the runway, default 260 × 70 m), with
/// `hangars` (default 2; a share `open` of them with the doors open,
/// default 0.5), the control building, `barracks` (default 4) and `fuel`
/// dumps (default 6) behind it; a `fence` (default true) round the field
/// `margin_m` (default 110 m) off the runway.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct AirfieldDef {
    pub(super) runway_m: [P; 2],
    #[serde(default)]
    pub(super) width_m: Option<f64>,
    #[serde(default)]
    pub(super) apron_m: Option<P>,
    #[serde(default)]
    pub(super) apron_size_m: Option<[f64; 2]>,
    #[serde(default)]
    pub(super) hangars: Option<u32>,
    #[serde(default)]
    pub(super) open: Option<f64>,
    #[serde(default)]
    pub(super) barracks: Option<u32>,
    #[serde(default)]
    pub(super) fuel: Option<u32>,
    #[serde(default)]
    pub(super) fence: Option<bool>,
    #[serde(default)]
    pub(super) margin_m: Option<f64>,
    #[serde(default)]
    pub(super) damaged: f64,
}

/// A rail yard (`[[rail_yard]]`): `tracks` (default 6) parallel tracks
/// along the line `from_m` – `to_m` (the first track on the line, the
/// others beside it away from the station), the station building on `side`
/// (`left` or `right` of the line looking from `from_m`, default left) at
/// `station_at` (share of the length, default 0.5), `platforms` island
/// platforms (default 2) of `platform_m` (default 180 m) under canopies, the
/// engine shed at the `to_m` end, the signal box and a goods shed at the
/// `from_m` end (each switched by its name, default true).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct RailYardDef {
    pub(super) from_m: P,
    pub(super) to_m: P,
    #[serde(default)]
    pub(super) tracks: Option<u32>,
    #[serde(default)]
    pub(super) side: Option<String>,
    #[serde(default)]
    pub(super) station_at: Option<f64>,
    #[serde(default)]
    pub(super) platforms: Option<u32>,
    #[serde(default)]
    pub(super) platform_m: Option<f64>,
    #[serde(default)]
    pub(super) engine_shed: Option<bool>,
    #[serde(default)]
    pub(super) signal_box: Option<bool>,
    #[serde(default)]
    pub(super) goods_shed: Option<bool>,
    #[serde(default)]
    pub(super) damaged: f64,
}

/// The baroque church (`[[cathedral]]`): `center_m` the middle of the
/// whole church (71 × 35 m), `facing_m` the direction its twin-tower front
/// faces.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct CathedralDef {
    pub(super) center_m: P,
    pub(super) facing_m: P,
    #[serde(default)]
    pub(super) damaged: f64,
}

/// A railway section on arches, cut out of its `[[rail]]` by [`expand`]:
/// the section's polyline (a whole number of spans long) and the rail's
/// embankment.
#[derive(Clone)]
pub(super) struct ViaductRun {
    points: Vec<V>,
    embankment: f64,
}

/// A span of a viaduct as [`ground`] laid it.
pub(super) struct Span {
    center: V,
    dir: V,
    variant: &'static str,
}

// Sizes of the models (catalog boxes, m).
const SPAN_M: f64 = 20.0;
/// Heights of the viaduct variants (base to parapet top) and their names.
const SPAN_HEIGHTS: [(f64, &str); 6] = [
    (10.0, "H10"),
    (13.0, "H13"),
    (16.0, "Intact"),
    (19.0, "H19"),
    (22.0, "H22"),
    (25.0, "H25"),
];
/// Track level under the parapet top of a span.
const SPAN_TRACK_M: f64 = 1.05;
/// Below this height a span gives way to an embankment.
const SPAN_MIN_M: f64 = 8.5;
const TRACK_GAP_M: f64 = 4.5;
const ISLAND_M: f64 = 9.5;
const CANOPY_M: f64 = 30.0;
const STATION_HALF_M: (f64, f64) = (9.0, 45.0);
const STATION_TRACK_M: f64 = 1.75;
const SHED_HALF_M: (f64, f64) = (11.0, 25.0);
const SHED_TRACKS_M: [f64; 3] = [-7.07, 0.0, 7.07];
const HANGAR_HALF_M: (f64, f64) = (15.0, 20.0);
const TOWER_HALF_M: (f64, f64) = (5.0, 7.0);
const NAVE_M: f64 = 44.0;
const TOWER_M: f64 = 11.0;
const CHOIR_M: f64 = 16.0;

fn v(p: P) -> V {
    (p[0], p[1])
}

fn p(v: V) -> P {
    [v.0, v.1]
}

/// The left normal of a direction (map coordinates, y south).
fn left_of(d: V) -> V {
    (d.1, -d.0)
}

/// A rectangle's corners from its middle, half extents along `a` and `b`.
fn rect(c: V, a: V, ha: f64, b: V, hb: f64) -> Vec<P> {
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .iter()
        .map(|&(s, t)| p(add(c, add(mul(a, s * ha), mul(b, t * hb)))))
        .collect()
}

/// Lengths along a polyline: the cumulative length at every point.
fn stations(pts: &[V]) -> Vec<f64> {
    let mut s = vec![0.0];
    for w in pts.windows(2) {
        s.push(s[s.len() - 1] + len(sub(w[1], w[0])));
    }
    s
}

/// The point at length `t` along a polyline.
fn at(pts: &[V], st: &[f64], t: f64) -> V {
    let t = t.clamp(0.0, st[st.len() - 1]);
    for k in 0..pts.len() - 1 {
        if t <= st[k + 1] || k == pts.len() - 2 {
            let seg = st[k + 1] - st[k];
            let f = if seg > 1e-9 { (t - st[k]) / seg } else { 0.0 };
            return add(pts[k], mul(sub(pts[k + 1], pts[k]), f.clamp(0.0, 1.0)));
        }
    }
    pts[pts.len() - 1]
}

/// The length along a polyline of the point on it nearest to `q`.
fn project(pts: &[V], st: &[f64], q: V) -> f64 {
    let mut best = (f64::MAX, 0.0);
    for k in 0..pts.len() - 1 {
        let d = sub(pts[k + 1], pts[k]);
        let l = len(d);
        if l < 1e-9 {
            continue;
        }
        let t = (dot(sub(q, pts[k]), d) / l).clamp(0.0, l);
        let e = len(sub(q, add(pts[k], mul(d, t / l))));
        if e < best.0 {
            best = (e, st[k] + t);
        }
    }
    best.1
}

/// The piece of a polyline between lengths `a` and `b`.
fn cut(pts: &[V], st: &[f64], a: f64, b: f64) -> Vec<V> {
    let mut out = vec![at(pts, st, a)];
    for (k, &s) in st.iter().enumerate() {
        if s > a + 1e-6 && s < b - 1e-6 {
            out.push(pts[k]);
        }
    }
    out.push(at(pts, st, b));
    out
}

/// Adds the ground the compositions need and cuts the viaduct sections out
/// of their rails.
pub(super) fn expand(sketch: &mut Sketch) {
    let mut rails = Vec::new();
    for r in std::mem::take(&mut sketch.rail) {
        let Some(section) = r.viaduct_m else {
            rails.push(r);
            continue;
        };
        let pts: Vec<V> = r.points_m.iter().map(|&q| v(q)).collect();
        if pts.len() < 2 {
            continue;
        }
        let st = stations(&pts);
        let (mut s0, mut s1) = (
            project(&pts, &st, v(section[0])),
            project(&pts, &st, v(section[1])),
        );
        if s1 < s0 {
            std::mem::swap(&mut s0, &mut s1);
        }
        // spans of 20 m, shifted (by 0.5 m steps) so that the passages lie
        // as far from the piers as they can: under the middle of a span
        let passages: Vec<f64> = r
            .passages_m
            .iter()
            .map(|&q| project(&pts, &st, v(q)))
            .filter(|&sp| sp > s0 && sp < s1)
            .collect();
        let mut start = s0;
        if !passages.is_empty() {
            let mut best = f64::MIN;
            for j in 0..40 {
                let s = s0 + f64::from(j) * 0.5;
                let clear = passages
                    .iter()
                    .map(|&sp| {
                        let u = (sp - s).rem_euclid(SPAN_M);
                        u.min(SPAN_M - u)
                    })
                    .fold(f64::MAX, f64::min);
                if clear > best + 1e-9 {
                    best = clear;
                    start = s;
                }
            }
        }
        let n = ((s1 - start) / SPAN_M).floor().max(0.0);
        let end = start + n * SPAN_M;
        let embankment = r.embankment_m.unwrap_or(0.8);
        for (a, b) in [(0.0, start), (end, st[st.len() - 1])] {
            if b - a > 1.0 {
                rails.push(Rail {
                    points_m: cut(&pts, &st, a, b).into_iter().map(p).collect(),
                    embankment_m: Some(embankment),
                    viaduct_m: None,
                    passages_m: Vec::new(),
                });
            }
        }
        if n >= 1.0 {
            sketch.viaducts.push(ViaductRun {
                points: cut(&pts, &st, start, end),
                embankment,
            });
        }
    }
    sketch.rail = rails;
    for a in sketch.airfield.clone() {
        let (ra, rb) = (v(a.runway_m[0]), v(a.runway_m[1]));
        let width = a.width_m.unwrap_or(50.0);
        sketch.road.push(RoadDef {
            class: "road".into(),
            width_m: width,
            points_m: vec![p(ra), p(rb)],
            sunken_m: None,
        });
        let Some(apron) = a.apron_m.map(v) else {
            continue;
        };
        let d = norm(sub(rb, ra));
        let n = left_of(d);
        let side = if dot(sub(apron, ra), n) >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let [along, across] = a.apron_size_m.unwrap_or([260.0, 70.0]);
        sketch.square.push(Area {
            kind: String::new(),
            spacing_m: None,
            max_grade: None,
            max_height_m: None,
            min_grade: None,
            polygon_m: rect(apron, d, along / 2.0, n, across / 2.0),
        });
        // the taxiway from the apron's middle to the runway
        let edge = sub(apron, mul(n, side * across / 2.0));
        let on_runway = add(ra, mul(d, dot(sub(edge, ra), d)));
        sketch.road.push(RoadDef {
            class: "road".into(),
            width_m: 20.0,
            points_m: vec![p(add(edge, mul(n, side * 4.0))), p(on_runway)],
            sunken_m: None,
        });
    }
    for y in sketch.rail_yard.clone() {
        let (a, b) = (v(y.from_m), v(y.to_m));
        let d = norm(sub(b, a));
        let station = station_side(&y, d);
        let far = mul(station, -1.0);
        for o in track_offsets(&y) {
            sketch.rail.push(Rail {
                points_m: vec![p(add(a, mul(far, o))), p(add(b, mul(far, o)))],
                embankment_m: Some(0.0),
                viaduct_m: None,
                passages_m: Vec::new(),
            });
        }
        let l = len(sub(b, a));
        if y.engine_shed.unwrap_or(true) {
            let (c, _) = shed_at(&y, a, d, far, l);
            for t in SHED_TRACKS_M {
                let x = add(c, mul(far, t));
                sketch.rail.push(Rail {
                    points_m: vec![
                        p(add(x, mul(d, SHED_HALF_M.1 - 2.0))),
                        p(sub(x, mul(d, SHED_HALF_M.1 + 70.0))),
                    ],
                    embankment_m: Some(0.0),
                    viaduct_m: None,
                    passages_m: Vec::new(),
                });
            }
        }
        // the forecourt before the station building
        let mid = add(a, mul(d, l * y.station_at.unwrap_or(0.5)));
        let front = add(
            mid,
            mul(station, STATION_TRACK_M + 2.0 * STATION_HALF_M.0 + 14.0),
        );
        sketch.square.push(Area {
            kind: String::new(),
            spacing_m: None,
            max_grade: None,
            max_height_m: None,
            min_grade: None,
            polygon_m: rect(front, d, STATION_HALF_M.1 + 10.0, station, 13.0),
        });
    }
}

/// Direction from the first track towards the station building.
fn station_side(y: &RailYardDef, d: V) -> V {
    if y.side.as_deref() == Some("right") {
        mul(left_of(d), -1.0)
    } else {
        left_of(d)
    }
}

/// Offsets of the tracks from the line, away from the station: island
/// platforms between the first pairs, then tracks 4.5 m apart.
fn track_offsets(y: &RailYardDef) -> Vec<f64> {
    let n = y.tracks.unwrap_or(6).max(1) as usize;
    let islands = y.platforms.unwrap_or(2) as usize;
    let mut out = Vec::with_capacity(n);
    let mut o = 0.0;
    for k in 0..n {
        out.push(o);
        // after the first track of a platform pair comes the island
        o += if k % 2 == 0 && k / 2 < islands {
            ISLAND_M
        } else {
            TRACK_GAP_M
        };
    }
    out
}

/// The engine shed's middle and the direction its doors face.
fn shed_at(y: &RailYardDef, a: V, d: V, far: V, l: f64) -> (V, V) {
    let last = track_offsets(y).last().copied().unwrap_or(0.0);
    let c = add(
        add(a, mul(d, l - SHED_HALF_M.1 - 5.0)),
        mul(far, last + 8.0 + SHED_HALF_M.0),
    );
    (c, mul(d, -1.0))
}

/// Lays the ground under the viaduct spans: the track runs straight between
/// the ground (plus the rail's embankment) at the section's ends; every span
/// gets the height variant nearest to what the ground under its middle
/// needs, and the ground there is moved (by at most half a height step) to
/// the span's foot; where less than 8.5 m are needed the line runs on an
/// embankment of its own (a ballast bed on a dam with slopes of 1:2).
pub(super) fn ground(
    runs: &[ViaductRun],
    heights: &mut [f64],
    terrain: &mut [u8],
    (sx, sy): (usize, usize),
    half: (f64, f64),
) -> Vec<Span> {
    let mut spans = Vec::new();
    let sample = |heights: &[f64], q: V| {
        let gx = ((q.0 + half.0) / CELL_M).clamp(0.0, (sx - 1) as f64);
        let gy = ((q.1 + half.1) / CELL_M).clamp(0.0, (sy - 1) as f64);
        let (i, j) = ((gx as usize).min(sx - 2), (gy as usize).min(sy - 2));
        let (fx, fy) = (gx - i as f64, gy - j as f64);
        let h = |i: usize, j: usize| heights[j * sx + i];
        let top = h(i, j) + (h(i + 1, j) - h(i, j)) * fx;
        let bottom = h(i, j + 1) + (h(i + 1, j + 1) - h(i, j + 1)) * fx;
        top + (bottom - top) * fy
    };
    for run in runs {
        let st = stations(&run.points);
        let total = st[st.len() - 1];
        let t0 = sample(heights, run.points[0]) + run.embankment;
        let t1 = sample(heights, run.points[run.points.len() - 1]) + run.embankment;
        let track = |s: f64| t0 + (t1 - t0) * s / total.max(1e-6);
        let n = (total / SPAN_M).round() as usize;
        for k in 0..n {
            let s = SPAN_M * (k as f64 + 0.5);
            let c = at(&run.points, &st, s);
            let dir = norm(sub(
                at(&run.points, &st, s + SPAN_M / 2.0),
                at(&run.points, &st, s - SPAN_M / 2.0),
            ));
            let g = sample(heights, c);
            let need = track(s) + SPAN_TRACK_M - g;
            if need < SPAN_MIN_M {
                dam(
                    &run.points,
                    &st,
                    (s - SPAN_M / 2.0, s + SPAN_M / 2.0),
                    &track,
                    heights,
                    terrain,
                    (sx, sy),
                    half,
                );
                continue;
            }
            let (h, variant) = SPAN_HEIGHTS
                .iter()
                .copied()
                .min_by(|a, b| {
                    (a.0 - need)
                        .abs()
                        .partial_cmp(&(b.0 - need).abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or((16.0, "Intact"));
            let foot = track(s) + SPAN_TRACK_M - h;
            settle(c, foot, heights, (sx, sy), half);
            spans.push(Span {
                center: c,
                dir,
                variant,
            });
        }
    }
    spans
}

/// Moves the ground within 4 m of `c` to `z`, blending into the ground
/// around it up to 9 m.
fn settle(c: V, z: f64, heights: &mut [f64], (sx, sy): (usize, usize), half: (f64, f64)) {
    let r = 9.0;
    let (i0, i1) = cells(c.0 - r, c.0 + r, half.0, sx);
    let (j0, j1) = cells(c.1 - r, c.1 + r, half.1, sy);
    for j in j0..=j1 {
        for i in i0..=i1 {
            let q = (-half.0 + i as f64 * CELL_M, -half.1 + j as f64 * CELL_M);
            let w = 1.0 - crate::gen_land::smoothstep(4.0, r, len(sub(q, c)));
            let k = j * sx + i;
            heights[k] += (z - heights[k]) * w;
        }
    }
}

/// The sample index range covering `a..b` on one axis.
fn cells(a: f64, b: f64, half: f64, n: usize) -> (usize, usize) {
    let lo = ((a + half) / CELL_M).floor().max(0.0) as usize;
    let hi = (((b + half) / CELL_M).ceil().max(0.0) as usize).min(n - 1);
    (lo.min(n - 1), hi)
}

/// An embankment (or a cutting) carrying the track between lengths `range`
/// of the polyline: crown 4 m to each side at the track's height, slopes of
/// 1:2, a ballast bed 3.5 m to each side.
#[allow(clippy::too_many_arguments)]
fn dam(
    pts: &[V],
    st: &[f64],
    range: (f64, f64),
    track: &dyn Fn(f64) -> f64,
    heights: &mut [f64],
    terrain: &mut [u8],
    (sx, sy): (usize, usize),
    half: (f64, f64),
) {
    let (a, b) = (at(pts, st, range.0), at(pts, st, range.1));
    let reach = 4.0 + 2.0 * 30.0;
    let (i0, i1) = cells(a.0.min(b.0) - reach, a.0.max(b.0) + reach, half.0, sx);
    let (j0, j1) = cells(a.1.min(b.1) - reach, a.1.max(b.1) + reach, half.1, sy);
    let d = norm(sub(b, a));
    let l = len(sub(b, a));
    for j in j0..=j1 {
        for i in i0..=i1 {
            let q = (-half.0 + i as f64 * CELL_M, -half.1 + j as f64 * CELL_M);
            let t = dot(sub(q, a), d);
            if t < -2.0 || t > l + 2.0 {
                continue;
            }
            let across = len(sub(q, add(a, mul(d, t.clamp(0.0, l)))));
            let z = track(range.0 + t.clamp(0.0, l));
            let k = j * sx + i;
            let h = heights[k];
            let slope = (across - 4.0).max(0.0) * 0.5;
            if h < z - slope {
                heights[k] = z - slope;
            } else if h > z + slope {
                heights[k] = z + slope;
            }
            if across < 3.5 {
                terrain[k] = super::DIRT_TRACK;
            }
        }
    }
}

/// Puts the spans of the viaducts, the airfields, rail yards and churches.
pub(super) fn place(objects: &mut Objects, sketch: &Sketch, spans: &[Span], seed: u64) -> usize {
    if spans.is_empty()
        && sketch.airfield.is_empty()
        && sketch.rail_yard.is_empty()
        && sketch.cathedral.is_empty()
    {
        return 0;
    }
    let mut placed = 0;
    for s in spans {
        if objects.place_unchecked(
            "env_viaduct_arch",
            s.variant,
            s.center,
            heading_of(s.dir.0, s.dir.1),
        ) {
            placed += 1;
            // keep houses and trees out from under the arches
            for k in -3..=3 {
                let q = add(s.center, mul(s.dir, f64::from(k) * 3.0));
                objects.block(Rect {
                    x0: q.0 - 4.5,
                    y0: q.1 - 4.5,
                    x1: q.0 + 4.5,
                    y1: q.1 + 4.5,
                });
            }
        }
    }
    let mut placer = Placer::new(objects, seed ^ 0x616c_7069_6e65_3134);
    placer.respect = false;
    placer.any_ground = true;
    for c in &sketch.cathedral {
        cathedral(&mut placer, c);
    }
    for y in &sketch.rail_yard {
        rail_yard(&mut placer, y);
    }
    for a in &sketch.airfield {
        airfield(&mut placer, a);
    }
    placed + placer.houses()
}

fn cathedral(placer: &mut Placer, c: &CathedralDef) {
    let f = norm(v(c.facing_m));
    let a = left_of(f);
    let total = TOWER_M + NAVE_M + CHOIR_M;
    let front = add(v(c.center_m), mul(f, total / 2.0));
    // the pieces' -Y is the west front: +Y points away from the front
    let h = heading_of(-f.0, -f.1);
    for s in [-1.0, 1.0] {
        let var = placer.variant(c.damaged, 0.0);
        let q = add(sub(front, mul(f, TOWER_M / 2.0)), mul(a, s * 12.0));
        placer.put_checked("env_cathedral_tower", var, q, h, (5.5, 5.5), 0.5, false);
    }
    let var = placer.variant(c.damaged, 0.0);
    let q = sub(front, mul(f, TOWER_M + NAVE_M / 2.0));
    placer.put_checked("env_cathedral_nave", var, q, h, (17.5, 22.0), 1.0, false);
    let var = placer.variant(c.damaged, 0.0);
    let q = sub(front, mul(f, TOWER_M + NAVE_M + CHOIR_M / 2.0));
    placer.put_checked("env_cathedral_choir", var, q, h, (9.5, 8.0), 0.5, false);
}

fn rail_yard(placer: &mut Placer, y: &RailYardDef) {
    let (a, b) = (v(y.from_m), v(y.to_m));
    let l = len(sub(b, a));
    let d = norm(sub(b, a));
    let station = station_side(y, d);
    let far = mul(station, -1.0);
    let offsets = track_offsets(y);
    let last = offsets.last().copied().unwrap_or(0.0);
    let mid_s = l * y.station_at.unwrap_or(0.5);
    let mid = add(a, mul(d, mid_s));
    let along = heading_of(d.0, d.1);
    // the station building: its track side (-X) 1.75 m from the first track
    let c = add(mid, mul(station, STATION_TRACK_M + STATION_HALF_M.0));
    let var = placer.variant(y.damaged, 0.0);
    placer.put_checked(
        "env_station_building",
        var,
        c,
        heading_for_right(station),
        STATION_HALF_M,
        1.0,
        false,
    );
    // island platforms between the first track pairs
    let islands = (y.platforms.unwrap_or(2) as usize).min(offsets.len() / 2);
    let pieces = ((y.platform_m.unwrap_or(180.0) / CANOPY_M).round() as usize).max(1);
    for k in 0..islands {
        let o = offsets[2 * k] + ISLAND_M / 2.0;
        for j in 0..pieces {
            let s = mid_s + CANOPY_M * (j as f64 - (pieces as f64 - 1.0) / 2.0);
            if s - CANOPY_M / 2.0 < 0.0 || s + CANOPY_M / 2.0 > l {
                continue;
            }
            let var = placer.variant(y.damaged, 0.0);
            placer.put_checked(
                "env_platform_roof",
                var,
                add(add(a, mul(d, s)), mul(far, o)),
                along,
                (4.0, CANOPY_M / 2.0),
                0.0,
                false,
            );
        }
    }
    if y.engine_shed.unwrap_or(true) {
        let (c, doors) = shed_at(y, a, d, far, l);
        let var = placer.variant(y.damaged, 0.0);
        placer.put_checked(
            "env_engine_shed",
            var,
            c,
            heading_of(doors.0, doors.1),
            SHED_HALF_M,
            1.0,
            false,
        );
    }
    if y.signal_box.unwrap_or(true) {
        let c = add(add(a, mul(d, 40.0)), mul(far, last + 8.0));
        let var = placer.variant(y.damaged, 0.0);
        placer.put_checked("env_signal_box", var, c, along, (3.0, 5.0), 0.5, false);
    }
    if y.goods_shed.unwrap_or(true) {
        // the warehouse's long side (+Y) along the tracks, a ramp beside it
        let c = add(add(a, mul(d, 70.0)), mul(far, last + 6.0 + 8.0 + 14.0));
        let var = placer.variant(y.damaged, 0.0);
        placer.put_checked("env_warehouse", var, c, along, (8.0, 15.0), 1.0, false);
        placer.put_checked(
            "env_loading_ramp",
            "Ramp",
            add(c, mul(far, -11.5)),
            along,
            (3.0, 15.0),
            0.5,
            false,
        );
    }
}

fn airfield(placer: &mut Placer, a: &AirfieldDef) {
    let (ra, rb) = (v(a.runway_m[0]), v(a.runway_m[1]));
    let d = norm(sub(rb, ra));
    let n = left_of(d);
    let l = len(sub(rb, ra));
    let width = a.width_m.unwrap_or(50.0);
    // the field: kept free of trees and houses
    let margin = a.margin_m.unwrap_or(110.0);
    let steps = (l / 25.0).ceil() as usize;
    for k in 0..=steps {
        let q = add(ra, mul(d, l * k as f64 / steps as f64));
        placer.objects.reserved.push((q, width / 2.0 + 30.0));
    }
    if a.fence.unwrap_or(true) {
        let corners = rect(
            add(ra, mul(d, l / 2.0)),
            d,
            l / 2.0 + 60.0,
            n,
            width / 2.0 + margin,
        );
        let mut ring = corners.clone();
        ring.push(corners[0]);
        fence_line(
            &mut *placer.objects,
            &FenceDef {
                points_m: ring,
                kind: None,
                variant: None,
                spacing_m: None,
            },
            &[],
        );
    }
    let Some(apron) = a.apron_m.map(v) else {
        return;
    };
    let side = if dot(sub(apron, ra), n) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let out = mul(n, side); // from the runway towards the apron
    let [along, across] = a.apron_size_m.unwrap_or([260.0, 70.0]);
    let back = add(apron, mul(out, across / 2.0));
    let face = heading_for_right(mul(out, -1.0));
    // hangars side by side behind the apron, the doors to it
    let k = a.hangars.unwrap_or(2) as usize;
    let gap = 12.0;
    let row = k as f64 * 2.0 * HANGAR_HALF_M.1 + (k.saturating_sub(1)) as f64 * gap;
    let open = a.open.unwrap_or(0.5);
    for j in 0..k {
        let u = -row / 2.0 + HANGAR_HALF_M.1 + j as f64 * (2.0 * HANGAR_HALF_M.1 + gap);
        let c = add(add(back, mul(out, HANGAR_HALF_M.0 + 2.0)), mul(d, u));
        let var = placer.variant(a.damaged, 0.0);
        let var = if var == "Intact" && (j as f64 + 0.5) / k as f64 <= open {
            "Open"
        } else {
            var
        };
        placer.put_checked("env_hangar", var, c, face, HANGAR_HALF_M, 1.0, false);
    }
    // the control building at the apron's +d end, its door to the apron
    let c = add(
        add(back, mul(out, TOWER_HALF_M.0 + 3.0)),
        mul(d, along / 2.0 - TOWER_HALF_M.1 - 6.0),
    );
    let var = placer.variant(a.damaged, 0.0);
    placer.put_checked("env_airfield_tower", var, c, face, TOWER_HALF_M, 0.5, false);
    // barracks behind the hangars, the fuel dump at the -d end
    let rows = a.barracks.unwrap_or(4) as usize;
    let behind = add(back, mul(out, 2.0 * HANGAR_HALF_M.0 + 22.0));
    for j in 0..rows {
        let u = -(rows as f64 - 1.0) * 9.0 + j as f64 * 18.0;
        let var = placer.variant(a.damaged, 0.0);
        placer.put_checked(
            "env_barracks",
            var,
            add(behind, mul(d, u)),
            heading_of(out.0, out.1),
            (4.0, 6.0),
            0.5,
            false,
        );
    }
    let dump = add(add(back, mul(out, 12.0)), mul(d, -(along / 2.0) + 12.0));
    for j in 0..a.fuel.unwrap_or(6) {
        let (col, line) = (f64::from(j % 3), f64::from(j / 3));
        let q = add(add(dump, mul(d, col * 7.0)), mul(out, line * 6.0));
        placer.put_checked(
            "env_dump_fuel",
            "Intact",
            q,
            heading_of(d.0, d.1),
            (1.8, 2.4),
            0.2,
            false,
        );
    }
}

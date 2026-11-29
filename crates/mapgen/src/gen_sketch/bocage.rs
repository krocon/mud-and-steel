//! Prompt 147: bocage (`[[bocage]]`): small irregular fields enclosed by
//! hedgerow banks (`env_hedge_bank`), lanes between banks, a gap of one
//! path cell for vehicles into every field.
//!
//! 1. **Lattice** (before the ground is sampled, own random stream): rows
//!    of fields across `axis`, each row cut into fields of its own widths
//!    (so field corners do not line up from row to row), the borders
//!    between rows wavy polylines, the corners jittered: four-sided fields
//!    of `size_m`. Every field gets its crop.
//! 2. **Crops** (on the sampled terrain, before mirroring): the crop of a
//!    field is painted on grass inside it, 4.5 m inside its border and 8 m
//!    off every way (the headland and the verges stay grass).
//! 3. **Banks** (with the objects): the field borders, both sides of every
//!    way through the area and the outline are cut where they meet ways,
//!    water, the areas that stay out (villages, woods, farms, ...) and the
//!    other banks, and filled with 8 m pieces end to end (overlapping,
//!    `Short` 4 m pieces for short runs).
//! 4. **Gaps**: the free ground is labeled on the 4 m path grid (cells a
//!    piece overlaps are closed, as in the simulation, and so are deep
//!    water, woods and the map's edge); the parts that touch a way or the
//!    ground outside the areas are the network, every other part is a
//!    field. Fields are joined to the network one by one,
//!    each over a gap to a part already joined (at most two gaps per
//!    field, three where nothing else is left), then a share of the
//!    fields with one gap gets a second one; a gap never lies on the
//!    straight line through the middle of the field from another gap of
//!    it (the way through the fields zigzags). A gap is the width that
//!    opens a path cell across the bank (5-9 m, checked on the local
//!    grid; a place where no width up to 12 m opens one is not taken),
//!    with a field gate (`env_fence_wood`, blocks nothing) in most.
//!
//! Like every generator: only basic arithmetic and `sqrt`; the same sketch
//! gives the same files.

use super::plan::{bounds, edge_distance, inside, segment_distance};
use super::schema::{BocageDef, P, Sketch};
use super::{
    CELL_M, DEEP_WATER, DIRT_TRACK, FIELD_GRAIN, FIELD_GREEN, FIELD_PLOUGHED, GRASS, ROAD,
    SHALLOW_WATER,
};
use crate::gen_land::{Objects, Rect, Way, dist, heading_of};
use crate::gen_map::Random;
use sim::Rng;

/// Length of a bank piece and of the short piece (m), its half width.
const PIECE_M: f64 = 8.0;
const SHORT_M: f64 = 4.0;
const HALF_WIDTH_M: f64 = 1.0;
/// Step between the middles of overlapping pieces (m), at most.
const STEP_M: f64 = 7.6;
/// A bank beside a way: its middle this far from the way's center line, at
/// least, and 2.5 m beyond the way's edge (lanes keep 13 m between the
/// banks: a chain of 4 m path cells needs a band of 5.7 m at 45°, plus the
/// corners where pieces meet; with 11 m lanes broke at diagonal headings).
const WAYSIDE_MIN_M: f64 = 7.5;
/// The headland: crops start this far inside a field's border, this far
/// off the edge of a way.
const HEADLAND_M: f64 = 4.5;
/// Spacing of the orchard trees (rows along x and y).
const ORCHARD_M: f64 = 12.0;
const VERGE_M: f64 = 8.0;
/// Path cells (m).
const PATH_CELL_M: f64 = 4.0;

/// Crops of a field.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Crop {
    Grain,
    Green,
    Ploughed,
    /// Grain land with haystacks.
    Stubble,
    Meadow,
    /// Fruit trees on grass.
    Orchard,
}

impl Crop {
    fn parse(name: &str) -> Result<Self, String> {
        Ok(match name {
            "grain" => Self::Grain,
            "green" => Self::Green,
            "ploughed" => Self::Ploughed,
            "stubble" => Self::Stubble,
            "meadow" => Self::Meadow,
            "orchard" => Self::Orchard,
            other => {
                return Err(format!(
                    "bocage: unknown crop {other:?} (grain, green, ploughed, stubble, meadow, orchard)"
                ));
            }
        })
    }

    const fn terrain(self) -> Option<u8> {
        match self {
            Self::Grain | Self::Stubble => Some(FIELD_GRAIN),
            Self::Green => Some(FIELD_GREEN),
            Self::Ploughed => Some(FIELD_PLOUGHED),
            Self::Meadow | Self::Orchard => None,
        }
    }
}

/// A wavy border between two rows: `v` along `u`, piecewise linear.
struct Border {
    knots: Vec<(f64, f64)>,
}

impl Border {
    fn v_at(&self, u: f64) -> f64 {
        let k = &self.knots;
        if u <= k[0].0 {
            return k[0].1;
        }
        for w in k.windows(2) {
            if u <= w[1].0 {
                let t = (u - w[0].0) / (w[1].0 - w[0].0);
                return w[0].1 + (w[1].1 - w[0].1) * t;
            }
        }
        k[k.len() - 1].1
    }
}

/// One field of the lattice.
pub(super) struct Cell {
    /// Outline in map coordinates.
    pub(super) polygon: Vec<P>,
    pub(super) crop: Crop,
    pub(super) center: (f64, f64),
}

/// The fields of one `[[bocage]]` area and its frame.
pub(super) struct Lattice {
    pub(super) def: BocageDef,
    /// Unit vectors along and across the rows.
    a: (f64, f64),
    b: (f64, f64),
    borders: Vec<Border>,
    /// Field corners per row: `(u at the upper border, u at the lower)`.
    columns: Vec<Vec<(f64, f64)>>,
    pub(super) cells: Vec<Cell>,
    seed: u64,
}

impl Lattice {
    fn xy(&self, u: f64, v: f64) -> (f64, f64) {
        (self.a.0 * u + self.b.0 * v, self.a.1 * u + self.b.1 * v)
    }

    /// The field borders: the row borders and the edges between fields.
    fn lines(&self) -> Vec<Vec<(f64, f64)>> {
        let mut out = Vec::new();
        for border in &self.borders {
            out.push(border.knots.iter().map(|&(u, v)| self.xy(u, v)).collect());
        }
        for (r, row) in self.columns.iter().enumerate() {
            for &(ut, ub) in row {
                let top = self.xy(ut, self.borders[r].v_at(ut));
                let bottom = self.xy(ub, self.borders[r + 1].v_at(ub));
                out.push(vec![top, bottom]);
            }
        }
        out
    }
}

/// Builds the lattice of `def` (the `index`-th bocage of the sketch).
pub(super) fn lattice(def: &BocageDef, index: usize, seed: u64) -> Result<Lattice, String> {
    if def.polygon_m.len() < 3 {
        return Err("bocage: polygon_m needs three points".into());
    }
    let seed = seed ^ 0x626f_6361_6765 ^ ((index as u64 + 1) << 40);
    let mut random = Random(Rng::new(seed));
    let [lo, hi] = def.size_m.unwrap_or([120.0, 280.0]);
    if !(20.0..=1000.0).contains(&lo) || hi < lo {
        return Err(format!("bocage: size_m {lo}..{hi}"));
    }
    let (ax, ay) = match def.axis {
        Some([x, y]) => {
            let l = (x * x + y * y).sqrt();
            if l == 0.0 {
                return Err("bocage: axis must not be zero".into());
            }
            (x / l, y / l)
        }
        None => (1.0, 0.0),
    };
    let (a, b) = ((ax, ay), (-ay, ax));
    let crops = if def.kinds.is_empty() {
        vec![
            Crop::Grain,
            Crop::Green,
            Crop::Stubble,
            Crop::Meadow,
            Crop::Ploughed,
        ]
    } else {
        def.kinds
            .iter()
            .map(|k| Crop::parse(k))
            .collect::<Result<_, _>>()?
    };
    // The polygon in the frame.
    let (mut u0, mut u1, mut v0, mut v1) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for p in &def.polygon_m {
        let (u, v) = (p[0] * a.0 + p[1] * a.1, p[0] * b.0 + p[1] * b.1);
        u0 = u0.min(u);
        u1 = u1.max(u);
        v0 = v0.min(v);
        v1 = v1.max(v);
    }
    let amp = 0.1 * lo;
    let (us, ue) = (u0 - hi, u1 + hi);
    let mut vs = vec![v0 - random.range(0.2, 0.8) * lo];
    while *vs.last().unwrap() < v1 {
        let v = vs.last().unwrap() + random.range(lo, hi);
        vs.push(v);
    }
    let borders: Vec<Border> = vs
        .iter()
        .map(|&v| {
            let mut knots = Vec::new();
            let mut u = us;
            while u < ue {
                knots.push((u, v + random.range(-amp, amp)));
                u += random.range(55.0, 85.0);
            }
            knots.push((ue, v + random.range(-amp, amp)));
            Border { knots }
        })
        .collect();
    let mut columns = Vec::new();
    for _ in 0..vs.len() - 1 {
        let mut row = Vec::new();
        let mut u = u0 - random.range(0.2, 0.9) * lo;
        while u < u1 + lo {
            row.push((u + random.range(-amp, amp), u + random.range(-amp, amp)));
            u += random.range(lo, hi);
        }
        columns.push(row);
    }
    let mut lattice = Lattice {
        def: def.clone(),
        a,
        b,
        borders,
        columns,
        cells: Vec::new(),
        seed,
    };
    let mut cells = Vec::new();
    for r in 0..lattice.columns.len() {
        let row = &lattice.columns[r];
        for w in row.windows(2) {
            let ((tl, bl), (tr, br)) = (w[0], w[1]);
            let mut poly: Vec<P> = Vec::new();
            let top = &lattice.borders[r];
            let bottom = &lattice.borders[r + 1];
            let push = |poly: &mut Vec<P>, p: (f64, f64)| poly.push([p.0, p.1]);
            push(&mut poly, lattice.xy(tl, top.v_at(tl)));
            for &(u, v) in &top.knots {
                if u > tl && u < tr {
                    push(&mut poly, lattice.xy(u, v));
                }
            }
            push(&mut poly, lattice.xy(tr, top.v_at(tr)));
            push(&mut poly, lattice.xy(br, bottom.v_at(br)));
            for &(u, v) in bottom.knots.iter().rev() {
                if u > bl && u < br {
                    push(&mut poly, lattice.xy(u, v));
                }
            }
            push(&mut poly, lattice.xy(bl, bottom.v_at(bl)));
            let n = poly.len() as f64;
            let center = (
                poly.iter().map(|p| p[0]).sum::<f64>() / n,
                poly.iter().map(|p| p[1]).sum::<f64>() / n,
            );
            let crop = crops[(random.unit() * crops.len() as f64) as usize % crops.len()];
            cells.push(Cell {
                polygon: poly,
                crop,
                center,
            });
        }
    }
    lattice.cells = cells;
    Ok(lattice)
}

/// Areas that stay out of the bocage: circles and polygons (with a margin).
pub(super) struct Zones {
    /// Prompt 147: the woods (vehicles do not pass them).
    woods: Vec<(Vec<P>, Rect)>,
    circles: Vec<((f64, f64), f64)>,
    /// Outline, margin and the bounds grown by the margin.
    polygons: Vec<(Vec<P>, f64, Rect)>,
}

impl Zones {
    /// Villages, towns, woods, fields, patchworks, farms, squares, lakes,
    /// camps, castle ruins, villas, buildings, works, starts, supply points
    /// and crossings of the sketch.
    pub(super) fn of(sketch: &Sketch) -> Self {
        let mut circles = Vec::new();
        let mut polygons = Vec::new();
        for s in &sketch.start {
            circles.push(((s.position_m[0], s.position_m[1]), 72.0));
        }
        for s in &sketch.supply {
            circles.push(((s.position_m[0], s.position_m[1]), 28.0));
        }
        for m in &sketch.marker {
            if let Some(r) = m.flat_m {
                circles.push(((m.position_m[0], m.position_m[1]), r + 6.0));
            }
        }
        for f in &sketch.farm {
            circles.push(((f.center_m[0], f.center_m[1]), 58.0));
        }
        for c in &sketch.crossing {
            circles.push(((c.position_m[0], c.position_m[1]), 32.0));
        }
        for b in &sketch.building {
            circles.push(((b.position_m[0], b.position_m[1]), 16.0));
        }
        for w in &sketch.works {
            circles.push(((w.position_m[0], w.position_m[1]), 40.0));
        }
        for (list, margin) in [
            (&sketch.field, 4.0),
            (&sketch.square, 10.0),
            (&sketch.lake, 8.0),
        ] {
            for a in list.iter() {
                polygons.push((a.polygon_m.clone(), margin));
            }
        }
        for v in &sketch.village {
            polygons.push((v.polygon_m.clone(), 6.0));
        }
        for t in &sketch.town {
            polygons.push((t.polygon_m.clone(), 6.0));
        }
        for p in &sketch.patchwork {
            polygons.push((p.polygon_m.clone(), 4.0));
        }
        for c in &sketch.camp {
            polygons.push((c.polygon_m.clone(), 8.0));
        }
        for c in &sketch.castle_ruin {
            polygons.push((c.polygon_m.clone(), 22.0));
        }
        for v in &sketch.villas {
            polygons.push((v.polygon_m.clone(), 6.0));
        }
        for b in &sketch.bocage {
            for poly in &b.exclude_m {
                polygons.push((poly.clone(), 0.0));
            }
        }
        let polygons = polygons
            .into_iter()
            .filter(|(poly, _)| poly.len() >= 3)
            .map(|(poly, m)| {
                let b = bounds(&poly);
                let r = Rect {
                    x0: b.x0 - m,
                    y0: b.y0 - m,
                    x1: b.x1 + m,
                    y1: b.y1 + m,
                };
                (poly, m, r)
            })
            .collect();
        let woods = sketch
            .wood
            .iter()
            .filter(|a| a.polygon_m.len() >= 3)
            .map(|a| (a.polygon_m.clone(), bounds(&a.polygon_m)))
            .collect();
        Self {
            woods,
            circles,
            polygons,
        }
    }

    /// Whether `p` stays out of the bocage: in or within 6 m of a wood, or
    /// in one of the other areas.
    pub(super) fn contains(&self, p: (f64, f64)) -> bool {
        self.near_wood(p) || self.open(p)
    }

    /// Within 6 m of a wood (or in it).
    pub(super) fn near_wood(&self, p: (f64, f64)) -> bool {
        const MARGIN: f64 = 6.0;
        self.woods.iter().any(|(poly, r)| {
            p.0 >= r.x0 - MARGIN
                && p.0 <= r.x1 + MARGIN
                && p.1 >= r.y0 - MARGIN
                && p.1 <= r.y1 + MARGIN
                && (inside(p, poly) || edge_distance(p, poly) < MARGIN)
        })
    }

    /// In an area that stays out other than a wood: places vehicles reach
    /// (the network of the gap planning).
    pub(super) fn open(&self, p: (f64, f64)) -> bool {
        self.circles.iter().any(|&(c, r)| dist(p, c) < r)
            || self.polygons.iter().any(|(poly, m, r)| {
                p.0 >= r.x0
                    && p.0 <= r.x1
                    && p.1 >= r.y0
                    && p.1 <= r.y1
                    && (inside(p, poly) || edge_distance(p, poly) < *m)
            })
    }
}

/// A bucketed index of the ways' segments (32 m buckets).
struct WayIndex<'a> {
    ways: &'a [Way],
    origin: (f64, f64),
    columns: usize,
    rows: usize,
    buckets: Vec<Vec<(usize, usize)>>,
}

const WAY_BUCKET_M: f64 = 32.0;
/// Ways are looked up within this distance (m).
const WAY_REACH_M: f64 = 40.0;

impl<'a> WayIndex<'a> {
    fn new(ways: &'a [Way], half: (f64, f64)) -> Self {
        let origin = (-half.0 - 64.0, -half.1 - 64.0);
        let columns = ((2.0 * half.0 + 128.0) / WAY_BUCKET_M).ceil() as usize + 1;
        let rows = ((2.0 * half.1 + 128.0) / WAY_BUCKET_M).ceil() as usize + 1;
        let mut buckets = vec![Vec::new(); columns * rows];
        for (w, way) in ways.iter().enumerate() {
            let reach = way.half + WAY_REACH_M;
            for (s, seg) in way.points.windows(2).enumerate() {
                let (x0, x1) = (
                    seg[0].0.min(seg[1].0) - reach,
                    seg[0].0.max(seg[1].0) + reach,
                );
                let (y0, y1) = (
                    seg[0].1.min(seg[1].1) - reach,
                    seg[0].1.max(seg[1].1) + reach,
                );
                let c = |v: f64, o: f64, n: usize| {
                    ((v - o) / WAY_BUCKET_M).floor().clamp(0.0, (n - 1) as f64) as usize
                };
                for j in c(y0, origin.1, rows)..=c(y1, origin.1, rows) {
                    for i in c(x0, origin.0, columns)..=c(x1, origin.0, columns) {
                        buckets[j * columns + i].push((w, s));
                    }
                }
            }
        }
        Self {
            ways,
            origin,
            columns,
            rows,
            buckets,
        }
    }

    /// `(way, distance to its center line)` of the ways within reach of `p`.
    fn near(&self, p: (f64, f64)) -> Vec<(usize, f64)> {
        let i = ((p.0 - self.origin.0) / WAY_BUCKET_M)
            .floor()
            .clamp(0.0, (self.columns - 1) as f64) as usize;
        let j = ((p.1 - self.origin.1) / WAY_BUCKET_M)
            .floor()
            .clamp(0.0, (self.rows - 1) as f64) as usize;
        let mut out: Vec<(usize, f64)> = Vec::new();
        for &(w, s) in &self.buckets[j * self.columns + i] {
            let pts = &self.ways[w].points;
            let d = segment_distance(p, [pts[s].0, pts[s].1], [pts[s + 1].0, pts[s + 1].1]);
            match out.iter_mut().find(|e| e.0 == w) {
                Some(e) => e.1 = e.1.min(d),
                None => out.push((w, d)),
            }
        }
        out
    }
}

/// Middle of the banks beside `way` from its center line (m).
pub(super) fn wayside(way: &Way) -> f64 {
    (way.half + 2.5).max(WAYSIDE_MIN_M)
}

/// Distance of every terrain sample to the nearest way sample (road or
/// track), in meters (a two-pass chamfer over the raster; 200 m at most).
pub(super) fn way_distance(terrain: &[u8], sx: usize) -> Vec<f32> {
    let sy = terrain.len() / sx;
    let far = 200.0f32;
    let mut d: Vec<f32> = terrain
        .iter()
        .map(|&t| {
            if matches!(t, ROAD | DIRT_TRACK) {
                0.0
            } else {
                far
            }
        })
        .collect();
    let (s, g) = (CELL_M as f32, CELL_M as f32 * std::f32::consts::SQRT_2);
    for j in 0..sy {
        for i in 0..sx {
            let k = j * sx + i;
            let mut v = d[k];
            if i > 0 {
                v = v.min(d[k - 1] + s);
            }
            if j > 0 {
                v = v.min(d[k - sx] + s);
                if i > 0 {
                    v = v.min(d[k - sx - 1] + g);
                }
                if i + 1 < sx {
                    v = v.min(d[k - sx + 1] + g);
                }
            }
            d[k] = v;
        }
    }
    for j in (0..sy).rev() {
        for i in (0..sx).rev() {
            let k = j * sx + i;
            let mut v = d[k];
            if i + 1 < sx {
                v = v.min(d[k + 1] + s);
            }
            if j + 1 < sy {
                v = v.min(d[k + sx] + s);
                if i + 1 < sx {
                    v = v.min(d[k + sx + 1] + g);
                }
                if i > 0 {
                    v = v.min(d[k + sx - 1] + g);
                }
            }
            d[k] = v;
        }
    }
    d
}

/// Paints the crops of the fields on the grass of `terrain` (see the
/// module documentation).
pub(super) fn paint_crops(
    lattices: &[Lattice],
    zones: &Zones,
    terrain: &mut [u8],
    sx: usize,
    half: (f64, f64),
) {
    if lattices.is_empty() {
        return;
    }
    let way_dist = way_distance(terrain, sx);
    let sy = terrain.len() / sx;
    for l in lattices {
        let area = bounds(&l.def.polygon_m);
        let edge = l.def.edge.unwrap_or(true);
        for cell in &l.cells {
            let Some(id) = cell.crop.terrain() else {
                continue;
            };
            let r = bounds(&cell.polygon);
            let (x0, x1) = (r.x0.max(area.x0), r.x1.min(area.x1));
            let (y0, y1) = (r.y0.max(area.y0), r.y1.min(area.y1));
            if x0 > x1 || y0 > y1 {
                continue;
            }
            let i0 = ((x0 + half.0) / CELL_M).floor().max(0.0) as usize;
            let i1 = (((x1 + half.0) / CELL_M).ceil() as usize).min(sx - 1);
            let j0 = ((y0 + half.1) / CELL_M).floor().max(0.0) as usize;
            let j1 = (((y1 + half.1) / CELL_M).ceil() as usize).min(sy - 1);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let k = j * sx + i;
                    if terrain[k] != GRASS || f64::from(way_dist[k]) < VERGE_M {
                        continue;
                    }
                    let p = (-half.0 + i as f64 * CELL_M, -half.1 + j as f64 * CELL_M);
                    if !inside(p, &cell.polygon)
                        || edge_distance(p, &cell.polygon) < HEADLAND_M
                        || !inside(p, &l.def.polygon_m)
                        || (edge && edge_distance(p, &l.def.polygon_m) < HEADLAND_M)
                        || zones.contains(p)
                    {
                        continue;
                    }
                    terrain[k] = id;
                }
            }
        }
    }
}

/// A run of bank along a line, from arc length `s0` to `s1`.
#[derive(Clone)]
struct Run {
    line: usize,
    s0: f64,
    s1: f64,
}

/// A bank piece: middle, unit direction along it, length.
#[derive(Clone, Copy)]
struct Piece {
    at: (f64, f64),
    dir: (f64, f64),
    len: f64,
    /// Index of its run.
    run: usize,
    /// Arc length of its middle on the run's line.
    s: f64,
}

/// A polyline with its cumulative arc lengths.
struct Line {
    pts: Vec<(f64, f64)>,
    acc: Vec<f64>,
}

impl Line {
    fn new(pts: Vec<(f64, f64)>) -> Self {
        let mut acc = vec![0.0];
        for w in pts.windows(2) {
            acc.push(acc.last().unwrap() + dist(w[0], w[1]));
        }
        Self { pts, acc }
    }

    fn len(&self) -> f64 {
        *self.acc.last().unwrap()
    }

    /// Point and unit direction at arc length `s`.
    fn at(&self, s: f64) -> ((f64, f64), (f64, f64)) {
        let s = s.clamp(0.0, self.len());
        let mut k = 0;
        while k + 2 < self.acc.len() && self.acc[k + 1] < s {
            k += 1;
        }
        let (a, b) = (self.pts[k], self.pts[k + 1]);
        let l = (self.acc[k + 1] - self.acc[k]).max(1e-9);
        let t = (s - self.acc[k]) / l;
        let d = ((b.0 - a.0) / l, (b.1 - a.1) / l);
        ((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), d)
    }

    /// Unit direction of the chord from `s - h` to `s + h`.
    fn chord(&self, s: f64, h: f64) -> (f64, f64) {
        let (p, _) = self.at(s - h);
        let (q, _) = self.at(s + h);
        let l = dist(p, q);
        if l < 1e-6 {
            return self.at(s).1;
        }
        ((q.0 - p.0) / l, (q.1 - p.1) / l)
    }
}

/// Pieces filling `s0..s1` of `line` end to end, overlapping; a run of
/// 4-8 m gets two short pieces at its ends, a shorter one (from 1.5 m)
/// one short piece in its middle.
fn fill(line: &Line, run: usize, (s0, s1): (f64, f64)) -> Vec<Piece> {
    let len = s1 - s0;
    let piece = |s: f64, l: f64| {
        let (at, _) = line.at(s);
        Piece {
            at,
            dir: line.chord(s, l / 2.0),
            len: l,
            run,
            s,
        }
    };
    if len < 1.5 {
        return Vec::new();
    }
    if len < SHORT_M {
        return vec![piece((s0 + s1) / 2.0, SHORT_M)];
    }
    if len < PIECE_M {
        return vec![
            piece(s0 + SHORT_M / 2.0, SHORT_M),
            piece(s1 - SHORT_M / 2.0, SHORT_M),
        ];
    }
    let inner = len - PIECE_M;
    let n = (inner / STEP_M).ceil() as usize + 1;
    let step = if n > 1 { inner / (n - 1) as f64 } else { 0.0 };
    (0..n)
        .map(|k| piece(s0 + PIECE_M / 2.0 + step * k as f64, PIECE_M))
        .collect()
}

/// The path grid of the map: 4 m cells, the first centered 1 m inside
/// the west and north edge.
struct Grid {
    origin: (f64, f64),
    columns: usize,
    rows: usize,
}

impl Grid {
    fn new(half: (f64, f64)) -> Self {
        Self {
            origin: (-half.0 - 1.0, -half.1 - 1.0),
            columns: ((2.0 * half.0 + 2.0) / PATH_CELL_M).ceil() as usize,
            rows: ((2.0 * half.1 + 2.0) / PATH_CELL_M).ceil() as usize,
        }
    }

    fn cell(&self, p: (f64, f64)) -> Option<(usize, usize)> {
        let i = ((p.0 - self.origin.0) / PATH_CELL_M).floor();
        let j = ((p.1 - self.origin.1) / PATH_CELL_M).floor();
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.columns && (j as usize) < self.rows)
            .then_some((i as usize, j as usize))
    }

    /// A cell on the map's edge (or beyond the simulation's grid, which
    /// leaves the last half cell out): closed to vehicles.
    fn edge(&self, i: usize, j: usize) -> bool {
        i == 0 || j == 0 || i + 1 >= self.columns || j + 1 >= self.rows
    }

    /// `p` moved into the grid.
    fn clamp(&self, p: (f64, f64)) -> (f64, f64) {
        let (x1, y1) = (
            self.origin.0 + self.columns as f64 * PATH_CELL_M - 0.01,
            self.origin.1 + self.rows as f64 * PATH_CELL_M - 0.01,
        );
        (p.0.clamp(self.origin.0, x1), p.1.clamp(self.origin.1, y1))
    }

    fn center(&self, i: usize, j: usize) -> (f64, f64) {
        (
            self.origin.0 + (i as f64 + 0.5) * PATH_CELL_M,
            self.origin.1 + (j as f64 + 0.5) * PATH_CELL_M,
        )
    }
}

/// Unit vectors (forward, right) of a piece as the simulation turns it:
/// its whole-degree heading through the simulation's sine table.
fn axes(heading: u16) -> ((f64, f64), (f64, f64)) {
    let (sin, cos) = sim::objects::sin_cos_deg(heading);
    let (s, c) = (sin.to_num::<f64>(), cos.to_num::<f64>());
    ((s, -c), (c, s))
}

/// Whether a piece (its box as the simulation turns it) overlaps the open
/// square of half edge `h` around `c` (the simulation's separating axis
/// test, in floats: for the generator's own layout only).
fn overlaps(piece: &Piece, c: (f64, f64), h: f64) -> bool {
    let (f, r) = axes(heading_of(piece.dir.0, piece.dir.1));
    let (hl, hw) = (piece.len / 2.0, HALF_WIDTH_M);
    let d = (c.0 - piece.at.0, c.1 - piece.at.1);
    let ex = hl * f.0.abs() + hw * r.0.abs();
    let ey = hl * f.1.abs() + hw * r.1.abs();
    if d.0.abs() >= h + ex || d.1.abs() >= h + ey {
        return false;
    }
    let along = |a: (f64, f64)| d.0 * a.0 + d.1 * a.1;
    let square = |a: (f64, f64)| h * (a.0.abs() + a.1.abs());
    along(f).abs() < hl + square(f) && along(r).abs() < hw + square(r)
}

/// Marks the path cells the pieces overlap in `blocked` (a window of the
/// grid starting at `(i0, j0)`, `w` cells wide).
fn mark(
    blocked: &mut [bool],
    grid: &Grid,
    (i0, j0, w, h): (usize, usize, usize, usize),
    pieces: &[Piece],
) {
    for p in pieces {
        // (clamped: a piece near the map's edge counts too)
        let reach = p.len / 2.0 + HALF_WIDTH_M + PATH_CELL_M;
        let lo = grid.cell(grid.clamp((p.at.0 - reach, p.at.1 - reach)));
        let hi = grid.cell(grid.clamp((p.at.0 + reach, p.at.1 + reach)));
        let (Some(lo), Some(hi)) = (lo, hi) else {
            continue;
        };
        for j in lo.1.max(j0)..=hi.1.min(j0 + h - 1) {
            for i in lo.0.max(i0)..=hi.0.min(i0 + w - 1) {
                if overlaps(p, grid.center(i, j), PATH_CELL_M / 2.0) {
                    blocked[(j - j0) * w + (i - i0)] = true;
                }
            }
        }
    }
}

/// What the bocage of a map came to (summary and tests).
#[derive(Default)]
pub(super) struct Report {
    /// Per field (a part of the ground closed by banks before the gaps):
    /// its free path cell nearest to its middle, its size (m²), its gaps
    /// and its part id (as in `gaps`).
    pub(super) fields: Vec<((f64, f64), f64, u32, usize)>,
    /// Middle of every gap, the two parts it joins (`usize::MAX`: the
    /// network of ways and open ground) and its width (m).
    pub(super) gaps: Vec<((f64, f64), usize, usize, f64)>,
    pub(super) pieces: usize,
    /// Gaps that needed more than 9 m to open a path cell.
    pub(super) wide_gaps: usize,
}

/// Places the banks, gaps, gates and field objects of every bocage area
/// (see the module documentation). `terrain_at`: the terrain id at a point.
#[allow(clippy::too_many_lines)]
pub(super) fn place(
    objects: &mut Objects,
    lattices: &[Lattice],
    zones: &Zones,
    ways: &[Way],
    terrain_at: &dyn Fn(f64, f64) -> u8,
    half: (f64, f64),
    biome: &str,
) -> Report {
    let mut report = Report::default();
    if lattices.is_empty() {
        return report;
    }
    let index = WayIndex::new(ways, half);
    let grid = Grid::new(half);
    let water = |p: (f64, f64)| matches!(terrain_at(p.0, p.1), SHALLOW_WATER | DEEP_WATER);
    let near_water = |p: (f64, f64)| {
        water(p)
            || [(3.0, 0.0), (-3.0, 0.0), (0.0, 3.0), (0.0, -3.0)]
                .iter()
                .any(|d| water((p.0 + d.0, p.1 + d.1)))
    };
    // One pass over every area together, so that fields across the
    // border of two areas are closed by the banks of both.
    let mut random = Random(Rng::new(lattices[0].seed ^ 0x6761_7073));
    let first = &lattices[0].def;
    // --- Lines and runs ------------------------------------------------------
    // Kinds: 0 field border, 1 wayside, 2 outline; the area of the line.
    let mut lines: Vec<(Line, u8, Option<usize>, usize)> = Vec::new();
    for (li, l) in lattices.iter().enumerate() {
        let def = &l.def;
        let area = &def.polygon_m;
        for pts in l.lines() {
            lines.push((Line::new(pts), 0, None, li));
        }
        let ab = bounds(area);
        for (w, way) in ways.iter().enumerate() {
            let near = way.points.iter().any(|p| {
                p.0 > ab.x0 - 50.0 && p.0 < ab.x1 + 50.0 && p.1 > ab.y0 - 50.0 && p.1 < ab.y1 + 50.0
            });
            if !near || way.points.len() < 2 {
                continue;
            }
            let o = wayside(way);
            for side in [-1.0, 1.0] {
                let n = way.points.len();
                let mut pts = Vec::with_capacity(n);
                for k in 0..n {
                    let a = way.points[k.saturating_sub(1)];
                    let b = way.points[(k + 1).min(n - 1)];
                    let d = dist(a, b).max(1e-9);
                    let (nx, ny) = (-(b.1 - a.1) / d, (b.0 - a.0) / d);
                    pts.push((
                        way.points[k].0 + side * o * nx,
                        way.points[k].1 + side * o * ny,
                    ));
                }
                lines.push((Line::new(pts), 1, Some(w), li));
            }
        }
        if def.edge.unwrap_or(true) {
            let mut pts: Vec<(f64, f64)> = area.iter().map(|p| (p[0], p[1])).collect();
            pts.push(pts[0]);
            lines.push((Line::new(pts), 2, None, li));
        }
    }
    let allowed = |p: (f64, f64), kind: u8, own: Option<usize>, li: usize| -> bool {
        if kind != 2 && !inside(p, &lattices[li].def.polygon_m) {
            return false;
        }
        // On the map (areas may reach beyond its edges).
        if p.0.abs() > half.0 - 3.0 || p.1.abs() > half.1 - 3.0 {
            return false;
        }
        if zones.contains(p) || near_water(p) {
            return false;
        }
        for (w, d) in index.near(p) {
            let way = &ways[w];
            let o = wayside(way);
            let ok = match kind {
                0 => d >= o - 0.5,
                1 if Some(w) == own => true,
                1 => d >= o - 0.5,
                _ => d >= o + 6.0,
            };
            if !ok {
                return false;
            }
        }
        true
    };
    let mut runs: Vec<Run> = Vec::new();
    for (k, (line, kind, own, li)) in lines.iter().enumerate() {
        let len = line.len();
        let steps = (len / 1.0).ceil() as usize;
        let mut start: Option<f64> = None;
        for i in 0..=steps {
            let s = (i as f64).min(len);
            let ok = allowed(line.at(s).0, *kind, *own, *li);
            match (ok, start) {
                (true, None) => start = Some(s),
                (false, Some(s0)) => {
                    if s - 1.0 - s0 >= 3.0 {
                        runs.push(Run {
                            line: k,
                            s0,
                            s1: s - 1.0,
                        });
                    }
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(s0) = start
            && len - s0 >= 3.0
        {
            runs.push(Run {
                line: k,
                s0,
                s1: len,
            });
        }
    }
    // Open borders (a share of the field border runs stays without bank).
    runs.retain(|r| {
        let open = lattices[lines[r.line].3].def.open;
        lines[r.line].1 != 0 || open <= 0.0 || random.unit() >= open
    });
    let tentative: Vec<Vec<Piece>> = runs
        .iter()
        .enumerate()
        .map(|(k, r)| fill(&lines[r.line].0, k, (r.s0, r.s1)))
        .collect();
    {
        let mut ab = bounds(&lattices[0].def.polygon_m);
        for l in &lattices[1..] {
            let b = bounds(&l.def.polygon_m);
            ab = Rect {
                x0: ab.x0.min(b.x0),
                y0: ab.y0.min(b.y0),
                x1: ab.x1.max(b.x1),
                y1: ab.y1.max(b.y1),
            };
        }
        // --- Parts of the ground ----------------------------------------------
        let closed = |c: (f64, f64)| terrain_at(c.0, c.1) == DEEP_WATER || zones.near_wood(c);
        let lo = grid
            .cell(grid.clamp((ab.x0 - 24.0, ab.y0 - 24.0)))
            .unwrap_or((0, 0));
        let hi = grid
            .cell(grid.clamp((ab.x1 + 24.0, ab.y1 + 24.0)))
            .unwrap_or((grid.columns - 1, grid.rows - 1));
        let (i0, j0) = lo;
        let (w, h) = (hi.0 - i0 + 1, hi.1 - j0 + 1);
        let mut blocked = vec![false; w * h];
        let all: Vec<Piece> = tentative.iter().flatten().copied().collect();
        mark(&mut blocked, &grid, (i0, j0, w, h), &all);
        let mut network_cell = vec![false; w * h];
        for j in 0..h {
            for i in 0..w {
                let c = grid.center(i0 + i, j0 + j);
                let k = j * w + i;
                // Deep water and the dense woods with their edge (also
                // the belts on the banks of brooks; banks end 6 m before a
                // wood and its edge trees close that) close the ground to
                // vehicles, and so does the map's edge (the simulation
                // closes it).
                if closed(c) || grid.edge(i0 + i, j0 + j) {
                    blocked[k] = true;
                    continue;
                }
                if !lattices.iter().any(|l| inside(c, &l.def.polygon_m))
                    || zones.open(c)
                    || matches!(terrain_at(c.0, c.1), ROAD | DIRT_TRACK)
                {
                    network_cell[k] = true;
                }
            }
        }
        let mut label = vec![usize::MAX; w * h];
        let mut parts: Vec<(bool, usize, (f64, f64))> = Vec::new(); // network?, cells, a cell
        let mut stack = Vec::new();
        for start in 0..w * h {
            if blocked[start] || label[start] != usize::MAX {
                continue;
            }
            let id = parts.len();
            let (mut net, mut count) = (false, 0usize);
            label[start] = id;
            stack.push(start);
            while let Some(k) = stack.pop() {
                count += 1;
                net |= network_cell[k];
                let (i, j) = (k % w, k / w);
                let mut visit = |n: usize| {
                    if !blocked[n] && label[n] == usize::MAX {
                        label[n] = id;
                        stack.push(n);
                    }
                };
                if i > 0 {
                    visit(k - 1);
                }
                if i + 1 < w {
                    visit(k + 1);
                }
                if j > 0 {
                    visit(k - w);
                }
                if j + 1 < h {
                    visit(k + w);
                }
            }
            parts.push((net, count, grid.center(i0 + start % w, j0 + start / w)));
        }
        let part_at = |p: (f64, f64)| -> Option<usize> {
            let (ci, cj) = grid.cell(p)?;
            if ci < i0 || cj < j0 || ci >= i0 + w || cj >= j0 + h {
                return None;
            }
            let k = (cj - j0) * w + (ci - i0);
            (!blocked[k]).then_some(label[k])
        };
        // Pockets under 1 600 m² (a square of 40 m: corners between banks,
        // woods and water) are not fields: they join nothing.
        let field = |p: usize| !parts[p].0 && parts[p].1 * 16 >= 1600;
        // Candidate gaps: pieces between two parts.
        let mut candidates: Vec<(usize, usize, usize)> = Vec::new(); // (a, b, piece index in `all`)
        for (pi, p) in all.iter().enumerate() {
            let n = (-p.dir.1, p.dir.0);
            let side = |s: f64| part_at((p.at.0 + n.0 * s, p.at.1 + n.1 * s));
            let (Some(a), Some(b)) = (side(3.5), side(-3.5)) else {
                continue;
            };
            if a == b || !(field(a) || field(b)) {
                continue;
            }
            if p.len < PIECE_M {
                continue;
            }
            candidates.push((a.min(b), a.max(b), pi));
        }
        candidates.sort_unstable();
        // Middle of each part (mean of its cells), for the zigzag rule.
        let mut sums = vec![(0.0, 0.0, 0usize); parts.len()];
        for j in 0..h {
            for i in 0..w {
                let k = j * w + i;
                if label[k] != usize::MAX {
                    let c = grid.center(i0 + i, j0 + j);
                    let e = &mut sums[label[k]];
                    e.0 += c.0;
                    e.1 += c.1;
                    e.2 += 1;
                }
            }
        }
        let middle: Vec<(f64, f64)> = sums
            .iter()
            .map(|&(x, y, n)| (x / n.max(1) as f64, y / n.max(1) as f64))
            .collect();
        // The cell of each part nearest to its middle, for the report (the
        // middle of a field round a grove lies in the grove).
        let mut inner: Vec<((f64, f64), f64)> = middle.iter().map(|&m| (m, f64::MAX)).collect();
        for j in 0..h {
            for i in 0..w {
                let l = label[j * w + i];
                if l != usize::MAX {
                    let c = grid.center(i0 + i, j0 + j);
                    let d = dist(c, middle[l]);
                    if d < inner[l].1 {
                        inner[l] = (c, d);
                    }
                }
            }
        }
        // --- Gaps ------------------------------------------------------------
        let [gmin, gmax] = first.gaps.unwrap_or([1, 2]);
        let three = first.three.unwrap_or(0.06);
        let mut degree = vec![0u32; parts.len()];
        let mut joined: Vec<bool> = parts.iter().map(|p| p.0).collect();
        let mut gaps_of: Vec<Vec<(f64, f64)>> = vec![Vec::new(); parts.len()];
        let mut chosen: Vec<(usize, usize, usize)> = Vec::new(); // (piece, a, b)
        let mut used_runs: Vec<Vec<f64>> = vec![Vec::new(); runs.len()];
        let straight = |part: usize, g: (f64, f64), gaps: &[(f64, f64)]| {
            let size = (parts[part].1 as f64 * 16.0).sqrt();
            gaps.iter().any(|&h| {
                segment_distance(middle[part], [h.0, h.1], [g.0, g.1]) < 0.22 * size
                    || dist(h, g) < 30.0
            })
        };
        // The candidates of a pair, middle 70 % of their run order.
        let pair_candidates = |a: usize, b: usize| -> Vec<usize> {
            let lo = candidates.partition_point(|c| (c.0, c.1) < (a, b));
            let hi = candidates.partition_point(|c| (c.0, c.1) <= (a, b));
            let mut list: Vec<usize> = candidates[lo..hi].iter().map(|c| c.2).collect();
            list.sort_by(|&x, &y| {
                (all[x].run, all[x].s)
                    .partial_cmp(&(all[y].run, all[y].s))
                    .unwrap()
            });
            let n = list.len();
            if n >= 4 {
                let cut = n * 15 / 100;
                list = list[cut..n - cut].to_vec();
            }
            list
        };
        // Neighbours of every part (over candidate pieces), ascending.
        let mut adjacent: Vec<Vec<usize>> = vec![Vec::new(); parts.len()];
        for c in &candidates {
            adjacent[c.0].push(c.1);
            adjacent[c.1].push(c.0);
        }
        for list in &mut adjacent {
            list.sort_unstable();
            list.dedup();
        }
        let neighbours = |a: usize| -> Vec<usize> { adjacent[a].clone() };
        // Whether a gap at candidate piece `pi` opens a path cell across the
        // bank at some width (a gap beside water, a wood belt or a steep
        // bank may not: then another place of the border is taken).
        let gap_widths = [5.0, 5.5, 6.0, 6.5, 7.0, 7.5, 8.0, 9.0, 10.0, 12.0];
        let shifts = [0.0, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5];
        let opening = |pi: usize| -> bool {
            let p = &all[pi];
            let run = &runs[p.run];
            let line = &lines[run.line].0;
            let others: Vec<Piece> = all
                .iter()
                .filter(|q| q.run != p.run && dist(q.at, p.at) < 40.0)
                .copied()
                .collect();
            gap_widths.iter().any(|&gw| {
                shifts.iter().any(|&shift| {
                    let pieces = run_pieces(line, p.run, run, &[(p.s + shift, gw)]);
                    opens(&grid, &closed, &pieces, &others, p.at, p.dir)
                })
            })
        };
        let try_gap = |a: usize,
                       b: usize,
                       random: &mut Random,
                       degree: &mut [u32],
                       gaps_of: &mut [Vec<(f64, f64)>],
                       chosen: &mut Vec<(usize, usize, usize)>,
                       used_runs: &mut [Vec<f64>]|
         -> bool {
            let list = pair_candidates(a.min(b), a.max(b));
            if list.is_empty() {
                return false;
            }
            let start = (random.unit() * list.len() as f64) as usize % list.len();
            for k in 0..list.len() {
                let pi = list[(start + k) % list.len()];
                let p = &all[pi];
                if used_runs[p.run].iter().any(|&s| (s - p.s).abs() < 24.0) {
                    continue;
                }
                let bad = [a, b]
                    .iter()
                    .any(|&f| field(f) && straight(f, p.at, &gaps_of[f]));
                if bad || !opening(pi) {
                    continue;
                }
                used_runs[p.run].push(p.s);
                for f in [a, b] {
                    degree[f] += 1;
                    gaps_of[f].push(p.at);
                }
                chosen.push((pi, a, b));
                return true;
            }
            false
        };
        // Fields in a fixed random order.
        let mut order: Vec<usize> = (0..parts.len()).filter(|&p| field(p)).collect();
        for i in (1..order.len()).rev() {
            let j = (random.unit() * (i + 1) as f64) as usize % (i + 1);
            order.swap(i, j);
        }
        let mut limit = gmax.max(gmin);
        loop {
            let mut progress = true;
            while progress {
                progress = false;
                for &f in &order {
                    if joined[f] {
                        continue;
                    }
                    let mut options: Vec<usize> = neighbours(f)
                        .into_iter()
                        .filter(|&n| joined[n] && (parts[n].0 || degree[n] < limit))
                        .collect();
                    // Fields joined over a field, not always straight to a way.
                    if options.len() > 1 && random.unit() < 0.5 {
                        options.sort_by_key(|&n| u8::from(parts[n].0));
                    } else {
                        options.sort_by_key(|&n| u8::from(!parts[n].0));
                    }
                    for n in options {
                        if try_gap(
                            f,
                            n,
                            &mut random,
                            &mut degree,
                            &mut gaps_of,
                            &mut chosen,
                            &mut used_runs,
                        ) {
                            joined[f] = true;
                            progress = true;
                            break;
                        }
                    }
                }
            }
            let left = order.iter().filter(|&&f| !joined[f]).count();
            if left == 0 || limit >= gmax.max(gmin) + 2 {
                break;
            }
            limit += 1;
        }
        // Second gaps (and a few thirds) for fields with one.
        for &f in &order {
            let want = if random.unit() < three {
                3
            } else if random.unit() < 0.65 {
                2
            } else {
                gmin.max(1)
            }
            .clamp(gmin, gmax.max(gmin) + 1);
            if degree[f] >= want {
                continue;
            }
            let mut options = neighbours(f);
            let start = (random.unit() * options.len().max(1) as f64) as usize;
            let count = options.len();
            options.rotate_left(start.min(count));
            for n in options {
                if degree[f] >= want {
                    break;
                }
                if !parts[n].0 && degree[n] >= gmax.max(gmin) {
                    continue;
                }
                if chosen
                    .iter()
                    .any(|&(_, a, b)| (a, b) == (f, n) || (a, b) == (n, f))
                {
                    continue;
                }
                try_gap(
                    f,
                    n,
                    &mut random,
                    &mut degree,
                    &mut gaps_of,
                    &mut chosen,
                    &mut used_runs,
                );
            }
        }
        // --- Cut the gaps, place the pieces ----------------------------------------
        // Gaps per run: (arc length of the middle, piece, a, b).
        let mut cuts: Vec<Vec<(f64, usize, usize, usize)>> = vec![Vec::new(); runs.len()];
        for &(pi, a, b) in &chosen {
            cuts[all[pi].run].push((all[pi].s, pi, a, b));
        }
        let mut placed: Vec<Piece> = Vec::new();
        for (r, run) in runs.iter().enumerate() {
            let line = &lines[run.line].0;
            let mut list = cuts[r].clone();
            list.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
            // Widths per gap, widened until a path cell opens across.
            let mut widths: Vec<(f64, f64)> = list.iter().map(|g| (g.0, gap_widths[0])).collect();
            for g in 0..list.len() {
                let (s, pi, a, b) = list[g];
                // The other runs' pieces near the gap, once.
                let at = all[pi].at;
                let others: Vec<Piece> = all
                    .iter()
                    .filter(|p| p.run != r && dist(p.at, at) < 40.0)
                    .copied()
                    .collect();
                let mut ok = false;
                for (wi, &gw) in gap_widths.iter().enumerate() {
                    for shift in shifts {
                        widths[g] = (s + shift, gw);
                        let pieces = run_pieces(line, r, run, &widths);
                        if opens(&grid, &closed, &pieces, &others, all[pi].at, all[pi].dir) {
                            ok = true;
                            break;
                        }
                    }
                    if ok {
                        if wi >= 8 {
                            report.wide_gaps += 1;
                        }
                        break;
                    }
                }
                if !ok {
                    widths[g] = (s, 14.0);
                    report.wide_gaps += 1;
                }
                let (at, dir) = line.at(widths[g].0);
                report.gaps.push((
                    at,
                    if parts[a].0 { usize::MAX } else { a },
                    if parts[b].0 { usize::MAX } else { b },
                    widths[g].1,
                ));
                // A field gate across most gaps (it blocks nothing).
                if random.unit() < 0.7 {
                    for t in [-1.25, 1.25] {
                        objects.place(
                            "env_fence_wood",
                            "Segment",
                            (at.0 + dir.0 * t, at.1 + dir.1 * t),
                            heading_of(dir.0, dir.1),
                            -0.3,
                        );
                    }
                }
            }
            placed.extend(run_pieces(line, r, run, &widths));
        }
        for p in &placed {
            let def = &lattices[lines[runs[p.run].line].3].def;
            let trees = def.trees.unwrap_or(0.25);
            let thin = def.thin.unwrap_or(0.05);
            let variant = if p.len < PIECE_M {
                "Short"
            } else {
                let x = random.unit();
                if x < trees {
                    "Tree"
                } else if x < trees + thin {
                    "Thin"
                } else {
                    "Segment"
                }
            };
            objects.place_row(
                "env_hedge_bank",
                variant,
                p.at,
                heading_of(p.dir.0, p.dir.1),
            );
            // Keep later objects off the bank.
            let n = (p.len / 2.0).ceil() as usize;
            for k in 0..=n {
                let t = -p.len / 2.0 + p.len * k as f64 / n as f64;
                let c = (p.at.0 + p.dir.0 * t, p.at.1 + p.dir.1 * t);
                objects.block(Rect {
                    x0: c.0 - 1.4,
                    y0: c.1 - 1.4,
                    x1: c.0 + 1.4,
                    y1: c.1 + 1.4,
                });
            }
        }
        report.pieces += placed.len();
        // --- The report ----------------------------------------------------------------
        for (p, part) in parts.iter().enumerate() {
            if field(p) {
                report
                    .fields
                    .push((inner[p].0, part.1 as f64 * 16.0, degree[p], p));
            }
        }
    }
    // --- Fields: haystacks, orchards, single trees -------------------------------
    for l in lattices {
        let area = &l.def.polygon_m;
        for cell in &l.cells {
            if !inside(cell.center, area) || zones.contains(cell.center) {
                continue;
            }
            let r = bounds(&cell.polygon);
            let deep = |p: (f64, f64)| {
                inside(p, &cell.polygon)
                    && edge_distance(p, &cell.polygon) > 9.0
                    && inside(p, area)
                    && !zones.contains(p)
                    && index
                        .near(p)
                        .iter()
                        .all(|&(w, d)| d > wayside(&ways[w]) + 4.0)
            };
            match cell.crop {
                Crop::Stubble => {
                    // Rows of haystacks across the field.
                    let mut y = r.y0 + random.range(8.0, 20.0);
                    while y < r.y1 {
                        let mut x = r.x0 + random.range(6.0, 18.0);
                        while x < r.x1 {
                            if deep((x, y)) && random.unit() < 0.5 {
                                let variant = if random.unit() < 0.7 { "Rick" } else { "Round" };
                                let heading = objects.heading();
                                objects.place("env_hay_bale", variant, (x, y), heading, 1.0);
                            }
                            x += random.range(22.0, 34.0);
                        }
                        y += random.range(26.0, 40.0);
                    }
                }
                Crop::Orchard => {
                    // Apple trees in summer leaf (young oaks of the catalog
                    // stand in for them; the blossoming trees are spring).
                    let (kind, variants): (&str, &[&str]) = if biome == "winter" {
                        ("env_tree_deciduous", &["Bare"])
                    } else {
                        ("env_tree_deciduous", &["OakYoung"])
                    };
                    // 12 m apart in rows along x and y (half a meter
                    // off): between two rows a full row of 4 m path cells
                    // stays free, so vehicles cross the orchard.
                    let mut y = r.y0 + 9.0;
                    while y < r.y1 {
                        let mut x = r.x0 + 9.0;
                        while x < r.x1 {
                            let p = (x + random.range(-0.5, 0.5), y + random.range(-0.5, 0.5));
                            if deep(p) {
                                let variant = variants[(random.unit() * variants.len() as f64)
                                    as usize
                                    % variants.len()];
                                let heading = objects.heading();
                                objects.place(kind, variant, p, heading, 0.5);
                            }
                            x += ORCHARD_M;
                        }
                        y += ORCHARD_M;
                    }
                }
                Crop::Meadow => {
                    // One or two single trees.
                    for _ in 0..(random.unit() * 3.0) as usize {
                        let p = (random.range(r.x0, r.x1), random.range(r.y0, r.y1));
                        if deep(p) {
                            let variant = if biome == "winter" {
                                "Bare"
                            } else if random.unit() < 0.6 {
                                "Oak"
                            } else {
                                "Beech"
                            };
                            let heading = objects.heading();
                            objects.place("env_tree_deciduous", variant, p, heading, 1.0);
                        }
                    }
                }
                Crop::Grain | Crop::Green | Crop::Ploughed => {}
            }
        }
    }
    report
}

/// The pieces of `run` with its gaps `(middle, width)` cut out.
fn run_pieces(line: &Line, r: usize, run: &Run, gaps: &[(f64, f64)]) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut s = run.s0;
    for &(m, w) in gaps {
        let (g0, g1) = (m - w / 2.0, m + w / 2.0);
        if g0 > s {
            out.extend(fill(line, r, (s, g0)));
        }
        s = s.max(g1);
    }
    if run.s1 > s {
        out.extend(fill(line, r, (s, run.s1)));
    }
    out
}

/// Whether the ground around a gap at `at` (a bank along `dir`) lets a
/// path cell through from one side to the other: a search over the free
/// path cells of a 48 m window (the run's new pieces and `others`, the
/// other runs' pieces near it, the map's edge and what `closed` says:
/// deep water, woods and their edge, closed).
fn opens(
    grid: &Grid,
    closed: &dyn Fn((f64, f64)) -> bool,
    run_pieces: &[Piece],
    others: &[Piece],
    at: (f64, f64),
    dir: (f64, f64),
) -> bool {
    const HALF_WINDOW: f64 = 24.0;
    let (Some(lo), Some(hi)) = (
        grid.cell(grid.clamp((at.0 - HALF_WINDOW, at.1 - HALF_WINDOW))),
        grid.cell(grid.clamp((at.0 + HALF_WINDOW, at.1 + HALF_WINDOW))),
    ) else {
        return false;
    };
    let (w, h) = (hi.0 - lo.0 + 1, hi.1 - lo.1 + 1);
    let mut blocked = vec![false; w * h];
    let near = |p: &&Piece| dist(p.at, at) < HALF_WINDOW + PIECE_M + PATH_CELL_M;
    let own: Vec<Piece> = run_pieces.iter().filter(near).copied().collect();
    mark(&mut blocked, grid, (lo.0, lo.1, w, h), others);
    mark(&mut blocked, grid, (lo.0, lo.1, w, h), &own);
    for j in 0..h {
        for i in 0..w {
            if grid.edge(lo.0 + i, lo.1 + j) || closed(grid.center(lo.0 + i, lo.1 + j)) {
                blocked[j * w + i] = true;
            }
        }
    }
    let n = (-dir.1, dir.0);
    let cell = |p: (f64, f64)| {
        let (i, j) = grid.cell(p)?;
        (i >= lo.0 && j >= lo.1 && i < lo.0 + w && j < lo.1 + h)
            .then(|| (j - lo.1) * w + (i - lo.0))
    };
    // The first free cell on each side (4-10 m off the bank's line).
    let side = |sign: f64| {
        [4.0, 6.0, 8.0, 10.0].iter().find_map(|&d| {
            cell((at.0 + sign * n.0 * d, at.1 + sign * n.1 * d)).filter(|&k| !blocked[k])
        })
    };
    let (Some(a), Some(b)) = (side(1.0), side(-1.0)) else {
        return false;
    };
    let mut seen = vec![false; w * h];
    let mut stack = vec![a];
    seen[a] = true;
    while let Some(k) = stack.pop() {
        if k == b {
            return true;
        }
        let (i, j) = (k % w, k / w);
        // Stay near the gap: within 14 m of it.
        let c = grid.center(lo.0 + i, lo.1 + j);
        if dist(c, at) > 14.0 {
            continue;
        }
        for (ok, nk) in [
            (i > 0, k.wrapping_sub(1)),
            (i + 1 < w, k + 1),
            (j > 0, k.wrapping_sub(w)),
            (j + 1 < h, k + w),
        ] {
            if ok && !blocked[nk] && !seen[nk] {
                seen[nk] = true;
                stack.push(nk);
            }
        }
    }
    false
}

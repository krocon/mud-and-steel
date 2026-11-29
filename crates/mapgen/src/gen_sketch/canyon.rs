//! Prompt 146: canyons cut into a plain (`[[canyon]]`) and the ramps that
//! lead down into them (`[[canyon_ramp]]`).
//!
//! A canyon branch is a center line (the river) with a floor width and a
//! floor height per point. Away from every branch the ground is lifted to
//! the plain (`plain_m`); towards a branch it falls in banded rock walls to
//! the floor: scree at the foot, then bands of at most 20 m that rise in an
//! S-curve (210 % on average) and ease into a narrow shelf between them,
//! all steeper than the 60 % the path grid lets through. A terrace
//! (`[[canyon.terrace]]`, on one side of a stretch of the line) is a level
//! bench halfway up: the lower wall rises from the floor to it, the upper
//! wall from it to the plain. Several branches (a fork round an island) are
//! joined by taking the deepest cut. Ramps for vehicles along lines lead
//! from a lower level (the floor, a terrace) to a higher one as ledges cut
//! into the wall (`ledge`); their levels are the canyon's at the first and
//! the last point. Without `[[canyon]]` nothing changes.

use super::mesa::{PathRamp, RAMP_CUT_GRADE, RAMP_FILL_GRADE, RAMP_SHOULDER_M};
use super::schema::P;
use crate::gen_land::{Noise, Objects, dist, noise, smoothstep};
use serde::Deserialize;

/// One branch of a canyon.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct CanyonDef {
    /// Name for the generator's report.
    #[serde(default)]
    pub(super) name: String,
    /// The center line (the river), in the direction of the flow.
    pub(super) points_m: Vec<P>,
    /// Width of the floor at each point (m), interpolated along the line.
    pub(super) floors_m: Vec<f64>,
    /// Height of the floor at each point (m above the map's datum).
    pub(super) levels_m: Vec<f64>,
    /// Height of the plain the canyon is cut into (the same on every
    /// branch of a map).
    pub(super) plain_m: f64,
    /// Noise that frays the walls (m, default 6).
    #[serde(default)]
    pub(super) rough_m: Option<f64>,
    #[serde(default)]
    pub(super) terrace: Vec<TerraceDef>,
}

/// A bench halfway up one wall of a stretch of a branch.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct TerraceDef {
    /// `left` or `right` of the line's direction (map coordinates, y
    /// south: going south, `left` is east).
    pub(super) side: String,
    /// The stretch: both points projected onto the line.
    pub(super) from_m: P,
    pub(super) to_m: P,
    /// Width of the level bench (m).
    pub(super) width_m: f64,
    /// Length over which the bench narrows to nothing at both ends
    /// (inside the stretch, default 60 m).
    #[serde(default)]
    pub(super) taper_m: Option<f64>,
}

/// A ramp for vehicles along a line from a lower level of the canyons to
/// a higher one (the floor to a terrace, a terrace to the plain).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct CanyonRampDef {
    /// Markers `descent_<name>_foot` (beyond the first point) and
    /// `descent_<name>_top` (beyond the last point).
    pub(super) name: String,
    pub(super) points_m: Vec<P>,
    /// Width of the bed (m, default 18: two tanks pass each other).
    #[serde(default)]
    pub(super) width_m: Option<f64>,
}

/// Scree at the foot of a wall: at most 4 m, a grade from 35 to 60 %.
const TALUS_MAX_M: f64 = 4.0;
const TALUS_SHARE: f64 = 0.15;
const TALUS_GRADE: f64 = 0.475;
/// A band of a wall rises in an S-curve at this mean grade (210 %, the
/// steepest 315 %); between two bands it eases into a narrow shelf.
const BAND_GRADE: f64 = 2.1;
/// A band is at most this high: higher walls get more bands (taller
/// S-curves would ease into shelves wide enough to stand on).
const BAND_MAX_M: f64 = 20.0;
/// Spatial index: bucket size (m).
const BUCKET_M: f64 = 100.0;
/// A ramp's fill below its bed: a scree shoulder of `RAMP_FILL_GRADE`
/// over this width, then a steep edge (so a ramp high up a wall does not
/// pour a fan of fill down to the floor).
const LEDGE_FILL_M: f64 = 12.0;
const LEDGE_EDGE_GRADE: f64 = 3.0;

/// A ramp along a line cut into a wall (a canyon's, or a mesa's with
/// `ledges`): the bed rises evenly from `lo` to `hi`; above it the wall is
/// cut back at `RAMP_CUT_GRADE`, below it a narrow shoulder of fill
/// (unlike a mesa's ramp, whose fill spreads over the level below).
pub(super) fn ledge(r: &PathRamp, p: (f64, f64), value: f64, lo: f64, hi: f64) -> f64 {
    let reach = (hi - lo) / RAMP_CUT_GRADE + LEDGE_FILL_M + 1.0;
    if !r.near(p, reach) {
        return value;
    }
    let (s, v) = r.frame(p);
    let bed = lo + (hi - lo) * (s / r.len).clamp(0.0, 1.0);
    let off = (v - r.half_w).max(0.0);
    let fill = if off <= LEDGE_FILL_M {
        bed - off * RAMP_FILL_GRADE
    } else {
        bed - LEDGE_FILL_M * RAMP_FILL_GRADE - (off - LEDGE_FILL_M) * LEDGE_EDGE_GRADE
    };
    value.max(fill).min(bed + off * RAMP_CUT_GRADE)
}

/// Rise of a wall of `h` m `x` m from its foot: a scree slope (the given
/// share of a full one) at the foot, then bands of at most `BAND_MAX_M`.
fn wall(x: f64, h: f64, talus: f64) -> f64 {
    if x <= 0.0 || h <= 0.0 {
        return 0.0;
    }
    let th = (h * TALUS_SHARE).min(TALUS_MAX_M) * talus;
    let tw = th / TALUS_GRADE;
    if x < tw {
        // Grade from 35 % at the foot to 60 % at the cliff (as a mesa's).
        let t = x / tw;
        return th * t * (0.737 + 0.263 * t);
    }
    let bands = ((h - th) / BAND_MAX_M).ceil().max(1.0);
    let band = (h - th) / bands;
    let per = band / BAND_GRADE;
    let x = x - tw;
    let k = (x / per).floor();
    if k >= bands {
        return h;
    }
    let t = x / per - k;
    (th + band * (k + t * t * (3.0 - 2.0 * t))).min(h)
}

/// Horizontal width of such a wall.
fn wall_width(h: f64, talus: f64) -> f64 {
    if h <= 0.0 {
        return 0.0;
    }
    let th = (h * TALUS_SHARE).min(TALUS_MAX_M) * talus;
    th / TALUS_GRADE + (h - th) / BAND_GRADE
}

struct Terrace {
    /// `true`: right of the line's direction.
    right: bool,
    s0: f64,
    s1: f64,
    width: f64,
    taper: f64,
}

struct Branch {
    points: Vec<(f64, f64)>,
    along: Vec<f64>,
    floors: Vec<f64>,
    levels: Vec<f64>,
    plain: f64,
    rough: f64,
    terraces: Vec<Terrace>,
    /// Bucket grid over the branch's reach: origin, columns, rows and the
    /// segments within reach of each bucket.
    origin: (f64, f64),
    columns: usize,
    rows: usize,
    buckets: Vec<Vec<usize>>,
}

/// Projects `p` onto the polyline: (length along it, distance, side:
/// positive to the right of the direction).
fn project(
    points: &[(f64, f64)],
    along: &[f64],
    segments: &[usize],
    p: (f64, f64),
) -> (f64, f64, f64) {
    let (mut best, mut s, mut side) = (f64::INFINITY, 0.0, 0.0);
    for &i in segments {
        let (a, b) = (points[i], points[i + 1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l2 = dx * dx + dy * dy;
        if l2 <= 0.0 {
            continue;
        }
        let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0);
        let q = (a.0 + t * dx, a.1 + t * dy);
        let d = dist(p, q);
        if d < best {
            best = d;
            s = along[i] + t * (along[i + 1] - along[i]);
            // Map coordinates (y south): going north, east is to the right.
            side = dx * (p.1 - q.1) - dy * (p.0 - q.0);
        }
    }
    (s, best, side)
}

impl Branch {
    fn new(def: &CanyonDef) -> Result<Self, String> {
        let n = def.points_m.len();
        if n < 2 || def.floors_m.len() != n || def.levels_m.len() != n {
            return Err(format!(
                "canyon {:?}: needs two points and a floor width and level per point",
                def.name
            ));
        }
        let points: Vec<(f64, f64)> = def.points_m.iter().map(|p| (p[0], p[1])).collect();
        let mut along = vec![0.0];
        for w in points.windows(2) {
            along.push(along[along.len() - 1] + dist(w[0], w[1]));
        }
        let rough = def.rough_m.unwrap_or(6.0);
        let all: Vec<usize> = (0..n - 1).collect();
        let terraces = def
            .terrace
            .iter()
            .map(|t| {
                let right = match t.side.as_str() {
                    "right" => true,
                    "left" => false,
                    other => {
                        return Err(format!(
                            "canyon {:?}: terrace side {other:?} (\"left\" or \"right\")",
                            def.name
                        ));
                    }
                };
                let s0 = project(&points, &along, &all, (t.from_m[0], t.from_m[1])).0;
                let s1 = project(&points, &along, &all, (t.to_m[0], t.to_m[1])).0;
                Ok(Terrace {
                    right,
                    s0: s0.min(s1),
                    s1: s0.max(s1),
                    width: t.width_m,
                    taper: t.taper_m.unwrap_or(60.0),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let mut branch = Self {
            points,
            along,
            floors: def.floors_m.clone(),
            levels: def.levels_m.clone(),
            plain: def.plain_m,
            rough,
            terraces,
            origin: (0.0, 0.0),
            columns: 0,
            rows: 0,
            buckets: Vec::new(),
        };
        // Reach: half the widest floor, both walls, the widest terrace.
        let widest_floor = branch.floors.iter().copied().fold(0.0, f64::max);
        let lowest = branch.levels.iter().copied().fold(f64::INFINITY, f64::min);
        let widest_terrace = branch.terraces.iter().map(|t| t.width).fold(0.0, f64::max);
        let h = branch.plain - lowest;
        let reach = widest_floor / 2.0
            + wall_width(h / 2.0, 1.0) * 2.0
            + widest_terrace
            + 3.0 * rough
            + 8.0;
        let (mut x0, mut y0, mut x1, mut y1) = (
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        );
        for p in &branch.points {
            x0 = x0.min(p.0);
            y0 = y0.min(p.1);
            x1 = x1.max(p.0);
            y1 = y1.max(p.1);
        }
        let (x0, y0) = (x0 - reach, y0 - reach);
        let columns = ((x1 + reach - x0) / BUCKET_M).ceil() as usize + 1;
        let rows = ((y1 + reach - y0) / BUCKET_M).ceil() as usize + 1;
        let mut buckets = vec![Vec::new(); columns * rows];
        for i in 0..n - 1 {
            let (a, b) = (branch.points[i], branch.points[i + 1]);
            let c0 = (((a.0.min(b.0) - reach - x0) / BUCKET_M).floor().max(0.0)) as usize;
            let c1 = (((a.0.max(b.0) + reach - x0) / BUCKET_M).floor() as usize).min(columns - 1);
            let r0 = (((a.1.min(b.1) - reach - y0) / BUCKET_M).floor().max(0.0)) as usize;
            let r1 = (((a.1.max(b.1) + reach - y0) / BUCKET_M).floor() as usize).min(rows - 1);
            for r in r0..=r1 {
                for c in c0..=c1 {
                    buckets[r * columns + c].push(i);
                }
            }
        }
        branch.origin = (x0, y0);
        branch.columns = columns;
        branch.rows = rows;
        branch.buckets = buckets;
        Ok(branch)
    }

    /// Value of a per-point list at `s` along the line.
    fn at(&self, list: &[f64], s: f64) -> f64 {
        let i = self
            .along
            .partition_point(|&a| a <= s)
            .clamp(1, self.along.len() - 1);
        let (a0, a1) = (self.along[i - 1], self.along[i]);
        let t = if a1 > a0 {
            ((s - a0) / (a1 - a0)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        list[i - 1] + (list[i] - list[i - 1]) * t
    }

    /// Width of the terrace on `right`'s side at `s` (0 without one).
    fn terrace_width(&self, right: bool, s: f64, vary: &Noise) -> f64 {
        self.terraces
            .iter()
            .filter(|t| t.right == right && s > t.s0 && s < t.s1)
            .map(|t| {
                let taper = t.taper.min((t.s1 - t.s0) / 2.0).max(1.0);
                // The bench widens and narrows by up to a quarter along
                // the line (an own noise per side), so it is no box.
                let side = if right { 5000.0 } else { -5000.0 };
                let width = t.width * (0.75 + 0.5 * vary.at(s, side));
                width
                    * smoothstep(t.s0, t.s0 + taper, s)
                    * (1.0 - smoothstep(t.s1 - taper, t.s1, s))
            })
            .fold(0.0, f64::max)
    }

    /// The branch's ground at `p` (the plain away from it).
    fn lift(&self, p: (f64, f64), fray: &[Noise; 3]) -> f64 {
        let c = (p.0 - self.origin.0) / BUCKET_M;
        let r = (p.1 - self.origin.1) / BUCKET_M;
        if c < 0.0 || r < 0.0 || c >= self.columns as f64 || r >= self.rows as f64 {
            return self.plain;
        }
        let segments = &self.buckets[r as usize * self.columns + c as usize];
        if segments.is_empty() {
            return self.plain;
        }
        let (s, d, side) = project(&self.points, &self.along, segments, p);
        let floor = self.at(&self.levels, s);
        let half = self.at(&self.floors, s) / 2.0;
        let x = d - half
            + self.rough
                * ((fray[0].at(p.0, p.1) - 0.5) * 1.4 + (fray[1].at(p.0, p.1) - 0.5) * 0.6);
        if x <= 0.0 {
            return floor;
        }
        let terrace = floor + (self.plain - floor) / 2.0;
        let width = self.terrace_width(side > 0.0, s, &fray[2]);
        let lower = terrace - floor;
        let w1 = wall_width(lower, 1.0);
        if x < w1 {
            return floor + wall(x, lower, 1.0);
        }
        if x < w1 + width {
            return terrace;
        }
        // The scree at the foot of the upper wall only on a terrace.
        let talus = smoothstep(0.0, 30.0, width);
        terrace + wall(x - w1 - width, self.plain - terrace, talus)
    }
}

/// The canyons of a map ready to sample.
pub(super) struct CanyonPlan {
    branches: Vec<Branch>,
    pub(super) ramps: Vec<(String, PathRamp, f64, f64)>,
    /// Fray of the walls (two octaves) and the width of the terraces.
    fray: [Noise; 3],
}

impl CanyonPlan {
    pub(super) fn new(
        defs: &[CanyonDef],
        ramps: &[CanyonRampDef],
        seed: u64,
    ) -> Result<Option<Self>, String> {
        if defs.is_empty() {
            if !ramps.is_empty() {
                return Err("canyon ramps need a [[canyon]]".into());
            }
            return Ok(None);
        }
        let mut plan = Self {
            branches: defs.iter().map(Branch::new).collect::<Result<_, _>>()?,
            ramps: Vec::new(),
            fray: [
                noise(seed, 1461, 45.0),
                noise(seed, 1462, 14.0),
                noise(seed, 1463, 90.0),
            ],
        };
        for r in ramps {
            let path = PathRamp::new(&r.points_m, r.width_m.unwrap_or(18.0) / 2.0)?;
            let (first, last) = (path.points[0], path.points[path.points.len() - 1]);
            let (lo, hi) = (plan.cut(first), plan.cut(last));
            if hi <= lo + 1.0 {
                return Err(format!(
                    "canyon ramp {:?}: its last point ({:.0} m) must lie higher than its first ({:.0} m)",
                    r.name, hi, lo
                ));
            }
            plan.ramps.push((r.name.clone(), path, lo, hi));
        }
        Ok(Some(plan))
    }

    /// The canyons without their ramps: the deepest cut of all branches.
    fn cut(&self, p: (f64, f64)) -> f64 {
        self.branches
            .iter()
            .map(|b| b.lift(p, &self.fray))
            .fold(f64::INFINITY, f64::min)
    }

    /// Height of the ground at `p` above the map's datum (before the ground
    /// noise): the plain, the walls, terraces and floors, the ramps.
    pub(super) fn lift(&self, p: (f64, f64)) -> f64 {
        let mut v = self.cut(p);
        for (_, r, lo, hi) in &self.ramps {
            v = ledge(r, p, v, *lo, *hi);
        }
        v
    }

    /// True on the track along a ramp's bed.
    pub(super) fn on_track(&self, p: (f64, f64)) -> bool {
        self.ramps
            .iter()
            .any(|(_, r, _, _)| r.near(p, -RAMP_SHOULDER_M))
    }

    /// Markers beyond the foot and the top of every ramp.
    pub(super) fn markers(&self) -> Vec<(String, (f64, f64))> {
        let mut out = Vec::new();
        for (name, r, _, _) in &self.ramps {
            let (a, b) = (r.points[0], r.points[1]);
            let l = dist(a, b);
            out.push((
                format!("descent_{name}_foot"),
                (a.0 - (b.0 - a.0) / l * 12.0, a.1 - (b.1 - a.1) / l * 12.0),
            ));
            out.push((format!("descent_{name}_top"), r.top(12.0)));
        }
        out
    }

    /// The generator's report: every ramp with its levels, length and grade.
    pub(super) fn report(&self) -> String {
        self.ramps
            .iter()
            .map(|(name, r, lo, hi)| {
                format!(
                    "{name} {lo:.0}->{hi:.0} m along {:.0} m at {:.1} %",
                    r.len,
                    (hi - lo) / r.len * 100.0
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Keeps the ramps' beds free of objects.
    pub(super) fn reserve(&self, objects: &mut Objects) {
        for (_, r, _, _) in &self.ramps {
            let mut s = 0.0;
            while s <= r.len {
                let mut i = 0;
                while i + 2 < r.along.len() && r.along[i + 1] < s {
                    i += 1;
                }
                let t = (s - r.along[i]) / (r.along[i + 1] - r.along[i]);
                let (a, b) = (r.points[i], r.points[i + 1]);
                objects.reserved.push((
                    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t),
                    r.half_w + 2.0,
                ));
                s += 4.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_rise_in_bands_steeper_than_the_grade_limit() {
        for h in [12.0, 27.0, 54.0, 61.0, 108.0] {
            let w = wall_width(h, 1.0);
            assert!((wall(w + 1.0, h, 1.0) - h).abs() < 1e-9);
            // Beyond the scree every 2 m rise more than 60 % of 2 m.
            let tw = (h * TALUS_SHARE).min(TALUS_MAX_M) / TALUS_GRADE;
            let mut x = tw;
            while x + 2.0 <= w {
                assert!(
                    wall(x + 2.0, h, 1.0) - wall(x, h, 1.0) > 1.2,
                    "{h} m at {x}"
                );
                x += 0.25;
            }
            // Continuous and rising.
            let mut x = 0.0;
            while x < w {
                assert!(wall(x + 0.01, h, 1.0) >= wall(x, h, 1.0));
                assert!(wall(x + 0.01, h, 1.0) - wall(x, h, 1.0) < 0.05);
                x += 0.01;
            }
        }
    }
}

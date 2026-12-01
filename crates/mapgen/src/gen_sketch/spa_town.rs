//! The compositions of a small spa town in the low mountains (prompt 139)
//! as one table each in a sketch:
//!
//! - `[[castle_ruin]]`: the ring wall as a polygon: a round bastion on
//!   every corner, the curtain wall between them in pieces of 20 m (a
//!   share with old breaches, a share damaged), the gate in the middle of
//!   a named edge, the keep and the great hall at named points, the court
//!   with shrubs and boulders;
//! - `[[town]] terrace = true` (see `schema::Town`): closed rows of houses
//!   along the streets, the old town's half-timbered houses side by side;
//! - `[[villas]]`: plots of about 25 m × 40 m along the roads of a
//!   polygon, each with a villa near the street, a fence, hedge or garden
//!   wall round its garden and one or two trees behind the house.
//!
//! Each has a random stream of its own, so sketches without these tables
//! are made exactly as before.

use super::city::{Placer, V, add, axes, dot, mul, norm, sub};
use super::plan::inside;
use super::schema::{FenceDef, HedgeDef, P, Town};
use super::works::{fence_line, hedge_line};
use crate::gen_land::{Objects, Way, dist, heading_of};
use crate::gen_map::Random;
use serde::Deserialize;
use sim::{ObjectRules, Rng};

/// A castle ruin (`[[castle_ruin]]`): `polygon_m` the center line of its
/// ring wall (corners in order), the gate in the middle of edge
/// `gate_edge` (from corner `gate_edge` to the next, default 0), the keep
/// at `keep_m` and the great hall at `palas_m` (its length along the
/// nearest edge); a share `breaches` (default 0.25) of the wall pieces
/// with old breaches, a share `damaged` damaged; `bastions` (default true)
/// on the corners.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct CastleRuinDef {
    pub(super) polygon_m: Vec<P>,
    #[serde(default)]
    pub(super) gate_edge: usize,
    #[serde(default)]
    pub(super) keep_m: Option<P>,
    #[serde(default)]
    pub(super) palas_m: Option<P>,
    #[serde(default)]
    pub(super) breaches: Option<f64>,
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) bastions: Option<bool>,
    /// Prompt 140: edges (corner index to the next) whose middle wall piece
    /// is always an old breach (`Breach`: a way in for infantry).
    #[serde(default)]
    pub(super) breach_edges: Vec<usize>,
    /// Prompt 141: the intact fortress (barracks) instead of the ruin:
    /// round towers on the corners, curtain walls with a roofed wall walk,
    /// the gate building, a round tower at `keep_m`, the hall at `palas_m`,
    /// the chapel with its tower at `chapel_m`; no breaches.
    #[serde(default)]
    pub(super) intact: bool,
    #[serde(default)]
    pub(super) chapel_m: Option<P>,
}

/// A villa quarter (`[[villas]]`): along every road and track inside
/// `polygon_m`, plots `plot_m` wide along the street and deep (default
/// 25 m × 40 m) on both sides, each with a house of `kinds` (default the
/// two villas) 5 m behind its front fence, a boundary (`boundary`:
/// "fence", "hedge", "wall" or "mixed", the default: one of the three per
/// plot) and up to `trees` (default 2) trees in the garden behind; a share
/// `damaged` damaged or ruined.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct VillasDef {
    pub(super) polygon_m: Vec<P>,
    #[serde(default)]
    pub(super) kinds: Vec<String>,
    #[serde(default)]
    pub(super) plot_m: Option<[f64; 2]>,
    #[serde(default)]
    pub(super) boundary: Option<String>,
    #[serde(default)]
    pub(super) trees: Option<u32>,
    #[serde(default)]
    pub(super) damaged: f64,
}

/// The pieces of a castle: kinds, the corner piece's radius, how far the
/// wall runs into it, the gate's width and depth, the hall's size.
struct Pieces {
    wall: &'static str,
    corner: &'static str,
    gate: &'static str,
    keep: &'static str,
    hall: &'static str,
    corner_r: f64,
    into_corner: f64,
    gate_size: (f64, f64),
    keep_m: f64,
    hall_size: (f64, f64),
    wall_half: f64,
}

const RUIN: Pieces = Pieces {
    wall: "env_ruin_wall",
    corner: "env_ruin_bastion",
    gate: "env_ruin_gate",
    keep: "env_ruin_keep",
    hall: "env_ruin_palas",
    corner_r: BASTION_R_M,
    into_corner: WALL_INTO_BASTION_M,
    gate_size: (GATE_WIDTH_M, GATE_DEPTH_M),
    keep_m: KEEP_M,
    hall_size: PALAS_M,
    wall_half: 1.5,
};

/// Prompt 141: the intact mountain fortress.
const FORTRESS: Pieces = Pieces {
    wall: "env_fortress_wall",
    corner: "env_fortress_tower",
    gate: "env_fortress_gate",
    keep: "env_fortress_tower",
    hall: "env_fortress_hall",
    corner_r: 6.0,
    into_corner: 1.5,
    gate_size: (18.0, 12.0),
    keep_m: 12.0,
    hall_size: (14.0, 32.0),
    wall_half: 2.0,
};

// Sizes of the models (catalog boxes, m).
const WALL_M: f64 = 20.0;
const BASTION_R_M: f64 = 9.0;
/// The wall runs this far into a corner bastion.
const WALL_INTO_BASTION_M: f64 = 2.0;
const GATE_WIDTH_M: f64 = 18.06;
const GATE_DEPTH_M: f64 = 12.03;
const KEEP_M: f64 = 10.0;
const PALAS_M: (f64, f64) = (15.06, 32.03);
const VILLAS: [&str; 2] = ["env_villa", "env_villa_brick"];

fn v(p: P) -> V {
    (p[0], p[1])
}

/// Puts the castle ruins of a sketch; returns the pieces placed.
pub(super) fn castle_ruins(objects: &mut Objects, ruins: &[CastleRuinDef], seed: u64) -> usize {
    if ruins.is_empty() {
        return 0;
    }
    let mut placer = Placer::new(objects, seed ^ 0x6361_7374_6c65_7275);
    placer.respect = false;
    placer.any_ground = true;
    for c in ruins {
        castle(&mut placer, c);
    }
    placer.houses()
}

fn castle(placer: &mut Placer, c: &CastleRuinDef) {
    let pts: Vec<V> = c.polygon_m.iter().map(|&p| v(p)).collect();
    let n = pts.len();
    if n < 3 {
        return;
    }
    let mid = mul(
        pts.iter().fold((0.0, 0.0), |s, &p| add(s, p)),
        1.0 / n as f64,
    );
    let bastions = c.bastions.unwrap_or(true);
    let kit = if c.intact { &FORTRESS } else { &RUIN };
    let breaches = if c.intact {
        0.0
    } else {
        c.breaches.unwrap_or(0.25)
    };
    if bastions {
        for &p in &pts {
            // the round face (-Y) to the field, the gorge (+Y) to the court
            // (the fortress tower's door)
            let inward = norm(sub(mid, p));
            let var = placer.variant(c.damaged, 0.0);
            placer.put_checked(
                kit.corner,
                var,
                p,
                heading_of(inward.0, inward.1),
                (kit.corner_r, kit.corner_r),
                1.0,
                false,
            );
        }
    }
    let trim = if bastions {
        kit.corner_r - kit.into_corner
    } else {
        0.0
    };
    let mut odd = false;
    for k in 0..n {
        let (a, b) = (pts[k], pts[(k + 1) % n]);
        let d = norm(sub(b, a));
        let length = dist(a, b);
        let mut runs = Vec::new();
        if k == c.gate_edge % n {
            let m = length / 2.0;
            runs.push((trim, m - kit.gate_size.0 / 2.0));
            runs.push((m + kit.gate_size.0 / 2.0, length - trim));
            // the passage across the wall, the towers along it
            let gate = add(a, mul(d, m));
            let inward = norm(sub(mid, gate));
            let along = if dot(inward, (d.1, -d.0)) > 0.0 {
                (d.1, -d.0)
            } else {
                (-d.1, d.0)
            };
            let var = placer.variant(c.damaged, 0.0);
            placer.put_checked(
                kit.gate,
                var,
                gate,
                heading_of(along.0, along.1),
                (kit.gate_size.0 / 2.0, kit.gate_size.1 / 2.0),
                1.0,
                false,
            );
        } else {
            runs.push((trim, length - trim));
        }
        for (u0, u1) in runs {
            let run = u1 - u0;
            if run < 4.0 {
                continue;
            }
            let pieces = (run / WALL_M).ceil().max(1.0) as usize;
            let step = run / pieces as f64;
            for i in 0..pieces {
                let center = add(a, mul(d, u0 + step * (i as f64 + 0.5)));
                let roll = placer.unit();
                let var = if roll < c.damaged {
                    "Damaged"
                } else if roll < c.damaged + breaches {
                    odd = !odd;
                    if odd { "Breach" } else { "BreachSide" }
                } else {
                    "Intact"
                };
                let var = if c.breach_edges.contains(&k) && i == pieces / 2 && !c.intact {
                    "Breach"
                } else {
                    var
                };
                placer.put_checked(
                    kit.wall,
                    var,
                    center,
                    heading_of(d.0, d.1),
                    (kit.wall_half, step / 2.0),
                    0.5,
                    false,
                );
            }
        }
    }
    // the keep and the great hall, the hall along the nearest edge
    if let Some(p) = c.keep_m {
        let d = nearest_edge(&pts, v(p));
        let var = placer.variant(c.damaged, 0.0);
        placer.put_checked(
            kit.keep,
            var,
            v(p),
            heading_of(d.0, d.1),
            (kit.keep_m / 2.0, kit.keep_m / 2.0),
            1.0,
            true,
        );
    }
    if let Some(p) = c.palas_m {
        let d = nearest_edge(&pts, v(p));
        let var = placer.variant(c.damaged, 0.0);
        placer.put_checked(
            kit.hall,
            var,
            v(p),
            heading_of(d.0, d.1),
            (kit.hall_size.0 / 2.0, kit.hall_size.1 / 2.0),
            1.0,
            true,
        );
    }
    // Prompt 141: the chapel with its tower, a court of barracks with trucks
    if let (true, Some(p)) = (c.intact, c.chapel_m) {
        let d = nearest_edge(&pts, v(p));
        let var = placer.variant(c.damaged, 0.0);
        placer.put_checked(
            "env_fortress_chapel",
            var,
            v(p),
            heading_of(d.0, d.1),
            (5.0, 10.0),
            1.0,
            true,
        );
    }
    if c.intact {
        let mut placed = 0;
        for _ in 0..40 {
            if placed >= 2 {
                break;
            }
            let q = add(
                mid,
                (placer.unit() * 30.0 - 15.0, placer.unit() * 30.0 - 15.0),
            );
            let h = (placer.unit() * 360.0) as u16 % 360;
            let var = if placed == 0 { "Tilt" } else { "Loaded" };
            if placer.objects.place("env_truck_parked", var, q, h, 1.0) {
                placed += 1;
            }
        }
        return;
    }
    // the court: shrubs and fallen stones in the grass
    let (x0, x1, y0, y1) = pts.iter().fold(
        (f64::MAX, f64::MIN, f64::MAX, f64::MIN),
        |(a, b, c, d), p| (a.min(p.0), b.max(p.0), c.min(p.1), d.max(p.1)),
    );
    let inner: Vec<P> = pts
        .iter()
        .map(|&p| {
            let q = add(mid, mul(sub(p, mid), 0.75));
            [q.0, q.1]
        })
        .collect();
    let mut placed = 0;
    for _ in 0..80 {
        if placed >= 14 {
            break;
        }
        let p = (
            x0 + (x1 - x0) * placer.unit(),
            y0 + (y1 - y0) * placer.unit(),
        );
        if !inside(p, &inner) {
            continue;
        }
        let roll = placer.unit();
        let heading = (placer.unit() * 360.0) as u16 % 360;
        let (kind, var) = if roll < 0.55 {
            ("env_bush", if roll < 0.3 { "Hazel" } else { "Round" })
        } else {
            ("env_rock", if roll < 0.8 { "Small" } else { "Medium" })
        };
        if placer.objects.place(kind, var, p, heading, 0.5) {
            placed += 1;
        }
    }
}

/// Direction of the polygon edge nearest to `p`.
fn nearest_edge(pts: &[V], p: V) -> V {
    let n = pts.len();
    let mut best = (f64::MAX, (1.0, 0.0));
    for k in 0..n {
        let (a, b) = (pts[k], pts[(k + 1) % n]);
        let d = norm(sub(b, a));
        let t = dot(sub(p, a), d).clamp(0.0, dist(a, b));
        let e = dist(p, add(a, mul(d, t)));
        if e < best.0 {
            best = (e, d);
        }
    }
    best.1
}

/// Closed rows of houses along the streets (`[[town]] terrace = true`);
/// returns the houses placed.
pub(super) fn terrace(
    objects: &mut Objects,
    rules: &ObjectRules,
    t: &Town,
    ways: &[Way],
    seed: u64,
) -> usize {
    // half extents (across the street = model X, along it = model Y)
    let sizes: Vec<(&str, f64, f64)> = t
        .kinds
        .iter()
        .map(|k| {
            let probe = editor::PlacedObject {
                kind: k.clone(),
                variant: "Intact".into(),
                x_mm: 0,
                y_mm: 0,
                heading_deg: 0,
            };
            let (ex, ey) = editor::compound::half_extent(rules, &probe);
            (k.as_str(), ex as f64 / 1000.0, ey as f64 / 1000.0)
        })
        .collect();
    if sizes.is_empty() {
        return 0;
    }
    let setback = t.setback_m.unwrap_or(1.0);
    let gap = t.gap_m.unwrap_or(0.0);
    let mut placer = Placer::new(objects, seed ^ 0x7465_7272_6163_6500);
    for way in ways {
        for s in way.points.windows(2) {
            let (a, b) = (s[0], s[1]);
            let len = dist(a, b);
            if len < 6.0 {
                continue;
            }
            let d = ((b.0 - a.0) / len, (b.1 - a.1) / len);
            let heading = heading_of(d.0, d.1);
            for side in [1.0, -1.0] {
                // left of the direction for side 1
                let n = (d.1 * side, -d.0 * side);
                let h = if side > 0.0 {
                    heading
                } else {
                    (heading + 180) % 360
                };
                // the model's +X must face the street
                let (right, _) = axes(h);
                debug_assert!(dot(right, n) < 0.0);
                let mut u = 0.0;
                while u < len {
                    let pick = (placer.unit() * sizes.len() as f64) as usize;
                    let (kind, hx, hy) = sizes[pick.min(sizes.len() - 1)];
                    if u + 2.0 * hy > len {
                        break;
                    }
                    let off = way.half + setback + hx;
                    let p = add(add(a, mul(d, u + hy)), mul(n, off));
                    let var = placer.variant(t.damaged * 0.65, t.damaged * 0.35);
                    if inside(p, &t.polygon_m)
                        && placer.put_checked(kind, var, p, h, (hx, hy), 0.6, true)
                    {
                        u += 2.0 * hy + gap;
                    } else {
                        u += 2.0;
                    }
                }
            }
        }
    }
    placer.houses()
}

/// The villa quarters of a sketch; returns the villas placed.
pub(super) fn villas(
    objects: &mut Objects,
    rules: &ObjectRules,
    quarters: &[VillasDef],
    ways: &[Way],
    biome: &str,
    seed: u64,
) -> Result<usize, String> {
    if quarters.is_empty() {
        return Ok(0);
    }
    let mut random = Random(Rng::new(seed ^ 0x7669_6c6c_6173_0000));
    let mut count = 0;
    for q in quarters {
        let kinds: Vec<&str> = if q.kinds.is_empty() {
            VILLAS.to_vec()
        } else {
            q.kinds.iter().map(String::as_str).collect()
        };
        let [width, depth] = q.plot_m.unwrap_or([25.0, 40.0]);
        let boundary = q.boundary.as_deref().unwrap_or("mixed");
        if !matches!(boundary, "mixed" | "fence" | "hedge" | "wall") {
            return Err(format!(
                "villas: boundary {boundary:?}; known: mixed, fence, hedge, wall"
            ));
        }
        let trees = q.trees.unwrap_or(2);
        for way in ways {
            for s in way.points.windows(2) {
                let (a, b) = (s[0], s[1]);
                let len = dist(a, b);
                let plots = (len / width).floor() as usize;
                if plots == 0 {
                    continue;
                }
                let d = ((b.0 - a.0) / len, (b.1 - a.1) / len);
                let heading = heading_of(d.0, d.1);
                let lead = (len - plots as f64 * width) / 2.0;
                for side in [1.0, -1.0] {
                    let n = (d.1 * side, -d.0 * side);
                    let h = if side > 0.0 {
                        heading
                    } else {
                        (heading + 180) % 360
                    };
                    let front = way.half + 2.0;
                    let mut last_left: Option<f64> = None;
                    for k in 0..plots {
                        let u0 = lead + width * k as f64;
                        let at = |u: f64, o: f64| add(add(a, mul(d, u)), mul(n, o));
                        let middle = at(u0 + width / 2.0, front + depth / 2.0);
                        if !inside(middle, &q.polygon_m)
                            || !inside(at(u0 + width / 2.0, front + 1.0), &q.polygon_m)
                        {
                            last_left = None;
                            continue;
                        }
                        let kind = kinds
                            [((random.unit() * kinds.len() as f64) as usize).min(kinds.len() - 1)];
                        let probe = editor::PlacedObject {
                            kind: kind.into(),
                            variant: "Intact".into(),
                            x_mm: 0,
                            y_mm: 0,
                            heading_deg: 0,
                        };
                        let (ex, _) = editor::compound::half_extent(rules, &probe);
                        let hx = ex as f64 / 1000.0;
                        let roll = random.unit();
                        let variant = if roll < q.damaged * 0.35 {
                            "Ruin"
                        } else if roll < q.damaged {
                            "Damaged"
                        } else {
                            "Intact"
                        };
                        let house = at(u0 + width / 2.0, front + 5.0 + hx);
                        if !objects.place(kind, variant, house, h, 1.0) {
                            last_left = None;
                            continue;
                        }
                        count += 1;
                        // the boundary: front with a gate, the left side,
                        // the back; the right side where no plot follows
                        let style = match boundary {
                            "mixed" => {
                                ["fence", "hedge", "wall"][(random.unit() * 3.0) as usize % 3]
                            }
                            other => other,
                        };
                        let (f, back) = (front + 0.6, front + depth - 0.6);
                        let (l, r) = (u0 + 0.5, u0 + width - 0.5);
                        let gate = u0 + width / 2.0 + if random.unit() < 0.5 { -4.0 } else { 4.0 };
                        let mut lines = vec![
                            vec![at(l, f), at(gate - 1.6, f)],
                            vec![at(gate + 1.6, f), at(r, f)],
                            vec![at(l, back), at(r, back)],
                        ];
                        if last_left != Some(u0) {
                            lines.push(vec![at(l, f), at(l, back)]);
                        }
                        lines.push(vec![at(r, f), at(r, back)]);
                        last_left = Some(u0 + width);
                        for line in lines {
                            boundary_line(objects, style, &line, ways);
                        }
                        // trees in the garden behind the house
                        let n_trees = (random.unit() * f64::from(trees + 1)) as u32;
                        for _ in 0..n_trees.max(1).min(trees) {
                            let p = at(
                                u0 + width * random.range(0.2, 0.8),
                                front + depth * random.range(0.62, 0.85),
                            );
                            let roll = random.unit();
                            let (kind, var) = if biome == "winter" {
                                ("env_tree_deciduous", "Bare")
                            } else if roll < 0.45 {
                                (
                                    "env_tree_deciduous",
                                    if roll < 0.2 { "Beech" } else { "OakYoung" },
                                )
                            } else if roll < 0.75 {
                                ("env_tree_blossom", "BlossomYoung")
                            } else {
                                ("env_tree_birch", "Birch")
                            };
                            let turn = (random.unit() * 360.0) as u16 % 360;
                            objects.place(kind, var, p, turn, 0.5);
                        }
                    }
                }
            }
        }
    }
    Ok(count)
}

/// A garden boundary along `line`: a picket fence, a hedge or a low stone
/// wall, left out on ways.
fn boundary_line(objects: &mut Objects, style: &str, line: &[V], ways: &[Way]) {
    let points_m: Vec<P> = line.iter().map(|p| [p.0, p.1]).collect();
    match style {
        "hedge" => hedge_line(
            objects,
            &HedgeDef {
                points_m,
                variant: Some("Segment".into()),
                bank: false,
                trees_every: 0,
            },
            ways,
        ),
        "wall" => {
            for w in line.windows(2) {
                let len = dist(w[0], w[1]);
                let pieces = (len / 3.0).round().max(1.0) as usize;
                let d = norm(sub(w[1], w[0]));
                for i in 0..pieces {
                    let p = add(w[0], mul(d, len * (i as f64 + 0.5) / pieces as f64));
                    if ways
                        .iter()
                        .any(|way| way.distance(p.0, p.1) < way.half + 2.2)
                    {
                        continue;
                    }
                    objects.place("env_wall_stone", "Segment", p, heading_of(d.0, d.1), -0.5);
                }
            }
        }
        _ => fence_line(
            objects,
            &FenceDef {
                points_m,
                kind: Some("picket".into()),
                variant: None,
                spacing_m: None,
            },
            ways,
        ),
    }
}

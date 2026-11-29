//! The compositions of a southern city (prompt 144) as one table each in a
//! sketch:
//!
//! - `[[stadium]]`: an open stadium of the 1920s / 1930s: a ring of stand
//!   pieces round a field with a running track (straight runs of 30 m and
//!   rounded corners of five curved pieces each), gate buildings with a
//!   passage onto the field and a paved forecourt before each gate; or a
//!   small ground (`small = true`): one stand on a long side, low banks on
//!   the others;
//! - `[[palazzo]]`: the wings and corner pieces of a palazzo round a court
//!   with a fountain and trees, a gate wing in the middle of the first side;
//! - `[[palazzine]]`: plots along the roads of a polygon, each with a
//!   palazzina, an iron railing with a gate on the street and a stone pine or
//!   cypress in the garden; a share of the plots stays garden (density);
//! - `[[sports_ground]]`: a football field, tennis courts or a running track
//!   as ground with their line markings, a low fence round them and a
//!   changing house.
//!
//! [`ground`] levels the ground under stadiums and sports grounds and paints
//! the field, the track, the courts and the forecourts; [`place`] puts the
//! stadiums, palazzi and sports grounds (before the city blocks, which keep
//! off their areas), [`palazzine`] the residential quarters (after the
//! villas). Each has a random stream of its own; sketches without these
//! tables are made exactly as before. Like the other generators this runs
//! outside the simulation with basic arithmetic and `sqrt` only.

use super::CELL_M;
use super::city::{V, add, dot, heading_for_right, mul, norm, sin_cos, sub};
use super::plan::inside;
use super::schema::{FenceDef, P, Sketch};
use super::works::fence_line;
use crate::gen_land::{Objects, Rect, Way, dist, heading_of, smoothstep};
use crate::gen_map::Random;
use serde::Deserialize;
use sim::{ObjectRules, Rng};

const GRASS: u8 = 0;
const DIRT_TRACK: u8 = 1;
const ROAD: u8 = 2;

/// An open stadium (`[[stadium]]`): the middle `center_m`, the outer size
/// `length_m` × `width_m` (default 250 × 190 m; rounded to the pieces:
/// 160 m plus a multiple of 30 m each way), the long axis turned by
/// `turn_deg` (0, 90, 180 or 270; 0: the long axis runs east–west), gate
/// buildings in the straight pieces nearest to `gates_m` (default: the
/// middles of both ends), a paved forecourt `forecourt_m` (default 40 m)
/// deep before each gate, the running track (`track`, default true) round
/// the football pitch; shares `damaged` and `ruined` of the pieces.
/// `small = true`: a small ground of `length_m` × `width_m` (default
/// 120 × 80 m, the field) with one stand along the +side and low banks on
/// the other three sides, open corners, no track and no gate.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct StadiumDef {
    pub(super) center_m: P,
    #[serde(default)]
    pub(super) length_m: Option<f64>,
    #[serde(default)]
    pub(super) width_m: Option<f64>,
    #[serde(default)]
    pub(super) turn_deg: Option<u16>,
    #[serde(default)]
    pub(super) gates_m: Vec<P>,
    #[serde(default)]
    pub(super) forecourt_m: Option<f64>,
    #[serde(default)]
    pub(super) track: Option<bool>,
    #[serde(default)]
    pub(super) small: bool,
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) ruined: f64,
}

/// A palazzo (`[[palazzo]]`): corner pieces at the corners of the
/// rectangle `size_m` (outer walls) around `center_m`, wings of 40 m
/// between them (27.6 m plus a multiple of 40 m fills a side; else the
/// joints are spread between the wings), the side along `axis_m` (default
/// east) has the gate wing in its middle; a fountain and trees in the court.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct PalazzoDef {
    pub(super) center_m: P,
    pub(super) size_m: P,
    #[serde(default)]
    pub(super) axis_m: Option<P>,
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) ruined: f64,
}

/// A quarter of palazzine (`[[palazzine]]`): along every road and track
/// inside `polygon_m` plots `plot_m` wide along the street and deep
/// (default 22 × 26 m) on both sides; a share `density` (default 0.9) of
/// them with a palazzina 3 m behind the front (the three designs mixed),
/// the others gardens; an iron railing with a gate on the street
/// (`railings`, default true); up to `trees` (default 1) stone pines or
/// cypresses in each garden; shares `damaged` and `ruined`.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct PalazzineDef {
    pub(super) polygon_m: Vec<P>,
    #[serde(default)]
    pub(super) plot_m: Option<[f64; 2]>,
    #[serde(default)]
    pub(super) density: Option<f64>,
    #[serde(default)]
    pub(super) railings: Option<bool>,
    #[serde(default)]
    pub(super) trees: Option<u32>,
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) ruined: f64,
}

/// A sports ground (`[[sports_ground]]`): `field` "football" (a pitch with
/// its lines, default size 120 × 80 m), "tennis" (`courts` courts side by
/// side, default 4, each 18.3 × 36.6 m with its run-off, clay) or "track"
/// (a 400 m track of cinder round grass, default 190 × 105 m) around
/// `center_m`, the length along the direction `turn_deg` (0, 90, 180, 270);
/// a low picket fence round it with a gate (`fence`, default true) and a
/// changing house at a corner (`changing`, default true).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct SportsGroundDef {
    pub(super) center_m: P,
    pub(super) field: String,
    #[serde(default)]
    pub(super) size_m: Option<[f64; 2]>,
    #[serde(default)]
    pub(super) turn_deg: Option<u16>,
    #[serde(default)]
    pub(super) courts: Option<u32>,
    #[serde(default)]
    pub(super) fence: Option<bool>,
    #[serde(default)]
    pub(super) changing: Option<bool>,
}

// Sizes of the models (catalog boxes, m).
const STAND: &str = "env_stadium_stand";
const CURVE: &str = "env_stadium_curve";
const GATE: &str = "env_stadium_gate";
const STAND_M: f64 = 30.0;
const STAND_DEPTH_M: f64 = 20.0;
const BANK_DEPTH_M: f64 = 10.0;
/// The curved piece: 18° of a ring whose outer face has a radius of 80 m;
/// the center of the curve lies 69.630 m along +X from the model origin.
const CURVE_OUTER_M: f64 = 80.0;
const CURVE_CENTER_M: f64 = 69.630;
const CURVE_DEG: i32 = 18;
/// 400 m track: straights 84.39 m, inner radius 36.5 m, six lanes of 1.22 m.
const TRACK_STRAIGHT_M: f64 = 84.39;
const TRACK_INNER_M: f64 = 36.5;
const TRACK_LANES_M: f64 = 7.32;
const PALAZZO_CORNER: &str = "env_palazzo_corner";
const PALAZZO_WING: &str = "env_palazzo_wing";
/// Palazzo: the corner piece's walls 6.9 m from its center (it takes
/// 13.8 m of each side), the wing's street wall 6.4 m from its center.
const PZ_CORNER_WALL_M: f64 = 6.9;
const PZ_WING_FRONT_M: f64 = 6.4;
const PZ_WING_M: f64 = 40.0;
const PALAZZINA: &str = "env_palazzina";
const PALAZZINA_HALF_M: (f64, f64) = (7.8, 8.8);

/// The unit vector at `deg` degrees in map coordinates (the direction a
/// model's +X points at heading `deg`).
fn e(deg: i32) -> V {
    let (s, c) = sin_cos(f64::from(deg));
    (c, s)
}

fn heading(deg: i32) -> u16 {
    deg.rem_euclid(360) as u16
}

fn v(p: P) -> V {
    (p[0], p[1])
}

/// One piece of a stadium: kind, the stage variants' base ("" or "Bank"),
/// position, heading, whether it is a gate building.
struct Piece {
    kind: &'static str,
    bank: bool,
    pos: V,
    heading: u16,
    gate: bool,
}

/// What a stadium covers: its pieces, the forecourts (middle, outward
/// direction along the gate's axis), the local axes and half sizes.
struct Layout {
    pieces: Vec<Piece>,
    gates: Vec<(V, V)>,
    c: V,
    a: V,
    b: V,
    /// Outer half extents along a and b, the corner radius (0: rectangle).
    half: (f64, f64),
    corner: f64,
    turn: i32,
}

fn layout(s: &StadiumDef) -> Layout {
    let c = v(s.center_m);
    let turn = i32::from(s.turn_deg.unwrap_or(0) / 90 * 90);
    let (a, b) = (e(turn), e(turn + 90));
    let mut pieces = Vec::new();
    if s.small {
        // the field L × W; the stand along +b, banks on the other sides
        let (l, w) = (s.length_m.unwrap_or(120.0), s.width_m.unwrap_or(80.0));
        let n_l = ((l / STAND_M).floor() as i32).max(1);
        let n_w = ((w / STAND_M).floor() as i32).max(1);
        for i in 0..n_l {
            let u = (f64::from(i) - f64::from(n_l - 1) / 2.0) * STAND_M;
            pieces.push(Piece {
                kind: STAND,
                bank: false,
                pos: add(c, add(mul(a, u), mul(b, w / 2.0 + STAND_DEPTH_M / 2.0))),
                heading: heading(turn + 270),
                gate: false,
            });
            pieces.push(Piece {
                kind: STAND,
                bank: true,
                pos: add(c, add(mul(a, u), mul(b, -(w / 2.0 + BANK_DEPTH_M / 2.0)))),
                heading: heading(turn + 90),
                gate: false,
            });
        }
        for j in 0..n_w {
            let t = (f64::from(j) - f64::from(n_w - 1) / 2.0) * STAND_M;
            for sa in [-1.0, 1.0] {
                pieces.push(Piece {
                    kind: STAND,
                    bank: true,
                    pos: add(
                        c,
                        add(mul(a, sa * (l / 2.0 + BANK_DEPTH_M / 2.0)), mul(b, t)),
                    ),
                    heading: heading(if sa > 0.0 { turn + 180 } else { turn }),
                    gate: false,
                });
            }
        }
        return Layout {
            pieces,
            gates: Vec::new(),
            c,
            a,
            b,
            half: (l / 2.0 + BANK_DEPTH_M, w / 2.0 + STAND_DEPTH_M),
            corner: 0.0,
            turn,
        };
    }
    let n_l =
        (((s.length_m.unwrap_or(250.0) - 2.0 * CURVE_OUTER_M) / STAND_M).round() as i32).max(0);
    let n_w =
        (((s.width_m.unwrap_or(190.0) - 2.0 * CURVE_OUTER_M) / STAND_M).round() as i32).max(0);
    let ha = CURVE_OUTER_M + f64::from(n_l) * STAND_M / 2.0;
    let hb = CURVE_OUTER_M + f64::from(n_w) * STAND_M / 2.0;
    // straight runs: along a on both long sides, along b on both ends; the
    // stands face the field (+X inwards)
    for sb in [-1, 1] {
        for i in 0..n_l {
            let u = (f64::from(i) - f64::from(n_l - 1) / 2.0) * STAND_M;
            pieces.push(Piece {
                kind: STAND,
                bank: false,
                pos: add(
                    c,
                    add(
                        mul(a, u),
                        mul(b, f64::from(sb) * (hb - STAND_DEPTH_M / 2.0)),
                    ),
                ),
                heading: heading(turn + 90 + if sb > 0 { 180 } else { 0 }),
                gate: false,
            });
        }
    }
    for sa in [-1, 1] {
        for j in 0..n_w {
            let t = (f64::from(j) - f64::from(n_w - 1) / 2.0) * STAND_M;
            pieces.push(Piece {
                kind: STAND,
                bank: false,
                pos: add(
                    c,
                    add(
                        mul(a, f64::from(sa) * (ha - STAND_DEPTH_M / 2.0)),
                        mul(b, t),
                    ),
                ),
                heading: heading(turn + if sa > 0 { 180 } else { 0 }),
                gate: false,
            });
        }
    }
    // the gates: in the straight pieces nearest to the given points, by
    // default the middles of both ends
    let wanted: Vec<V> = if s.gates_m.is_empty() {
        vec![add(c, mul(a, ha)), add(c, mul(a, -ha))]
    } else {
        s.gates_m.iter().map(|&q| v(q)).collect()
    };
    let mut gates = Vec::new();
    for q in wanted {
        let best = (0..pieces.len())
            .filter(|&k| !pieces[k].gate)
            .min_by(|&i, &j| {
                dist(pieces[i].pos, q)
                    .partial_cmp(&dist(pieces[j].pos, q))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        if let Some(k) = best {
            pieces[k].kind = GATE;
            pieces[k].gate = true;
            // outwards: against the piece's +X
            let out = mul(e(i32::from(pieces[k].heading)), -1.0);
            gates.push((pieces[k].pos, out));
        }
    }
    // the rounded corners: five pieces of 18° each about a center 80 m in
    // from both outer faces
    for sa in [-1, 1] {
        for sb in [-1, 1] {
            let k_c = add(
                c,
                add(
                    mul(a, f64::from(sa) * (ha - CURVE_OUTER_M)),
                    mul(b, f64::from(sb) * (hb - CURVE_OUTER_M)),
                ),
            );
            let a0 = turn + if sa < 0 { 180 } else { 0 };
            let a1 = turn + 90 + if sb < 0 { 180 } else { 0 };
            let sgn = if (a1 - a0).rem_euclid(360) == 90 {
                1
            } else {
                -1
            };
            for k in 0..90 / CURVE_DEG {
                let phi = a0 + sgn * (CURVE_DEG / 2 + CURVE_DEG * k);
                let d = e(phi);
                pieces.push(Piece {
                    kind: CURVE,
                    bank: false,
                    pos: add(k_c, mul(d, CURVE_CENTER_M)),
                    heading: heading(phi + 180),
                    gate: false,
                });
            }
        }
    }
    Layout {
        pieces,
        gates,
        c,
        a,
        b,
        half: (ha, hb),
        corner: CURVE_OUTER_M,
        turn,
    }
}

impl Layout {
    /// Local coordinates (along a, along b) of a map point.
    fn local(&self, p: V) -> V {
        let d = sub(p, self.c);
        (dot(d, self.a), dot(d, self.b))
    }

    /// Signed distance of a point (local) from the outer outline: a
    /// rectangle with rounded corners (negative inside).
    fn outline(&self, q: V) -> f64 {
        let r = self.corner;
        let (dx, dy) = (q.0.abs() - (self.half.0 - r), q.1.abs() - (self.half.1 - r));
        let out = (dx.max(0.0) * dx.max(0.0) + dy.max(0.0) * dy.max(0.0)).sqrt();
        out + dx.max(dy).min(0.0) - r
    }
}

/// Distance of a point (local, the track's straights along the first axis)
/// from the middle of a 400 m track's oval line at radius `r`.
fn track_offset(q: V) -> f64 {
    let u = (q.0.abs() - TRACK_STRAIGHT_M / 2.0).max(0.0);
    (u * u + q.1 * q.1).sqrt()
}

/// A sports ground's rectangle and axes.
struct Ground {
    c: V,
    a: V,
    b: V,
    half: (f64, f64),
    turn: i32,
}

fn sports_layout(g: &SportsGroundDef) -> Ground {
    let turn = i32::from(g.turn_deg.unwrap_or(0) / 90 * 90);
    let size = g.size_m.unwrap_or(match g.field.as_str() {
        "tennis" => [18.3 * f64::from(g.courts.unwrap_or(4)), 36.6],
        "track" => [190.0, 105.0],
        _ => [120.0, 80.0],
    });
    Ground {
        c: v(g.center_m),
        a: e(turn),
        b: e(turn + 90),
        half: (size[0] / 2.0, size[1] / 2.0),
        turn,
    }
}

/// Levels the ground under every stadium and sports ground (a margin
/// around them blends into the land) and paints them: the field grass, the
/// track cinder (the dirt track's ground), tennis courts clay (the same),
/// the forecourts and the passages through the gates paved.
pub(super) fn ground(
    sketch: &Sketch,
    heights: &mut [f64],
    terrain: &mut [u8],
    (sx, sy): (usize, usize),
    half: (f64, f64),
) -> Result<(), String> {
    if sketch.stadium.is_empty() && sketch.sports_ground.is_empty() {
        return Ok(());
    }
    let at = |i: usize, j: usize| (-half.0 + i as f64 * CELL_M, -half.1 + j as f64 * CELL_M);
    let index = |p: V| {
        let i = ((p.0 + half.0) / CELL_M)
            .round()
            .clamp(0.0, (sx - 1) as f64) as usize;
        let j = ((p.1 + half.1) / CELL_M)
            .round()
            .clamp(0.0, (sy - 1) as f64) as usize;
        j * sx + i
    };
    // the area a function covers: (margin of level ground, blend)
    let level =
        |c: V, reach: f64, sd: &dyn Fn(V) -> f64, margin: f64, blend: f64, heights: &mut [f64]| {
            let h0 = heights[index(c)];
            let (i0, i1) = (
                (((c.0 - reach + half.0) / CELL_M).floor().max(0.0)) as usize,
                (((c.0 + reach + half.0) / CELL_M).ceil() as usize).min(sx - 1),
            );
            let (j0, j1) = (
                (((c.1 - reach + half.1) / CELL_M).floor().max(0.0)) as usize,
                (((c.1 + reach + half.1) / CELL_M).ceil() as usize).min(sy - 1),
            );
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let p = at(i, j);
                    let d = sd(p);
                    if d > margin + blend {
                        continue;
                    }
                    let t = smoothstep(margin, margin + blend, d);
                    let k = j * sx + i;
                    heights[k] = h0 + (heights[k] - h0) * t;
                }
            }
        };
    for s in &sketch.stadium {
        let lay = layout(s);
        let reach = lay.half.0.max(lay.half.1) + 120.0;
        let sd = |p: V| lay.outline(lay.local(p));
        level(lay.c, reach, &sd, 25.0, 45.0, heights);
        let inner_depth = if s.small { 0.0 } else { STAND_DEPTH_M };
        let track = s.track.unwrap_or(!s.small);
        let fore = s.forecourt_m.unwrap_or(40.0);
        let (i0, i1, j0, j1) = (
            (((lay.c.0 - reach + half.0) / CELL_M).floor().max(0.0)) as usize,
            (((lay.c.0 + reach + half.0) / CELL_M).ceil() as usize).min(sx - 1),
            (((lay.c.1 - reach + half.1) / CELL_M).floor().max(0.0)) as usize,
            (((lay.c.1 + reach + half.1) / CELL_M).ceil() as usize).min(sy - 1),
        );
        for j in j0..=j1 {
            for i in i0..=i1 {
                let p = at(i, j);
                let q = lay.local(p);
                let k = j * sx + i;
                let d = lay.outline(q);
                let field = if s.small {
                    q.0.abs() < lay.half.0 - BANK_DEPTH_M && q.1.abs() < lay.half.1 - STAND_DEPTH_M
                } else {
                    d < -inner_depth
                };
                if field {
                    terrain[k] = GRASS;
                    if track {
                        let r = track_offset(q);
                        if r > TRACK_INNER_M - 1.0 && r < TRACK_INNER_M + TRACK_LANES_M + 1.5 {
                            terrain[k] = DIRT_TRACK;
                        }
                    }
                }
                // the forecourts and the passages through the gates
                for &(g, out) in &lay.gates {
                    let along = dot(sub(p, g), out);
                    let across = dot(sub(p, g), (-out.1, out.0)).abs();
                    let paved = (along > STAND_DEPTH_M / 2.0
                        && along < STAND_DEPTH_M / 2.0 + fore
                        && across < 35.0)
                        || (along > -STAND_DEPTH_M / 2.0 - 6.0
                            && along <= STAND_DEPTH_M / 2.0
                            && across < 5.0);
                    if paved {
                        terrain[k] = ROAD;
                    }
                }
            }
        }
    }
    for g in &sketch.sports_ground {
        if !matches!(g.field.as_str(), "football" | "tennis" | "track") {
            return Err(format!(
                "sports ground: field {:?}; known: football, tennis, track",
                g.field
            ));
        }
        let lay = sports_layout(g);
        let local = |p: V| {
            let d = sub(p, lay.c);
            (dot(d, lay.a), dot(d, lay.b))
        };
        let sd = |p: V| {
            let q = local(p);
            (q.0.abs() - lay.half.0).max(q.1.abs() - lay.half.1)
        };
        let reach = lay.half.0.max(lay.half.1) + 40.0;
        level(lay.c, reach, &sd, 6.0, 20.0, heights);
        let (i0, i1, j0, j1) = (
            (((lay.c.0 - reach + half.0) / CELL_M).floor().max(0.0)) as usize,
            (((lay.c.0 + reach + half.0) / CELL_M).ceil() as usize).min(sx - 1),
            (((lay.c.1 - reach + half.1) / CELL_M).floor().max(0.0)) as usize,
            (((lay.c.1 + reach + half.1) / CELL_M).ceil() as usize).min(sy - 1),
        );
        for j in j0..=j1 {
            for i in i0..=i1 {
                let p = at(i, j);
                let q = local(p);
                if q.0.abs() > lay.half.0 || q.1.abs() > lay.half.1 {
                    continue;
                }
                let k = j * sx + i;
                terrain[k] = match g.field.as_str() {
                    "tennis" => DIRT_TRACK,
                    "track" => {
                        let r = track_offset(q);
                        if r > TRACK_INNER_M - 1.0 && r < TRACK_INNER_M + TRACK_LANES_M + 1.5 {
                            DIRT_TRACK
                        } else {
                            GRASS
                        }
                    }
                    _ => GRASS,
                };
            }
        }
    }
    Ok(())
}

/// The points that keep `[[city_quarter]]` blocks off the stadiums,
/// palazzi and sports grounds of a sketch (their areas are free ground).
pub(super) fn keep_out(sketch: &Sketch) -> Vec<V> {
    let mut out: Vec<V> = sketch.stadium.iter().map(|s| v(s.center_m)).collect();
    out.extend(sketch.palazzo.iter().map(|p| v(p.center_m)));
    out.extend(sketch.sports_ground.iter().map(|g| v(g.center_m)));
    out
}

/// The stage variant of a piece: `Intact`, `Damaged`, `Ruin`, or the same
/// after the name of an intact variant (`Bank`, `BankDamaged`, ...).
fn stage(random: &mut Random, base: &str, damaged: f64, ruined: f64) -> String {
    let roll = random.unit();
    let st = if roll < ruined {
        "Ruin"
    } else if roll < ruined + damaged {
        "Damaged"
    } else {
        ""
    };
    match (base, st) {
        ("", "") => "Intact".into(),
        ("", s) => s.into(),
        (b, s) => format!("{b}{s}"),
    }
}

/// Puts the stadiums, palazzi and sports grounds of a sketch; returns the
/// pieces placed.
pub(super) fn place(objects: &mut Objects, sketch: &Sketch, ways: &[Way], seed: u64) -> usize {
    if sketch.stadium.is_empty() && sketch.palazzo.is_empty() && sketch.sports_ground.is_empty() {
        return 0;
    }
    let mut random = Random(Rng::new(seed ^ 0x7374_6164_696f_6e00));
    let mut placed = 0;
    for s in &sketch.stadium {
        let lay = layout(s);
        for piece in &lay.pieces {
            let var = stage(
                &mut random,
                if piece.bank { "Bank" } else { "" },
                s.damaged,
                s.ruined,
            );
            if objects.place_unchecked(piece.kind, &var, piece.pos, piece.heading) {
                placed += 1;
            }
        }
        // the line markings: the track round the pitch (the straights and
        // the pitch along the long axis)
        let lines = heading(lay.turn + 90);
        if s.track.unwrap_or(!s.small)
            && objects.place_unchecked("env_pitch_lines", "Track", lay.c, lines)
        {
            placed += 1;
        }
        // the pitch (105 x 68 m with its goals) where it fits
        let fits =
            !s.small || (s.length_m.unwrap_or(120.0) >= 110.0 && s.width_m.unwrap_or(80.0) >= 70.0);
        if fits && objects.place_unchecked("env_pitch_lines", "Football", lay.c, lines) {
            placed += 1;
        }
        // nothing else on the field and the forecourts
        let ext = lay.half.0.abs() * lay.a.0.abs() + lay.half.1.abs() * lay.b.0.abs();
        let eyt = lay.half.0.abs() * lay.a.1.abs() + lay.half.1.abs() * lay.b.1.abs();
        objects.block(Rect {
            x0: lay.c.0 - ext,
            y0: lay.c.1 - eyt,
            x1: lay.c.0 + ext,
            y1: lay.c.1 + eyt,
        });
        let fore = s.forecourt_m.unwrap_or(40.0);
        for &(g, out) in &lay.gates {
            let m = add(g, mul(out, STAND_DEPTH_M / 2.0 + fore / 2.0));
            let (hx, hy) = (
                (out.0.abs() * fore / 2.0 + out.1.abs() * 35.0),
                (out.1.abs() * fore / 2.0 + out.0.abs() * 35.0),
            );
            objects.block(Rect {
                x0: m.0 - hx,
                y0: m.1 - hy,
                x1: m.0 + hx,
                y1: m.1 + hy,
            });
        }
    }
    for p in &sketch.palazzo {
        placed += palazzo(objects, p, &mut random);
    }
    for g in &sketch.sports_ground {
        placed += sports_ground(objects, g, ways);
    }
    placed
}

fn palazzo(objects: &mut Objects, p: &PalazzoDef, random: &mut Random) -> usize {
    let c = v(p.center_m);
    let ax = norm(p.axis_m.map_or((1.0, 0.0), v));
    let ay = (-ax.1, ax.0);
    let (a, b) = (p.size_m[0] / 2.0, p.size_m[1] / 2.0);
    let mut placed = 0;
    for (sa, sb) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        let q = add(
            c,
            add(
                mul(ax, sa * (a - PZ_CORNER_WALL_M)),
                mul(ay, sb * (b - PZ_CORNER_WALL_M)),
            ),
        );
        let var = stage(random, "", p.damaged, p.ruined);
        if objects.place_unchecked(PALAZZO_CORNER, &var, q, heading_for_right(mul(ax, sa))) {
            placed += 1;
        }
    }
    let sides = [
        (ax, ay, a, b),
        (mul(ax, -1.0), ay, a, b),
        (ay, ax, b, a),
        (mul(ay, -1.0), ax, b, a),
    ];
    let corner = 2.0 * PZ_CORNER_WALL_M;
    for (side, (dir, along, half_side, half_len)) in sides.into_iter().enumerate() {
        let span = 2.0 * half_len - 2.0 * corner;
        let k = (span / PZ_WING_M).floor().max(0.0) as i32;
        if k == 0 {
            continue;
        }
        let joint = (span - f64::from(k) * PZ_WING_M) / f64::from(k + 1);
        let h = heading_for_right(dir);
        for i in 0..k {
            let u =
                -half_len + corner + joint * f64::from(i + 1) + PZ_WING_M * (f64::from(i) + 0.5);
            let q = add(c, add(mul(dir, half_side - PZ_WING_FRONT_M), mul(along, u)));
            let gate = side == 0 && i == (k - 1) / 2;
            let var = stage(random, if gate { "Gate" } else { "" }, p.damaged, p.ruined);
            if objects.place_unchecked(PALAZZO_WING, &var, q, h) {
                placed += 1;
            }
        }
    }
    // the court: a fountain in the middle, a stone pine or cypress in each
    // quarter
    let court = (a - 2.0 * PZ_CORNER_WALL_M, b - 2.0 * PZ_CORNER_WALL_M);
    if court.0 > 8.0 && court.1 > 8.0 {
        if objects.place("env_fountain", "Intact", c, 0, 0.5) {
            placed += 1;
        }
        for (sa, sb) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            let q = add(
                c,
                add(mul(ax, sa * court.0 * 0.55), mul(ay, sb * court.1 * 0.55)),
            );
            let (kind, var) = if random.unit() < 0.5 {
                ("env_tree_stone_pine", "StonePineYoung")
            } else {
                ("env_tree_cypress", "Cypress")
            };
            let turn = (random.unit() * 360.0) as u16 % 360;
            if objects.place(kind, var, q, turn, 0.5) {
                placed += 1;
            }
        }
    }
    placed
}

fn sports_ground(objects: &mut Objects, g: &SportsGroundDef, ways: &[Way]) -> usize {
    let lay = sports_layout(g);
    let mut placed = 0;
    match g.field.as_str() {
        "tennis" => {
            let n = g.courts.unwrap_or(4).max(1);
            let w = 2.0 * lay.half.0 / f64::from(n);
            for k in 0..n {
                let u = -lay.half.0 + w * (f64::from(k) + 0.5);
                let q = add(lay.c, mul(lay.a, u));
                // the court's length across the row (along b)
                if objects.place_unchecked("env_pitch_lines", "Tennis", q, heading(lay.turn + 180))
                {
                    placed += 1;
                }
            }
        }
        "track" => {
            for var in ["Track", "Football"] {
                if objects.place_unchecked("env_pitch_lines", var, lay.c, heading(lay.turn + 90)) {
                    placed += 1;
                }
            }
        }
        _ => {
            if objects.place_unchecked("env_pitch_lines", "Football", lay.c, heading(lay.turn + 90))
            {
                placed += 1;
            }
        }
    }
    let corner = |sa: f64, sb: f64, pad: f64| {
        add(
            lay.c,
            add(
                mul(lay.a, sa * (lay.half.0 + pad)),
                mul(lay.b, sb * (lay.half.1 + pad)),
            ),
        )
    };
    if g.fence.unwrap_or(true) {
        // a low picket fence round it, a gate of 5 m in the middle of the -b
        // side
        let gate_l = add(
            lay.c,
            add(mul(lay.b, -(lay.half.1 + 1.5)), mul(lay.a, -2.5)),
        );
        let gate_r = add(lay.c, add(mul(lay.b, -(lay.half.1 + 1.5)), mul(lay.a, 2.5)));
        let run = [
            gate_r,
            corner(1.0, -1.0, 1.5),
            corner(1.0, 1.0, 1.5),
            corner(-1.0, 1.0, 1.5),
            corner(-1.0, -1.0, 1.5),
            gate_l,
        ];
        fence_line(
            objects,
            &FenceDef {
                points_m: run.iter().map(|p| [p.0, p.1]).collect(),
                kind: Some("picket".into()),
                variant: None,
                spacing_m: None,
            },
            ways,
        );
    }
    if g.changing.unwrap_or(true) {
        // the changing house outside the -a, -b corner, facing the field
        let q = add(corner(-1.0, -1.0, 9.0), mul(lay.a, 6.0));
        if objects.place(
            "env_house_med_small",
            "Intact",
            q,
            heading(lay.turn + 90),
            0.5,
        ) {
            placed += 1;
        }
    }
    // nothing grows on the field
    let ext = lay.half.0 * lay.a.0.abs() + lay.half.1 * lay.b.0.abs();
    let eyt = lay.half.0 * lay.a.1.abs() + lay.half.1 * lay.b.1.abs();
    objects.block(Rect {
        x0: lay.c.0 - ext,
        y0: lay.c.1 - eyt,
        x1: lay.c.0 + ext,
        y1: lay.c.1 + eyt,
    });
    placed
}

/// The palazzine quarters of a sketch; returns the houses placed.
pub(super) fn palazzine(
    objects: &mut Objects,
    rules: &ObjectRules,
    quarters: &[PalazzineDef],
    ways: &[Way],
    biome: &str,
    seed: u64,
) -> usize {
    if quarters.is_empty() {
        return 0;
    }
    let mut random = Random(Rng::new(seed ^ 0x7061_6c61_7a7a_696e));
    let probe = editor::PlacedObject {
        kind: PALAZZINA.into(),
        variant: "Intact".into(),
        x_mm: 0,
        y_mm: 0,
        heading_deg: 0,
    };
    let (ex, _) = editor::compound::half_extent(rules, &probe);
    let hx = if ex > 0 {
        ex as f64 / 1000.0
    } else {
        PALAZZINA_HALF_M.0
    };
    let mut count = 0;
    for q in quarters {
        let [width, depth] = q.plot_m.unwrap_or([22.0, 26.0]);
        let density = q.density.unwrap_or(0.9);
        let railings = q.railings.unwrap_or(true);
        let trees = q.trees.unwrap_or(1);
        for way in ways {
            for s in way.points.windows(2) {
                let (a, b) = (s[0], s[1]);
                let len = dist(a, b);
                let plots = (len / width).floor() as usize;
                if plots == 0 {
                    continue;
                }
                let d = ((b.0 - a.0) / len, (b.1 - a.1) / len);
                let road = heading_of(d.0, d.1);
                let lead = (len - plots as f64 * width) / 2.0;
                for side in [1.0, -1.0] {
                    let n = (d.1 * side, -d.0 * side);
                    let h = if side > 0.0 { road } else { (road + 180) % 360 };
                    let front = way.half + 2.0;
                    for k in 0..plots {
                        let u0 = lead + width * k as f64;
                        let at = |u: f64, o: f64| add(add(a, mul(d, u)), mul(n, o));
                        let middle = at(u0 + width / 2.0, front + depth / 2.0);
                        if !inside(middle, &q.polygon_m)
                            || !inside(at(u0 + width / 2.0, front + 1.0), &q.polygon_m)
                        {
                            continue;
                        }
                        let built = random.unit() < density;
                        let design = random.unit();
                        let roll = random.unit();
                        let gate_side = random.unit() < 0.5;
                        let tree_roll = random.unit();
                        if built {
                            let base = if design < 0.45 {
                                ""
                            } else if design < 0.75 {
                                "B"
                            } else {
                                "C"
                            };
                            let st = if roll < q.ruined {
                                "Ruin"
                            } else if roll < q.ruined + q.damaged {
                                "Damaged"
                            } else {
                                ""
                            };
                            let var = match (base, st) {
                                ("", "") => "Intact".to_string(),
                                ("", s) => s.to_string(),
                                (b, s) => format!("{b}{s}"),
                            };
                            let house = at(u0 + width / 2.0, front + 3.0 + hx);
                            if !objects.place(PALAZZINA, &var, house, h, 0.4) {
                                continue;
                            }
                            count += 1;
                        }
                        if railings {
                            // the railing on the street with a gate between two piers
                            let f = front + 0.6;
                            let (l, r) = (u0 + 0.6, u0 + width - 0.6);
                            let gate = u0 + width / 2.0 + if gate_side { -4.5 } else { 4.5 };
                            for (s0, s1) in [(l, gate - 2.4), (gate + 2.4, r)] {
                                let pieces = ((s1 - s0) / 6.0 + 0.25).floor().max(0.0) as usize;
                                if pieces == 0 {
                                    continue;
                                }
                                let start = s0 + ((s1 - s0) - pieces as f64 * 6.0) / 2.0;
                                for i in 0..pieces {
                                    let p = at(start + 6.0 * (i as f64 + 0.5), f);
                                    objects.place("env_railing_iron", "Segment", p, road, -0.5);
                                }
                            }
                            for gp in [gate - 1.8, gate + 1.8] {
                                objects.place("env_railing_iron", "Pier", at(gp, f), road, -0.5);
                            }
                        }
                        // the garden's tree behind the house (two on an empty plot)
                        let n_trees = if built { trees } else { trees + 1 };
                        for t in 0..n_trees {
                            let p = at(
                                u0 + width
                                    * (0.25 + 0.5 * ((tree_roll + 0.37 * f64::from(t)) % 1.0)),
                                front
                                    + depth
                                        * if built {
                                            0.86
                                        } else {
                                            0.45 + 0.3 * f64::from(t)
                                        },
                            );
                            let (kind, var) = if biome == "winter" {
                                ("env_tree_deciduous", "Bare")
                            } else if (tree_roll * 7.0 + f64::from(t)) % 2.0 < 1.0 {
                                ("env_tree_stone_pine", "StonePineYoung")
                            } else {
                                ("env_tree_cypress", "Cypress")
                            };
                            let turn = ((tree_roll * 997.0) as u16 + 37 * t as u16) % 360;
                            objects.place(kind, var, p, turn, 0.5);
                        }
                    }
                }
            }
        }
    }
    count
}

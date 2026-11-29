//! City blocks, palaces and quadrangles of a sketch (prompt 134).
//!
//! `[[city_block]]` is a street block given as a polygon of its house
//! fronts; `[[city_quarter]]` finds the blocks itself between the roads of
//! the sketch inside a polygon (connected free ground, its convex hull
//! simplified to a few corners, set back from the road edge). Every block
//! gets a closed ring of houses of the `limestone` family (prompt 134):
//! corner houses at corners of 70°–115°, wedge houses at acute corners of
//! 38°–70°, straight pieces of 24, 20 and 16 m with one or two gate houses
//! on the long fronts, the lengths balanced over the pieces and small
//! joints; the court gets trees, sheds and, when it is large, a back
//! house. `[[palace]]` sets two curved wings with pavilions around a
//! terrace, `[[quad]]` a quadrangle of wings and corner pieces.
//!
//! Houses of a block touch, so they are written without the placer's
//! overlap test (its boxes are axis-aligned); each house blocks later
//! objects with small boxes along its footprint. Like the other generators
//! this runs outside the simulation with basic arithmetic and `sqrt` only.
//! Maps without these tables are unchanged.

use super::CELL_M;
use super::plan::inside;
use super::schema::P;
use crate::gen_land::{Objects, Rect, heading_of};
use crate::gen_map::Random;
use serde::Deserialize;

const ROAD: u8 = 2;
const DIRT_TRACK: u8 = 1;
const SHALLOW_WATER: u8 = 6;
const DEEP_WATER: u8 = 7;

/// A street block (`[[city_block]]`): the polygon runs along the house
/// fronts (the street wall line), four to six corners.
#[derive(Deserialize, Clone, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct CityBlockDef {
    pub(super) polygon_m: Vec<P>,
    /// Storey counts of the straight pieces that may be used (5: the short
    /// piece, 6: the two long ones; default both).
    #[serde(default)]
    pub(super) storeys: Vec<u32>,
    /// Facade family: `limestone` (prompt 134, default), `brick` (prompt
    /// 137), `alpine` (prompt 141) or `south` (prompt 144).
    #[serde(default)]
    pub(super) family: Option<String>,
    /// Prompt 137: curved pieces at flat corners (turns up to 65°), outer
    /// bends at convex and inner bends at concave corners (default false:
    /// the fronts end short of such corners).
    #[serde(default)]
    pub(super) curves: Option<bool>,
    /// Share of damaged and of ruined houses.
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) ruined: f64,
    /// Gate houses per block (default 1, at most 2).
    #[serde(default)]
    pub(super) gates: Option<u32>,
    /// Trees, sheds and a back house in the court (default true).
    #[serde(default)]
    pub(super) court: Option<bool>,
    /// Prompt 141 (`family = "alpine"`): arcade walks on every front
    /// (`true`) or on the fronts `arcade_edges` (edge k from corner k to
    /// the next); the other fronts have shops (variant `Plain`).
    #[serde(default)]
    pub(super) arcades: Option<bool>,
    #[serde(default)]
    pub(super) arcade_edges: Vec<usize>,
}

/// A quarter of blocks between the roads (`[[city_quarter]]`), with the
/// switches of `[[city_block]]` for all its blocks.
#[derive(Deserialize, Clone, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct CityQuarterDef {
    pub(super) polygon_m: Vec<P>,
    /// Pavement between the road edge and the house fronts (default 2 m).
    #[serde(default)]
    pub(super) setback_m: Option<f64>,
    /// Free areas smaller than this (m²) stay empty (default 1 600).
    #[serde(default)]
    pub(super) min_area_m2: Option<f64>,
    #[serde(default)]
    pub(super) storeys: Vec<u32>,
    #[serde(default)]
    pub(super) family: Option<String>,
    #[serde(default)]
    pub(super) curves: Option<bool>,
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) ruined: f64,
    #[serde(default)]
    pub(super) gates: Option<u32>,
    #[serde(default)]
    pub(super) court: Option<bool>,
    /// Prompt 136: blocks with other shares of damaged and ruined houses
    /// (the block that holds `at_m`).
    #[serde(default)]
    pub(super) wrecks: Vec<WreckDef>,
    /// Prompt 141: arcade walks on every front of the alpine family.
    #[serde(default)]
    pub(super) arcades: Option<bool>,
}

/// Prompt 136: a block of a quarter in ruins (`at_m` lies in it).
#[derive(Deserialize, Clone, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct WreckDef {
    pub(super) at_m: P,
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) ruined: f64,
}

/// Switches of a block.
#[derive(Clone, Default)]
pub(super) struct BlockStyle {
    family: Family,
    curves: bool,
    storeys: Vec<u32>,
    damaged: f64,
    ruined: f64,
    gates: Option<u32>,
    court: Option<bool>,
    /// Prompt 141: arcades on every front, or on these edges of the
    /// sketch's polygon.
    arcades: bool,
    arcade_edges: Vec<usize>,
}

#[allow(clippy::too_many_arguments)]
fn style_of(
    storeys: &[u32],
    family: Option<&String>,
    curves: Option<bool>,
    damaged: f64,
    ruined: f64,
    gates: Option<u32>,
    court: Option<bool>,
) -> Result<BlockStyle, String> {
    let family = match family.map(String::as_str) {
        None | Some("limestone") => Family::Limestone,
        Some("brick") => Family::Brick,
        Some("alpine") => Family::Alpine,
        Some("south") => Family::South,
        Some(f) => {
            return Err(format!(
                "city block: unknown facade family {f:?} (known: limestone, brick, alpine, south)"
            ));
        }
    };
    if family == Family::Alpine && curves == Some(true) {
        return Err("city block: the alpine family has no curved pieces".into());
    }
    if family == Family::South && curves == Some(true) {
        return Err("city block: the south family has no curved pieces".into());
    }
    Ok(BlockStyle {
        family,
        curves: curves.unwrap_or(false),
        storeys: storeys.to_vec(),
        damaged,
        ruined,
        gates,
        court,
        arcades: false,
        arcade_edges: Vec::new(),
    })
}

/// A palace (`[[palace]]`): two curved wings of `pieces` wing pieces each
/// on a circle of 115 m (the wing model's radius) around `center_m`, open
/// towards `facing_m` (a direction), with a pavilion in the middle of the
/// back and one at each end.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct PalaceDef {
    pub(super) center_m: P,
    pub(super) facing_m: P,
    #[serde(default)]
    pub(super) pieces: Option<u32>,
    #[serde(default)]
    pub(super) damaged: f64,
}

/// A quadrangle (`[[quad]]`): corner pieces at the four corners of a
/// rectangle `size_m` (outer walls) around `center_m`, wings of 40 m
/// between them; `axis_m` is the direction of the first side (default
/// east), whose middle keeps an entrance of at least 8 m. Sizes of 28.2 m
/// plus a multiple of 40 m fill a side.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct QuadDef {
    pub(super) center_m: P,
    pub(super) size_m: P,
    #[serde(default)]
    pub(super) axis_m: Option<P>,
    #[serde(default)]
    pub(super) damaged: f64,
}

// --- The pieces ------------------------------------------------------------

/// A straight piece: catalog id, box length (along the front), the street
/// wall's distance from the box center (+X), storeys.
struct Straight {
    kind: &'static str,
    length: f64,
    front: f64,
    storeys: u32,
}

const STRAIGHT: [Straight; 3] = [
    Straight {
        kind: "env_block_city",
        length: 24.0,
        front: 6.2,
        storeys: 6,
    },
    Straight {
        kind: "env_block_city_b",
        length: 20.0,
        front: 5.7,
        storeys: 6,
    },
    Straight {
        kind: "env_block_city_c",
        length: 16.0,
        front: 5.7,
        storeys: 5,
    },
];
const GATE: Straight = Straight {
    kind: "env_block_city_gate",
    length: 12.0,
    front: 6.2,
    storeys: 6,
};
/// Prompt 137: the brick family has the plans of the limestone houses,
/// one storey lower.
const BRICK_STRAIGHT: [Straight; 3] = [
    Straight {
        kind: "env_block_brick",
        length: 24.0,
        front: 6.2,
        storeys: 5,
    },
    Straight {
        kind: "env_block_brick_b",
        length: 20.0,
        front: 5.7,
        storeys: 5,
    },
    Straight {
        kind: "env_block_brick_c",
        length: 16.0,
        front: 5.7,
        storeys: 4,
    },
];
const BRICK_GATE: Straight = Straight {
    kind: "env_block_brick_gate",
    length: 12.0,
    front: 6.2,
    storeys: 5,
};
/// Prompt 141: the alpine family has the plans of the limestone houses:
/// five, four and three storeys.
const ALPINE_STRAIGHT: [Straight; 3] = [
    Straight {
        kind: "env_block_alpine",
        length: 24.0,
        front: 6.2,
        storeys: 5,
    },
    Straight {
        kind: "env_block_alpine_b",
        length: 20.0,
        front: 5.7,
        storeys: 4,
    },
    Straight {
        kind: "env_block_alpine_c",
        length: 16.0,
        front: 5.7,
        storeys: 3,
    },
];
const ALPINE_GATE: Straight = Straight {
    kind: "env_block_alpine_gate",
    length: 12.0,
    front: 6.2,
    storeys: 4,
};
/// Prompt 144: the south family has the plans of the limestone houses:
/// five, six and four storeys (the 20 m piece's balconies stand out 0.7 m).
const SOUTH_STRAIGHT: [Straight; 3] = [
    Straight {
        kind: "env_block_south",
        length: 24.0,
        front: 6.2,
        storeys: 5,
    },
    Straight {
        kind: "env_block_south_b",
        length: 20.0,
        front: 5.8,
        storeys: 6,
    },
    Straight {
        kind: "env_block_south_c",
        length: 16.0,
        front: 5.7,
        storeys: 4,
    },
];
const SOUTH_GATE: Straight = Straight {
    kind: "env_block_south_gate",
    length: 12.0,
    front: 6.2,
    storeys: 5,
};
/// Prompt 141: alpine houses with an arcade walk, and their variant with
/// shops instead (`Plain`, `PlainDamaged`, `PlainRuin`).
const ARCADED: [&str; 5] = [
    "env_block_alpine",
    "env_block_alpine_b",
    "env_block_alpine_corner",
    "env_block_alpine_wedge",
    "env_house_arcade",
];

/// The variant of `kind` in stage `var` with or without its arcade.
pub(super) fn arcade_variant(kind: &str, var: &'static str, arcade: bool) -> &'static str {
    if arcade || !ARCADED.contains(&kind) {
        return var;
    }
    match var {
        "Damaged" => "PlainDamaged",
        "Ruin" => "PlainRuin",
        _ => "Plain",
    }
}
/// Curved pieces (prompt 137): the street wall on a radius of 120 m, 22 m
/// of it, so one piece turns the front by 10.5°.
const CURVE_RADIUS_M: f64 = 120.0;
const CURVE_TURN_DEG: f64 = 22.0 / CURVE_RADIUS_M * 180.0 / std::f64::consts::PI;

/// Facade family of a block's houses.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Family {
    #[default]
    Limestone,
    Brick,
    Alpine,
    South,
}

impl Family {
    fn straight(self) -> &'static [Straight; 3] {
        match self {
            Self::Limestone => &STRAIGHT,
            Self::Brick => &BRICK_STRAIGHT,
            Self::Alpine => &ALPINE_STRAIGHT,
            Self::South => &SOUTH_STRAIGHT,
        }
    }

    fn gate(self) -> &'static Straight {
        match self {
            Self::Limestone => &GATE,
            Self::Brick => &BRICK_GATE,
            Self::Alpine => &ALPINE_GATE,
            Self::South => &SOUTH_GATE,
        }
    }

    fn corner(self) -> &'static str {
        match self {
            Self::Limestone => CORNER,
            Self::Brick => "env_block_brick_corner",
            Self::Alpine => "env_block_alpine_corner",
            Self::South => "env_block_south_corner",
        }
    }

    fn wedge(self) -> &'static str {
        match self {
            Self::Limestone => WEDGE,
            Self::Brick => "env_block_brick_wedge",
            Self::Alpine => "env_block_alpine_wedge",
            Self::South => "env_block_south_wedge",
        }
    }

    /// Curved piece (outer or inner bend) and the distance of the middle
    /// of its street wall from the model origin along +X (built models).
    fn curve(self, outer: bool) -> (&'static str, f64) {
        match (self, outer) {
            // the alpine and south families have none (style_of refuses
            // curves with them)
            (Self::Limestone | Self::Alpine | Self::South, true) => ("env_block_city_curve", 6.449),
            (Self::Limestone | Self::Alpine | Self::South, false) => {
                ("env_block_city_curve_in", 5.975)
            }
            (Self::Brick, true) => ("env_block_brick_curve", 6.624),
            (Self::Brick, false) => ("env_block_brick_curve_in", 6.149),
        }
    }
}
/// Depth of the houses behind the front (straight pieces end this far
/// before a corner without a corner house, so their backs do not cross).
const DEPTH_M: f64 = 13.0;
/// Corner house: both street walls 7.7 m from its center; it takes 16.2 m
/// of each front.
const CORNER: &str = "env_block_city_corner";
const CORNER_WALL_M: f64 = 7.7;
const CORNER_TAKES_M: f64 = 16.2;
/// Wedge house (50°): the apex of its street walls lies 17.661 m along +X
/// from the model origin; it takes 27.88 m of each front.
const WEDGE: &str = "env_block_city_wedge";
const WEDGE_APEX_M: f64 = 17.661;
const WEDGE_TAKES_M: f64 = 27.88;
/// Palace wing: the center of its curve lies 111.532 m along +X from the
/// model origin; one piece spans 27.39° of the circle.
const WING: &str = "env_palace_wing";
const WING_CENTER_M: f64 = 111.532;
const WING_RADIUS_M: f64 = 115.0;
const WING_SPAN_DEG: f64 = 27.39;
const PAVILION: &str = "env_palace_pavilion";
const PAVILION_M: f64 = 26.0;
/// Quadrangle: corner piece 15 m (outer walls 7.05 m from its center),
/// wings 40 × 13 m (outer wall 6.05 m from the center).
const QUAD_CORNER: &str = "env_quad_corner";
const QUAD_WING: &str = "env_quad_wing";

/// What [`city_blocks`] did, for the generator's report.
#[derive(Default)]
pub(super) struct CityReport {
    pub(super) blocks: usize,
    pub(super) houses: usize,
    pub(super) left_out: usize,
}

pub(super) type V = (f64, f64);

pub(super) fn sub(a: V, b: V) -> V {
    (a.0 - b.0, a.1 - b.1)
}
pub(super) fn add(a: V, b: V) -> V {
    (a.0 + b.0, a.1 + b.1)
}
pub(super) fn mul(a: V, k: f64) -> V {
    (a.0 * k, a.1 * k)
}
pub(super) fn dot(a: V, b: V) -> f64 {
    a.0 * b.0 + a.1 * b.1
}
pub(super) fn len(a: V) -> f64 {
    dot(a, a).sqrt()
}
pub(super) fn norm(a: V) -> V {
    let l = len(a).max(1e-9);
    (a.0 / l, a.1 / l)
}
fn cross(a: V, b: V) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

/// `(sin, cos)` of `deg` degrees from Taylor series after reducing to
/// 0–45° (basic arithmetic only: the same on every platform).
pub(super) fn sin_cos(deg: f64) -> (f64, f64) {
    let d = deg.rem_euclid(360.0);
    let q = (d / 90.0).floor();
    let r = d - q * 90.0;
    let (s, c) = if r <= 45.0 {
        taylor(r)
    } else {
        let (s, c) = taylor(90.0 - r);
        (c, s)
    };
    match q as i32 {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

fn taylor(deg: f64) -> (f64, f64) {
    let x = deg * std::f64::consts::PI / 180.0;
    let x2 = x * x;
    let s = x
        * (1.0
            - x2 / 6.0
                * (1.0 - x2 / 20.0 * (1.0 - x2 / 42.0 * (1.0 - x2 / 72.0 * (1.0 - x2 / 110.0)))));
    let c = 1.0
        - x2 / 2.0 * (1.0 - x2 / 12.0 * (1.0 - x2 / 30.0 * (1.0 - x2 / 56.0 * (1.0 - x2 / 90.0))));
    (s, c)
}

/// Model axes `(right, forward)` (+X, +Y) of an integer heading, in map
/// coordinates (x east, y south), as the simulation turns objects.
pub(super) fn axes(heading: u16) -> (V, V) {
    let (s, c) = sin_cos(f64::from(heading));
    ((c, s), (s, -c))
}

/// Heading that turns the model's +X towards `r`.
pub(super) fn heading_for_right(r: V) -> u16 {
    // forward = right turned by -90° in map coordinates: (r.y, -r.x)
    heading_of(r.1, -r.0)
}

/// Angle between two unit vectors in degrees (0–180), from the dot product
/// with a polynomial arc cosine (Abramowitz–Stegun 4.4.45, 7e-5 rad).
fn angle_deg(a: V, b: V) -> f64 {
    let x = dot(a, b).clamp(-1.0, 1.0);
    let ax = x.abs();
    let r = (1.0 - ax).sqrt()
        * (1.570_728_8 + ax * (-0.212_114_4 + ax * (0.074_261_0 + ax * -0.018_729_3)));
    let r = if x < 0.0 { std::f64::consts::PI - r } else { r };
    r * 180.0 / std::f64::consts::PI
}

pub(super) struct Placer<'o, 'a> {
    pub(super) objects: &'o mut Objects<'a>,
    random: Random,
    report: CityReport,
    /// Prompt 137: houses may stand on roads and tracks (a station over
    /// its tracks); water stays out.
    pub(super) any_ground: bool,
    /// Footprints placed so far (center, right, forward, half x, half y)
    /// for the court's checks.
    boxes: Vec<(V, V, V, f64, f64)>,
    /// Prompt 139: also keep off objects placed before (terraces of a
    /// town, castle ruins, among houses of other tables).
    pub(super) respect: bool,
}

impl<'o, 'a> Placer<'o, 'a> {
    /// Prompt 139: a placer of its own with its own random stream that
    /// keeps its houses off the objects placed before.
    pub(super) fn new(objects: &'o mut Objects<'a>, seed: u64) -> Self {
        Self {
            objects,
            random: Random(sim::Rng::new(seed)),
            report: CityReport::default(),
            any_ground: false,
            boxes: Vec::new(),
            respect: true,
        }
    }

    /// A random number in 0..1 of the placer's stream.
    pub(super) fn unit(&mut self) -> f64 {
        self.random.unit()
    }

    /// Houses the placer wrote.
    pub(super) fn houses(&self) -> usize {
        self.report.houses
    }
}

impl Placer<'_, '_> {
    /// Writes a house unless its footprint (shrunk by `inset`) stands on a
    /// road, track or water, then blocks later objects with small boxes
    /// along it.
    pub(super) fn put(
        &mut self,
        kind: &str,
        variant: &str,
        pos: V,
        heading: u16,
        half: V,
        inset: f64,
    ) -> bool {
        self.put_checked(kind, variant, pos, heading, half, inset, true)
    }

    /// As [`Self::put`]; `overlap` false skips the test against houses
    /// placed before (the pieces of a palace are made to fit).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn put_checked(
        &mut self,
        kind: &str,
        variant: &str,
        pos: V,
        heading: u16,
        half: V,
        inset: f64,
        overlap: bool,
    ) -> bool {
        let (r, f) = axes(heading);
        let (hx, hy) = ((half.0 - inset).max(0.5), (half.1 - inset).max(0.5));
        for (a, b) in [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (0.0, 0.0),
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, 1.0),
            (0.0, -1.0),
        ] {
            let p = add(pos, add(mul(r, a * hx), mul(f, b * hy)));
            let t = self.objects.terrain_at(p.0, p.1);
            if matches!(t, SHALLOW_WATER | DEEP_WATER)
                || (!self.any_ground && matches!(t, ROAD | DIRT_TRACK))
            {
                self.report.left_out += 1;
                return false;
            }
        }
        if self.respect {
            let (sx, sy) = (
                (half.0 - inset - 0.5).max(0.3),
                (half.1 - inset - 0.5).max(0.3),
            );
            for (a, b) in [
                (-1.0, -1.0),
                (1.0, -1.0),
                (1.0, 1.0),
                (-1.0, 1.0),
                (0.0, 0.0),
            ] {
                if self
                    .objects
                    .taken(add(pos, add(mul(r, a * sx), mul(f, b * sy))))
                {
                    self.report.left_out += 1;
                    return false;
                }
            }
        }
        let core = (half.0 - 2.0, half.1 - 2.0);
        if overlap
            && self.boxes.iter().any(|&(c, br, bf, bx, by)| {
                [
                    (-1.0, -1.0),
                    (1.0, -1.0),
                    (1.0, 1.0),
                    (-1.0, 1.0),
                    (0.0, 0.0),
                ]
                .iter()
                .any(|&(a, b)| {
                    let p = add(
                        pos,
                        add(mul(r, a * core.0.max(0.3)), mul(f, b * core.1.max(0.3))),
                    );
                    let d = sub(p, c);
                    dot(d, br).abs() < bx - 1.0 && dot(d, bf).abs() < by - 1.0
                })
            })
        {
            self.report.left_out += 1;
            return false;
        }
        if !self.objects.place_unchecked(kind, variant, pos, heading) {
            self.report.left_out += 1;
            return false;
        }
        // small boxes every 3 m over the footprint keep trees and props out
        let (nx, ny) = ((half.0 / 1.5).ceil() as i32, (half.1 / 1.5).ceil() as i32);
        // (prompt 137: railings and piers narrower than 1.6 m)
        let (cx, cy) = ((half.0 - 0.8).max(0.0), (half.1 - 0.8).max(0.0));
        for i in -nx..=nx {
            for j in -ny..=ny {
                let p = add(
                    pos,
                    add(
                        mul(r, (f64::from(i) * 1.5).clamp(-cx, cx)),
                        mul(f, (f64::from(j) * 1.5).clamp(-cy, cy)),
                    ),
                );
                self.objects.block(Rect {
                    x0: p.0 - 0.9,
                    y0: p.1 - 0.9,
                    x1: p.0 + 0.9,
                    y1: p.1 + 0.9,
                });
            }
        }
        self.boxes.push((pos, r, f, half.0, half.1));
        self.report.houses += 1;
        true
    }

    pub(super) fn variant(&mut self, damaged: f64, ruined: f64) -> &'static str {
        let roll = self.random.unit();
        if roll < ruined {
            "Ruin"
        } else if roll < ruined + damaged {
            "Damaged"
        } else {
            "Intact"
        }
    }

    fn in_house(&self, p: V, pad: f64) -> bool {
        self.boxes.iter().any(|&(c, r, f, hx, hy)| {
            let d = sub(p, c);
            dot(d, r).abs() < hx + pad && dot(d, f).abs() < hy + pad
        })
    }
}

/// Polygon with positive shoelace area (the interior lies left of every
/// edge in the algebraic sense: the outward normal of edge d is (d.y, -d.x)).
fn oriented(poly: &[V]) -> Vec<V> {
    let mut a = 0.0;
    for i in 0..poly.len() {
        a += cross(poly[i], poly[(i + 1) % poly.len()]);
    }
    let mut p = poly.to_vec();
    if a < 0.0 {
        p.reverse();
    }
    p
}

fn outward(d: V) -> V {
    (d.1, -d.0)
}

/// The polygon moved inwards by `by` m (edges parallel).
fn inset(poly: &[V], by: f64) -> Vec<V> {
    let n = poly.len();
    let lines: Vec<(V, V)> = (0..n)
        .map(|i| {
            let d = norm(sub(poly[(i + 1) % n], poly[i]));
            (sub(poly[i], mul(outward(d), by)), d)
        })
        .collect();
    (0..n)
        .map(|i| {
            let (p0, d0) = lines[(i + n - 1) % n];
            let (p1, d1) = lines[i];
            let den = cross(d0, d1);
            if den.abs() < 1e-9 {
                p1
            } else {
                add(p0, mul(d0, cross(sub(p1, p0), d1) / den))
            }
        })
        .collect()
}

fn area(poly: &[V]) -> f64 {
    (0..poly.len())
        .map(|i| cross(poly[i], poly[(i + 1) % poly.len()]))
        .sum::<f64>()
        / 2.0
}

/// Lengths of straight pieces that fill `span` m: the longest sum of
/// allowed lengths not above it, in a random order; `gate` puts a gate
/// house in the middle.
fn fill(
    span: f64,
    allowed: &[&'static Straight],
    gate: Option<&'static Straight>,
    random: &mut Random,
) -> Vec<&'static Straight> {
    let rest = gate.map_or(span, |g| span - g.length);
    if rest < -1e-6 {
        return Vec::new();
    }
    let max = rest.max(0.0).floor() as usize;
    // reachable[s]: s m are a sum of allowed lengths
    let mut reach = vec![false; max + 1];
    reach[0] = true;
    for s in 1..=max {
        reach[s] = allowed
            .iter()
            .any(|p| (p.length as usize) <= s && reach[s - p.length as usize]);
    }
    let mut t = (0..=max).rev().find(|&s| reach[s]).unwrap_or(0);
    let mut out = Vec::new();
    while t > 0 {
        let fits: Vec<_> = allowed
            .iter()
            .filter(|p| (p.length as usize) <= t && reach[t - p.length as usize])
            .collect();
        let k = ((random.unit() * fits.len() as f64) as usize).min(fits.len() - 1);
        out.push(*fits[k]);
        t -= fits[k].length as usize;
    }
    if let Some(g) = gate {
        out.insert(out.len() / 2, g);
    }
    out
}

/// The houses of one block along the polygon of its fronts.
fn block(placer: &mut Placer, poly: &[V], style: &BlockStyle, biome: &str) {
    let reversed = {
        let mut a = 0.0;
        for i in 0..poly.len() {
            a += cross(poly[i], poly[(i + 1) % poly.len()]);
        }
        a < 0.0
    };
    let poly = oriented(poly);
    let n = poly.len();
    if n < 3 || area(&poly) < 400.0 {
        return;
    }
    // Prompt 141: arcade walks on the fronts named in the sketch's order
    // (edge k of a reversed polygon is edge n - 2 - k of the sketch's).
    let arcade = |i: usize| {
        let k = if reversed { (2 * n - 2 - i) % n } else { i };
        style.arcades || style.arcade_edges.contains(&k)
    };
    let family = style.family;
    let allowed: Vec<&'static Straight> = family
        .straight()
        .iter()
        .filter(|p| style.storeys.is_empty() || style.storeys.contains(&p.storeys))
        .collect();
    let allowed = if allowed.is_empty() {
        family.straight().iter().collect()
    } else {
        allowed
    };
    let (damaged, ruined) = (style.damaged, style.ruined);
    placer.report.blocks += 1;
    // Corners: what each takes of its two fronts.
    let mut take = vec![0.0; n]; // at vertex i, along both edges meeting there
    for i in 0..n {
        let prev = poly[(i + n - 1) % n];
        let (v, next) = (poly[i], poly[(i + 1) % n]);
        let d_in = norm(sub(v, prev));
        let d_out = norm(sub(next, v));
        let (n_in, n_out) = (outward(d_in), outward(d_out));
        let turn = cross(d_in, d_out);
        // interior angle: 180° minus the turn (convex corners turn left)
        let alpha = 180.0 - angle_deg(d_in, d_out) * turn.signum();
        let b = norm(add(n_in, n_out));
        if (70.0..=115.0).contains(&alpha) {
            // model +X and +Y along the two fronts' normals, turned so that
            // their bisector is the corner's
            // model +Y = +X turned by -90° in map coordinates
            let r = norm(add(b, (-b.1, b.0)));
            let h = heading_for_right(r);
            let (r, f) = axes(h);
            // the model's wall corner (7.7, 7.7) on the corner of the fronts
            let pos = sub(v, add(mul(r, CORNER_WALL_M), mul(f, CORNER_WALL_M)));
            let var = placer.variant(damaged, ruined);
            let var = arcade_variant(family.corner(), var, arcade((i + n - 1) % n) || arcade(i));
            placer.put(family.corner(), var, pos, h, (8.5, 8.5), 1.0);
            take[i] = CORNER_TAKES_M;
        } else if (38.0..70.0).contains(&alpha) {
            let h = heading_for_right(b);
            let (r, _f) = axes(h);
            let pos = sub(v, mul(r, WEDGE_APEX_M));
            let var = placer.variant(damaged, ruined);
            let var = arcade_variant(family.wedge(), var, arcade((i + n - 1) % n) || arcade(i));
            // the wedge's own sim box (objects.toml): 21 x 10 m
            placer.put(family.wedge(), var, pos, h, (10.5, 5.0), 0.5);
            take[i] = WEDGE_TAKES_M;
        } else if style.curves
            && (115.0 < alpha && alpha < 230.0)
            && (alpha - 180.0).abs() >= CURVE_TURN_DEG / 2.0
        {
            // Prompt 137: curved pieces round the corner on an arc of the
            // pieces' radius, symmetric about the bisector; the fronts end
            // where the arc ends.
            let outer = alpha < 180.0;
            let theta = (180.0 - alpha).abs();
            let k = (theta / CURVE_TURN_DEG).round().max(1.0) as usize;
            let (kind, front) = family.curve(outer);
            let (_, half_theta_cos) = sin_cos(theta / 2.0);
            // the center of the arc: inside the block at a convex corner,
            // on the street side at a concave one
            let to_center = if outer { mul(b, -1.0) } else { b };
            let c = add(v, mul(to_center, CURVE_RADIUS_M / half_theta_cos));
            let mut reach: f64 = 0.0;
            for j in 0..k {
                let phi = (j as f64 - (k as f64 - 1.0) / 2.0) * CURVE_TURN_DEG;
                let (s, co) = sin_cos(phi);
                // from the center towards the street wall's middle
                let away = mul(to_center, -1.0);
                let w = (away.0 * co - away.1 * s, away.0 * s + away.1 * co);
                let wall = add(c, mul(w, CURVE_RADIUS_M));
                // the street normal: away from the center at an outer bend,
                // towards it at an inner one
                let r = if outer { w } else { mul(w, -1.0) };
                let pos = sub(wall, mul(r, front));
                let var = placer.variant(damaged, ruined);
                placer.put_checked(
                    kind,
                    var,
                    pos,
                    heading_for_right(r),
                    (7.0, 11.0),
                    1.0,
                    false,
                );
            }
            // the ends of the arc, projected on the two fronts
            for sgn in [-1.0, 1.0] {
                let phi = sgn * k as f64 * CURVE_TURN_DEG / 2.0;
                let (s, co) = sin_cos(phi);
                let away = mul(to_center, -1.0);
                let w = (away.0 * co - away.1 * s, away.0 * s + away.1 * co);
                let end = add(c, mul(w, CURVE_RADIUS_M));
                reach = reach
                    .max(dot(sub(end, v), d_out))
                    .max(dot(sub(v, end), d_in));
            }
            take[i] = reach.max(0.0);
        } else {
            take[i] = DEPTH_M / (alpha.clamp(20.0, 179.0) / 2.0).to_radians().tan();
        }
    }
    // Fronts: straight pieces, gates on the longest.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| {
        let la = len(sub(poly[(a + 1) % n], poly[a]));
        let lb = len(sub(poly[(b + 1) % n], poly[b]));
        lb.partial_cmp(&la).unwrap_or(std::cmp::Ordering::Equal)
    });
    let gates = style.gates.unwrap_or(1).min(2) as usize;
    for i in 0..n {
        let (a, bv) = (poly[i], poly[(i + 1) % n]);
        let l = len(sub(bv, a));
        let d = norm(sub(bv, a));
        let nrm = outward(d);
        let (u0, u1) = (take[i], l - take[(i + 1) % n]);
        let span = u1 - u0;
        if span < 11.9 {
            continue;
        }
        let gate = (order.iter().take(gates).any(|&k| k == i)
            && span >= family.gate().length + 16.0)
            .then(|| family.gate());
        let pieces = fill(span, &allowed, gate, &mut placer.random);
        if pieces.is_empty() {
            continue;
        }
        let used: f64 = pieces.iter().map(|p| p.length).sum();
        let joint = (span - used) / (pieces.len() + 1) as f64;
        let mut u = u0 + joint;
        let h = heading_for_right(nrm);
        let (r, _f) = axes(h);
        for p in pieces {
            let c = add(a, mul(d, u + p.length / 2.0));
            let pos = sub(c, mul(r, p.front));
            let var = placer.variant(damaged, ruined);
            let var = arcade_variant(p.kind, var, arcade(i));
            let half = (p.front + 0.8, p.length / 2.0);
            placer.put(p.kind, var, pos, h, half, 0.8);
            u += p.length + joint;
        }
    }
    if style.court.unwrap_or(true) {
        court(placer, &poly, biome, style.family);
    }
}

/// Trees, sheds and a back house in the court of a block.
fn court(placer: &mut Placer, poly: &[V], biome: &str, family: Family) {
    // Prompt 144: a southern court has a Mediterranean back house and stone
    // pines, cypresses and olives (the same draws as the other families).
    let south = family == Family::South;
    let inner = inset(poly, DEPTH_M + 1.5);
    let a = area(&inner);
    if inner.len() < 3 || a < 150.0 || area(poly) < a {
        return;
    }
    let pts: Vec<P> = inner.iter().map(|p| [p.0, p.1]).collect();
    let (x0, x1) = inner
        .iter()
        .fold((f64::MAX, f64::MIN), |m, p| (m.0.min(p.0), m.1.max(p.0)));
    let (y0, y1) = inner
        .iter()
        .fold((f64::MAX, f64::MIN), |m, p| (m.0.min(p.1), m.1.max(p.1)));
    let ok = |placer: &Placer, p: V, pad: f64| inside(p, &pts) && !placer.in_house(p, pad);
    // back houses in a large court (one per 4 000 m², at most three), their
    // fronts along the court's longest side
    let n = inner.len();
    let k = (0..n)
        .max_by(|&i, &j| {
            let li = len(sub(inner[(i + 1) % n], inner[i]));
            let lj = len(sub(inner[(j + 1) % n], inner[j]));
            li.partial_cmp(&lj).unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(0);
    let d = norm(sub(inner[(k + 1) % n], inner[k]));
    let h = heading_for_right(mul(outward(d), -1.0));
    let houses = if a > 1400.0 {
        (a / 4000.0).ceil().clamp(1.0, 3.0) as usize
    } else {
        0
    };
    let center: V = mul(
        inner.iter().fold((0.0, 0.0), |s, p| add(s, *p)),
        1.0 / n as f64,
    );
    let mut built = 0;
    for t in 0..houses * 10 {
        if built >= houses {
            break;
        }
        let p = if t == 0 {
            center
        } else {
            (placer.random.range(x0, x1), placer.random.range(y0, y1))
        };
        if !ok(placer, p, 9.0) {
            continue;
        }
        let var = placer.variant(0.0, 0.0);
        let (back, half) = if south {
            ("env_house_med_two", (3.7, 4.5))
        } else {
            ("env_house_town", (5.0, 6.0))
        };
        if placer.put(back, var, p, h, half, 0.5) {
            built += 1;
        }
    }
    let trees: &[&str] = if biome == "winter" {
        &["Bare"]
    } else if south {
        &["StonePine", "Cypress", "Olive"]
    } else {
        &["Oak", "Beech", "OakYoung"]
    };
    let count = ((a / 260.0) as usize).clamp(1, 18);
    let mut placed = 0;
    for _ in 0..count * 8 {
        if placed >= count {
            break;
        }
        let p = (placer.random.range(x0, x1), placer.random.range(y0, y1));
        if !ok(placer, p, 2.5) {
            continue;
        }
        let k = ((placer.random.unit() * trees.len() as f64) as usize).min(trees.len() - 1);
        let h = (placer.random.unit() * 360.0) as u16 % 360;
        let kind = match trees[k] {
            "StonePine" => "env_tree_stone_pine",
            "Cypress" => "env_tree_cypress",
            "Olive" => "env_tree_olive",
            _ => "env_tree_deciduous",
        };
        if placer.objects.place(kind, trees[k], p, h, 1.5) {
            placed += 1;
        }
    }
    // one or two sheds against the backs of the houses
    let sheds = 1 + usize::from(a > 700.0);
    let mut put = 0;
    for _ in 0..12 {
        if put >= sheds {
            break;
        }
        let n = inner.len();
        let i = ((placer.random.unit() * n as f64) as usize).min(n - 1);
        let d = norm(sub(inner[(i + 1) % n], inner[i]));
        let t = placer.random.range(0.25, 0.75);
        let p = add(
            add(inner[i], mul(sub(inner[(i + 1) % n], inner[i]), t)),
            mul(outward(d), -2.5),
        );
        if !ok(placer, p, 1.0) {
            continue;
        }
        let h = heading_for_right(mul(outward(d), -1.0));
        if placer.objects.place("env_shed_wood", "Intact", p, h, 0.5) {
            put += 1;
        }
    }
}

/// Free areas of a quarter between its roads: connected samples off roads,
/// tracks and water inside the polygon, each as its convex hull simplified
/// to a few corners and set back from the road edge.
fn quarter_blocks(
    objects: &Objects,
    q: &CityQuarterDef,
    half: (f64, f64),
    samples: (usize, usize),
) -> Vec<Vec<V>> {
    let (sx, sy) = samples;
    let poly = &q.polygon_m;
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in poly {
        x0 = x0.min(p[0]);
        x1 = x1.max(p[0]);
        y0 = y0.min(p[1]);
        y1 = y1.max(p[1]);
    }
    let idx =
        |v: f64, h: f64, n: usize| ((v + h) / CELL_M).round().clamp(0.0, (n - 1) as f64) as usize;
    let (i0, i1) = (idx(x0, half.0, sx), idx(x1, half.0, sx));
    let (j0, j1) = (idx(y0, half.1, sy), idx(y1, half.1, sy));
    let (w, h) = (i1 - i0 + 1, j1 - j0 + 1);
    let pos = |i: usize, j: usize| {
        (
            -half.0 + (i0 + i) as f64 * CELL_M,
            -half.1 + (j0 + j) as f64 * CELL_M,
        )
    };
    let free: Vec<bool> = (0..w * h)
        .map(|k| {
            let p = pos(k % w, k / w);
            inside(p, poly)
                && !matches!(
                    objects.terrain_at(p.0, p.1),
                    ROAD | DIRT_TRACK | SHALLOW_WATER | DEEP_WATER
                )
        })
        .collect();
    let mut seen = vec![false; w * h];
    let min_area = q.min_area_m2.unwrap_or(1600.0);
    let setback = q.setback_m.unwrap_or(2.0);
    let mut out = Vec::new();
    for start in 0..w * h {
        if !free[start] || seen[start] {
            continue;
        }
        let mut stack = vec![start];
        seen[start] = true;
        let mut cells = Vec::new();
        let mut edge = false;
        // Prompt 136: areas at the water (islands, quays) are no blocks.
        let mut shore = false;
        while let Some(k) = stack.pop() {
            cells.push(k);
            let (i, j) = (k % w, k / w);
            if i == 0 || j == 0 || i == w - 1 || j == h - 1 {
                edge = true;
            }
            let mut nb = Vec::with_capacity(4);
            if i > 0 {
                nb.push(k - 1);
            }
            if i + 1 < w {
                nb.push(k + 1);
            }
            if j > 0 {
                nb.push(k - w);
            }
            if j + 1 < h {
                nb.push(k + w);
            }
            for m in nb {
                if free[m] && !seen[m] {
                    seen[m] = true;
                    stack.push(m);
                } else if !free[m] {
                    // a neighbour that is neither free nor road or water lies
                    // outside the polygon: the area is not closed by roads
                    let p = pos(m % w, m / w);
                    if !inside(p, poly) {
                        edge = true;
                    } else if matches!(objects.terrain_at(p.0, p.1), SHALLOW_WATER | DEEP_WATER) {
                        shore = true;
                    }
                }
            }
        }
        let a = cells.len() as f64 * CELL_M * CELL_M;
        if edge || shore || a < min_area || a > 60_000.0 {
            continue;
        }
        // hull of the cell squares (their corners one sample apart)
        let mut pts: Vec<V> = Vec::with_capacity(cells.len() * 4);
        for &k in &cells {
            let (x, y) = pos(k % w, k / w);
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                pts.push((x + dx, y + dy));
            }
        }
        let hull = simplify(&convex_hull(pts));
        if hull.len() < 3 {
            continue;
        }
        out.push(inset(&oriented(&hull), setback));
    }
    out
}

/// Convex hull (monotone chain), positive orientation.
fn convex_hull(mut pts: Vec<V>) -> Vec<V> {
    pts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    pts.dedup();
    if pts.len() < 3 {
        return pts;
    }
    let mut lower: Vec<V> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2
            && cross(
                sub(lower[lower.len() - 1], lower[lower.len() - 2]),
                sub(p, lower[lower.len() - 2]),
            ) <= 0.0
        {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<V> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2
            && cross(
                sub(upper[upper.len() - 1], upper[upper.len() - 2]),
                sub(p, upper[upper.len() - 2]),
            ) <= 0.0
        {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// Drops hull corners that lie within 2.5 m of the line through their
/// neighbours, then replaces short edges (under 7 m, the rounded corners
/// of road junctions) by the meeting point of their neighbours.
fn simplify(hull: &[V]) -> Vec<V> {
    let mut p = hull.to_vec();
    loop {
        let n = p.len();
        if n <= 3 {
            break;
        }
        let mut best = (f64::MAX, 0);
        for i in 0..n {
            let (a, b, c) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]);
            let d = cross(sub(c, a), sub(b, a)).abs() / len(sub(c, a)).max(1e-9);
            if d < best.0 {
                best = (d, i);
            }
        }
        if best.0 > 2.5 {
            break;
        }
        p.remove(best.1);
    }
    loop {
        let n = p.len();
        if n <= 3 {
            break;
        }
        let k = (0..n).find(|&i| len(sub(p[(i + 1) % n], p[i])) < 7.0);
        let Some(i) = k else { break };
        let (a0, a1) = (p[(i + n - 1) % n], p[i]);
        let (b0, b1) = (p[(i + 1) % n], p[(i + 2) % n]);
        let (d0, d1) = (sub(a1, a0), sub(b1, b0));
        let den = cross(d0, d1);
        if den.abs() < 1e-9 {
            p.remove(i);
            continue;
        }
        let x = add(a0, mul(d0, cross(sub(b0, a0), d1) / den));
        if len(sub(x, a1)) > 10.0 {
            p.remove(i);
            continue;
        }
        p[i] = x;
        p.remove((i + 1) % n);
    }
    p
}

/// Places every `[[city_block]]`, `[[city_quarter]]`, `[[palace]]` and
/// `[[quad]]` of the sketch.
#[allow(clippy::too_many_arguments)]
pub(super) fn city(
    objects: &mut Objects,
    blocks: &[CityBlockDef],
    quarters: &[CityQuarterDef],
    palaces: &[PalaceDef],
    quads: &[QuadDef],
    landmarks: &super::landmarks::Landmarks,
    biome: &str,
    seed: u64,
    half: (f64, f64),
    samples: (usize, usize),
    keep_out: &[V],
) -> Result<CityReport, String> {
    if blocks.is_empty()
        && quarters.is_empty()
        && palaces.is_empty()
        && quads.is_empty()
        && landmarks.is_empty()
    {
        return Ok(CityReport::default());
    }
    let mut found: Vec<(Vec<V>, BlockStyle)> = Vec::new();
    for q in quarters {
        let style = style_of(
            &q.storeys,
            q.family.as_ref(),
            q.curves,
            q.damaged,
            q.ruined,
            q.gates,
            q.court,
        )?;
        let style = BlockStyle {
            arcades: q.arcades.unwrap_or(false),
            ..style
        };
        for p in quarter_blocks(objects, q, half, samples) {
            let pp: Vec<P> = p.iter().map(|v| [v.0, v.1]).collect();
            // prompt 144: stadiums, palazzi and sports grounds are no blocks
            if keep_out.iter().any(|&k| inside(k, &pp)) {
                continue;
            }
            let wreck = q
                .wrecks
                .iter()
                .find(|w| inside((w.at_m[0], w.at_m[1]), &pp));
            let style = match wreck {
                Some(w) => BlockStyle {
                    damaged: w.damaged,
                    ruined: w.ruined,
                    ..style.clone()
                },
                None => style.clone(),
            };
            found.push((p, style));
        }
    }
    let mut placer = Placer {
        objects,
        random: Random(sim::Rng::new(seed ^ 0x6369_7479_626c_6b73)),
        report: CityReport::default(),
        any_ground: false,
        boxes: Vec::new(),
        respect: false,
    };
    // Prompt 137: the landmarks first, the blocks leave them room.
    super::landmarks::place(&mut placer, landmarks);
    for p in palaces {
        palace(&mut placer, p);
    }
    for q in quads {
        quad(&mut placer, q);
    }
    for b in blocks {
        let poly: Vec<V> = b.polygon_m.iter().map(|p| (p[0], p[1])).collect();
        let style = style_of(
            &b.storeys,
            b.family.as_ref(),
            b.curves,
            b.damaged,
            b.ruined,
            b.gates,
            b.court,
        )?;
        let style = BlockStyle {
            arcades: b.arcades.unwrap_or(false),
            arcade_edges: b.arcade_edges.clone(),
            ..style
        };
        block(&mut placer, &poly, &style, biome);
    }
    for (poly, style) in &found {
        block(&mut placer, poly, style, biome);
    }
    Ok(placer.report)
}

fn palace(placer: &mut Placer, p: &PalaceDef) {
    let c = (p.center_m[0], p.center_m[1]);
    let face = norm((p.facing_m[0], p.facing_m[1]));
    let back = mul(face, -1.0);
    let pieces = p.pieces.unwrap_or(3);
    let pav_deg = PAVILION_M / WING_RADIUS_M * 180.0 / std::f64::consts::PI / 2.0 + 0.4;
    // a direction at `deg` from the back axis
    let dir = |deg: f64| {
        let (s, co) = sin_cos(deg);
        (back.0 * co - back.1 * s, back.0 * s + back.1 * co)
    };
    let pavilion = |placer: &mut Placer, deg: f64| {
        let d = dir(deg);
        let h = heading_for_right(mul(d, -1.0));
        let var = placer.variant(p.damaged, 0.0);
        placer.put_checked(
            PAVILION,
            var,
            add(c, mul(d, WING_RADIUS_M)),
            h,
            (13.0, 13.0),
            1.0,
            false,
        );
    };
    pavilion(placer, 0.0);
    for side in [-1.0, 1.0] {
        let mut deg = pav_deg;
        for _ in 0..pieces {
            let mid = deg + WING_SPAN_DEG / 2.0;
            let d = dir(side * mid);
            // +X towards the center of the curve
            let h = heading_for_right(mul(d, -1.0));
            let (r, _f) = axes(h);
            let pos = sub(c, mul(r, WING_CENTER_M));
            let var = placer.variant(p.damaged, 0.0);
            placer.put_checked(WING, var, pos, h, (11.0, 29.0), 1.0, false);
            deg += WING_SPAN_DEG;
        }
        pavilion(placer, side * (deg + pav_deg - 0.4));
    }
}

fn quad(placer: &mut Placer, q: &QuadDef) {
    let c = (q.center_m[0], q.center_m[1]);
    let ax = norm(q.axis_m.map_or((1.0, 0.0), |a| (a[0], a[1])));
    let ay = (-ax.1, ax.0);
    let (a, b) = (q.size_m[0] / 2.0, q.size_m[1] / 2.0);
    // corners: the corner piece's center 7.05 m inside both outer walls
    for (sa, sb) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
        let p = add(c, add(mul(ax, sa * (a - 7.05)), mul(ay, sb * (b - 7.05))));
        let h = heading_for_right(mul(ax, sa));
        let var = placer.variant(q.damaged, 0.0);
        placer.put(QUAD_CORNER, var, p, h, (7.5, 7.5), 1.0);
    }
    // wings: as many 40 m pieces as fit between the corner pieces; the
    // first side (+axis) keeps an entrance of at least 8 m in its middle
    // (a gap between its wings: infantry and vehicles get into the court)
    let sides = [
        (ax, ay, a, b),
        (mul(ax, -1.0), ay, a, b),
        (ay, ax, b, a),
        (mul(ay, -1.0), ax, b, a),
    ];
    for (side, (dir, along, half_side, half_len)) in sides.into_iter().enumerate() {
        let span = 2.0 * half_len - 2.0 * 14.1;
        let entrance = side == 0;
        let k = (((span - if entrance { 8.0 } else { 0.0 }) / 40.0)
            .floor()
            .max(0.0)) as i32;
        if k == 0 {
            continue;
        }
        let h = heading_for_right(dir);
        let mut us = Vec::new();
        if entrance {
            // wings against both corner pieces, the gap in between
            let first = k / 2;
            for i in 0..first {
                us.push(-half_len + 14.1 + 40.0 * f64::from(i) + 20.0);
            }
            for i in 0..k - first {
                us.push(half_len - 14.1 - 40.0 * f64::from(i) - 20.0);
            }
        } else {
            let joint = (span - f64::from(k) * 40.0) / f64::from(k + 1);
            for i in 0..k {
                us.push(-half_len + 14.1 + joint * f64::from(i + 1) + 40.0 * f64::from(i) + 20.0);
            }
        }
        for u in us {
            let p = add(c, add(mul(dir, half_side - 6.05), mul(along, u)));
            let var = placer.variant(q.damaged, 0.0);
            placer.put(QUAD_WING, var, p, h, (6.5, 20.0), 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sin_cos_matches_the_library() {
        for d in 0..720 {
            let (s, c) = sin_cos(f64::from(d) * 0.5);
            let x = (f64::from(d) * 0.5).to_radians();
            assert!(
                (s - x.sin()).abs() < 1e-9 && (c - x.cos()).abs() < 1e-9,
                "{d}"
            );
        }
    }

    #[test]
    fn fronts_fill_with_small_joints() {
        let mut random = Random(sim::Rng::new(1));
        let all: Vec<&'static Straight> = STRAIGHT.iter().collect();
        for span in [40.0, 57.5, 83.0, 120.0] {
            let p = fill(span, &all, None, &mut random);
            let used: f64 = p.iter().map(|p| p.length).sum();
            assert!(span - used < 4.0 && used <= span, "{span}: {used}");
        }
        let p = fill(60.0, &all, Some(&GATE), &mut random);
        assert!(p.iter().any(|p| p.kind == GATE.kind));
    }

    #[test]
    fn hull_of_a_square_has_four_corners() {
        let mut pts = Vec::new();
        for i in 0..20 {
            for j in 0..15 {
                pts.push((f64::from(i) * 2.0, f64::from(j) * 2.0));
            }
        }
        assert_eq!(simplify(&convex_hull(pts)).len(), 4);
    }
}

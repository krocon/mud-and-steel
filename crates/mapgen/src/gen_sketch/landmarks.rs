//! Landmarks of a northern European city (prompt 137) as one line each in
//! a sketch:
//!
//! - `[[council_hall]]`: a neo-gothic hall along a quay line, end pieces
//!   with small towers at both ends and middle pieces between, the clock
//!   tower beyond one end;
//! - `[[city_palace]]`: the classicist palace (middle piece and two side
//!   wings) behind a paved forecourt with a railing, gate piers and a gate;
//! - `[[station]]`: the head building, `bays` bays of the train shed behind
//!   it and the tracks (`[[rail]]`) out of the shed's open end;
//! - `[[power_station]]`: the brick block, its chimney beyond one end and a
//!   coal yard beside it (dark ground, a coal heap, a loading ramp, tubs).
//!
//! [`expand`] adds the ground these need (squares, tracks, painted ground)
//! to the sketch before the terrain is drawn; [`place`] puts the objects
//! with the city placer before the blocks, so blocks leave them room.
//! Sketches without these tables are unchanged.

use super::city::{Placer, V, add, axes, dot, heading_for_right, mul, norm, sub};
use super::schema::{Area, P, Paint, Rail, Sketch};
use serde::Deserialize;

/// A council hall (`[[council_hall]]`): its front wall stands on the line
/// `from_m` – `to_m` (a quay) and faces `side` of it (`left` or `right`
/// looking from `from_m`, default left); pieces of 60 m fill the line, the
/// clock tower (`tower`, default true) stands beyond `to_m`.
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct CouncilHallDef {
    pub(super) from_m: P,
    pub(super) to_m: P,
    #[serde(default)]
    pub(super) side: Option<String>,
    #[serde(default)]
    pub(super) tower: Option<bool>,
    #[serde(default)]
    pub(super) damaged: f64,
}

/// A city palace (`[[city_palace]]`): `center_m` is the middle of its
/// front line, `facing_m` the direction the front faces; a forecourt
/// `forecourt_m` deep (default 60 m) as wide as the palace (110 m).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct CityPalaceDef {
    pub(super) center_m: P,
    pub(super) facing_m: P,
    #[serde(default)]
    pub(super) forecourt_m: Option<f64>,
    #[serde(default)]
    pub(super) damaged: f64,
}

/// A terminal station (`[[station]]`): `front_m` is the middle of the
/// head building's front line, `facing_m` the direction it faces (the
/// tracks leave the other way); `bays` shed bays of 40 m (default 4), the
/// tracks run `rail_m` beyond the open end (default 150 m).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct StationDef {
    pub(super) front_m: P,
    pub(super) facing_m: P,
    #[serde(default)]
    pub(super) bays: Option<u32>,
    #[serde(default)]
    pub(super) rail_m: Option<f64>,
    #[serde(default)]
    pub(super) damaged: f64,
}

/// A power station (`[[power_station]]`) around `center_m`, its 120 m
/// length along `axis_m`; the chimney stands beyond the `+axis` end, the
/// coal yard on the left of the axis (`yard`, default true).
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(super) struct PowerStationDef {
    pub(super) center_m: P,
    pub(super) axis_m: P,
    #[serde(default)]
    pub(super) yard: Option<bool>,
    #[serde(default)]
    pub(super) damaged: f64,
}

/// The landmark tables of a sketch.
pub(super) struct Landmarks<'s> {
    pub(super) halls: &'s [CouncilHallDef],
    pub(super) palaces: &'s [CityPalaceDef],
    pub(super) stations: &'s [StationDef],
    pub(super) plants: &'s [PowerStationDef],
}

impl Landmarks<'_> {
    pub(super) fn is_empty(&self) -> bool {
        self.halls.is_empty()
            && self.palaces.is_empty()
            && self.stations.is_empty()
            && self.plants.is_empty()
    }
}

// Sizes of the models (catalog boxes).
const HALL_PIECE_M: f64 = 60.0;
const HALL_DEPTH_M: f64 = 18.0;
const TOWER_M: f64 = 12.0;
const PALACE_DEPTH_M: f64 = 22.0;
const PALACE_MIDDLE_M: f64 = 50.0;
const PALACE_WING_M: f64 = 30.0;
const FRONT_DEPTH_M: f64 = 18.0;
const SHED_BAY_M: f64 = 40.0;
const SHED_WIDTH_M: f64 = 66.0;
/// Lateral offsets of the four tracks in the shed (between and beside the
/// three platforms).
const TRACKS_M: [f64; 4] = [-27.0, -9.1, 9.1, 27.0];
const PLANT_LENGTH_M: f64 = 120.0;
const PLANT_WIDTH_M: f64 = 60.0;
const CHIMNEY_M: f64 = 10.0;
const RAILING_M: f64 = 6.0;
const GATE_M: f64 = 12.0;

fn v(p: P) -> V {
    (p[0], p[1])
}

fn p(v: V) -> P {
    [v.0, v.1]
}

/// The right-hand normal of a direction (map coordinates, y south).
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

/// Adds the squares, tracks and painted ground the landmarks need.
pub(super) fn expand(sketch: &mut Sketch) {
    for s in sketch.station.clone() {
        let f = norm(v(s.facing_m));
        let a = left_of(f);
        let front = v(s.front_m);
        let bays = f64::from(s.bays.unwrap_or(4));
        let inside = sub(front, mul(f, FRONT_DEPTH_M + 2.0));
        let out = sub(
            front,
            mul(
                f,
                FRONT_DEPTH_M + SHED_BAY_M * bays + s.rail_m.unwrap_or(150.0),
            ),
        );
        for t in TRACKS_M {
            sketch.rail.push(Rail {
                points_m: vec![p(add(inside, mul(a, t))), p(add(out, mul(a, t)))],
                embankment_m: Some(0.0),
                ..Rail::default()
            });
        }
        // a paved forecourt before the head building
        sketch.square.push(Area {
            kind: String::new(),
            spacing_m: None,
            max_grade: None,
            max_height_m: None,
            min_grade: None,
            polygon_m: rect(
                add(front, mul(f, 16.0)),
                a,
                SHED_WIDTH_M / 2.0 + 6.0,
                f,
                16.0,
            ),
        });
    }
    for c in sketch.city_palace.clone() {
        let f = norm(v(c.facing_m));
        let a = left_of(f);
        let depth = c.forecourt_m.unwrap_or(60.0);
        let half = PALACE_MIDDLE_M / 2.0 + PALACE_WING_M;
        sketch.square.push(Area {
            kind: String::new(),
            spacing_m: None,
            max_grade: None,
            max_height_m: None,
            min_grade: None,
            polygon_m: rect(
                add(v(c.center_m), mul(f, depth / 2.0)),
                a,
                half,
                f,
                depth / 2.0,
            ),
        });
    }
    for w in sketch.power_station.clone() {
        if !w.yard.unwrap_or(true) {
            continue;
        }
        let ax = norm(v(w.axis_m));
        let side = left_of(ax);
        let c = add(v(w.center_m), mul(side, PLANT_WIDTH_M / 2.0 + 34.0));
        sketch.paint.push(Paint {
            terrain: "mud".into(),
            polygon_m: rect(c, ax, PLANT_LENGTH_M / 2.0, side, 30.0),
            noise_m: None,
            cover: None,
        });
    }
}

/// Puts every landmark of the sketch.
pub(super) fn place(placer: &mut Placer, l: &Landmarks) {
    for h in l.halls {
        hall(placer, h);
    }
    for c in l.palaces {
        palace(placer, c);
    }
    for s in l.stations {
        station(placer, s);
    }
    for w in l.plants {
        plant(placer, w);
    }
}

fn hall(placer: &mut Placer, h: &CouncilHallDef) {
    let (a, b) = (v(h.from_m), v(h.to_m));
    let d = norm(sub(b, a));
    let length = dot(sub(b, a), d);
    // the front faces left (default) or right of the line
    let out = if h.side.as_deref() == Some("right") {
        mul(left_of(d), -1.0)
    } else {
        left_of(d)
    };
    let tower = h.tower.unwrap_or(true);
    let room = length - if tower { TOWER_M + 2.0 } else { 0.0 };
    let n = (room / HALL_PIECE_M).floor().max(1.0) as usize;
    for k in 0..n {
        let c = sub(
            add(a, mul(d, HALL_PIECE_M * (k as f64 + 0.5))),
            mul(out, HALL_DEPTH_M / 2.0),
        );
        let end = k == 0 || k + 1 == n;
        let kind = if end {
            "env_council_hall_end"
        } else {
            "env_council_hall"
        };
        // An end piece's tower end (+Y) points out of the line; both long
        // sides are fronts, so it may turn by 180°.
        let want = if k + 1 == n { d } else { mul(d, -1.0) };
        let mut r = out;
        if end && dot(axes(heading_for_right(r)).1, want) < 0.0 {
            r = mul(r, -1.0);
        }
        let var = placer.variant(h.damaged, 0.0);
        placer.put_checked(kind, var, c, heading_for_right(r), (9.0, 30.0), 1.0, false);
    }
    if tower {
        let c = sub(
            add(a, mul(d, HALL_PIECE_M * n as f64 + 2.0 + TOWER_M / 2.0)),
            mul(out, TOWER_M / 2.0),
        );
        let var = placer.variant(h.damaged, 0.0);
        placer.put_checked(
            "env_clock_tower",
            var,
            c,
            heading_for_right(out),
            (6.0, 6.0),
            0.5,
            false,
        );
    }
}

fn palace(placer: &mut Placer, c: &CityPalaceDef) {
    let before = placer.any_ground;
    placer.any_ground = true;
    palace_on(placer, c);
    placer.any_ground = before;
}

fn palace_on(placer: &mut Placer, c: &CityPalaceDef) {
    let f = norm(v(c.facing_m));
    let a = left_of(f);
    let front = v(c.center_m);
    let h = heading_for_right(f);
    let mid = sub(front, mul(f, PALACE_DEPTH_M / 2.0));
    let var = placer.variant(c.damaged, 0.0);
    placer.put_checked("env_city_palace", var, mid, h, (11.0, 25.0), 1.0, false);
    for s in [-1.0, 1.0] {
        let w = add(mid, mul(a, s * (PALACE_MIDDLE_M + PALACE_WING_M) / 2.0));
        let var = placer.variant(c.damaged, 0.0);
        placer.put_checked("env_city_palace_wing", var, w, h, (11.0, 15.0), 1.0, false);
    }
    // the railing round the forecourt: the front side with the gate in its
    // middle, the two sides back to the palace; piers at the corners and
    // at the gate
    let depth = c.forecourt_m.unwrap_or(60.0);
    let half = PALACE_MIDDLE_M / 2.0 + PALACE_WING_M;
    let far = add(front, mul(f, depth));
    let pier = |placer: &mut Placer, at: V| {
        placer.put_checked("env_railing_iron", "Pier", at, h, (0.6, 0.6), 0.0, false);
    };
    for s in [-1.0, 1.0] {
        pier(placer, add(far, mul(a, s * half)));
        pier(placer, add(far, mul(a, s * (GATE_M / 2.0 + 0.6))));
    }
    // front: from the gate piers out to the corners
    let run = |placer: &mut Placer, from: V, dir: V, length: f64| {
        let n = (length / RAILING_M).round().max(1.0) as usize;
        let step = length / n as f64;
        for k in 0..n {
            let c = add(from, mul(dir, step * (k as f64 + 0.5)));
            // segment length along +Y = dir: +X is dir turned left
            let r = (-dir.1, dir.0);
            let r = if dot(axes(heading_for_right(r)).1, dir) < 0.0 {
                mul(r, -1.0)
            } else {
                r
            };
            placer.put_checked(
                "env_railing_iron",
                "Segment",
                c,
                heading_for_right(r),
                (0.3, 3.0),
                0.0,
                false,
            );
        }
    };
    for s in [-1.0, 1.0] {
        let start = add(far, mul(a, s * (GATE_M / 2.0 + 1.2)));
        run(placer, start, mul(a, s), half - GATE_M / 2.0 - 1.8);
        let corner = add(far, mul(f, -0.6));
        run(
            placer,
            add(corner, mul(a, s * half)),
            mul(f, -1.0),
            depth - 1.2,
        );
    }
}

fn station(placer: &mut Placer, s: &StationDef) {
    let f = norm(v(s.facing_m));
    let a = left_of(f);
    let front = v(s.front_m);
    let before = placer.any_ground;
    placer.any_ground = true;
    let var = placer.variant(s.damaged, 0.0);
    let head = sub(front, mul(f, FRONT_DEPTH_M / 2.0));
    placer.put_checked(
        "env_station_front",
        var,
        head,
        heading_for_right(f),
        (9.0, 33.0),
        1.0,
        false,
    );
    for k in 0..s.bays.unwrap_or(4) {
        let c = sub(
            front,
            mul(f, FRONT_DEPTH_M + SHED_BAY_M * (f64::from(k) + 0.5)),
        );
        // the bay's length (+Y) along the tracks: +X across them
        let r = a;
        let var = placer.variant(s.damaged, 0.0);
        placer.put_checked(
            "env_station_shed",
            var,
            c,
            heading_for_right(r),
            (33.0, 20.0),
            1.0,
            false,
        );
    }
    placer.any_ground = before;
}

fn plant(placer: &mut Placer, w: &PowerStationDef) {
    let ax = norm(v(w.axis_m));
    let side = left_of(ax);
    let c = v(w.center_m);
    // +Y along the axis: +X is the axis turned to the right
    let r = mul(side, -1.0);
    let r = if dot(axes(heading_for_right(r)).1, ax) < 0.0 {
        mul(r, -1.0)
    } else {
        r
    };
    let var = placer.variant(w.damaged, 0.0);
    placer.put_checked(
        "env_power_station",
        var,
        c,
        heading_for_right(r),
        (30.0, 60.0),
        1.0,
        false,
    );
    let chimney = add(c, mul(ax, PLANT_LENGTH_M / 2.0 + 4.0 + CHIMNEY_M / 2.0));
    let var = placer.variant(w.damaged, 0.0);
    placer.put_checked(
        "env_chimney_tall",
        var,
        chimney,
        heading_for_right(r),
        (5.0, 5.0),
        0.5,
        false,
    );
    if !w.yard.unwrap_or(true) {
        return;
    }
    let yard = add(c, mul(side, PLANT_WIDTH_M / 2.0 + 34.0));
    placer.put_checked(
        "env_spoil_heap",
        "Old",
        sub(yard, mul(ax, 20.0)),
        heading_for_right(r),
        (18.0, 24.0),
        1.0,
        false,
    );
    placer.put_checked(
        "env_loading_ramp",
        "Ramp",
        add(add(yard, mul(ax, 36.0)), mul(side, 18.0)),
        heading_for_right(r),
        (3.0, 15.0),
        0.5,
        false,
    );
    for k in 0..3 {
        placer.put_checked(
            "env_mine_tubs",
            "Train",
            add(
                add(yard, mul(ax, 28.0 + 7.0 * f64::from(k))),
                mul(side, -10.0),
            ),
            heading_for_right(r),
            (0.6, 3.0),
            0.0,
            false,
        );
    }
}

//! Industrial compositions for sketch maps (prompt 155):
//!
//! - `[[factory]]`: industrial plant inside a polygon (`steel`, `machine`,
//!   `chemical`, `mill`) with factory halls, boiler house, brick chimneys,
//!   works tower / silos / storage tanks, pipe bridges, and courtyard stacks.
//! - `[[train]]`: standing freight train along a track (`env_rail_track` +
//!   optional `env_locomotive` + `env_wagon_{box,flat,hopper,tank}`) with
//!   periodic crossing gaps.
//! - `[[harbor]]`: quay wall along a shoreline with portal cranes at regular
//!   spacing, quay rail track, cargo sheds, stacks, and optional moored
//!   freighter.

use super::plan::{bounds, inside};
use super::schema::{P, Sketch};
use crate::gen_land::{Objects, heading_of};
use crate::gen_map::Random;
use serde::Deserialize;
use sim::Rng;

#[derive(Deserialize, Clone)]
pub(super) struct FactoryDef {
    pub(super) polygon_m: Vec<P>,
    #[serde(default = "default_steel")]
    pub(super) kind: String,
    #[serde(default)]
    pub(super) facing_m: Option<P>,
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) ruins: f64,
    #[serde(default)]
    pub(super) chimneys: Option<u32>,
}

#[derive(Deserialize, Clone)]
pub(super) struct TrainDef {
    pub(super) from_m: P,
    pub(super) to_m: P,
    #[serde(default)]
    pub(super) wagons: Vec<String>,
    #[serde(default = "default_true")]
    pub(super) locomotive: bool,
    #[serde(default)]
    pub(super) gap_every: Option<usize>,
    #[serde(default)]
    pub(super) spacing_m: Option<f64>,
    #[serde(default = "default_true")]
    pub(super) track: bool,
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) ruins: f64,
}

#[derive(Deserialize, Clone)]
pub(super) struct HarborDef {
    pub(super) from_m: P,
    pub(super) to_m: P,
    pub(super) land_side: P,
    #[serde(default)]
    pub(super) crane_spacing_m: Option<f64>,
    #[serde(default = "default_true")]
    pub(super) sheds: bool,
    #[serde(default = "default_true")]
    pub(super) track: bool,
    #[serde(default)]
    pub(super) freighter: bool,
    #[serde(default)]
    pub(super) damaged: f64,
    #[serde(default)]
    pub(super) ruins: f64,
}

#[derive(Deserialize, Clone)]
pub(super) struct VineyardDef {
    pub(super) polygon_m: Vec<P>,
    /// Row heading in degrees (0 = north-south rows, 90 = east-west rows).
    #[serde(default)]
    pub(super) heading_deg: u16,
    /// Spacing between parallel vine rows (m; default 5.0).
    #[serde(default)]
    pub(super) row_gap_m: Option<f64>,
    /// Optional vineyard keeper's stone shed inside the plot.
    #[serde(default)]
    pub(super) hut_m: Option<P>,
}

fn default_steel() -> String {
    "steel".into()
}

fn default_true() -> bool {
    true
}

fn pick_variant(rng: &mut Random, damaged: f64, ruins: f64) -> &'static str {
    let r = rng.unit();
    if r < ruins {
        "Ruin"
    } else if r < ruins + damaged {
        "Damaged"
    } else {
        "Intact"
    }
}

fn norm(v: (f64, f64)) -> (f64, f64) {
    let l = (v.0 * v.0 + v.1 * v.1).sqrt().max(1e-6);
    (v.0 / l, v.1 / l)
}

/// Places all `[[factory]]`, `[[train]]`, `[[harbor]]`, and `[[vineyard]]` compositions.
/// Returns 0 immediately if none are present so older maps remain bit-exact.
pub(super) fn place(objects: &mut Objects, sketch: &Sketch, seed: u64) -> usize {
    if sketch.factory.is_empty()
        && sketch.train.is_empty()
        && sketch.harbor.is_empty()
        && sketch.vineyard.is_empty()
    {
        return 0;
    }
    let mut rng = Random(Rng::new(seed ^ 0x696e_6475_7374_3135));
    let mut placed = 0usize;
    for f in &sketch.factory {
        placed += place_factory(objects, f, &mut rng);
    }
    for t in &sketch.train {
        placed += place_train(objects, t, &mut rng);
    }
    for h in &sketch.harbor {
        placed += place_harbor(objects, h, &mut rng);
    }
    for v in &sketch.vineyard {
        placed += place_vineyard(objects, v, &mut rng);
    }
    placed
}

fn place_factory(objects: &mut Objects, f: &FactoryDef, rng: &mut Random) -> usize {
    if f.polygon_m.len() < 3 {
        return 0;
    }
    let b = bounds(&f.polygon_m);
    let (x0, y0, x1, y1) = (b.x0, b.y0, b.x1, b.y1);
    let cx = 0.5 * (x0 + x1);
    let cy = 0.5 * (y0 + y1);
    let dir = f.facing_m.map(|p| norm((p[0], p[1]))).unwrap_or((1.0, 0.0));
    let hdg = heading_of(dir.0, dir.1);
    let mut placed = 0usize;

    let mut pipe_pos: Option<(f64, f64)> = None;
    let mut put = |kind: &str, var: &str, p: (f64, f64), h: u16, pad: f64| -> bool {
        if inside(p, &f.polygon_m) && objects.place(kind, var, p, h, pad) {
            placed += 1;
            true
        } else {
            false
        }
    };

    // 1. Key landmark structures according to factory kind.
    let n_chimneys = f.chimneys.unwrap_or(match f.kind.as_str() {
        "steel" => 2,
        "chemical" => 2,
        _ => 1,
    });
    for i in 0..n_chimneys {
        let p = (cx - 42.0 + f64::from(i) * 26.0, cy - 34.0);
        let var = pick_variant(rng, f.damaged, f.ruins);
        put("env_chimney_brick", var, p, hdg, 1.5);
    }
    // Boiler house beside the chimneys.
    put(
        "env_factory_boiler",
        pick_variant(rng, f.damaged, f.ruins),
        (cx - 14.0, cy - 2.0),
        hdg,
        1.5,
    );

    match f.kind.as_str() {
        "chemical" => {
            // Storage tank battery + overhead pipe bridge.
            for (dx, dy, v_intact) in [
                (44.0, -34.0, "Intact"),
                (68.0, -34.0, "Tall"),
                (44.0, -10.0, "Small"),
                (68.0, -10.0, "Intact"),
            ] {
                let var = match pick_variant(rng, f.damaged, f.ruins) {
                    "Intact" => v_intact,
                    other => other,
                };
                put("env_tank_storage", var, (cx + dx, cy + dy), hdg, 1.5);
            }
            pipe_pos = Some((cx + 18.0, cy - 20.0));
        }
        "mill" => {
            // Silo battery of 4 cylinders + brick warehouse.
            for (dx, dy) in [(44.0, -30.0), (58.0, -30.0), (44.0, -16.0), (58.0, -16.0)] {
                let var = pick_variant(rng, f.damaged, f.ruins);
                put("env_silo", var, (cx + dx, cy + dy), hdg, 1.0);
            }
            put(
                "env_warehouse",
                pick_variant(rng, f.damaged, f.ruins),
                (cx + 48.0, cy + 20.0),
                hdg,
                2.0,
            );
        }
        "machine" => {
            put(
                "env_works_tower",
                pick_variant(rng, f.damaged, f.ruins),
                (cx + 50.0, cy - 32.0),
                hdg,
                1.5,
            );
            put(
                "env_warehouse",
                pick_variant(rng, f.damaged, f.ruins),
                (cx + 48.0, cy + 16.0),
                hdg,
                2.0,
            );
        }
        _ => {
            // "steel" default: works tower + pipe bridge + factory hall wing.
            put(
                "env_works_tower",
                pick_variant(rng, f.damaged, f.ruins),
                (cx + 52.0, cy - 34.0),
                hdg,
                1.5,
            );
            pipe_pos = Some((cx + 18.0, cy - 22.0));
        }
    }

    // 2. Parallel rows of factory halls across the remaining interior.
    let mut y = y0 + 26.0;
    while y <= y1 - 24.0 {
        let mut x = x0 + 28.0;
        while x <= x1 - 28.0 {
            let p = (x, y);
            let var = pick_variant(rng, f.damaged, f.ruins);
            let _ = put("env_factory_hall", var, p, hdg, 3.0);
            x += 54.0;
        }
        y += 38.0;
    }

    // 3. Courtyard cargo stacks (crates & barrels).
    for (dx, dy, kind, var) in [
        (-52.0, 26.0, "env_crate", "Stack"),
        (-42.0, 32.0, "env_barrel", "Group"),
        (10.0, 32.0, "env_crate", "Stack"),
        (22.0, 26.0, "env_woodpile", "Stack"),
    ] {
        put(kind, var, (cx + dx, cy + dy), (hdg + 90) % 360, 1.0);
    }
    drop(put);
    if let Some(p) = pipe_pos
        && inside(p, &f.polygon_m)
        && objects.place_unchecked("env_pipe_bridge", "Intact", p, hdg)
    {
        placed += 1;
    }

    placed
}

fn place_train(objects: &mut Objects, t: &TrainDef, rng: &mut Random) -> usize {
    let dx = t.to_m[0] - t.from_m[0];
    let dy = t.to_m[1] - t.from_m[1];
    let total = (dx * dx + dy * dy).sqrt();
    if total < 10.0 {
        return 0;
    }
    let dir = (dx / total, dy / total);
    let hdg = heading_of(dir.0, dir.1);
    let mut placed = 0usize;

    // Optional modular 3D rail track under the whole train run.
    if t.track {
        let mut s = 5.0;
        while s < total {
            let p = (t.from_m[0] + dir.0 * s, t.from_m[1] + dir.1 * s);
            if objects.place_unchecked("env_rail_track", "Intact", p, hdg) {
                placed += 1;
            }
            s += 10.0;
        }
    }

    let spacing = t.spacing_m.unwrap_or(16.0).max(12.0);
    let default_wagons = ["box", "hopper", "flat", "box"];
    let mut s = 12.0;

    if t.locomotive && s + 10.0 < total {
        let p = (t.from_m[0] + dir.0 * s, t.from_m[1] + dir.1 * s);
        let var = pick_variant(rng, t.damaged, t.ruins);
        if objects.place("env_locomotive", var, p, hdg, 0.5) {
            placed += 1;
        }
        s += spacing + 4.0;
    }

    let mut idx = 0usize;
    while s + 8.0 < total {
        if let Some(every) = t.gap_every
            && every > 0
            && idx > 0
            && idx.is_multiple_of(every)
        {
            s += 12.0;
            if s + 8.0 >= total {
                break;
            }
        }
        let kind_name = if t.wagons.is_empty() {
            default_wagons[idx % default_wagons.len()]
        } else {
            t.wagons[idx % t.wagons.len()].as_str()
        };
        let obj_id = match kind_name {
            "flat" => "env_wagon_flat",
            "hopper" => "env_wagon_hopper",
            "tank" => "env_wagon_tank",
            _ => "env_wagon_box",
        };
        let p = (t.from_m[0] + dir.0 * s, t.from_m[1] + dir.1 * s);
        let var = pick_variant(rng, t.damaged, t.ruins);
        if objects.place(obj_id, var, p, hdg, 0.4) {
            placed += 1;
        }
        s += spacing;
        idx += 1;
    }
    placed
}

fn place_harbor(objects: &mut Objects, h: &HarborDef, rng: &mut Random) -> usize {
    let dx = h.to_m[0] - h.from_m[0];
    let dy = h.to_m[1] - h.from_m[1];
    let total = (dx * dx + dy * dy).sqrt();
    if total < 20.0 {
        return 0;
    }
    let along = (dx / total, dy / total);
    let land = norm((h.land_side[0], h.land_side[1]));
    let hdg_along = heading_of(along.0, along.1);
    let hdg_water = heading_of(-land.0, -land.1);
    let mut placed = 0usize;

    // 1. Quay wall along the water edge.
    let mut s = 8.0;
    while s < total {
        let p = (h.from_m[0] + along.0 * s, h.from_m[1] + along.1 * s);
        if objects.place_unchecked("env_quay_wall", "Intact", p, hdg_along) {
            placed += 1;
        }
        s += 16.0;
    }

    // 2. Quay rail track 12 m inland.
    if h.track {
        let mut s = 5.0;
        while s < total {
            let p = (
                h.from_m[0] + along.0 * s + land.0 * 12.0,
                h.from_m[1] + along.1 * s + land.1 * 12.0,
            );
            if objects.place_unchecked("env_rail_track", "Intact", p, hdg_along) {
                placed += 1;
            }
            s += 10.0;
        }
    }

    // 3. Portal cranes at regular spacing 8 m inland.
    let crane_step = h.crane_spacing_m.unwrap_or(62.0).max(28.0);
    let mut s = crane_step * 0.5;
    while s <= total - 16.0 {
        let p = (
            h.from_m[0] + along.0 * s + land.0 * 8.0,
            h.from_m[1] + along.1 * s + land.1 * 8.0,
        );
        let var = pick_variant(rng, h.damaged, h.ruins);
        if objects.place("env_crane_harbor", var, p, hdg_water, 1.0) {
            placed += 1;
        }
        // Cargo stack beside each crane apron.
        let sp = (
            p.0 + land.0 * 14.0 + along.0 * 12.0,
            p.1 + land.1 * 14.0 + along.1 * 12.0,
        );
        if objects.place("env_crate", "Stack", sp, hdg_along, 0.8) {
            placed += 1;
        }
        s += crane_step;
    }

    // 4. Harbor cargo sheds 34 m inland.
    if h.sheds {
        let mut s = 42.0;
        while s <= total - 36.0 {
            let p = (
                h.from_m[0] + along.0 * s + land.0 * 36.0,
                h.from_m[1] + along.1 * s + land.1 * 36.0,
            );
            let var = pick_variant(rng, h.damaged, h.ruins);
            if objects.place("env_harbor_shed", var, p, hdg_along, 2.5) {
                placed += 1;
            }
            s += 78.0;
        }
    }

    // 5. Optional moored freighter 18 m off the quay wall on the water side.
    if h.freighter && total >= 110.0 {
        let mid = total * 0.5;
        let p = (
            h.from_m[0] + along.0 * mid - land.0 * 18.0,
            h.from_m[1] + along.1 * mid - land.1 * 18.0,
        );
        if objects.place_unchecked("env_freighter", "Intact", p, hdg_along) {
            placed += 1;
        }
    }

    placed
}

fn place_vineyard(objects: &mut Objects, v: &VineyardDef, rng: &mut Random) -> usize {
    if v.polygon_m.len() < 3 {
        return 0;
    }
    let mut placed = 0usize;
    if let Some(hut) = v.hut_m
        && objects.place(
            "env_house_stone",
            "Intact",
            (hut[0], hut[1]),
            v.heading_deg,
            1.5,
        )
    {
        placed += 1;
    }
    let rad = (f64::from(v.heading_deg)).to_radians();
    // Row direction (along length = 6 m) and across-row direction
    let along = (rad.sin(), -rad.cos());
    let across = (rad.cos(), rad.sin());
    let mut u_min = f64::INFINITY;
    let mut u_max = f64::NEG_INFINITY;
    let mut w_min = f64::INFINITY;
    let mut w_max = f64::NEG_INFINITY;
    for p in &v.polygon_m {
        let u = p[0] * along.0 + p[1] * along.1;
        let w = p[0] * across.0 + p[1] * across.1;
        u_min = u_min.min(u);
        u_max = u_max.max(u);
        w_min = w_min.min(w);
        w_max = w_max.max(w);
    }
    let piece = 6.2;
    let gap = v.row_gap_m.unwrap_or(5.0).max(3.0);
    let mut w = w_min + gap * 0.5;
    while w < w_max {
        let mut u = u_min + piece * 0.5;
        while u < u_max {
            let x = u * along.0 + w * across.0;
            let y = u * along.1 + w * across.1;
            if inside((x, y), &v.polygon_m) {
                let r = rng.unit();
                let var = if r < 0.72 {
                    "Row"
                } else if r < 0.88 {
                    "RowYoung"
                } else {
                    "RowGap"
                };
                let hdg = if rng.unit() < 0.5 {
                    v.heading_deg
                } else {
                    (v.heading_deg + 180) % 360
                };
                if objects.place_unchecked_on("env_bush_vine", var, (x, y), hdg, false) {
                    placed += 1;
                }
            }
            u += piece;
        }
        w += gap;
    }
    placed
}

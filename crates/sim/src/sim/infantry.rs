//! The infantry update (prompt 022): soldiers in formation, stances, cover
//! spots and buildings. Rules: `crate::infantry` (`data/infantry.toml`).
//!
//! A squad is one [`Unit`]: orders, paths, vision and target selection stay
//! per squad. Its soldiers have their own positions and hit points; every
//! hit strikes one soldier (see `sim/combat.rs`). Order within a tick (see
//! [`Sim::step`]): commands, path planning, [`Sim::update_stances`] (stance
//! and speed), aiming and firing, unit movement, [`Sim::update_squads`]
//! (soldiers follow their places, cover, entering buildings), projectiles.

use super::tactics::Follow;
use super::{Route, Sim, Unit, stop};
use crate::command::{PlayerId, UnitId};
use crate::hash::StableHasher;
use crate::infantry::{InfantryRules, Stance, StanceOrder};
use crate::map::Map;
use crate::math::{Fixed, Vec2};
use crate::objects::Shape;
use crate::path::PathGrid;
use serde::{Deserialize, Serialize};

/// State of a building as far as infantry cares (prompt 020 decides it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildingCondition {
    Intact,
    Damaged,
    /// Cannot be occupied any more; still cover.
    Ruin,
}

/// One soldier of a squad.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Soldier {
    pub(super) position: Vec2,
    /// Ground height at `position` in meters.
    pub(super) height: Fixed,
    pub(super) hp: u32,
    /// Cover spot (or window in a building) while the squad stands.
    pub(super) spot: Option<Vec2>,
    /// Object whose soft cover the spot uses.
    pub(super) cover: Option<u32>,
    /// Ticks left knocked down by a blast (prompt 048): lying, getting up,
    /// picking up the weapon; no moving, no firing.
    pub(super) knocked: u32,
    /// Where the blast that knocked him down (last) went off.
    pub(super) knock_from: Vec2,
    /// Prompt 194: the last throw by a blast: where he flew from, the tick
    /// it began and its flight time in ticks (0: never thrown). He is at
    /// the landing point (`position`) from the start; the presentation
    /// shows the arc.
    #[serde(default)]
    pub(super) throw_from: Vec2,
    #[serde(default)]
    pub(super) throw_tick: u64,
    #[serde(default)]
    pub(super) flight: u32,
    /// Wounds and buddy aid (prompt 049).
    #[serde(default)]
    pub(super) wound: super::care::Wound,
    /// Ticks left lying after throwing himself down under close fire
    /// (prompt 196): no moving, no firing, the prone hit box.
    #[serde(default)]
    pub(super) down: u32,
    /// Ticks after getting up before he throws himself down again.
    #[serde(default)]
    pub(super) up: u32,
    /// Current movement speed (m/tick) for smooth individual acceleration.
    #[serde(default)]
    pub(super) speed: Fixed,
    /// Staggered startup delay (ticks) when stepping off from standstill.
    #[serde(default)]
    pub(super) lag: u8,
    /// Whether this soldier was actively moving on the previous tick.
    #[serde(default)]
    pub(super) was_moving: bool,
}

impl Soldier {
    pub(super) const fn alive(&self) -> bool {
        self.hp > 0
    }

    /// Whether the soldier stands at his cover spot.
    pub(super) fn at_spot(&self) -> bool {
        self.spot
            .is_some_and(|s| (s - self.position).length() < Fixed::ONE / 2)
    }

    /// Whether the soldier has a cover spot (prompt 047).
    pub(super) const fn has_spot(&self) -> bool {
        self.spot.is_some()
    }

    /// Whether he lies whatever the squad's stance: knocked down (prompt
    /// 048), wounded (prompt 049) or down under close fire (prompt 196).
    pub(super) fn lying(&self) -> bool {
        self.knocked > 0 || self.down > 0 || self.wound.lying()
    }
}

/// Infantry state of a unit.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Squad {
    pub(super) soldiers: Vec<Soldier>,
    pub(super) stance: Stance,
    pub(super) order: StanceOrder,
    /// Ticks left of a stance change (no movement, no fire).
    pub(super) changing: u32,
    /// Ticks left under fire.
    pub(super) suppressed: u32,
    /// The building (object index) the squad is in.
    pub(super) garrison: Option<u32>,
    /// Where the squad entered its building; it leaves there.
    door: Vec2,
    /// Building to enter on arrival.
    pub(super) enter: Option<u32>,
    /// Round robin over living soldiers for muzzles.
    pub(super) turn: u32,
    /// Squad position for which the cover spots were chosen.
    pub(super) spots_at: Option<Vec2>,
    /// Fire teams, suppression, blind fire, jams (prompt 047).
    #[serde(default)]
    pub(super) tactics: super::tactics::Tactics,
    /// Recorded breadcrumb trail along the squad's traversed route so marching
    /// columns bend smoothly around corners.
    #[serde(default)]
    pub(super) trail: Vec<Vec2>,
}

impl Squad {
    pub(super) fn alive_count(&self) -> u32 {
        self.soldiers.iter().filter(|s| s.alive()).count() as u32
    }

    /// The `k`-th living soldier (counted cyclically), if any lives.
    pub(super) fn living(&self, k: u32) -> Option<&Soldier> {
        self.living_index(k).map(|i| &self.soldiers[i])
    }

    /// Index of the `k`-th living soldier (counted cyclically).
    pub(super) fn living_index(&self, k: u32) -> Option<usize> {
        let alive = self.alive_count();
        if alive == 0 {
            return None;
        }
        self.soldiers
            .iter()
            .enumerate()
            .filter(|(_, s)| s.alive())
            .nth((k % alive) as usize)
            .map(|(i, _)| i)
    }

    /// The soldier shooters aim at: the `k`-th living one that is up
    /// (counted cyclically), or any living one when all are down (prompt
    /// 049: the heavily wounded lie and draw no aimed fire while comrades
    /// stand).
    pub(super) fn aim_soldier(&self, k: u32) -> Option<&Soldier> {
        let up = |s: &&Soldier| s.alive() && !s.wound.lying();
        let count = self.soldiers.iter().filter(up).count() as u32;
        if count == 0 || count == self.alive_count() {
            return self.living(k);
        }
        self.soldiers.iter().filter(up).nth((k % count) as usize)
    }

    pub(super) fn hash_into(&self, h: &mut StableHasher) {
        h.write_u64(self.soldiers.len() as u64);
        for s in &self.soldiers {
            h.write_i64(s.position.x.to_bits());
            h.write_i64(s.position.y.to_bits());
            h.write_i64(s.height.to_bits());
            h.write_u32(s.hp);
            match s.spot {
                None => h.write_u8(0),
                Some(p) => {
                    h.write_u8(1);
                    h.write_i64(p.x.to_bits());
                    h.write_i64(p.y.to_bits());
                }
            }
            h.write_u32(s.cover.unwrap_or(u32::MAX));
            h.write_u32(s.knocked);
            h.write_i64(s.knock_from.x.to_bits());
            h.write_i64(s.knock_from.y.to_bits());
            h.write_i64(s.throw_from.x.to_bits());
            h.write_i64(s.throw_from.y.to_bits());
            h.write_u64(s.throw_tick);
            h.write_u32(s.flight);
            // Prompt 196, only when used (a state without it hashes as
            // before).
            if s.down > 0 || s.up > 0 {
                h.write_u8(0x96);
                h.write_u32(s.down);
                h.write_u32(s.up);
            }
            if s.speed > Fixed::ZERO || s.lag > 0 || s.was_moving {
                h.write_u8(0xa1);
                h.write_i64(s.speed.to_bits());
                h.write_u8(s.lag);
                h.write_u8(u8::from(s.was_moving));
            }
        }
        h.write_u8(self.stance.index() as u8);
        h.write_u8(match self.order {
            StanceOrder::Auto => 255,
            StanceOrder::Fixed(s) => s.index() as u8,
        });
        h.write_u32(self.changing);
        h.write_u32(self.suppressed);
        h.write_u32(self.garrison.unwrap_or(u32::MAX));
        h.write_i64(self.door.x.to_bits());
        h.write_i64(self.door.y.to_bits());
        h.write_u32(self.enter.unwrap_or(u32::MAX));
        h.write_u32(self.turn);
        match self.spots_at {
            None => h.write_u8(0),
            Some(p) => {
                h.write_u8(1);
                h.write_i64(p.x.to_bits());
                h.write_i64(p.y.to_bits());
            }
        }
        self.tactics.hash_into(h);
        if !self.trail.is_empty() {
            h.write_u8(0xa2);
            h.write_u64(self.trail.len() as u64);
            for p in &self.trail {
                h.write_i64(p.x.to_bits());
                h.write_i64(p.y.to_bits());
            }
        }
    }
}

/// Infantry values of a unit type with the rules applied.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct TypeInfantry {
    /// Formation places relative to the squad: (forward, right) in meters.
    pub(super) places: Vec<(Fixed, Fixed)>,
    /// Width of the formation plus one spacing (like a footprint).
    pub(super) spread: Fixed,
    change_ticks: u32,
    pub(super) suppressed_ticks: u32,
    /// Ticks a soldier stays down after a blast (prompt 048).
    pub(super) knock_ticks: u32,
}

/// Infantry rules with per-type and per-object values, built once.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct InfantryRt {
    pub(super) rules: InfantryRules,
    /// Per unit type; `None` for vehicles.
    pub(super) types: Vec<Option<TypeInfantry>>,
    /// Per object kind: soft cover in percent.
    cover_pct: Vec<u32>,
    /// Per object kind: whether a squad uses it as a cover spot.
    pub(super) cover_spot: Vec<bool>,
    /// Per object kind: index into `rules.building.kinds`.
    building: Vec<Option<usize>>,
    /// Objects that give cover spots, bucketed.
    pub(super) index: Buckets,
}

/// Ticks of `ms` real milliseconds at `tick_hz`, divided by the time factor
/// `(num, den)`.
fn ticks(ms: u32, tick_hz: u32, (num, den): (u32, u32)) -> u32 {
    let (num, den) = if num == 0 || den == 0 {
        (1, 1)
    } else {
        (u64::from(num), u64::from(den))
    };
    let t = u64::from(ms) * u64::from(tick_hz) * den / (1000 * num);
    u32::try_from(t).unwrap_or(u32::MAX)
}

pub(super) fn mm(v: u32) -> Fixed {
    Fixed::from_num(v) / 1000
}

/// Formation places of `n` soldiers: rows of `row_size` across the facing,
/// the leader in the middle of the front row, every second row shifted by
/// half a spacing.
fn places(n: usize, row_size: usize, spacing: Fixed) -> Vec<(Fixed, Fixed)> {
    let row_size = row_size.max(1);
    let rows = n.div_ceil(row_size);
    let half = spacing / 2;
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let (row, col) = (k / row_size, k % row_size);
        let in_row = row_size.min(n - row * row_size);
        // Lateral slots sorted from the middle outwards (left first).
        let mut order: Vec<usize> = (0..in_row).collect();
        order.sort_by_key(|&j| ((2 * j).abs_diff(in_row - 1), j));
        let j = order[col];
        let steps = i64::try_from(2 * j).unwrap_or(0) - i64::try_from(in_row).unwrap_or(0) + 1;
        let mut right = half * Fixed::from_num(steps);
        if row % 2 == 1 {
            right += half;
        }
        let forward_steps =
            i64::try_from(rows).unwrap_or(0) - 1 - 2 * i64::try_from(row).unwrap_or(0);
        out.push((half * Fixed::from_num(forward_steps), right));
    }
    out
}

impl InfantryRt {
    pub(super) fn new(
        rules: &InfantryRules,
        unit_types: &[crate::data::UnitType],
        map: &Map,
        tick_hz: u32,
    ) -> Self {
        let spacing = mm(rules.formation.spacing_mm);
        let types = unit_types
            .iter()
            .map(|t| {
                let c = &t.combat;
                c.is_infantry().then(|| {
                    let n = usize::from(c.squad_size);
                    let row = rules.formation.row_size as usize;
                    let width = Fixed::from_num(n.min(row).saturating_sub(1)) * spacing;
                    TypeInfantry {
                        places: places(n, row, spacing),
                        spread: (width + spacing).max(t.footprint_m),
                        change_ticks: ticks(rules.stance.change_ms, tick_hz, c.time_ratio),
                        suppressed_ticks: ticks(rules.stance.suppressed_ms, tick_hz, c.time_ratio),
                        knock_ticks: ticks(rules.knockdown.down_ms, tick_hz, c.time_ratio),
                    }
                })
            })
            .collect();
        let kinds = map.object_kinds();
        let cover_pct: Vec<u32> = kinds.iter().map(|k| rules.cover_pct(&k.id)).collect();
        let building: Vec<Option<usize>> = kinds
            .iter()
            .map(|k| rules.building.kinds.iter().position(|b| b.id == k.id))
            .collect();
        let cover_spot: Vec<bool> = kinds
            .iter()
            .zip(&cover_pct)
            .map(|(k, &pct)| {
                k.deck.is_none() && (pct > 0 || (k.blocks.large() && k.height > Fixed::ZERO))
            })
            .collect();
        let index = Buckets::new(map, |kind| cover_spot[usize::from(kind)]);
        Self {
            rules: rules.clone(),
            types,
            cover_pct,
            cover_spot,
            building,
            index,
        }
    }

    /// Soft cover of map object `object` in percent.
    pub(super) fn cover_pct(&self, map: &Map, object: u32) -> u32 {
        let kind = map.objects()[object as usize].kind;
        self.cover_pct[usize::from(kind)]
    }

    /// Building rules of map object `object`, if infantry can occupy it.
    pub(super) fn building(
        &self,
        map: &Map,
        object: u32,
    ) -> Option<&crate::infantry::BuildingKind> {
        let o = map.objects().get(object as usize)?;
        let b = self.building[usize::from(o.kind)]?;
        Some(&self.rules.building.kinds[b])
    }

    pub(super) fn stance_height(&self, stance: Stance) -> Fixed {
        mm(self.rules.stance.values(stance).height_mm)
    }

    pub(super) fn half_width(&self) -> Fixed {
        mm(self.rules.soldier.half_width_mm)
    }
}

/// Map objects bucketed by 16 m cells, for area queries.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Buckets {
    origin: Vec2,
    columns: u32,
    rows: u32,
    buckets: Vec<Vec<u32>>,
}

const BUCKET_M: i32 = 16;

impl Buckets {
    fn new(map: &Map, keep: impl Fn(u16) -> bool) -> Self {
        let size = map.size();
        let origin = Vec2::new(-size.x / 2, -size.y / 2);
        let bucket = Fixed::from_num(BUCKET_M);
        let columns = (size.x / bucket).ceil().to_num::<u32>() + 1;
        let rows = (size.y / bucket).ceil().to_num::<u32>() + 1;
        let mut index = Self {
            origin,
            columns,
            rows,
            buckets: vec![Vec::new(); (columns * rows) as usize],
        };
        let kinds = map.object_kinds();
        for (i, object) in (0u32..).zip(map.objects()) {
            if !keep(object.kind) {
                continue;
            }
            let extent = object.half_extent(kinds[usize::from(object.kind)].shape);
            let (c0, r0) = index.cell(object.position - extent);
            let (c1, r1) = index.cell(object.position + extent);
            for r in r0..=r1 {
                for c in c0..=c1 {
                    index.buckets[(r * columns + c) as usize].push(i);
                }
            }
        }
        index
    }

    fn cell(&self, p: Vec2) -> (u32, u32) {
        let bucket = Fixed::from_num(BUCKET_M);
        let axis = |v: Fixed, o: Fixed, n: u32| {
            ((v - o) / bucket)
                .floor()
                .max(Fixed::ZERO)
                .to_num::<u32>()
                .min(n - 1)
        };
        (
            axis(p.x, self.origin.x, self.columns),
            axis(p.y, self.origin.y, self.rows),
        )
    }

    /// Objects whose box overlaps the square `center ± half`, ascending.
    pub(super) fn near(&self, center: Vec2, half: Fixed) -> Vec<u32> {
        let d = Vec2::new(half, half);
        let (c0, r0) = self.cell(center - d);
        let (c1, r1) = self.cell(center + d);
        let mut out = Vec::new();
        for r in r0..=r1 {
            for c in c0..=c1 {
                out.extend(&self.buckets[(r * self.columns + c) as usize]);
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

fn dot(a: Vec2, b: Vec2) -> Fixed {
    a.x * b.x + a.y * b.y
}

/// Right-hand side of a facing (as in the hit boxes).
pub(super) fn right_of(f: Vec2) -> Vec2 {
    Vec2::new(-f.y, f.x)
}

/// Distance from `p` to the ground shape of an object (0 inside).
pub(super) fn distance_to_shape(
    p: Vec2,
    object: &crate::objects::MapObject,
    shape: Shape,
) -> Fixed {
    let rel = p - object.position;
    match shape {
        Shape::Circle { radius } => (rel.length() - radius).max(Fixed::ZERO),
        // The tower's feet (prompt 135): the nearest foot.
        Shape::Feet { .. } => object
            .parts(shape)
            .map(|(o, s)| distance_to_shape(p, &o, s))
            .min()
            .unwrap_or(Fixed::ZERO),
        Shape::Box {
            half_length,
            half_width,
        } => {
            let (forward, right) = object.axes();
            let a = (dot(rel, forward).abs() - half_length).max(Fixed::ZERO);
            let b = (dot(rel, right).abs() - half_width).max(Fixed::ZERO);
            Vec2::new(a, b).length()
        }
    }
}

/// Cover spots behind an object as seen along `facing`: one behind a round
/// object, a line along a box's long side every `spacing`.
pub(super) fn spots_behind(
    object: &crate::objects::MapObject,
    shape: Shape,
    facing: Vec2,
    gap: Fixed,
    spacing: Fixed,
    out: &mut Vec<Vec2>,
) {
    match shape {
        Shape::Circle { radius } => out.push(object.position - facing.scale(radius + gap)),
        // The tower's feet (prompt 135): behind each foot.
        Shape::Feet { .. } => {
            for (o, s) in object.parts(shape) {
                spots_behind(&o, s, facing, gap, spacing, out);
            }
        }
        Shape::Box {
            half_length,
            half_width,
        } => {
            let (forward, right) = object.axes();
            // The axis that runs across the facing carries the line.
            let (along, half_along, depth, half_depth) =
                if dot(forward, facing).abs() <= dot(right, facing).abs() {
                    (forward, half_length, right, half_width)
                } else {
                    (right, half_width, forward, half_length)
                };
            let side = if dot(depth, facing) >= Fixed::ZERO {
                -Fixed::ONE
            } else {
                Fixed::ONE
            };
            let back = object.position + depth.scale(side * (half_depth + gap));
            let steps = (half_along * 2 / spacing).to_num::<i64>().clamp(0, 16);
            for k in 0..=steps {
                let t = if steps == 0 {
                    Fixed::ZERO
                } else {
                    -half_along + half_along * 2 * Fixed::from_num(k) / Fixed::from_num(steps)
                };
                out.push(back + along.scale(t));
            }
        }
    }
}

impl Sim {
    /// Infantry state of a new unit of type `t` at `position`, or `None`
    /// for vehicles.
    pub(super) fn new_squad(
        rt: &InfantryRt,
        t: usize,
        position: Vec2,
        facing: Vec2,
        soldier_hp: u32,
        map: &Map,
    ) -> Option<Box<Squad>> {
        let ty = rt.types[t].as_ref()?;
        let right = right_of(facing);
        let soldiers = ty
            .places
            .iter()
            .map(|&(f, r)| {
                let mut p = position + facing.scale(f) + right.scale(r);
                if !map.contains(p) {
                    p = position;
                }
                Soldier {
                    position: p,
                    height: map.height_at(p),
                    hp: soldier_hp,
                    spot: None,
                    cover: None,
                    knocked: 0,
                    knock_from: Vec2::ZERO,
                    throw_from: Vec2::ZERO,
                    throw_tick: 0,
                    flight: 0,
                    wound: super::care::Wound::default(),
                    down: 0,
                    up: 0,
                    speed: Fixed::ZERO,
                    lag: 0,
                    was_moving: false,
                }
            })
            .collect();
        Some(Box::new(Squad {
            soldiers,
            stance: Stance::Stand,
            order: StanceOrder::Auto,
            changing: 0,
            suppressed: 0,
            garrison: None,
            door: position,
            enter: None,
            turn: 0,
            spots_at: None,
            tactics: super::tactics::Tactics::default(),
            trail: Vec::new(),
        }))
    }

    /// Condition of building `object`: the damage stage of prompt 020
    /// (a destroyed building is a ruin; a placed `Ruin` variant starts as
    /// one).
    pub fn building_condition(&self, object: u32) -> BuildingCondition {
        match self.object_stage(object) {
            Some(crate::destruction::ObjectStage::Destroyed) => BuildingCondition::Ruin,
            Some(crate::destruction::ObjectStage::Damaged) => BuildingCondition::Damaged,
            _ => BuildingCondition::Intact,
        }
    }

    /// Whether map object `object` still gives cover: not destroyed, or a
    /// ruin (felled trees, flattened fences and burnt bushes give none).
    pub(super) fn gives_cover(&self, object: u32) -> bool {
        self.object_stage(object) != Some(crate::destruction::ObjectStage::Destroyed)
            || self.object_is_ruin(object)
    }

    /// Soldiers of `player` in building `object`.
    pub fn building_occupants(&self, object: u32) -> (Option<PlayerId>, u32) {
        let mut owner = None;
        let mut count = 0;
        for u in &self.units {
            if let Some(s) = &u.squad
                && u.alive()
                && s.garrison == Some(object)
            {
                owner = Some(u.owner);
                count += s.alive_count();
            }
        }
        (owner, count)
    }

    /// Soldier capacity of building `object`, if infantry can occupy it.
    pub fn building_capacity(&self, object: u32) -> Option<u32> {
        self.infantry
            .building(&self.map, object)
            .map(|b| b.capacity)
    }

    /// The building infantry can occupy whose ground shape contains `p`, if
    /// any. Queries the spatial infantry bucket index instead of scanning
    /// every map object.
    pub fn building_at(&self, p: Vec2) -> Option<u32> {
        let map = &self.map;
        let kinds = map.object_kinds();
        let objects = map.objects();
        let contains = |i: u32| -> bool {
            if self.building_capacity(i).is_none() {
                return false;
            }
            let o = objects[i as usize];
            let rel = p - o.position;
            match kinds[usize::from(o.kind)].shape {
                Shape::Circle { radius } => rel.length() <= radius,
                shape @ Shape::Feet { .. } => o
                    .parts(shape)
                    .any(|(f, s)| distance_to_shape(p, &f, s) == Fixed::ZERO),
                Shape::Box {
                    half_length,
                    half_width,
                } => {
                    let (forward, right) = o.axes();
                    let along = rel.x * forward.x + rel.y * forward.y;
                    let across = rel.x * right.x + rel.y * right.y;
                    along.abs() <= half_length && across.abs() <= half_width
                }
            }
        };
        if self
            .infantry
            .building
            .iter()
            .zip(&self.infantry.cover_spot)
            .all(|(b, &c)| b.is_none() || c)
        {
            let (c, r) = self.infantry.index.cell(p);
            let idx = (r * self.infantry.index.columns + c) as usize;
            self.infantry.index.buckets[idx]
                .iter()
                .copied()
                .find(|&i| contains(i))
        } else {
            (0u32..objects.len() as u32).find(|&i| contains(i))
        }
    }

    /// The building of squad `i` became a ruin: every occupant dies with
    /// `collapse_loss_pct`; the survivors stay in the rubble at their
    /// window spots (a squad in a ruin, no longer garrisoned).
    fn collapse(&mut self, i: usize) {
        let loss = self.infantry.rules.building.collapse_loss_pct;
        let unit = &mut self.units[i];
        let squad = unit.squad.as_mut().expect("checked");
        for soldier in squad.soldiers.iter_mut().filter(|s| s.alive()) {
            if self.rng.below(100) < loss {
                soldier.hp = 0;
            }
        }
        unit.hp = squad.soldiers.iter().map(|s| s.hp).sum();
        squad.garrison = None;
        squad.spots_at = Some(unit.position);
        unit.elevation_mm = 0;
        unit.vision_dirty = true;
        if unit.hp == 0 {
            let (id, at) = (unit.id, unit.position);
            let z = unit.height;
            self.destroy(i, id, crate::combat::Vec3::new(at.x, at.y, z));
        }
    }

    /// Soldiers standing inside the ground shape of map object `object`
    /// (a ruin), as (unit index, soldier index).
    pub(super) fn soldiers_in(&self, object: u32) -> Vec<(usize, usize)> {
        let o = self.map.objects()[object as usize];
        let shape = self.map.object_kinds()[usize::from(o.kind)].shape;
        let reach = o.half_extent(shape);
        let mut out = Vec::new();
        for (j, u) in self.units.iter().enumerate() {
            let Some(s) = &u.squad else { continue };
            if !u.alive() || s.garrison.is_some() {
                continue;
            }
            let d = u.position - o.position;
            if d.x.abs() > reach.x + u.spread || d.y.abs() > reach.y + u.spread {
                continue;
            }
            for (k, x) in s.soldiers.iter().enumerate() {
                if x.alive() && distance_to_shape(x.position, &o, shape) == Fixed::ZERO {
                    out.push((j, k));
                }
            }
        }
        out
    }

    /// Drops a pending order to enter a building (`Stop`).
    pub(super) fn cancel_enter(&mut self, index: usize) {
        if let Some(s) = &mut self.units[index].squad {
            s.enter = None;
        }
    }

    /// `SetStance` for one unit.
    pub(super) fn set_stance(&mut self, index: usize, order: StanceOrder) {
        if let Some(s) = &mut self.units[index].squad {
            s.order = order;
        }
    }

    /// `Garrison` for the listed (owned, living) units.
    pub(super) fn order_garrison(&mut self, indices: &[usize], building: u32) {
        let Some(object) = self.map.objects().get(building as usize).copied() else {
            return;
        };
        if self.infantry.building(&self.map, building).is_none() {
            return;
        }
        // A ruin cannot be occupied: the squads move into the rubble and
        // take cover there.
        let ruin = self.building_condition(building) == BuildingCondition::Ruin;
        for &i in indices {
            if self.units[i].squad.is_none() {
                continue;
            }
            if self.units[i].squad.as_ref().and_then(|s| s.garrison) == Some(building) {
                continue;
            }
            self.leave_building(i);
            let unit = &mut self.units[i];
            unit.combat.attack = None;
            if let Some(s) = &mut unit.squad {
                s.enter = (!ruin).then_some(building);
            }
            let id = self.paths.request(
                (&self.map, &self.terrain),
                unit.position,
                object.position,
                unit.unit_type as usize,
                vec![(unit.id, Vec2::ZERO)],
            );
            unit.target = Some(object.position);
            unit.route = Route::Waiting(id);
            unit.replans = 0;
        }
    }

    /// Takes unit `i` out of its building (to where it entered), and drops
    /// a pending order to enter one.
    pub(super) fn leave_building(&mut self, i: usize) {
        let old_garrison = self.units[i].squad.as_ref().and_then(|s| s.garrison);
        let was_entering = self.units[i]
            .squad
            .as_ref()
            .is_some_and(|s| s.enter.is_some());
        let map = &self.map;
        let unit = &mut self.units[i];
        let Some(s) = &mut unit.squad else {
            return;
        };
        s.enter = None;
        if s.garrison.take().is_none() {
            if was_entering {
                self.note_left_building(i, None);
            }
            return;
        }
        let door = s.door;
        for soldier in &mut s.soldiers {
            soldier.position = door;
            soldier.height = map.height_at(door);
            soldier.spot = None;
            soldier.cover = None;
            soldier.speed = Fixed::ZERO;
            soldier.lag = 0;
            soldier.was_moving = false;
        }
        s.spots_at = None;
        s.trail.clear();
        unit.position = door;
        unit.height = map.height_at(door);
        unit.elevation_mm = 0;
        unit.vision_dirty = true;
        self.note_left_building(i, old_garrison);
    }

    /// Puts every soldier of squad `i` at `at`, out of cover (mounting and
    /// dismounting, prompt 034).
    pub(super) fn set_squad_at(&mut self, i: usize, at: Vec2) {
        let height = self.map.height_at(at);
        let Some(s) = &mut self.units[i].squad else {
            return;
        };
        for soldier in &mut s.soldiers {
            soldier.position = at;
            soldier.height = height;
            soldier.spot = None;
            soldier.cover = None;
        }
        s.spots_at = None;
    }

    /// Stances and speed factors of every squad, before firing and moving.
    pub(super) fn update_stances(&mut self) {
        // Squads lining up to climb aboard walk upright (prompt 163).
        let mounting = self.squads_lining_up();
        let again = self.tactics.again;
        // Squads behind a tank in a fight move crouched (prompt 198).
        let crouch: Vec<bool> = (0..self.units.len())
            .map(|i| self.units[i].drill.escort.is_some() && self.escort_crouches(i))
            .collect();
        for (unit, crouch) in self.units.iter_mut().zip(crouch) {
            if !unit.alive() {
                continue;
            }
            let moving = matches!(unit.route, Route::Following { .. })
                || mounting.binary_search(&unit.id).is_ok();
            let Some(s) = &mut unit.squad else {
                continue;
            };
            let ty = self.infantry.types[unit.unit_type as usize]
                .as_ref()
                .expect("squads have infantry types");
            s.suppressed = s.suppressed.saturating_sub(1);
            s.changing = s.changing.saturating_sub(1);
            for soldier in &mut s.soldiers {
                soldier.knocked = soldier.knocked.saturating_sub(1);
                // Up again from hitting the dirt: some time before the
                // next (prompt 196).
                soldier.up = soldier.up.saturating_sub(1);
                if soldier.down == 1 {
                    soldier.up = again;
                }
                soldier.down = soldier.down.saturating_sub(1);
            }
            if s.tactics.retreating {
                // Retreating squads run upright without stance-change pauses (prompt 234).
                s.stance = Stance::Stand;
                s.changing = 0;
                unit.speed_pct = self.infantry.rules.stance.values(Stance::Stand).speed_pct;
                continue;
            }
            let wanted = if s.garrison.is_some() {
                Stance::Stand
            } else {
                match s.order {
                    StanceOrder::Fixed(stance) => stance,
                    StanceOrder::Auto if moving && crouch => Stance::Kneel,
                    StanceOrder::Auto if moving => Stance::Stand,
                    StanceOrder::Auto if s.suppressed > 0 => Stance::Prone,
                    StanceOrder::Auto => Stance::Kneel,
                }
            };
            // Pinned, close firefights, moving in contact (prompt 047).
            let wanted = super::tactics::auto_stance(s, moving, wanted);
            if wanted != s.stance && s.changing == 0 {
                s.stance = wanted;
                s.changing = ty.change_ticks;
            }
            unit.speed_pct = if s.changing > 0 {
                0
            } else {
                self.infantry.rules.stance.values(s.stance).speed_pct
            };
        }
    }

    /// After movement: soldiers follow their places (or cover spots),
    /// squads enter buildings.
    pub(super) fn update_squads(&mut self) {
        for i in 0..self.units.len() {
            if self.units[i].squad.is_none()
                || !self.units[i].alive()
                || super::transport::aboard(&self.units[i])
            {
                continue;
            }
            // A building that collapses around its occupants (prompt 020).
            if let Some(b) = self.units[i].squad.as_ref().and_then(|s| s.garrison)
                && self.building_condition(b) == BuildingCondition::Ruin
            {
                self.collapse(i);
                if !self.units[i].alive() {
                    continue;
                }
            }
            self.try_enter(i);
            let standing = self.units[i].route == Route::None;
            let garrisoned = self.units[i]
                .squad
                .as_ref()
                .is_some_and(|s| s.garrison.is_some());
            if standing && !garrisoned {
                let at = self.units[i].position;
                if self.units[i]
                    .squad
                    .as_ref()
                    .is_some_and(|s| s.spots_at != Some(at))
                {
                    self.choose_spots(i);
                }
            }
            self.update_squad_trail(i);
            self.follow_places(i, standing);
        }
    }

    /// Enters the pending building of unit `i` once it is close enough, if
    /// there is room and no enemy inside; gives up when it stopped short.
    fn try_enter(&mut self, i: usize) {
        let Some(building) = self.units[i].squad.as_ref().and_then(|s| s.enter) else {
            return;
        };
        let object = self.map.objects()[building as usize];
        let kind = &self.map.object_kinds()[usize::from(object.kind)];
        let near = distance_to_shape(self.units[i].position, &object, kind.shape)
            <= mm(self.infantry.rules.building.enter_mm);
        if !near {
            if self.units[i].route == Route::None
                && let Some(s) = &mut self.units[i].squad
            {
                s.enter = None;
            }
            return;
        }
        let (owner, inside) = self.building_occupants(building);
        let capacity = self.building_capacity(building).unwrap_or(0);
        let unit = &self.units[i];
        let squad = unit.squad.as_ref().expect("checked");
        let fits = owner.is_none_or(|o| o == unit.owner)
            && inside + squad.alive_count() <= capacity
            && self.building_condition(building) != BuildingCondition::Ruin;
        let (shape, height) = (kind.shape, kind.height);
        let map = &self.map;
        let unit = &mut self.units[i];
        if fits {
            stop(unit);
        }
        let position = unit.position;
        let squad = unit.squad.as_mut().expect("checked");
        squad.enter = None;
        if !fits {
            return;
        }
        squad.door = position;
        squad.garrison = Some(building);
        squad.spots_at = None;
        // Windows: points around the walls, 1 m inside, by soldier index.
        let windows = windows(&object, shape, squad.soldiers.len());
        for (soldier, w) in squad.soldiers.iter_mut().zip(windows) {
            soldier.position = w;
            soldier.height = map.height_at(w);
            soldier.spot = Some(w);
            soldier.cover = None;
        }
        unit.position = object.position;
        unit.height = map.height_at(object.position);
        // Observers look out of the upper windows, just over the roof.
        let eye = super::vision::eye_mm(height) + 500;
        unit.elevation_mm = eye;
        unit.vision_dirty = true;
    }

    /// Picks cover spots near every soldier's formation place.
    fn choose_spots(&mut self, i: usize) {
        if self.spots_in_ruin(i) {
            return;
        }
        let ty = self.infantry.types[self.units[i].unit_type as usize]
            .as_ref()
            .expect("squads have infantry types");
        let places: Vec<Option<(Fixed, Fixed)>> = ty.places.iter().copied().map(Some).collect();
        self.choose_spots_for(i, &places);
        let center = self.units[i].position;
        if let Some(s) = &mut self.units[i].squad {
            s.spots_at = Some(center);
        }
    }

    /// Formation place of soldier `k` of squad `i`: (forward, right).
    pub(super) fn formation_place(&self, i: usize, k: usize) -> (Fixed, Fixed) {
        self.infantry.types[self.units[i].unit_type as usize]
            .as_ref()
            .and_then(|t| t.places.get(k).copied())
            .unwrap_or((Fixed::ZERO, Fixed::ZERO))
    }

    /// Number of cover spots of objects (and craters) within `half` of
    /// `center` (prompt 047: where a bound ends).
    pub(super) fn cover_spots_near(&self, center: Vec2, half: Fixed) -> u32 {
        let objects = self
            .infantry
            .index
            .near(center, half)
            .into_iter()
            .filter(|&o| {
                let kind = usize::from(self.map.objects()[o as usize].kind);
                self.infantry.cover_spot[kind] && self.gives_cover(o)
            })
            .count();
        let craters = self.crater_spots(center, half).len().min(8);
        u32::try_from(objects + craters).unwrap_or(u32::MAX)
    }

    /// Picks cover spots near the given places (forward, right) of the
    /// soldiers of squad `i`; soldiers without a place keep their spot
    /// (prompt 047: only the moving fire team takes new spots).
    pub(super) fn choose_spots_for(&mut self, i: usize, wanted: &[Option<(Fixed, Fixed)>]) {
        let rules = &self.infantry.rules.cover;
        let (gap, spacing, search) = (
            mm(rules.gap_mm),
            mm(rules.spot_spacing_mm),
            mm(rules.search_mm),
        );
        let unit = &self.units[i];
        let ty = self.infantry.types[unit.unit_type as usize]
            .as_ref()
            .expect("squads have infantry types");
        let facing = unit.facing;
        let right = right_of(facing);
        let center = unit.position;
        let profile = unit.unit_type as usize;
        let kinds = self.map.object_kinds();
        let objects = self.map.objects();
        let mut spots: Vec<(Vec2, Option<u32>)> = Vec::new();
        let mut buffer = Vec::new();
        for o in self.infantry.index.near(center, ty.spread / 2 + search) {
            let object = &objects[o as usize];
            let kind_index = usize::from(object.kind);
            if !self.infantry.cover_spot[kind_index] || !self.gives_cover(o) {
                continue;
            }
            buffer.clear();
            let grid_ref = &self.paths.grid;
            let map_ref = &self.map;
            super::infantry_motion::spots_behind_passable(
                object,
                kinds[kind_index].shape,
                facing,
                gap,
                spacing,
                |p| map_ref.contains(p) && grid_ref.passable_for(profile, p),
                &mut buffer,
            );
            spots.extend(buffer.iter().map(|&p| (p, Some(o))));
        }
        // Craters (prompt 021): spots without an object, cover all round.
        let crater_spots = self.crater_spots(center, ty.spread / 2 + search);
        spots.extend(crater_spots.into_iter().map(|p| (p, None)));
        // Firing positions of trenches and MG nests (prompt 052).
        let trench_spots = self.trench_spots(center, ty.spread / 2 + search, facing);
        spots.extend(trench_spots.into_iter().map(|p| (p, None)));
        // Cover spots behind engineer-built sandbag walls (prompt 235).
        let sandbag_spots = self.sandbag_spots(center, ty.spread / 2 + search, facing);
        spots.extend(sandbag_spots.into_iter().map(|p| (p, None)));
        let grid = &self.paths.grid;
        let map = &self.map;
        spots.retain(|&(p, _)| map.contains(p) && grid.passable_for(profile, p));
        let unit = &mut self.units[i];
        let squad = unit.squad.as_mut().expect("checked");
        // Spots kept by soldiers without a new place are taken.
        let mut used: Vec<bool> = spots
            .iter()
            .map(|&(p, _)| {
                squad
                    .soldiers
                    .iter()
                    .zip(wanted)
                    .any(|(s, w)| w.is_none() && s.spot == Some(p))
            })
            .collect();
        for (soldier, place) in squad.soldiers.iter_mut().zip(wanted) {
            let Some((f, r)) = *place else {
                continue;
            };
            let place = center + facing.scale(f) + right.scale(r);
            let best = spots
                .iter()
                .enumerate()
                .filter(|&(k, _)| !used[k])
                .map(|(k, &(p, o))| ((p - place).length(), k, p, o))
                .filter(|&(d, ..)| d <= search)
                .min_by_key(|&(d, k, ..)| (d, k));
            match best {
                Some((_, k, p, o)) => {
                    used[k] = true;
                    soldier.spot = Some(p);
                    soldier.cover = o;
                }
                None => {
                    soldier.spot = None;
                    soldier.cover = None;
                }
            }
        }
        squad.spots_at = None;
    }

    /// A squad standing in a ruin (prompt 020) spreads its soldiers over
    /// the rubble, 1 m inside the walls like occupants at windows. Returns
    /// whether it did.
    fn spots_in_ruin(&mut self, i: usize) -> bool {
        let center = self.units[i].position;
        let ruin = self
            .infantry
            .index
            .near(center, Fixed::ONE)
            .into_iter()
            .find(|&o| {
                let object = self.map.objects()[o as usize];
                let shape = self.map.object_kinds()[usize::from(object.kind)].shape;
                self.object_is_ruin(o) && distance_to_shape(center, &object, shape) == Fixed::ZERO
            });
        let Some(ruin) = ruin else {
            return false;
        };
        let object = self.map.objects()[ruin as usize];
        let shape = self.map.object_kinds()[usize::from(object.kind)].shape;
        let unit = &mut self.units[i];
        let squad = unit.squad.as_mut().expect("checked");
        let spots = windows(&object, shape, squad.soldiers.len());
        for (soldier, spot) in squad.soldiers.iter_mut().zip(spots) {
            soldier.spot = Some(spot);
            soldier.cover = Some(ruin);
        }
        squad.spots_at = Some(center);
        true
    }

    /// Moves the soldiers of unit `i` towards their places.
    fn follow_places(&mut self, i: usize, standing: bool) {
        let unit = &self.units[i];
        let ty = self.infantry.types[unit.unit_type as usize]
            .as_ref()
            .expect("squads have infantry types");
        let rules = &self.infantry.rules;
        let speed = unit.speed_road
            * Fixed::from_num(rules.formation.catch_up_pct)
            * Fixed::from_num(
                rules
                    .stance
                    .values(unit.squad.as_ref().expect("checked").stance)
                    .speed_pct,
            )
            / 10_000;
        // Running and out of breath (prompt 196), or retreating (prompt 234).
        let tactics = &unit.squad.as_ref().expect("checked").tactics;
        let rush = &self.tactics.rules.rush;
        let speed = if tactics.retreating {
            speed * Fixed::from_num(self.tactics.rules.retreat.speed_pct) / 100
        } else if tactics.running {
            speed * Fixed::from_num(rush.speed_pct) / 100
        } else if tactics.tired {
            speed * Fixed::from_num(rush.tired_speed_pct) / 100
        } else {
            speed
        };
        // Soldiers settle even while the squad changes its stance.
        let speed = speed.max(unit.speed_offroad / 4);
        let (facing, center, profile) = (unit.facing, unit.position, unit.unit_type as usize);
        let right = right_of(facing);
        let grid: &PathGrid = &self.paths.grid;
        let map = &self.map;
        let terrain = &self.terrain;
        let ok = |p: Vec2| {
            map.contains(p)
                && terrain.types[usize::from(map.terrain_at(p))].passable
                && grid.passable_for(profile, p)
        };
        let spacing = mm(rules.formation.spacing_mm);
        let (overrun, dodge_step) = (&self.overrun, self.dodge_step());
        // Soldiers holding while their fire team bounds stay within the
        // squad's reach (hit tests look that far around it).
        let hold_limit = self.units[i].spread - Fixed::ONE;
        // In two files behind the tank the squad escorts (prompt 198), as
        // far as the squad's reach allows.
        let files: Vec<Vec2> = match self.escort_file(i) {
            Some((front, forward)) => {
                let n = self.units[i].squad.as_ref().map_or(0, |s| s.soldiers.len());
                let at: Vec<Vec2> = (0..n)
                    .map(|m| self.escort_place(front, forward, m))
                    .collect();
                let reach = at.iter().all(|&p| (p - center).length() <= hold_limit);
                if reach {
                    at
                } else {
                    // Centered on the squad instead.
                    let mid = at.iter().fold(Vec2::ZERO, |sum, &p| sum + p);
                    let count = Fixed::from_num(u32::try_from(n.max(1)).unwrap_or(1));
                    let shift = center - Vec2::new(mid.x / count, mid.y / count);
                    at.into_iter().map(|p| p + shift).collect()
                }
            }
            None => Vec::new(),
        };
        // Moving under fire near a sheltered wall: press single-file along it.
        let wall_hug = if files.is_empty() {
            self.wall_hug_places(i)
        } else {
            None
        };
        let wall_obj = wall_hug.as_ref().map(|&(_, obj)| obj);
        let wall_places = wall_hug.map(|(pts, _)| pts).unwrap_or_default();
        // Marching with no enemy in sight: single-file or staggered 2-file column.
        let column_places = if files.is_empty() && wall_places.is_empty() {
            self.march_column_places(i).unwrap_or_default()
        } else {
            Vec::new()
        };
        let motion_rt = self.tactics.infantry_motion;
        let tick = self.tick;
        let unit_id = self.units[i].id.0;
        let lining_up = self.transport_busy(self.units[i].id);
        let prev_positions: Vec<(Vec2, bool)> = self.units[i]
            .squad
            .as_ref()
            .expect("checked")
            .soldiers
            .iter()
            .map(|s| (s.position, s.alive()))
            .collect();
        let squad = self.units[i].squad.as_mut().expect("checked");
        if squad.garrison.is_some() {
            return;
        }
        if let Some(obj) = wall_obj {
            squad.tactics.wall_cover = Some(obj);
        }
        let (bound, pinned, retreating) = (
            squad.tactics.bound,
            squad.tactics.pinned,
            squad.tactics.retreating,
        );
        let n = squad.soldiers.len();
        let mut living = 0;
        for (k, (soldier, &(f, r))) in squad.soldiers.iter_mut().zip(&ty.places).enumerate() {
            let living_rank = living;
            let file_place = soldier
                .alive()
                .then(|| files.get(living_rank).copied())
                .flatten();
            let wall_place = soldier
                .alive()
                .then(|| wall_places.get(living_rank).copied())
                .flatten();
            let col_place = soldier
                .alive()
                .then(|| column_places.get(living_rank).copied())
                .flatten();
            living += usize::from(soldier.alive());
            let follow = if retreating {
                Follow::Formation { standing: false }
            } else {
                super::tactics::follow(bound, pinned, (k, n), standing, spacing)
            };
            // Knocked-down soldiers lie where the blast threw them; the
            // wounded and their helpers are placed by `sim/care.rs`.
            if !soldier.alive() || soldier.knocked > 0 || soldier.wound.held {
                soldier.speed = Fixed::ZERO;
                soldier.lag = 0;
                soldier.was_moving = false;
                continue;
            }
            // Out of the lane of a vehicle that is about to run him over
            // (prompt 093), instead of to his place.
            if let Some(aside) = overrun.dodge(i, k) {
                let next = soldier.position + aside.scale(dodge_step);
                if ok(next) || !ok(soldier.position) {
                    soldier.position = next;
                    soldier.height = map.height_at(next);
                }
                soldier.lag = 0;
                soldier.was_moving = true;
                continue;
            }
            // Down under close fire (prompt 196): he lies where he is,
            // unless the squad has gone on too far.
            if soldier.down > 0 {
                if (soldier.position - center).length() <= hold_limit {
                    soldier.speed = Fixed::ZERO;
                    soldier.was_moving = false;
                    continue;
                }
                soldier.down = 0;
            }
            let place = center + facing.scale(f) + right.scale(r);
            let mut in_column_or_wall = false;
            let bound_settling = matches!(follow, Follow::Line { spot: true, .. });
            // Fire teams (prompt 047), escort files, wall-hugging and march columns.
            let mut wanted = match follow {
                Follow::Hold if (soldier.position - center).length() <= hold_limit => {
                    soldier.speed = Fixed::ZERO;
                    soldier.was_moving = false;
                    continue;
                }
                Follow::Formation { standing: false } if file_place.is_some() => {
                    file_place.unwrap_or(place)
                }
                Follow::Formation { standing: false } if wall_place.is_some() => {
                    in_column_or_wall = true;
                    wall_place.unwrap_or(place)
                }
                Follow::Formation { standing: false } if col_place.is_some() => {
                    in_column_or_wall = true;
                    col_place.unwrap_or(place)
                }
                Follow::Hold | Follow::Formation { standing: false } => place,
                Follow::Formation { standing: true } => soldier.spot.unwrap_or(place),
                Follow::Line {
                    forward,
                    right: side,
                    spot,
                } => match soldier.spot {
                    Some(s) if spot => s,
                    _ => center + facing.scale(forward) + right.scale(side),
                },
            };
            // Organic deterministic drift so soldiers do not march in a rigid grid
            // (skipped while tightly shadowing a tank hull in escort files or
            // settling into a bounding overwatch line).
            if motion_rt.enabled
                && file_place.is_none()
                && !bound_settling
                && !retreating
                && !lining_up
                && soldier.spot.is_none()
                && motion_rt.jitter > Fixed::ZERO
            {
                let jitter = if wall_place.is_some() {
                    motion_rt.jitter / 2
                } else if in_column_or_wall {
                    motion_rt.jitter * 3 / 4
                } else {
                    motion_rt.jitter
                };
                let (of, ol) =
                    super::infantry_motion::organic_offset(unit_id, k, tick, !standing, jitter);
                let shifted = wanted + facing.scale(of) + right.scale(ol);
                if (shifted - center).length() <= hold_limit {
                    wanted = shifted;
                }
            }
            // Smart passable projection: step back toward center instead of
            // collapsing straight onto `center` and stacking soldiers.
            let wanted = if ok(wanted) {
                wanted
            } else if motion_rt.enabled {
                let mut found = center;
                for frac in [3, 2, 1] {
                    let probe = center + (wanted - center).scale(Fixed::from_num(frac) / 4);
                    if ok(probe) {
                        found = probe;
                        break;
                    }
                }
                found
            } else {
                center
            };
            // Personal-space repulsion between living comrades of the same squad
            // (skipped inside tight tank-escort files and settled cover spots).
            let wanted = if motion_rt.enabled
                && file_place.is_none()
                && motion_rt.personal_space > Fixed::ZERO
                && !lining_up
                && !soldier.at_spot()
            {
                let mut push = Vec2::ZERO;
                let ps = motion_rt.personal_space;
                let cur = prev_positions[k].0;
                for (other_k, &(other_p, other_alive)) in prev_positions.iter().enumerate() {
                    if other_k == k || !other_alive {
                        continue;
                    }
                    let d = cur - other_p;
                    if d.x.abs() >= ps || d.y.abs() >= ps {
                        continue;
                    }
                    let dist = d.length();
                    if dist >= ps {
                        continue;
                    }
                    let away = if dist == Fixed::ZERO {
                        if k < other_k {
                            right
                        } else {
                            Vec2::ZERO - right
                        }
                    } else {
                        Vec2::new(d.x / dist, d.y / dist)
                    };
                    let w = (ps - dist) / ps;
                    push = push + away.scale(w * (ps / 2));
                }
                if push != Vec2::ZERO {
                    let nudged = wanted + push;
                    if ok(nudged) && (nudged - center).length() <= hold_limit {
                        nudged
                    } else {
                        wanted
                    }
                } else {
                    wanted
                }
            } else {
                wanted
            };
            let delta = wanted - soldier.position;
            let distance = delta.length();
            let snap_eps = Fixed::from_num(5) / 100;
            if distance == Fixed::ZERO || (motion_rt.enabled && distance <= snap_eps) {
                if distance > Fixed::ZERO && (ok(wanted) || !ok(soldier.position)) {
                    soldier.position = wanted;
                    soldier.height = map.height_at(wanted);
                }
                soldier.speed = Fixed::ZERO;
                soldier.lag = 0;
                soldier.was_moving = false;
                continue;
            }
            if !motion_rt.enabled || file_place.is_some() || retreating || lining_up {
                let next = if distance <= speed {
                    wanted
                } else {
                    soldier.position
                        + Vec2::new(delta.x / distance, delta.y / distance).scale(speed)
                };
                if ok(next) || !ok(soldier.position) {
                    soldier.position = next;
                    soldier.height = map.height_at(next);
                }
                soldier.speed = speed.min(distance);
                soldier.lag = 0;
                soldier.was_moving = true;
                continue;
            }
            // Staggered start lag when stepping off from rest.
            if !soldier.was_moving
                && soldier.lag == 0
                && !standing
                && distance > Fixed::from_num(35) / 100
            {
                let delay = super::infantry_motion::start_lag_for(
                    unit_id,
                    k,
                    living_rank,
                    motion_rt.start_lag_ticks,
                );
                if delay > 0 {
                    soldier.lag = delay;
                    soldier.was_moving = true;
                }
            }
            if soldier.lag > 0 {
                soldier.lag -= 1;
                soldier.speed = Fixed::ZERO;
                continue;
            }
            // Individual pace spread; lagging soldiers catch up briskly.
            let mut pace_pct =
                super::infantry_motion::pace_factor_pct(unit_id, k, motion_rt.pace_var_pct);
            if distance > Fixed::from_num(25) / 10 && pace_pct < 100 {
                pace_pct = 100;
            }
            let max_step = speed * Fixed::from_num(pace_pct) / 100;
            let desired = if standing && distance < Fixed::ONE {
                (max_step * distance).max(Fixed::from_num(3) / 100)
            } else {
                max_step
            };
            let accel = motion_rt.soldier_accel.max(Fixed::from_bits(1));
            if soldier.speed < desired {
                soldier.speed = (soldier.speed + accel).min(desired);
            } else {
                soldier.speed = (soldier.speed - accel * 2).max(desired);
            }
            let step_len = soldier.speed.min(distance);
            let dir = Vec2::new(delta.x / distance, delta.y / distance);
            let direct = if distance <= step_len {
                wanted
            } else {
                soldier.position + dir.scale(step_len)
            };
            let next = if ok(direct) || !ok(soldier.position) {
                Some(direct)
            } else {
                // Smooth obstacle sliding around building corners.
                let step = dir.scale(step_len);
                let slide_x = soldier.position + Vec2::new(step.x, Fixed::ZERO);
                let slide_y = soldier.position + Vec2::new(Fixed::ZERO, step.y);
                let [a1, a2] = super::angled(dir);
                let candidates = [
                    (step.x.abs() * 4 >= step_len).then_some(slide_x),
                    (step.y.abs() * 4 >= step_len).then_some(slide_y),
                    Some(soldier.position + a1.scale(step_len)),
                    Some(soldier.position + a2.scale(step_len)),
                ];
                candidates.into_iter().flatten().find(|&p| ok(p))
            };
            if let Some(next) = next {
                soldier.position = next;
                soldier.height = map.height_at(next);
                soldier.was_moving = true;
            } else {
                soldier.speed = Fixed::ZERO;
            }
        }
    }

    /// Marks squads near `point` as under fire (rounds of other players)
    /// and suppresses them (prompt 047). A round of an automatic weapon
    /// (`automatic`) or a heavy one throws the soldiers within
    /// `drop.burst_mm` down (prompt 196).
    pub(super) fn near_miss(
        &mut self,
        point: Vec2,
        back: Vec2,
        shooter: UnitId,
        caliber_mm_x10: u32,
        automatic: bool,
    ) {
        let owner = match self.units.binary_search_by_key(&shooter, |u| u.id) {
            Ok(k) => self.units[k].owner,
            Err(_) => return,
        };
        let heavy = caliber_mm_x10 >= self.tactics.rules.suppression.heavy_caliber_mm_x10;
        let infantry = self
            .units
            .binary_search_by_key(&shooter, |u| u.id)
            .is_ok_and(|k| self.units[k].squad.is_some());
        if (automatic || heavy) && infantry {
            // Only the squads the burst is aimed at: the shooter's target
            // or one of its machine guns' targets.
            let aimed: Vec<UnitId> = self
                .units
                .binary_search_by_key(&shooter, |u| u.id)
                .ok()
                .map(|k| {
                    let c = &self.units[k].combat;
                    let attack = match c.attack {
                        Some(super::combat::Attack::Unit(id)) => Some(id),
                        _ => None,
                    };
                    attack
                        .into_iter()
                        .chain(c.auto_target)
                        .chain(c.mg_targets.iter().flatten().copied())
                        .collect()
                })
                .unwrap_or_default();
            let burst = mm(self.tactics.rules.drop.burst_mm);
            self.hit_the_dirt(point, burst, Some((owner, &aimed)));
        }
        let radius = mm(self.infantry.rules.stance.near_miss_mm);
        let threat_dir = crate::formation::normalized(back);
        let threat_ticks = if self.tactics.infantry_motion.enabled {
            self.tactics.infantry_motion.threat_remember
        } else {
            0
        };
        for unit in &mut self.units {
            if self.teams.allied(unit.owner, owner) || !unit.alive() {
                continue;
            }
            let veterancy = unit.veterancy;
            let Some(s) = &mut unit.squad else {
                continue;
            };
            let ty = self.infantry.types[unit.unit_type as usize]
                .as_ref()
                .expect("squads have infantry types");
            let d = point - unit.position;
            let reach = ty.spread + radius;
            if d.x.abs() > reach || d.y.abs() > reach {
                continue;
            }
            if s.soldiers
                .iter()
                .any(|x| x.alive() && (x.position - point).length() <= radius)
            {
                // Veterans keep their nerve longer (prompt 050).
                s.suppressed = self
                    .experience
                    .suppression_ticks(veterancy, ty.suppressed_ticks);
                self.tactics.near_miss(s, caliber_mm_x10);
                if threat_ticks > 0
                    && let Some(dir) = threat_dir
                {
                    s.tactics.threat_dir = dir;
                    s.tactics.threat_ticks = threat_ticks;
                }
            }
        }
    }
}

impl Sim {
    /// Soldiers within `radius` of `point` throw themselves down (prompt
    /// 196): squads with the automatic stance, not in a building, aboard a
    /// vehicle, lying already or charging in an assault; soldiers at a
    /// cover spot stay in their cover. `shooter`: only enemies of that
    /// player among the units its burst is aimed at (rounds); `None`:
    /// everybody (blasts).
    pub(super) fn hit_the_dirt(
        &mut self,
        point: Vec2,
        radius: Fixed,
        shooter: Option<(PlayerId, &[UnitId])>,
    ) {
        let ticks = self.tactics.drop;
        if self.tactics.rules.drop.enabled == 0 || radius <= Fixed::ZERO || ticks == 0 {
            return;
        }
        let reach = radius + self.unit_grid.max_reach;
        let mut near = Vec::new();
        self.unit_grid.query_sorted(
            point - Vec2::new(reach, reach),
            point + Vec2::new(reach, reach),
            &mut near,
        );
        for &j in &near {
            // Behind the hull of the tank it escorts, a soldier does not
            // throw himself down under bursts (prompt 198).
            let sheltered = if shooter.is_some() {
                self.sheltered_soldiers(j as usize)
            } else {
                Vec::new()
            };
            let unit = &mut self.units[j as usize];
            if !unit.alive()
                || super::transport::aboard(unit)
                || shooter.is_some_and(|(o, aimed)| {
                    self.teams.allied(unit.owner, o) || !aimed.contains(&unit.id)
                })
            {
                continue;
            }
            // A squad standing still lies down under fire anyway (the
            // automatic stance, prompt 022); this is for squads on the move.
            let moving = matches!(unit.route, Route::Following { .. });
            let Some(squad) = &mut unit.squad else {
                continue;
            };
            if !moving
                || squad.order != StanceOrder::Auto
                || squad.garrison.is_some()
                || squad.enter.is_some()
                || squad.tactics.wall_cover.is_some()
                || squad.stance == Stance::Prone
                || squad.tactics.assault
                || squad.tactics.retreating
            {
                continue;
            }
            for (k, s) in squad.soldiers.iter_mut().enumerate() {
                if s.alive()
                    && !sheltered.get(k).copied().unwrap_or(false)
                    && !s.lying()
                    && s.up == 0
                    && !s.wound.held
                    && !s.at_spot()
                    && (s.position - point).length() <= radius
                {
                    s.down = ticks;
                }
            }
        }
    }
}

/// Window spots of a building for `n` soldiers: points 1 m inside its
/// walls, spread around the perimeter.
fn windows(object: &crate::objects::MapObject, shape: Shape, n: usize) -> Vec<Vec2> {
    let inset = Fixed::ONE;
    let (forward, right) = object.axes();
    let (hl, hw) = match shape {
        Shape::Circle { radius } => (radius, radius),
        Shape::Feet {
            half_length,
            half_width,
            ..
        } => (half_length, half_width),
        Shape::Box {
            half_length,
            half_width,
        } => (half_length, half_width),
    };
    let (a, b) = ((hl - inset).max(Fixed::ZERO), (hw - inset).max(Fixed::ZERO));
    // Walk the rectangle's perimeter in n equal steps.
    let perimeter = (a + b) * 4;
    let count = Fixed::from_num(n.max(1));
    (0..n)
        .map(|k| {
            let mut t = perimeter * Fixed::from_num(k) / count + a;
            let (mut u, mut v);
            // Sides: front (+forward), right, back, left.
            if t <= b * 2 {
                (u, v) = (a, t - b);
            } else {
                t -= b * 2;
                if t <= a * 2 {
                    (u, v) = (a - t, b);
                } else {
                    t -= a * 2;
                    if t <= b * 2 {
                        (u, v) = (-a, b - t);
                    } else {
                        t -= b * 2;
                        (u, v) = (-a + t.min(a * 2), -b);
                    }
                }
            }
            if a == Fixed::ZERO {
                u = Fixed::ZERO;
            }
            if b == Fixed::ZERO {
                v = Fixed::ZERO;
            }
            object.position + forward.scale(u) + right.scale(v)
        })
        .collect()
}

/// Whether a unit stands inside a building.
pub(super) fn inside(unit: &Unit) -> bool {
    unit.squad.as_ref().is_some_and(|s| s.garrison.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_put_the_leader_in_front_and_center() {
        let p = places(9, 5, Fixed::from_num(3));
        assert_eq!(p.len(), 9);
        assert_eq!(p[0], (Fixed::from_num(3) / 2, Fixed::ZERO));
        // Back row shifted by half a spacing.
        assert_eq!(p[5].0, -Fixed::from_num(3) / 2);
        let mut lateral: Vec<Fixed> = p[..5].iter().map(|x| x.1).collect();
        lateral.sort();
        assert_eq!(lateral[0], Fixed::from_num(-6));
        assert_eq!(lateral[4], Fixed::from_num(6));
        // One soldier stands on the squad position.
        assert_eq!(places(1, 5, Fixed::ONE), vec![(Fixed::ZERO, Fixed::ZERO)]);
    }

    #[test]
    fn ticks_apply_the_time_factor() {
        assert_eq!(ticks(1000, 20, (2, 1)), 10);
        assert_eq!(ticks(5000, 20, (0, 0)), 100);
    }
}

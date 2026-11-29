//! Destruction of map objects (prompt 020): hit points and stages of every
//! object, crushing by vehicles, and keeping the path grid and the vision
//! grid in step with what is left. The rules: `crate::destruction`.
//!
//! The map stays as it was loaded; the state lives here. Only objects that
//! differ from their start (the stage their map variant gives) are stored,
//! so the state hash stays small on maps with 100 000 objects.
//!
//! Order within a tick (see [`Sim::step`]): [`Sim::crush_objects`] after
//! the movement, projectile hits in [`Sim::fly_projectiles`], then
//! [`Sim::apply_destruction`] rebuilds the path grid (components once) and
//! the vision cells of every object destroyed in this tick, re-plans routes
//! through them and queues the viewsheds that contain them.

use super::Sim;
use crate::combat::Vec3;
use crate::command::UnitId;
use crate::data::UnitType;
use crate::destruction::{
    ClassRule, DebrisBand, DestructionRules, ObjectCause, ObjectEvent, ObjectStage, ObjectState,
    Remains,
};
use crate::hash::StableHasher;
use crate::map::Map;
use crate::math::{Fixed, Vec2};
use crate::objects::{Blocks, MapObject, Shape, sin_cos_deg};
use crate::vision::{Sight, VisionRules};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Edge of the buckets of the object index in meters.
const BUCKET_M: i32 = 16;

/// How an object acts in its current stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Effective {
    pub(super) blocks: Blocks,
    pub(super) sight: Sight,
    /// Top above the ground for sight and projectiles, meters.
    pub(super) height: Fixed,
}

/// Destruction state of a match.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Destruction {
    rules: DestructionRules,
    /// Per map object kind: index into `rules.classes`.
    kind_class: Vec<Option<usize>>,
    /// Per map object kind: the stage its variant starts in.
    kind_stage: Vec<ObjectStage>,
    /// Per map object kind: how it affects sight (`data/vision.toml`).
    kind_sight: Vec<Sight>,
    /// Per map object kind: mass (kg) from which vehicles crush it, by
    /// class and variant (0: never; trees by trunk, prompt 106).
    #[serde(default)]
    kind_crush: Vec<u32>,
    /// Objects never crushed although their kind could be (trees in dense
    /// stands, prompt 106), ascending.
    #[serde(default)]
    dense: Vec<u32>,
    /// Objects whose state differs from their start, by index.
    changed: BTreeMap<u32, ObjectState>,
    /// Per unit type: catalog mass (kg).
    masses: Vec<u32>,
    /// Lightest vehicle that crushes anything (`None`: nothing to crush).
    min_crush_mass: Option<u32>,
    /// Objects that block, affect sight or can be destroyed, bucketed.
    origin: Vec2,
    columns: u32,
    rows: u32,
    buckets: Vec<Vec<u32>>,
    /// Ground areas of objects destroyed this tick (not yet applied).
    pending: Vec<(Vec2, Vec2)>,
    /// Ground areas of objects that only changed how they affect sight
    /// this tick (bare trees, prompt 085): vision cells only, no paths.
    #[serde(default)]
    pending_sight: Vec<(Vec2, Vec2)>,
    /// Events of the last tick (derived, not hashed).
    pub(super) events: Vec<ObjectEvent>,
    /// Bands of debris of fallen towers (prompt 135), in the order they fell.
    #[serde(default)]
    debris: Vec<DebrisBand>,
    /// Bands that fell this tick and have not yet struck what stands in
    /// them: index into `debris` and who brought the tower down.
    #[serde(default)]
    fresh_debris: Vec<(usize, UnitId)>,
}

impl Destruction {
    pub(super) fn new(
        rules: DestructionRules,
        map: &Map,
        vision: &VisionRules,
        unit_types: &[UnitType],
    ) -> Self {
        let kinds = map.object_kinds();
        let kind_class: Vec<Option<usize>> = kinds.iter().map(|k| rules.class_of(&k.id)).collect();
        let kind_stage = kinds
            .iter()
            .zip(&kind_class)
            .map(|(k, c)| {
                let Some(class) = c.map(|c| &rules.classes[c]) else {
                    return ObjectStage::Intact;
                };
                // Prompt 141: a kind with several intact variants names their
                // stages after them (`PlainRuin`, `H19Damaged`).
                let stage_of =
                    |v: &Option<String>| v.as_deref().is_some_and(|v| k.variant.ends_with(v));
                if stage_of(&class.ruin_variant) {
                    ObjectStage::Destroyed
                } else if stage_of(&class.damaged_variant) {
                    ObjectStage::Damaged
                } else {
                    ObjectStage::Intact
                }
            })
            .collect();
        let kind_sight: Vec<Sight> = kinds.iter().map(|k| vision.object_sight(&k.id)).collect();
        let size = map.size();
        let bucket = Fixed::from_num(BUCKET_M);
        let columns = (size.x / bucket).ceil().to_num::<u32>() + 1;
        let rows = (size.y / bucket).ceil().to_num::<u32>() + 1;
        let kind_crush = rules.kind_crush_kg(map);
        let dense = rules.dense_stands(map);
        let min_crush_mass = kind_crush.iter().copied().filter(|&m| m > 0).min();
        let mut d = Self {
            kind_class,
            kind_stage,
            kind_sight,
            kind_crush,
            dense,
            changed: BTreeMap::new(),
            masses: unit_types.iter().map(|t| t.mass_kg).collect(),
            min_crush_mass,
            origin: Vec2::new(-size.x / 2, -size.y / 2),
            columns,
            rows,
            buckets: vec![Vec::new(); (columns * rows) as usize],
            pending: Vec::new(),
            pending_sight: Vec::new(),
            events: Vec::new(),
            debris: Vec::new(),
            fresh_debris: Vec::new(),
            rules,
        };
        for (i, object) in (0u32..).zip(map.objects()) {
            let k = usize::from(object.kind);
            let kind = &kinds[k];
            if kind.blocks == Blocks::None
                && d.kind_sight[k] == Sight::Clear
                && d.kind_class[k].is_none()
            {
                continue;
            }
            let extent = object.half_extent(kind.shape);
            let (c0, r0) = d.bucket(object.position - extent);
            let (c1, r1) = d.bucket(object.position + extent);
            for r in r0..=r1 {
                for c in c0..=c1 {
                    d.buckets[(r * columns + c) as usize].push(i);
                }
            }
            // Objects placed as ruins act as ruins from the start: the
            // grids were built from their kind and are corrected once.
            if d.kind_stage[k] == ObjectStage::Destroyed {
                d.pending.push(area(object, kind.shape));
                // A tower placed as a ruin lies along its heading (prompt
                // 135); what the map put there stays.
                if let Some(rule) = d.kind_class[k].and_then(|c| d.rules.classes[c].debris) {
                    let band = DebrisBand::new(map, i, object.heading_deg, rule);
                    d.pending.push(band_area(&band, map));
                    d.debris.push(band);
                }
            } else if d.kind_stage[k] == ObjectStage::Damaged
                && d.kind_class[k].is_some_and(|c| d.rules.classes[c].damaged_blocks.is_some())
            {
                // placed with a breach (prompt 139)
                d.pending.push(area(object, kind.shape));
            } else if d.kind_stage[k] == ObjectStage::Damaged
                && d.kind_class[k].is_some_and(|c| d.rules.classes[c].damaged_clear)
            {
                d.pending_sight.push(area(object, kind.shape));
            }
        }
        d
    }

    fn bucket(&self, p: Vec2) -> (u32, u32) {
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

    /// Indices of the indexed objects whose bucket overlaps `low..high`
    /// (ascending, each once).
    pub(super) fn query(&self, low: Vec2, high: Vec2) -> Vec<u32> {
        let (c0, r0) = self.bucket(low);
        let (c1, r1) = self.bucket(high);
        let mut found = Vec::new();
        for r in r0..=r1 {
            for c in c0..=c1 {
                found.extend(&self.buckets[(r * self.columns + c) as usize]);
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }

    /// What the path grid needs to let heavy vehicles plan through the
    /// objects they crush (prompt 093).
    pub(super) fn crushing(&self, map: &Map) -> crate::path::Crushing {
        crate::path::Crushing {
            kind_kg: self
                .kind_crush
                .iter()
                .zip(map.object_kinds())
                .map(|(&kg, k)| if k.blocks.large() { kg } else { 0 })
                .collect(),
            never: self.dense.clone(),
            detour_m: self.rules.crush.detour_m,
            work_limits: Vec::new(),
        }
    }

    /// Mass from which vehicles crush object `i` as it stands now (0:
    /// never, or nothing left to crush).
    fn crush_kg(&self, map: &Map, i: u32) -> u32 {
        if self.state(map, i).stage == ObjectStage::Destroyed
            || self.dense.binary_search(&i).is_ok()
        {
            return 0;
        }
        let k = usize::from(map.objects()[i as usize].kind);
        self.kind_crush.get(k).copied().unwrap_or(0)
    }

    /// Speed in percent of a vehicle that just broke through a wall.
    pub(super) fn crush_slow_pct(&self) -> u32 {
        match self.rules.crush.slow_pct {
            0 => 100,
            pct => pct,
        }
    }

    fn class(&self, map: &Map, i: u32) -> Option<&ClassRule> {
        let k = usize::from(map.objects()[i as usize].kind);
        self.kind_class[k].map(|c| &self.rules.classes[c])
    }

    /// Prompt 147: whether map object `i` is a standing barrier engineers
    /// can blow a gap in: its class has hit points and leaves nothing when
    /// it is destroyed (hedgerow banks, hedges, walls, railings).
    pub(super) fn is_barrier(&self, map: &Map, i: u32) -> bool {
        self.class(map, i)
            .is_some_and(|c| c.remains == Remains::Gone && c.hp > 0)
            && self.state(map, i).stage != ObjectStage::Destroyed
    }

    /// Prompt 147: an engineer's charge of `caliber_mm_x10` at `at`
    /// destroys every standing barrier whose shape reaches into the square
    /// of half edge `reach` around it, in index order (the piece it lies on
    /// and its neighbours).
    pub(super) fn breach(
        &mut self,
        map: &Map,
        at: Vec3,
        reach: Fixed,
        caliber_mm_x10: u32,
        shooter: UnitId,
    ) {
        let p = at.ground();
        let corner = Vec2::new(reach, reach);
        for i in self.query(p - corner, p + corner) {
            if !self.is_barrier(map, i) {
                continue;
            }
            let object = &map.objects()[i as usize];
            let shape = map.object_kinds()[usize::from(object.kind)].shape;
            if !object.overlaps_square(shape, p, reach) {
                continue;
            }
            let hp = self.state(map, i).hp.max(1);
            let away = object.position - p;
            let direction = if away.length() > Fixed::ZERO {
                away.scale(Fixed::ONE / away.length())
            } else {
                Vec2::new(Fixed::ZERO, Fixed::ONE)
            };
            self.hit(map, i, (caliber_mm_x10, hp), direction, at, shooter);
        }
    }

    /// Prompt 147: the slowest `infantry_speed_pct` (`data/objects.toml`)
    /// of the standing objects whose shape holds `p` (hedgerow banks), or
    /// `None` where none slows infantry.
    pub(super) fn infantry_slow_at(&self, map: &Map, p: Vec2) -> Option<u32> {
        let (c, r) = self.bucket(p);
        let tiny = Fixed::ONE / 1000;
        let kinds = map.object_kinds();
        let mut slow: Option<u32> = None;
        for &i in &self.buckets[(r * self.columns + c) as usize] {
            let object = &map.objects()[i as usize];
            let kind = &kinds[usize::from(object.kind)];
            if kind.infantry_speed_pct >= 100
                || self.state(map, i).stage == ObjectStage::Destroyed
                || !object.overlaps_square(kind.shape, p, tiny)
            {
                continue;
            }
            slow = Some(slow.map_or(kind.infantry_speed_pct, |s| s.min(kind.infantry_speed_pct)));
        }
        slow
    }

    /// State of object `i` (`i` must be a valid index).
    pub(super) fn state(&self, map: &Map, i: u32) -> ObjectState {
        if let Some(&s) = self.changed.get(&i) {
            return s;
        }
        let k = usize::from(map.objects()[i as usize].kind);
        let stage = self.kind_stage[k];
        let hp = self.kind_class[k].map_or(0, |c| {
            let class = &self.rules.classes[c];
            match stage {
                ObjectStage::Intact => class.hp,
                ObjectStage::Damaged => class.damaged_hp(),
                ObjectStage::Destroyed => 0,
            }
        });
        ObjectState {
            hp,
            stage,
            fall_deg: 0,
        }
    }

    /// The shape object `i` blocks with now: its kind's, or for the ruin of
    /// a class with `ruin_outline` (prompt 141) the box around its feet.
    pub(super) fn shape(&self, map: &Map, i: u32) -> Shape {
        let shape = map.object_kinds()[usize::from(map.objects()[i as usize].kind)].shape;
        let outline = self.class(map, i).is_some_and(|c| c.ruin_outline)
            && self.state(map, i).stage == ObjectStage::Destroyed;
        if outline { shape.outline() } else { shape }
    }

    /// How object `i` acts now.
    pub(super) fn effective(&self, map: &Map, i: u32) -> Effective {
        let object = &map.objects()[i as usize];
        let k = usize::from(object.kind);
        let kind = &map.object_kinds()[k];
        let intact = Effective {
            blocks: kind.blocks,
            sight: self.kind_sight[k],
            height: kind.height,
        };
        let Some(class) = self.kind_class[k].map(|c| &self.rules.classes[c]) else {
            return intact;
        };
        match self.state(map, i).stage {
            ObjectStage::Intact => return intact,
            // A bare tree (prompt 085): no forest, trunk and branches only.
            ObjectStage::Damaged => {
                return Effective {
                    // a wall with a fresh breach (prompt 139)
                    blocks: class.damaged_blocks.unwrap_or(intact.blocks),
                    sight: if class.damaged_clear {
                        Sight::Clear
                    } else {
                        intact.sight
                    },
                    height: kind.height * Fixed::from_num(class.damaged_height_pct) / 100,
                };
            }
            ObjectStage::Destroyed => {}
        }
        match class.remains {
            // Rubble and wall stumps with gaps: they stop projectiles but
            // not sight (at 8 m vision cells a ruin would otherwise blind
            // the infantry inside it).
            Remains::Ruin => Effective {
                blocks: class.ruin_blocks,
                sight: Sight::Clear,
                height: kind.height * Fixed::from_num(class.ruin_height_pct) / 100,
            },
            Remains::Fallen | Remains::Gone | Remains::Flat => Effective {
                blocks: Blocks::None,
                sight: Sight::Clear,
                height: Fixed::ZERO,
            },
        }
    }

    /// Height up to which object `i` stops projectiles, if it does.
    pub(super) fn hit_height(&self, map: &Map, i: u32) -> Option<Fixed> {
        let e = self.effective(map, i);
        (e.blocks.large() && e.height > Fixed::ZERO).then_some(e.height)
    }

    /// Whether object `i` is a ruin now.
    pub(super) fn is_ruin(&self, map: &Map, i: u32) -> bool {
        self.class(map, i)
            .is_some_and(|c| c.remains == Remains::Ruin)
            && self.state(map, i).stage == ObjectStage::Destroyed
    }

    /// A projectile `(caliber_mm_x10, damage it would do to a vehicle)`
    /// hit object `i` at `at`, flying along `direction`. Returns the
    /// damage the object took.
    pub(super) fn hit(
        &mut self,
        map: &Map,
        i: u32,
        (caliber_mm_x10, damage): (u32, u32),
        direction: Vec2,
        at: Vec3,
        shooter: UnitId,
    ) -> u32 {
        let Some(class) = self.class(map, i) else {
            return 0;
        };
        if caliber_mm_x10 < class.min_caliber(&self.rules.damage) * 10 || damage == 0 {
            return 0;
        }
        let mut state = self.state(map, i);
        if class.hp == 0 || state.stage == ObjectStage::Destroyed {
            return 0;
        }
        let taken = damage.min(state.hp);
        state.hp -= taken;
        let stage = class.stage_at(state.hp);
        if stage == ObjectStage::Destroyed {
            state.fall_deg = class.round_fall(heading_deg(direction));
        }
        self.set(map, i, state, stage, at, ObjectCause::Hit(shooter));
        taken
    }

    /// The blast of an explosion of `caliber_mm_x10` at `at` damages the
    /// objects around it whose class takes blast damage (prompt 085),
    /// falling with the distance; destroyed ones fall away from the impact
    /// point. Blasts do not add up: an object keeps at most what an intact
    /// one has left after this blast (the strongest blast decides; direct
    /// hits still add), so a salvo leaves a lane of felled trees around the
    /// impacts in a wood of bare ones rather than clearing it. Objects in
    /// index order (deterministic).
    pub(super) fn blast(&mut self, map: &Map, caliber_mm_x10: u32, at: Vec3, shooter: UnitId) {
        let Some((center, radius_mm)) = self.rules.blast.and_then(|b| b.reach(caliber_mm_x10))
        else {
            return;
        };
        let p = at.ground();
        let radius = Fixed::from_num(radius_mm) / 1000;
        let reach = Vec2::new(radius, radius);
        for i in self.query(p - reach, p + reach) {
            let Some(class) = self.class(map, i) else {
                continue;
            };
            if !class.blast || class.hp == 0 {
                continue;
            }
            let mut state = self.state(map, i);
            if state.stage == ObjectStage::Destroyed {
                continue;
            }
            let away = map.objects()[i as usize].position - p;
            let d = away.length();
            if d >= radius {
                continue;
            }
            let damage = (Fixed::from_num(center) * (radius - d) / radius).to_num::<u32>();
            if damage == 0 {
                continue;
            }
            let left = class.hp.saturating_sub(damage);
            if left >= state.hp {
                continue;
            }
            state.hp = left;
            let stage = class.stage_at(state.hp);
            if stage == ObjectStage::Destroyed {
                state.fall_deg = heading_deg(away);
            }
            self.set(map, i, state, stage, at, ObjectCause::Hit(shooter));
        }
    }

    /// An explosion or a ground hit of direct fire `(caliber_mm_x10,
    /// damage it would do to a vehicle)` at `at`, flying along
    /// `direction`, inside the square of an object whose class is
    /// `shelled` (prompt 135: the iron tower) damages it like a direct hit;
    /// `except` (the object the round struck itself) is left out. Objects
    /// in index order.
    pub(super) fn shell_area(
        &mut self,
        map: &Map,
        round: (u32, u32),
        direction: Vec2,
        at: Vec3,
        shooter: UnitId,
        except: Option<u32>,
    ) {
        if !self.any_shelled() {
            return;
        }
        let p = at.ground();
        let tiny = Fixed::ONE / 1000;
        for i in self.query(p, p) {
            if Some(i) == except || !self.class(map, i).is_some_and(|c| c.shelled) {
                continue;
            }
            let object = &map.objects()[i as usize];
            let shape = match map.object_kinds()[usize::from(object.kind)].shape {
                feet @ Shape::Feet { .. } => feet.outline(),
                other => other,
            };
            if object.overlaps_square(shape, p, tiny) {
                self.hit(map, i, round, direction, at, shooter);
            }
        }
    }

    /// Whether some class takes area hits (prompt 135); a cheap test before
    /// the object index is asked.
    fn any_shelled(&self) -> bool {
        self.kind_class
            .iter()
            .any(|c| c.is_some_and(|c| self.rules.classes[c].shelled))
    }

    /// The debris band that contains `p` (prompt 135), and its rule.
    pub(super) fn debris_at(
        &self,
        map: &Map,
        p: Vec2,
    ) -> Option<(&DebrisBand, crate::destruction::DebrisRule)> {
        self.debris.iter().find(|b| b.contains(p)).and_then(|b| {
            let rule = self.class(map, b.object)?.debris?;
            Some((b, rule))
        })
    }

    /// Whether any tower has fallen (prompt 135).
    pub(super) fn has_debris(&self) -> bool {
        !self.debris.is_empty()
    }

    /// The debris bands of fallen towers (prompt 135), in the order they
    /// fell.
    pub(super) fn debris(&self) -> &[DebrisBand] {
        &self.debris
    }

    /// How the debris bands overlapping `low..high` act on paths and sight:
    /// as boxes that block vehicles and sight up to their height.
    fn debris_in<'a>(
        &'a self,
        map: &'a Map,
        low: Vec2,
        high: Vec2,
    ) -> impl Iterator<Item = (MapObject, Shape, Effective)> + 'a {
        self.debris.iter().filter_map(move |b| {
            let rule = self.class(map, b.object)?.debris?;
            let (o, shape) = b.as_object(map);
            let (a, z) = area(&o, shape);
            if a.x > high.x || z.x < low.x || a.y > high.y || z.y < low.y {
                return None;
            }
            Some((
                o,
                shape,
                Effective {
                    blocks: Blocks::Large,
                    sight: Sight::Solid,
                    height: Fixed::from_num(rule.height_mm) / 1000,
                },
            ))
        })
    }

    /// Fire (prompt 041) takes `damage` hit points of object `i`; the
    /// fire was started by `by`. Returns the damage taken.
    pub(super) fn burn(&mut self, map: &Map, i: u32, damage: u32, at: Vec3, by: UnitId) -> u32 {
        let Some(class) = self.class(map, i) else {
            return 0;
        };
        let mut state = self.state(map, i);
        if class.hp == 0 || state.stage == ObjectStage::Destroyed || damage == 0 {
            return 0;
        }
        let taken = damage.min(state.hp);
        state.hp -= taken;
        let stage = class.stage_at(state.hp);
        self.set(map, i, state, stage, at, ObjectCause::Fire(by));
        taken
    }

    /// Stores the new state of object `i`; on a change of stage an event,
    /// and for destroyed objects the area to rebuild.
    fn set(
        &mut self,
        map: &Map,
        i: u32,
        mut state: ObjectState,
        stage: ObjectStage,
        at: Vec3,
        cause: ObjectCause,
    ) {
        let before = state.stage;
        state.stage = stage;
        self.changed.insert(i, state);
        if stage == before {
            return;
        }
        let object = &map.objects()[i as usize];
        let remains = self.class(map, i).map_or(Remains::Gone, |c| c.remains);
        self.events.push(ObjectEvent {
            object: i,
            stage,
            remains,
            fall_deg: state.fall_deg,
            at,
            cause,
        });
        let shape = map.object_kinds()[usize::from(object.kind)].shape;
        if stage == ObjectStage::Destroyed {
            self.pending.push(area(object, shape));
            // A falling tower (prompt 135) leaves its band of debris.
            if let Some(rule) = self.class(map, i).and_then(|c| c.debris) {
                let band = DebrisBand::new(map, i, state.fall_deg, rule);
                self.pending.push(band_area(&band, map));
                let by = match cause {
                    ObjectCause::Hit(u) | ObjectCause::Crushed(u) | ObjectCause::Fire(u) => u,
                };
                self.fresh_debris.push((self.debris.len(), by));
                self.debris.push(band);
            }
        } else if stage == ObjectStage::Damaged
            && self
                .class(map, i)
                .is_some_and(|c| c.damaged_blocks.is_some())
        {
            // a breach changes the paths (prompt 139)
            self.pending.push(area(object, shape));
        } else if stage == ObjectStage::Damaged
            && self.class(map, i).is_some_and(|c| c.damaged_clear)
        {
            self.pending_sight.push(area(object, shape));
        }
    }

    pub(super) fn hash_into(&self, h: &mut StableHasher) {
        self.rules.hash_into(h);
        h.write_u64(self.changed.len() as u64);
        for (&i, s) in &self.changed {
            h.write_u32(i);
            h.write_u32(s.hp);
            h.write_u8(s.stage.code());
            h.write_u32(u32::from(s.fall_deg));
        }
        // Prompt 135: only once a tower has fallen.
        if !self.debris.is_empty() {
            h.write_u64(self.debris.len() as u64);
            for b in &self.debris {
                h.write_u32(b.object);
                h.write_i64(b.center.x.to_bits());
                h.write_i64(b.center.y.to_bits());
                h.write_u32(u32::from(b.heading_deg));
            }
        }
    }
}

/// Axis-aligned ground area of a debris band (prompt 135).
fn band_area(band: &DebrisBand, map: &Map) -> (Vec2, Vec2) {
    let (o, shape) = band.as_object(map);
    area(&o, shape)
}

/// Axis-aligned ground area of an object.
fn area(object: &MapObject, shape: Shape) -> (Vec2, Vec2) {
    let extent = object.half_extent(shape);
    (object.position - extent, object.position + extent)
}

/// `areas` with overlapping or touching rectangles joined into their
/// bounding box, so a salvo that fells a wood rebuilds a few large areas
/// instead of hundreds of small overlapping ones. Deterministic: depends
/// only on the order of `areas`.
fn merge_areas(mut areas: Vec<(Vec2, Vec2)>) -> Vec<(Vec2, Vec2)> {
    let mut i = 0;
    while i < areas.len() {
        let mut j = i + 1;
        let mut grown = false;
        while j < areas.len() {
            let (a, b) = (areas[i], areas[j]);
            if a.0.x <= b.1.x && b.0.x <= a.1.x && a.0.y <= b.1.y && b.0.y <= a.1.y {
                areas[i] = (
                    Vec2::new(a.0.x.min(b.0.x), a.0.y.min(b.0.y)),
                    Vec2::new(a.1.x.max(b.1.x), a.1.y.max(b.1.y)),
                );
                areas.swap_remove(j);
                grown = true;
            } else {
                j += 1;
            }
        }
        if !grown {
            i += 1;
        }
    }
    areas
}

/// Whole-degree heading (`0..360`, clockwise from north = -y) closest to
/// `v`; 0 for a zero vector.
pub(super) fn heading_deg(v: Vec2) -> u16 {
    let mut best = (Fixed::MIN, 0u16);
    for deg in 0..360u16 {
        let (sin, cos) = sin_cos_deg(deg);
        let along = v.x * sin - v.y * cos;
        if along > best.0 {
            best = (along, deg);
        }
    }
    if v == Vec2::ZERO { 0 } else { best.1 }
}

impl Sim {
    /// Vehicles heavy enough flatten crushable objects: fences and barbed
    /// wire under their footprint, objects that block vehicles (mud and
    /// dry-stone walls, prompt 093) only where the hull touches them (a
    /// row of squares as wide as the vehicle from its tail to its nose),
    /// so a tank driving along a wall leaves it standing and the gap is as
    /// wide as the tank. Breaking an object with hit points (a wall) slows
    /// the vehicle for a moment. Also starts the tick's object events, so
    /// it runs before any other destruction step of the tick.
    pub(super) fn crush_objects(&mut self) {
        self.destruction.events.clear();
        let Some(min_mass) = self.destruction.min_crush_mass else {
            return;
        };
        let map = Arc::clone(&self.map);
        let crush = self.destruction.rules.crush;
        for u in 0..self.units.len() {
            let unit = &self.units[u];
            let mass = self.destruction.masses[unit.unit_type as usize];
            if !unit.alive() || mass < min_mass || super::transport::aboard(unit) {
                continue;
            }
            let ty = &self.types[unit.unit_type as usize];
            let half = ty.half_width.min(ty.half_length);
            let along = ty.half_length - half;
            let probes = [
                unit.position + unit.facing.scale(along),
                unit.position,
                unit.position - unit.facing.scale(along),
            ];
            let footprint = unit.footprint / 2;
            let reach = ty.half_length.max(footprint);
            let reach = Vec2::new(reach, reach);
            let mut broken = 0;
            for i in self
                .destruction
                .query(unit.position - reach, unit.position + reach)
            {
                let d = &self.destruction;
                let kg = d.crush_kg(&map, i);
                if kg == 0 || mass < kg {
                    continue;
                }
                let Some(class) = d.class(&map, i) else {
                    continue;
                };
                let state = d.state(&map, i);
                let object = &map.objects()[i as usize];
                let kind = &map.object_kinds()[usize::from(object.kind)];
                let shape = kind.shape;
                let touched = if kind.blocks.large() {
                    probes
                        .iter()
                        .any(|&p| object.overlaps_square(shape, p, half))
                } else {
                    object.overlaps_square(shape, unit.position, footprint)
                };
                if !touched {
                    continue;
                }
                if class.hp > 0 {
                    broken += 1;
                }
                let at = Vec3::new(unit.position.x, unit.position.y, unit.height);
                let state = ObjectState {
                    hp: 0,
                    stage: state.stage,
                    fall_deg: heading_deg(unit.facing),
                };
                self.destruction.set(
                    &map,
                    i,
                    state,
                    ObjectStage::Destroyed,
                    at,
                    ObjectCause::Crushed(unit.id),
                );
            }
            if broken > 0 && crush.slow_ticks > 0 {
                let unit = &mut self.units[u];
                unit.crush_slow = (unit.crush_slow + broken * crush.slow_ticks)
                    .min(crush.slow_max_ticks.max(crush.slow_ticks));
            }
        }
    }

    /// Brings the path grid and the vision grid up to date with the objects
    /// destroyed since the last call: object flags, costs and components of
    /// their cells, routes through them, vision cells and the viewsheds
    /// that contain them.
    pub(super) fn apply_destruction(&mut self) {
        self.fall_debris();
        let areas = merge_areas(std::mem::take(&mut self.destruction.pending));
        let mut sight_areas = std::mem::take(&mut self.destruction.pending_sight);
        if areas.is_empty() && sight_areas.is_empty() {
            return;
        }
        sight_areas.extend_from_slice(&areas);
        let sight_areas = merge_areas(sight_areas);
        let map = Arc::clone(&self.map);
        let d = &self.destruction;
        let objects = |low: Vec2, high: Vec2| {
            let bands = d.debris_in(&map, low, high).map(|(o, s, e)| (o, s, e, 0));
            d.query(low, high)
                .into_iter()
                .map(|i| {
                    let object = map.objects()[i as usize];
                    (
                        object,
                        d.shape(&map, i),
                        d.effective(&map, i),
                        d.crush_kg(&map, i),
                    )
                })
                .chain(bands)
        };
        let grid = &mut self.paths.grid;
        let half_cell = grid.cell_size() / 2;
        let half = Vec2::new(half_cell, half_cell);
        let mut changed = Vec::with_capacity(areas.len());
        for &(low, high) in &areas {
            let rect = grid.cells_in(low, high);
            let (a, b) = (grid.center(rect.x0, rect.y0), grid.center(rect.x1, rect.y1));
            let list = objects(a - half, b + half).map(|(o, s, e, kg)| (o, s, e.blocks, kg));
            grid.rasterize_objects_in(rect, list);
            changed.push(grid.rebuild_cells(&map, &self.terrain, rect));
        }
        grid.relabel_components_in(&changed);
        let vision = Arc::make_mut(&mut self.vision.grid);
        let half_cell = vision.cell / 2;
        let half = Vec2::new(half_cell, half_cell);
        let mut cells = Vec::with_capacity(sight_areas.len());
        for &(low, high) in &sight_areas {
            let (c0, r0) = vision.cell_of(low);
            let (c1, r1) = vision.cell_of(high);
            let (c0, r0, c1, r1) = (c0 as u32, r0 as u32, c1 as u32, r1 as u32);
            let (a, b) = (vision.center(c0, r0), vision.center(c1, r1));
            let list = objects(a - half, b + half).map(|(o, s, e, _)| (o, s, e.sight, e.height));
            vision.rebuild_objects((c0, r0, c1, r1), list);
            cells.push((c0, r0, c1, r1));
        }
        for rect in changed {
            self.replan_through(rect);
        }
        for rect in cells {
            self.requeue_viewsheds(rect);
        }
    }

    /// The debris of the towers that fell this tick strikes what stands in
    /// its band (prompt 135): every other object with hit points or that
    /// vehicles can crush is destroyed (falling the same way), every
    /// soldier on the ground loses the class's `soldier_damage` and every
    /// vehicle its `vehicle_damage`. Objects in index order, units in unit
    /// order.
    fn fall_debris(&mut self) {
        let fresh = std::mem::take(&mut self.destruction.fresh_debris);
        if fresh.is_empty() {
            return;
        }
        let map = Arc::clone(&self.map);
        let mut destroyed: Vec<(usize, UnitId, Vec3)> = Vec::new();
        for (b, by) in fresh {
            // Prompt 137: in the river it lies under water; bridges it
            // falls on go down as if blown.
            let water = |id: u8| {
                self.terrain
                    .types
                    .get(usize::from(id))
                    .is_some_and(|t| !t.passable && t.name.contains("water"))
            };
            let (band, bridges) = self.destruction.debris[b].clipped(&map, water);
            self.destruction.debris[b] = band;
            for bridge in bridges {
                self.strike_bridge(bridge, by);
            }
            let Some(rule) = self
                .destruction
                .class(&map, band.object)
                .and_then(|c| c.debris)
            else {
                continue;
            };
            let (low, high) = band_area(&band, &map);
            for i in self.destruction.query(low, high) {
                if i == band.object {
                    continue;
                }
                let d = &self.destruction;
                let Some(class) = d.class(&map, i) else {
                    continue;
                };
                let state = d.state(&map, i);
                if state.stage == ObjectStage::Destroyed
                    || (class.hp == 0 && class.lightest_crusher_kg() == 0)
                {
                    continue;
                }
                let object = map.objects()[i as usize];
                if !band.contains(object.position) {
                    continue;
                }
                let at = Vec3::new(
                    object.position.x,
                    object.position.y,
                    map.height_at(object.position),
                );
                let state = ObjectState {
                    hp: 0,
                    stage: state.stage,
                    fall_deg: band.heading_deg,
                };
                self.destruction.set(
                    &map,
                    i,
                    state,
                    ObjectStage::Destroyed,
                    at,
                    ObjectCause::Hit(by),
                );
            }
            for j in 0..self.units.len() {
                let unit = &self.units[j];
                if !unit.alive()
                    || super::transport::aboard(unit)
                    || unit.height > map.height_at(unit.position) + Fixed::from_num(20)
                {
                    continue;
                }
                let at = Vec3::new(unit.position.x, unit.position.y, unit.height);
                let unit = &mut self.units[j];
                match &mut unit.squad {
                    Some(squad) => {
                        if squad.garrison.is_some() {
                            continue;
                        }
                        let mut hurt = false;
                        for s in squad.soldiers.iter_mut().filter(|s| s.alive()) {
                            if band.contains(s.position) {
                                s.hp = s.hp.saturating_sub(rule.soldier_damage);
                                hurt = true;
                            }
                        }
                        if hurt {
                            unit.hp = squad.soldiers.iter().map(|s| s.hp).sum();
                        }
                    }
                    None => {
                        if band.contains(unit.position) {
                            unit.hp = unit.hp.saturating_sub(rule.vehicle_damage);
                        }
                    }
                }
                if unit.hp == 0 {
                    destroyed.push((j, by, at));
                }
            }
        }
        for (j, by, at) in destroyed {
            if !self.units[j].alive() {
                self.destroy(j, by, at);
            }
        }
    }

    /// Debris bands of the towers that fell (prompt 135): middle, fall
    /// direction, half length and half width, and the tower.
    pub fn debris_bands(&self) -> &[DebrisBand] {
        self.destruction.debris()
    }

    /// Damage stage, hit points and fall direction of map object `index`
    /// (into [`Map::objects`]); `None` for an unknown index.
    pub fn object_state(&self, index: u32) -> Option<ObjectState> {
        ((index as usize) < self.map.objects().len())
            .then(|| self.destruction.state(&self.map, index))
    }

    /// Damage stage of map object `index` (intact, damaged, destroyed), for
    /// cover and occupying buildings (prompt 022).
    pub fn object_stage(&self, index: u32) -> Option<ObjectStage> {
        self.object_state(index).map(|s| s.stage)
    }

    /// Hit points of map object `index` and of an intact one of its kind
    /// (both 0 for objects that cannot be shot to pieces).
    pub fn object_hp(&self, index: u32) -> Option<(u32, u32)> {
        let state = self.object_state(index)?;
        let max = self.destruction.class(&self.map, index).map_or(0, |c| c.hp);
        Some((state.hp, max))
    }

    /// Which path size classes map object `index` blocks in its current
    /// stage (ruins block less than the intact building).
    pub fn object_blocks(&self, index: u32) -> Option<Blocks> {
        ((index as usize) < self.map.objects().len())
            .then(|| self.destruction.effective(&self.map, index).blocks)
    }

    /// What remains of map object `index` once destroyed (`None` for
    /// objects that cannot be destroyed).
    pub fn object_remains(&self, index: u32) -> Option<Remains> {
        if (index as usize) >= self.map.objects().len() {
            return None;
        }
        self.destruction.class(&self.map, index).map(|c| c.remains)
    }

    /// Every object whose state differs from its start, ascending by index.
    pub fn changed_objects(&self) -> impl Iterator<Item = (u32, ObjectState)> + '_ {
        self.destruction.changed.iter().map(|(&i, &s)| (i, s))
    }

    /// Objects that changed their stage during the last tick, in order.
    pub fn object_events(&self) -> &[ObjectEvent] {
        &self.destruction.events
    }

    /// The destruction rules of this match.
    pub const fn destruction_rules(&self) -> &DestructionRules {
        &self.destruction.rules
    }

    /// The map object that can be shelled ([`Self::shellable`], prompt
    /// 093) whose ground shape, grown by `margin` meters, contains `p`:
    /// the one whose middle is nearest, then the lowest index. For picking
    /// with the mouse (presentation and tools).
    pub fn shellable_object_at(&self, p: Vec2, margin: Fixed) -> Option<u32> {
        let reach = Vec2::new(margin, margin);
        self.destruction
            .query(p - reach, p + reach)
            .into_iter()
            .filter(|&i| {
                let object = &self.map.objects()[i as usize];
                let shape = self.map.object_kinds()[usize::from(object.kind)].shape;
                object.overlaps_square(shape, p, margin) && self.shellable(i)
            })
            .min_by_key(|&i| ((self.map.objects()[i as usize].position - p).length(), i))
    }

    /// Prompt 147: the standing barrier engineers can blow a gap in
    /// (hedgerow bank, hedge, wall, railing) whose ground shape, grown by
    /// `margin` meters, contains `p`: the one whose middle is nearest, then
    /// the lowest index; `None` on maps without the rules for it. For
    /// picking with the mouse (presentation and tools).
    pub fn barrier_at(&self, p: Vec2, margin: Fixed) -> Option<u32> {
        self.works.rules.object?;
        let reach = Vec2::new(margin, margin);
        self.destruction
            .query(p - reach, p + reach)
            .into_iter()
            .filter(|&i| {
                let object = &self.map.objects()[i as usize];
                let shape = self.map.object_kinds()[usize::from(object.kind)].shape;
                object.overlaps_square(shape, p, margin)
                    && self.destruction.is_barrier(&self.map, i)
            })
            .min_by_key(|&i| ((self.map.objects()[i as usize].position - p).length(), i))
    }

    /// Whether map object `index` is a ruin now.
    pub(super) fn object_is_ruin(&self, index: u32) -> bool {
        self.destruction.is_ruin(&self.map, index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_point_like_object_axes() {
        assert_eq!(heading_deg(Vec2::from_meters(0, -1)), 0);
        assert_eq!(heading_deg(Vec2::from_meters(1, 0)), 90);
        assert_eq!(heading_deg(Vec2::from_meters(0, 3)), 180);
        assert_eq!(heading_deg(Vec2::from_meters(-2, 0)), 270);
        assert_eq!(heading_deg(Vec2::from_meters(1, -1)), 45);
        assert_eq!(heading_deg(Vec2::ZERO), 0);
    }
}

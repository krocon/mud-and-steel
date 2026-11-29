//! Destruction of map objects (prompt 020): the rules and the public types.
//!
//! `data/destruction.toml` says per catalog id how many hit points an
//! object has, when it counts as damaged, what remains when it is destroyed
//! (a ruin, a felled tree, a gap, a flattened fence) and which vehicles
//! crush it. The state of every object and its effect on paths, sight and
//! projectiles: `crate::sim::destruction`.

use crate::combat::Vec3;
use crate::command::UnitId;
use crate::hash::StableHasher;
use crate::map::Map;
use crate::math::{Fixed, Vec2};
use crate::objects::{Blocks, MapObject, Shape, sin_cos_deg};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// The rules compiled into the simulation.
pub const BUILTIN_DESTRUCTION: &str = include_str!("../../../data/destruction.toml");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DestructionError(pub String);

impl fmt::Display for DestructionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid destruction rules: {}", self.0)
    }
}

impl std::error::Error for DestructionError {}

/// Damage stage of a map object.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum ObjectStage {
    #[default]
    Intact,
    Damaged,
    /// A ruin, a felled tree, a gap or a flattened fence (see [`Remains`]).
    Destroyed,
}

impl ObjectStage {
    pub const fn code(self) -> u8 {
        match self {
            Self::Intact => 0,
            Self::Damaged => 1,
            Self::Destroyed => 2,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Intact => "intact",
            Self::Damaged => "damaged",
            Self::Destroyed => "destroyed",
        }
    }
}

/// What is left of a destroyed object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Remains {
    /// A lower ruin that still blocks some units, projectiles and sight.
    Ruin,
    /// A felled tree: blocks nothing and is no forest any more.
    Fallen,
    /// Nothing (walls, hedges).
    Gone,
    /// Flattened (fences, barbed wire).
    Flat,
}

impl Remains {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ruin => "ruin",
            Self::Fallen => "fallen",
            Self::Gone => "gone",
            Self::Flat => "flat",
        }
    }
}

/// The rules of one group of catalog ids.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ClassRule {
    pub ids: Vec<String>,
    pub hp: u32,
    pub damaged_pct: u32,
    pub remains: Remains,
    #[serde(default = "no_blocks")]
    pub ruin_blocks: Blocks,
    #[serde(default)]
    pub ruin_height_pct: u32,
    #[serde(default)]
    pub crush_min_mass_kg: u32,
    /// Per model variant (`data/objects.toml`): the crush limit instead of
    /// `crush_min_mass_kg` (trees by trunk thickness, prompt 106; 0 =
    /// never).
    #[serde(default)]
    pub crush_variants: BTreeMap<String, u32>,
    /// Dense stands (prompt 106): an object of this class with at least
    /// `stand_min_objects` other objects of the class within
    /// `stand_radius_mm` (middle to middle, as the map places them) is
    /// never crushed. 0: no such check.
    #[serde(default)]
    pub stand_radius_mm: u32,
    #[serde(default)]
    pub stand_min_objects: u32,
    #[serde(default)]
    pub damaged_variant: Option<String>,
    #[serde(default)]
    pub ruin_variant: Option<String>,
    /// Takes damage from the blast of big explosions around the impact
    /// point ([`BlastRules`], prompt 085), not only from direct hits.
    #[serde(default)]
    pub blast: bool,
    /// A damaged object no longer counts for sight (a tree stripped of its
    /// leaves: its bare crown does not form forest).
    #[serde(default)]
    pub damaged_clear: bool,
    /// A damaged object stops projectiles only up to this share of its
    /// catalog height (a bare tree: trunk and main branches).
    #[serde(default = "full_height")]
    pub damaged_height_pct: u32,
    /// Prompt 135: rounds and explosions below this caliber do not hurt
    /// objects of the class (instead of `[damage] min_caliber_mm`).
    #[serde(default)]
    pub min_caliber_mm: Option<u32>,
    /// Prompt 135: every explosion (shells, bombs, rockets, charges,
    /// exploding dumps) and every ground hit of direct fire of at least
    /// the class's caliber inside the object's square damages it like a
    /// direct hit (the lattice over the ground is hit).
    #[serde(default)]
    pub shelled: bool,
    /// Prompt 135: the fall direction is rounded to multiples of this many
    /// degrees (0: whole degrees).
    #[serde(default)]
    pub fall_step_deg: u16,
    /// Prompt 135: when it falls, a band of debris in the fall direction.
    #[serde(default)]
    pub debris: Option<DebrisRule>,
    /// Prompt 139: which path size classes a damaged object blocks (a
    /// curtain wall with a fresh breach lets infantry through); `None`:
    /// as the intact object.
    #[serde(default)]
    pub damaged_blocks: Option<Blocks>,
    /// Prompt 141: the ruin of an object standing on feet covers its whole
    /// box, not only the feet (the fallen arch of a viaduct span lies in
    /// the span).
    #[serde(default)]
    pub ruin_outline: bool,
}

/// The band of debris a falling tower leaves (prompt 135): a strip from the
/// object's middle `length_mm` long in the fall direction and `width_mm`
/// wide. It blocks vehicles, slows infantry and covers it, and blocks
/// sight up to `height_mm`. Whatever stands in it when it falls takes the
/// damage: objects with hit points are destroyed, soldiers lose
/// `soldier_damage` and vehicles `vehicle_damage` hit points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DebrisRule {
    /// Prompt 137: 0 (or left out) = the object's height (a tall chimney
    /// falls its own length).
    #[serde(default)]
    pub length_mm: u32,
    pub width_mm: u32,
    pub height_mm: u32,
    /// Speed of infantry in the band, percent of its speed.
    pub infantry_speed_pct: u32,
    /// Chance (percent) that the debris catches a hit on a soldier of a
    /// squad standing in it.
    pub cover_pct: u32,
    pub soldier_damage: u32,
    pub vehicle_damage: u32,
}

const fn full_height() -> u32 {
    100
}

const fn no_blocks() -> Blocks {
    Blocks::None
}

impl ClassRule {
    /// Hit points at which an object counts as damaged.
    pub const fn damaged_hp(&self) -> u32 {
        // At most 100 % of a u32: fits in u64.
        (self.hp as u64 * self.damaged_pct as u64 / 100) as u32
    }

    /// Mass (kg) from which vehicles crush an object of this class placed
    /// as `variant` (0: never).
    pub fn crush_kg(&self, variant: &str) -> u32 {
        self.crush_variants
            .get(variant)
            .copied()
            .unwrap_or(self.crush_min_mass_kg)
    }

    /// Lightest vehicle (kg) that crushes some object of this class (0:
    /// none).
    pub fn lightest_crusher_kg(&self) -> u32 {
        std::iter::once(self.crush_min_mass_kg)
            .chain(self.crush_variants.values().copied())
            .filter(|&kg| kg > 0)
            .min()
            .unwrap_or(0)
    }

    /// Smallest caliber (mm) that damages objects of this class.
    pub fn min_caliber(&self, rules: &DamageRules) -> u32 {
        self.min_caliber_mm.unwrap_or(rules.min_caliber_mm)
    }

    /// `deg` rounded to the class's fall step (prompt 135).
    pub const fn round_fall(&self, deg: u16) -> u16 {
        let step = self.fall_step_deg;
        if step == 0 {
            return deg % 360;
        }
        ((deg + step / 2) / step * step) % 360
    }

    /// Stage of an object with `hp` hit points left.
    pub const fn stage_at(&self, hp: u32) -> ObjectStage {
        if hp == 0 {
            ObjectStage::Destroyed
        } else if hp <= self.damaged_hp() {
            ObjectStage::Damaged
        } else {
            ObjectStage::Intact
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DamageRules {
    pub min_caliber_mm: u32,
}

/// Damage of a big explosion to the objects around its impact point
/// (prompt 085; only classes with `blast = true`). Explosions below
/// `min_caliber_mm` do nothing (so a mortar barrage does not add up). At
/// the impact point an explosion of `caliber` mm deals `damage_per_mm ×
/// (caliber − base_caliber_mm)` hit points, falling linearly to 0 at
/// `radius_mm_per_mm × caliber` (at most `max_radius_m`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BlastRules {
    pub min_caliber_mm: u32,
    pub base_caliber_mm: u32,
    pub damage_per_mm: u32,
    pub radius_mm_per_mm: u32,
    pub max_radius_m: u32,
}

impl BlastRules {
    /// Damage at the impact point and radius (mm) of an explosion of
    /// `caliber_mm_x10`; `None` below the threshold.
    pub fn reach(&self, caliber_mm_x10: u32) -> Option<(u32, u32)> {
        let base = self.base_caliber_mm * 10;
        if caliber_mm_x10 < self.min_caliber_mm * 10
            || caliber_mm_x10 <= base
            || self.damage_per_mm == 0
        {
            return None;
        }
        let damage = u64::from(caliber_mm_x10 - base) * u64::from(self.damage_per_mm) / 10;
        let radius = (u64::from(caliber_mm_x10) * u64::from(self.radius_mm_per_mm) / 10)
            .min(u64::from(self.max_radius_m) * 1000);
        (radius > 0).then(|| {
            (
                u32::try_from(damage).unwrap_or(u32::MAX),
                u32::try_from(radius).unwrap_or(u32::MAX),
            )
        })
    }
}

/// Vehicles breaking through objects that block them (walls, prompt 093):
/// classes with `crush_min_mass_kg` whose objects block large units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CrushRules {
    /// Path cost of a cell with such an object, as meters of detour: a
    /// vehicle breaks through only where the way around is longer.
    pub detour_m: u32,
    /// Speed of a vehicle that just broke an object with hit points, in
    /// percent of its speed (0 or 100: no slow-down).
    pub slow_pct: u32,
    /// Ticks the slow-down lasts per broken object.
    pub slow_ticks: u32,
    /// Most ticks of slow-down a vehicle collects.
    pub slow_max_ticks: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    damage: DamageRules,
    #[serde(default)]
    blast: Option<BlastRules>,
    #[serde(default)]
    crush: CrushRules,
    class: Vec<ClassRule>,
}

/// All destruction rules.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DestructionRules {
    pub damage: DamageRules,
    /// Area damage of big explosions (`None`: only direct hits).
    #[serde(default)]
    pub blast: Option<BlastRules>,
    /// Breaking through walls (prompt 093).
    #[serde(default)]
    pub crush: CrushRules,
    pub classes: Vec<ClassRule>,
}

impl DestructionRules {
    pub fn parse(text: &str) -> Result<Self, DestructionError> {
        let file: File = toml::from_str(text).map_err(|e| DestructionError(e.to_string()))?;
        for (n, class) in file.class.iter().enumerate() {
            let err = |what: &str| DestructionError(format!("class {}: {what}", n + 1));
            if class.ids.is_empty() {
                return Err(err("needs at least one id"));
            }
            if class.damaged_pct >= 100 {
                return Err(err("damaged_pct must be below 100"));
            }
            if class.hp == 0 && class.lightest_crusher_kg() == 0 {
                return Err(err("needs hp or crush_min_mass_kg"));
            }
            if class.ruin_height_pct > 100 {
                return Err(err("ruin_height_pct above 100"));
            }
            if class.damaged_height_pct > 100 {
                return Err(err("damaged_height_pct above 100"));
            }
            if (class.stand_radius_mm == 0) != (class.stand_min_objects == 0) {
                return Err(err("stand_radius_mm and stand_min_objects go together"));
            }
            if class.fall_step_deg >= 360 {
                return Err(err("fall_step_deg must be below 360"));
            }
            if let Some(d) = class.debris
                && (d.width_mm == 0
                    || d.length_mm > 1_000_000
                    || d.width_mm > 1_000_000
                    || d.infantry_speed_pct == 0
                    || d.infantry_speed_pct > 100
                    || d.cover_pct > 100)
            {
                return Err(err(
                    "debris: sizes 1..=1 000 000 mm, speed 1..=100 %, cover <= 100 %",
                ));
            }
            if class.remains != Remains::Ruin
                && (class.ruin_blocks != Blocks::None || class.ruin_height_pct != 0)
            {
                return Err(err("ruin_blocks / ruin_height_pct need remains = \"ruin\""));
            }
            if class.damaged_blocks.is_some() && class.damaged_pct == 0 {
                return Err(err("damaged_blocks needs damaged_pct"));
            }
            for id in &class.ids {
                if file.class[..n].iter().any(|c| c.ids.contains(id)) {
                    return Err(err(&format!("'{id}' is in two classes")));
                }
            }
        }
        if file.crush.slow_pct > 100 {
            return Err(DestructionError("crush: slow_pct above 100".into()));
        }
        Ok(Self {
            damage: file.damage,
            blast: file.blast,
            crush: file.crush,
            classes: file.class,
        })
    }

    /// The rules from `data/destruction.toml`.
    /// Borrowed reference to the built-in rules, parsed once.
    pub fn builtin_ref() -> Result<&'static Self, &'static DestructionError> {
        static CACHE: std::sync::OnceLock<Result<DestructionRules, DestructionError>> =
            std::sync::OnceLock::new();
        CACHE
            .get_or_init(|| Self::parse(BUILTIN_DESTRUCTION))
            .as_ref()
    }

    pub fn builtin() -> Result<Self, DestructionError> {
        Self::builtin_ref().cloned().map_err(Clone::clone)
    }

    /// Index of the class of a catalog id.
    pub fn class_of(&self, id: &str) -> Option<usize> {
        self.classes
            .iter()
            .position(|c| c.ids.iter().any(|i| i == id))
    }

    /// Per object kind of `map` ([`Map::object_kinds`]): the mass (kg)
    /// from which vehicles crush it, by its class and variant (0: never).
    pub fn kind_crush_kg(&self, map: &Map) -> Vec<u32> {
        map.object_kinds()
            .iter()
            .map(|k| {
                self.class_of(&k.id)
                    .map_or(0, |c| self.classes[c].crush_kg(&k.variant))
            })
            .collect()
    }

    /// Indices (ascending) of the objects of `map` that could be crushed
    /// by their kind but stand in a dense stand of their class
    /// (`stand_radius_mm`, `stand_min_objects`, prompt 106): a wood, not
    /// a row of trees. Counted as the map places them.
    pub fn dense_stands(&self, map: &Map) -> Vec<u32> {
        let kind_kg = self.kind_crush_kg(map);
        let kind_class: Vec<Option<usize>> = map
            .object_kinds()
            .iter()
            .map(|k| self.class_of(&k.id))
            .collect();
        let mut dense = Vec::new();
        for (c, class) in self.classes.iter().enumerate() {
            if class.stand_radius_mm == 0 || class.stand_min_objects == 0 {
                continue;
            }
            let members: Vec<u32> = (0u32..)
                .zip(map.objects())
                .filter(|(_, o)| kind_class[usize::from(o.kind)] == Some(c))
                .map(|(i, _)| i)
                .collect();
            if members.is_empty() {
                continue;
            }
            // Buckets as large as the radius: neighbors lie in the 3 x 3
            // buckets around an object.
            let radius = Fixed::from_num(class.stand_radius_mm) / 1000;
            let size = map.size();
            let origin = Vec2::new(-size.x / 2, -size.y / 2);
            let columns = (size.x / radius).ceil().to_num::<i64>().max(0) + 1;
            let rows = (size.y / radius).ceil().to_num::<i64>().max(0) + 1;
            let bucket = |p: Vec2| {
                let axis = |v: Fixed, o: Fixed, n: i64| {
                    ((v - o) / radius).floor().to_num::<i64>().clamp(0, n - 1)
                };
                (axis(p.x, origin.x, columns), axis(p.y, origin.y, rows))
            };
            let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); (columns * rows) as usize];
            for &i in &members {
                let (bx, by) = bucket(map.objects()[i as usize].position);
                buckets[(by * columns + bx) as usize].push(i);
            }
            let r2 = radius * radius;
            for &i in &members {
                let object = &map.objects()[i as usize];
                if kind_kg[usize::from(object.kind)] == 0 {
                    continue;
                }
                let (bx, by) = bucket(object.position);
                let mut near = 0u32;
                'count: for y in (by - 1).max(0)..=(by + 1).min(rows - 1) {
                    for x in (bx - 1).max(0)..=(bx + 1).min(columns - 1) {
                        for &j in &buckets[(y * columns + x) as usize] {
                            if j == i {
                                continue;
                            }
                            let d = map.objects()[j as usize].position - object.position;
                            if d.x * d.x + d.y * d.y <= r2 {
                                near += 1;
                                if near >= class.stand_min_objects {
                                    break 'count;
                                }
                            }
                        }
                    }
                }
                if near >= class.stand_min_objects {
                    dense.push(i);
                }
            }
        }
        dense.sort_unstable();
        dense
    }

    /// What the path grid of `map` needs to let heavy vehicles plan
    /// through the objects they crush (prompts 093 and 106).
    pub fn crushing(&self, map: &Map) -> crate::path::Crushing {
        crate::path::Crushing {
            kind_kg: self
                .kind_crush_kg(map)
                .into_iter()
                .zip(map.object_kinds())
                .map(|(kg, k)| if k.blocks.large() { kg } else { 0 })
                .collect(),
            never: self.dense_stands(map),
            detour_m: self.crush.detour_m,
            work_limits: Vec::new(),
        }
    }

    pub(crate) fn hash_into(&self, h: &mut StableHasher) {
        h.write_u32(self.damage.min_caliber_mm);
        match self.blast {
            None => h.write_u8(0),
            Some(b) => {
                h.write_u8(1);
                h.write_u32(b.min_caliber_mm);
                h.write_u32(b.base_caliber_mm);
                h.write_u32(b.damage_per_mm);
                h.write_u32(b.radius_mm_per_mm);
                h.write_u32(b.max_radius_m);
            }
        }
        h.write_u32(self.crush.detour_m);
        h.write_u32(self.crush.slow_pct);
        h.write_u32(self.crush.slow_ticks);
        h.write_u32(self.crush.slow_max_ticks);
        h.write_u64(self.classes.len() as u64);
        for c in &self.classes {
            h.write_u64(c.ids.len() as u64);
            for id in &c.ids {
                h.write_bytes(id.as_bytes());
                h.write_u8(0);
            }
            h.write_u32(c.hp);
            h.write_u32(c.damaged_pct);
            h.write_bytes(c.remains.name().as_bytes());
            h.write_u8(match c.ruin_blocks {
                Blocks::None => 0,
                Blocks::Small => 1,
                Blocks::Large => 2,
                Blocks::All => 3,
            });
            h.write_u32(c.ruin_height_pct);
            h.write_u32(c.crush_min_mass_kg);
            h.write_u64(c.crush_variants.len() as u64);
            for (variant, &kg) in &c.crush_variants {
                h.write_bytes(variant.as_bytes());
                h.write_u8(0);
                h.write_u32(kg);
            }
            h.write_u32(c.stand_radius_mm);
            h.write_u32(c.stand_min_objects);
            for v in [&c.damaged_variant, &c.ruin_variant] {
                h.write_bytes(v.as_deref().unwrap_or("").as_bytes());
                h.write_u8(0);
            }
            h.write_u8(u8::from(c.blast) | u8::from(c.damaged_clear) << 1);
            h.write_u32(c.damaged_height_pct);
            // Prompt 135; classes without these fields hash as before.
            if c.min_caliber_mm.is_some() || c.shelled || c.fall_step_deg > 0 || c.debris.is_some()
            {
                h.write_u8(5);
                h.write_u32(c.min_caliber_mm.unwrap_or(u32::MAX));
                h.write_u8(u8::from(c.shelled));
                h.write_u32(u32::from(c.fall_step_deg));
                match c.debris {
                    None => h.write_u8(0),
                    Some(d) => {
                        h.write_u8(1);
                        for v in [
                            d.length_mm,
                            d.width_mm,
                            d.height_mm,
                            d.infantry_speed_pct,
                            d.cover_pct,
                            d.soldier_damage,
                            d.vehicle_damage,
                        ] {
                            h.write_u32(v);
                        }
                    }
                }
            }
            // Prompt 139; classes without it hash as before.
            if let Some(b) = c.damaged_blocks {
                h.write_u8(6);
                h.write_u8(match b {
                    Blocks::None => 0,
                    Blocks::Small => 1,
                    Blocks::Large => 2,
                    Blocks::All => 3,
                });
            }
            // Prompt 141; classes without it hash as before.
            if c.ruin_outline {
                h.write_u8(7);
            }
        }
    }
}

/// The band of debris of a fallen tower (prompt 135): a box of the class's
/// [`DebrisRule`] size from the middle of the tower in
/// its fall direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebrisBand {
    /// The tower (index into [`Map::objects`]).
    pub object: u32,
    /// Middle of the band.
    pub center: Vec2,
    /// Fall direction (the band's length runs along it).
    pub heading_deg: u16,
    pub half_length: Fixed,
    pub half_width: Fixed,
}

impl DebrisBand {
    pub fn new(map: &Map, object: u32, heading_deg: u16, rule: DebrisRule) -> Self {
        let o = &map.objects()[object as usize];
        let half_length = if rule.length_mm == 0 {
            map.object_kinds()[usize::from(o.kind)].height / 2
        } else {
            Fixed::from_num(rule.length_mm) / 2000
        };
        let (sin, cos) = sin_cos_deg(heading_deg);
        Self {
            object,
            center: o.position + Vec2::new(sin, -cos).scale(half_length),
            heading_deg,
            half_length,
            half_width: Fixed::from_num(rule.width_mm) / 2000,
        }
    }

    /// The band as a map object with a box (the tower's kind).
    pub fn as_object(&self, map: &Map) -> (MapObject, Shape) {
        let kind = map.objects()[self.object as usize].kind;
        (
            MapObject {
                kind,
                position: self.center,
                heading_deg: self.heading_deg,
            },
            Shape::Box {
                half_length: self.half_length,
                half_width: self.half_width,
            },
        )
    }

    /// The band cut short where its axis first reaches water that is not
    /// bridged (prompt 137: what falls into the river lies under water and
    /// blocks nothing); `water` tells water terrain ids. Also the bridge
    /// pieces (indices into [`Map::bridges`]) whose intact decks the axis
    /// crosses before that, in the order it crosses them.
    pub fn clipped(self, map: &Map, water: impl Fn(u8) -> bool) -> (Self, Vec<usize>) {
        let start = map.objects()[self.object as usize].position;
        let (sin, cos) = sin_cos_deg(self.heading_deg);
        let dir = Vec2::new(sin, -cos);
        let full = self.half_length * 2;
        let step = Fixed::from_num(2);
        let mut bridges = Vec::new();
        let mut end = full;
        let mut along = Fixed::ZERO;
        while along <= full {
            let p = start + dir.scale(along);
            let deck = map
                .bridges()
                .iter()
                .position(|b| b.intact && b.laid_by.is_none() && b.covers(p));
            match deck {
                Some(i) => {
                    if !bridges.contains(&i) {
                        bridges.push(i);
                    }
                }
                None if water(map.ground_terrain_at(p)) => {
                    end = along;
                    break;
                }
                None => {}
            }
            along += step;
        }
        let half_length = end / 2;
        (
            Self {
                center: start + dir.scale(half_length),
                half_length,
                ..self
            },
            bridges,
        )
    }

    /// Whether `p` lies in the band.
    pub fn contains(&self, p: Vec2) -> bool {
        let rel = p - self.center;
        let (sin, cos) = sin_cos_deg(self.heading_deg);
        let along = rel.x * sin - rel.y * cos;
        let across = rel.x * cos + rel.y * sin;
        along.abs() <= self.half_length && across.abs() <= self.half_width
    }
}

/// State of one map object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectState {
    /// Hit points left (0 for objects without hit points).
    pub hp: u32,
    pub stage: ObjectStage,
    /// Direction a felled tree or flattened fence fell to, `0..360`
    /// clockwise from north (like `MapObject::heading_deg`).
    pub fall_deg: u16,
}

/// Why an object changed its stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectCause {
    /// A projectile fired by this unit.
    Hit(UnitId),
    /// This vehicle drove over it.
    Crushed(UnitId),
    /// It burned (prompt 041); the unit whose hit started the fire.
    Fire(UnitId),
}

/// An object changed its stage during the last tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectEvent {
    /// Index into [`crate::Map::objects`].
    pub object: u32,
    pub stage: ObjectStage,
    /// What remains (only meaningful when `stage` is destroyed).
    pub remains: Remains,
    pub fall_deg: u16,
    /// Where the hit landed (or the crushing vehicle stood).
    pub at: Vec3,
    pub cause: ObjectCause,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;

    #[test]
    fn builtin_rules_parse_and_name_catalog_objects() {
        let rules = DestructionRules::builtin().unwrap();
        let catalog = Catalog::builtin().unwrap();
        for class in &rules.classes {
            for id in &class.ids {
                assert!(catalog.get(id).is_some(), "{id} is not in the catalog");
            }
        }
        let house = &rules.classes[rules.class_of("env_house_farm").unwrap()];
        assert_eq!(house.stage_at(2500), ObjectStage::Intact);
        assert_eq!(house.stage_at(1251), ObjectStage::Intact);
        assert_eq!(house.stage_at(1250), ObjectStage::Damaged);
        assert_eq!(house.stage_at(0), ObjectStage::Destroyed);
        let tree = &rules.classes[rules.class_of("env_tree_birch").unwrap()];
        assert_eq!(tree.stage_at(tree.hp), ObjectStage::Intact);
        assert_eq!(tree.stage_at(1), ObjectStage::Damaged);
        assert!(tree.blast && tree.damaged_clear);
        let blast = rules.blast.unwrap();
        // Mortars and light guns do not thin a forest; heavy charges do.
        assert!(blast.reach(800).is_none());
        assert!(blast.reach(750).is_none());
        let (h105, r105) = blast.reach(1050).unwrap();
        let (h132, r132) = blast.reach(1320).unwrap();
        assert!(h105 < tree.hp && h105 >= tree.hp - tree.damaged_hp());
        assert!(h132 > tree.hp && r132 > r105);
        assert!(rules.class_of("fort_bunker_mg").is_none());
    }

    #[test]
    fn rules_reject_bad_classes() {
        let bad = [
            "[damage]\nmin_caliber_mm = 20\n[[class]]\nids = []\nhp = 1\ndamaged_pct = 0\nremains = \"gone\"",
            "[damage]\nmin_caliber_mm = 20\n[[class]]\nids = [\"a\"]\nhp = 0\ndamaged_pct = 0\nremains = \"gone\"",
            "[damage]\nmin_caliber_mm = 20\n[[class]]\nids = [\"a\"]\nhp = 1\ndamaged_pct = 100\nremains = \"gone\"",
            "[damage]\nmin_caliber_mm = 20\n[[class]]\nids = [\"a\"]\nhp = 1\ndamaged_pct = 0\nremains = \"gone\"\nruin_height_pct = 5",
            "[damage]\nmin_caliber_mm = 20\n[[class]]\nids = [\"a\"]\nhp = 1\ndamaged_pct = 0\nremains = \"gone\"\n[[class]]\nids = [\"a\"]\nhp = 1\ndamaged_pct = 0\nremains = \"gone\"",
            "[damage]\nmin_caliber_mm = 20\n[[class]]\nids = [\"a\"]\nhp = 1\ndamaged_pct = 0\nremains = \"gone\"\nstand_radius_mm = 8000",
        ];
        for text in bad {
            assert!(DestructionRules::parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn variants_exist_in_the_object_rules() {
        let rules = DestructionRules::builtin().unwrap();
        let objects = crate::ObjectRules::builtin().unwrap();
        for class in &rules.classes {
            for id in &class.ids {
                for v in [&class.damaged_variant, &class.ruin_variant]
                    .into_iter()
                    .flatten()
                {
                    assert!(objects.find(id, v).is_some(), "{id} has no variant {v}");
                }
            }
            // Every crush variant belongs to at least one id of the class.
            for v in class.crush_variants.keys() {
                assert!(
                    class.ids.iter().any(|id| objects.find(id, v).is_some()),
                    "no id of {:?} has the variant {v}",
                    class.ids
                );
            }
        }
    }
}

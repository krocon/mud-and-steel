//! Realistic infantry marching, wall-hugging under fire, automatic building
//! shelter and organic individual soldier locomotion.
//!
//! Rules: `[infantry_motion]` in `data/tactics.toml`
//! (`crate::tactics::InfantryMotionRules`).
//!
//! - **March column (no enemy in sight, not under fire):** moving squads form a
//!   staggered 2-file column (`2er-Reihe`) from `two_files_from` living soldiers
//!   on, collapsing to single file (`1er-Reihe`) for small teams, narrow ground,
//!   bridges and tunnels. Soldiers sample along the curved polyline formed by
//!   the squad's recorded breadcrumb `trail` behind it and its remaining route
//!   ahead, so columns bend smoothly around building corners instead of swinging
//!   like a rigid plank.
//! - **Under fire — wall cover:** squads remember the direction of incoming fire
//!   (`threat_dir`). Moving squads under fire bend their route behind or along
//!   sheltered faces of nearby buildings and tall walls (macro detour with
//!   cooldown) and press single-file along those sheltered walls (micro
//!   wall-hugging). Standing squads under fire re-orient their cover spots
//!   toward the incoming fire and probe outward past `PathGrid` wall margins so
//!   buildings reliably yield passable cover spots.
//! - **Under fire — building shelter:** squads with automatic stance pinned or
//!   under heavy fire (or standing exposed in the open under fire) dash inside a
//!   nearby intact/damaged, unburnt, non-enemy building with enough capacity. A
//!   player order leaving a building sets a cooldown and remembers that building
//!   so automatic shelter never fights player control.
//! - **Organic individual soldier motion:** deterministic per-soldier pace
//!   variation, subtle organic drift, staggered start lag, smooth acceleration
//!   and arrival easing, personal-space repulsion between comrades, smart
//!   passable projection and wall-corner sliding.

use super::infantry::{BuildingCondition, distance_to_shape, mm, right_of, spots_behind};
use super::{Route, Sim, Unit, near_bridge, near_tunnel, stop};
use crate::infantry::{Stance, StanceOrder};
use crate::math::{Fixed, Vec2};
use crate::objects::Shape;
use crate::tactics::InfantryMotionRules;
use serde::{Deserialize, Serialize};

/// Maximum breadcrumb samples retained per squad (~30 m at 1.5 m spacing).
pub(super) const MAX_TRAIL: usize = 20;

/// `[infantry_motion]` rules converted to per-tick fixed-point constants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct InfantryMotionRt {
    pub(super) enabled: bool,
    pub(super) two_files_from: u32,
    pub(super) column_row: Fixed,
    pub(super) single_file: Fixed,
    pub(super) column_file: Fixed,
    pub(super) column_stagger: Fixed,
    pub(super) trail_step: Fixed,
    pub(super) enemy_alert: Fixed,
    pub(super) threat_remember: u32,
    pub(super) wall_search: Fixed,
    pub(super) wall_min_height: Fixed,
    pub(super) wall_gap: Fixed,
    pub(super) detour_max_extra: Fixed,
    pub(super) detour_cooldown: u32,
    pub(super) shelter_enabled: bool,
    pub(super) shelter_radius: Fixed,
    pub(super) shelter_moving_suppression: u32,
    pub(super) shelter_standing_suppression: u32,
    pub(super) shelter_cooldown: u32,
    pub(super) personal_space: Fixed,
    pub(super) jitter: Fixed,
    pub(super) pace_var_pct: u32,
    pub(super) start_lag_ticks: u32,
    /// Acceleration per tick in meters / tick².
    pub(super) soldier_accel: Fixed,
}

impl InfantryMotionRt {
    pub(super) fn new(
        rules: &InfantryMotionRules,
        tick_hz: u32,
        ticks: impl Fn(u32) -> u32,
    ) -> Self {
        let hz = Fixed::from_num(tick_hz.max(1));
        let soldier_accel = Fixed::from_num(rules.soldier_accel_mm_per_s2) / 1000 / (hz * hz);
        Self {
            enabled: rules.enabled == 1,
            two_files_from: rules.two_files_from.max(2),
            column_row: mm(rules.column_row_mm),
            single_file: mm(rules.single_file_mm),
            column_file: mm(rules.column_file_mm),
            column_stagger: mm(rules.column_stagger_mm),
            trail_step: mm(rules.trail_step_mm),
            enemy_alert: mm(rules.enemy_alert_mm),
            threat_remember: ticks(rules.threat_remember_ms),
            wall_search: mm(rules.wall_search_mm),
            wall_min_height: mm(rules.wall_min_height_mm),
            wall_gap: mm(rules.wall_gap_mm),
            detour_max_extra: mm(rules.detour_max_extra_mm),
            detour_cooldown: ticks(rules.detour_cooldown_ms),
            shelter_enabled: rules.enabled == 1 && rules.shelter_enabled == 1,
            shelter_radius: mm(rules.shelter_radius_mm),
            shelter_moving_suppression: rules.shelter_moving_suppression,
            shelter_standing_suppression: rules.shelter_standing_suppression,
            shelter_cooldown: ticks(rules.shelter_cooldown_ms),
            personal_space: mm(rules.personal_space_mm),
            jitter: mm(rules.jitter_mm),
            pace_var_pct: rules.pace_var_pct,
            start_lag_ticks: ticks(rules.start_lag_ms),
            soldier_accel,
        }
    }
}

/// A passable line along a sheltered face of a building or tall wall.
#[derive(Clone, Copy, Debug)]
pub(super) struct ShelteredWall {
    pub(super) object: u32,
    pub(super) start: Vec2,
    pub(super) end: Vec2,
    pub(super) tangent: Vec2,
    pub(super) length: Fixed,
}

fn dot(a: Vec2, b: Vec2) -> Fixed {
    a.x * b.x + a.y * b.y
}

/// Deterministic integer hash for per-soldier organic variation (no RNG draw).
pub(super) const fn soldier_hash(unit_id: u32, soldier_index: usize) -> u32 {
    let mut x = unit_id
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add((soldier_index as u32).wrapping_mul(0x85EB_CA6B));
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^ (x >> 16)
}

/// Smooth triangle wave in `[-1, +1]` with integer period `period >= 4`.
fn tri_wave(phase: u64, period: u64) -> Fixed {
    let p = period.max(4);
    let q = (phase % p) as i64;
    let half = (p / 2) as i64;
    let val = if q <= half {
        2 * q - half
    } else {
        3 * half - 2 * q
    };
    Fixed::from_num(val) / Fixed::from_num(half)
}

/// Deterministic organic position offset `(forward, right)` for soldier `k`.
/// While standing in open formation, returns a tiny static offset that keeps
/// pairwise distances well above 2 m; while moving, adds a gentle slow weave.
pub(super) fn organic_offset(
    unit_id: u32,
    k: usize,
    tick: u64,
    moving: bool,
    jitter: Fixed,
) -> (Fixed, Fixed) {
    if jitter <= Fixed::ZERO {
        return (Fixed::ZERO, Fixed::ZERO);
    }
    let h = soldier_hash(unit_id, k);
    let static_fwd = Fixed::from_num(i32::try_from(h & 0xFF).unwrap_or(0) - 128) / 128;
    let static_lat = Fixed::from_num(i32::try_from((h >> 8) & 0xFF).unwrap_or(0) - 128) / 128;
    if !moving {
        let cap = jitter.min(Fixed::from_num(28) / 100);
        return (static_fwd * cap, static_lat * cap);
    }
    let p_fwd = 109 + u64::from((h >> 16) % 73);
    let p_lat = 127 + u64::from((h >> 22) % 83);
    let w_fwd = tri_wave(tick + u64::from(h & 0x3FF), p_fwd);
    let w_lat = tri_wave(tick + u64::from((h >> 10) & 0x3FF), p_lat);
    let fwd = (static_fwd / 3 + w_fwd * 2 / 3) * jitter;
    let lat = (static_lat / 3 + w_lat * 2 / 3) * jitter;
    (fwd, lat)
}

/// Individual deterministic pace scale in percent (`100 - var ..= 100 + var`).
pub(super) const fn pace_factor_pct(unit_id: u32, k: usize, var_pct: u32) -> u32 {
    if var_pct == 0 {
        return 100;
    }
    let span = 2 * var_pct + 1;
    let h = soldier_hash(unit_id, k);
    100 - var_pct + (h % span)
}

/// Staggered start lag (ticks) when soldier `m` (living rank in column/squad)
/// starts moving from standstill. Point man (`m == 0`) steps off immediately.
pub(super) fn start_lag_for(unit_id: u32, k: usize, m: usize, max_lag: u32) -> u8 {
    if m == 0 || max_lag == 0 {
        return 0;
    }
    let h = soldier_hash(unit_id, k);
    let base = u32::try_from(m).unwrap_or(0) + (h % 3);
    u8::try_from(base.min(max_lag)).unwrap_or(u8::MAX)
}

/// Closest point on segment `[a, b]` to `p`, returning `(point, param_t_along_ab)`.
fn project_segment(p: Vec2, a: Vec2, b: Vec2) -> (Vec2, Fixed) {
    let ab = b - a;
    let len = ab.length();
    if len <= Fixed::ZERO {
        return (a, Fixed::ZERO);
    }
    let dir = Vec2::new(ab.x / len, ab.y / len);
    let t = dot(p - a, dir).clamp(Fixed::ZERO, len);
    (a + dir.scale(t), t)
}

/// Cover spots behind `object` like [`spots_behind`], probing slightly farther
/// outward when `PathGrid` blocks the default gap of a solid box (buildings).
pub(super) fn spots_behind_passable(
    object: &crate::objects::MapObject,
    shape: Shape,
    facing: Vec2,
    gap: Fixed,
    spacing: Fixed,
    passable: impl Fn(Vec2) -> bool,
    out: &mut Vec<Vec2>,
) {
    let start = out.len();
    spots_behind(object, shape, facing, gap, spacing, out);
    if out[start..].iter().any(|&p| passable(p)) {
        return;
    }
    if !matches!(shape, Shape::Box { .. }) {
        return;
    }
    // Building walls may lie inside a blocked 4 m path cell: probe outward
    // in 1 m steps up to 3 m beyond `gap` to find the tightest passable cover line.
    for extra in 1..=3 {
        out.truncate(start);
        spots_behind(
            object,
            shape,
            facing,
            gap + Fixed::from_num(extra),
            spacing,
            out,
        );
        if out[start..].iter().any(|&p| passable(p)) {
            return;
        }
    }
    out.truncate(start);
}

impl Sim {
    /// Replaces the `[infantry_motion]` rules of the match (for tests comparing
    /// with the rule off). Not a player command.
    pub fn set_infantry_motion_rules(&mut self, rules: InfantryMotionRules) {
        self.tactics.rules.infantry_motion = rules;
        let tick_hz = self.tick_hz;
        let ratio = self
            .unit_types
            .iter()
            .find(|t| t.combat.is_infantry())
            .map_or((1, 1), |t| t.combat.time_ratio);
        self.tactics.infantry_motion = InfantryMotionRt::new(&rules, tick_hz, |ms| {
            super::tactics::ticks_of(ms, tick_hz, ratio)
        });
    }

    /// The `[infantry_motion]` rules of the match.
    pub const fn infantry_motion_rules(&self) -> &InfantryMotionRules {
        &self.tactics.rules.infantry_motion
    }

    /// Remembers incoming fire direction `back` (pointing from the squad toward
    /// the shooter or blast) on squad `j`.
    pub(super) fn record_squad_threat(&mut self, j: usize, back: Vec2) {
        let rt = self.tactics.infantry_motion;
        if !rt.enabled || rt.threat_remember == 0 {
            return;
        }
        let Some(dir) = crate::formation::normalized(back) else {
            return;
        };
        if let Some(s) = &mut self.units[j].squad {
            s.tactics.threat_dir = dir;
            s.tactics.threat_ticks = rt.threat_remember;
        }
    }

    /// Remembers incoming fire direction from a blast at `blast_pos` on squad `j`.
    pub(super) fn record_squad_blast_threat(&mut self, j: usize, blast_pos: Vec2) {
        let pos = self.units[j].position;
        self.record_squad_threat(j, blast_pos - pos);
    }

    /// Direction toward the current threat to squad `i` (from recent fire or
    /// visible active target while under fire).
    pub(super) fn squad_threat_dir(&self, i: usize) -> Option<Vec2> {
        let unit = &self.units[i];
        let squad = unit.squad.as_ref()?;
        if squad.tactics.threat_ticks > 0 && squad.tactics.threat_dir != Vec2::ZERO {
            return Some(squad.tactics.threat_dir);
        }
        let target_id = unit.combat.auto_target.or(match unit.combat.attack {
            Some(super::combat::Attack::Unit(id)) => Some(id),
            _ => None,
        })?;
        let t = self.units.binary_search_by_key(&target_id, |u| u.id).ok()?;
        let enemy = &self.units[t];
        enemy
            .alive()
            .then(|| crate::formation::normalized(enemy.position - unit.position))
            .flatten()
    }

    /// Whether squad `i` currently sees an enemy (or its owner spots a hostile
    /// unit within `enemy_alert`). Used to switch between relaxed march column
    /// and combat movement.
    pub(super) fn squad_sees_enemy(&self, i: usize) -> bool {
        let unit = &self.units[i];
        if unit.combat.auto_target.is_some() || unit.combat.attack.is_some() {
            return true;
        }
        let owner = unit.owner;
        let pos = unit.position;
        let alert = self.tactics.infantry_motion.enemy_alert;
        for (j, other) in self.units.iter().enumerate() {
            if !other.alive()
                || other.link.is_some()
                || self.teams.allied(owner, other.owner)
                || !self.owner_sees(i, j)
            {
                continue;
            }
            if alert > Fixed::ZERO && (other.position - pos).length() <= alert {
                return true;
            }
            if self.sees_unit(i, j) {
                return true;
            }
        }
        false
    }

    /// Whether squad `i` is currently under enemy fire.
    pub(super) fn squad_under_fire(&self, i: usize) -> bool {
        self.units[i]
            .squad
            .as_ref()
            .is_some_and(|s| s.suppressed > 0 || s.tactics.suppression > 0)
    }

    /// Records the squad's position into its breadcrumb trail so marching
    /// soldiers follow curves cleanly around building corners.
    pub(super) fn update_squad_trail(&mut self, i: usize) {
        let step = self.tactics.infantry_motion.trail_step;
        let unit = &mut self.units[i];
        let pos = unit.position;
        let Some(squad) = &mut unit.squad else {
            return;
        };
        if squad.garrison.is_some() {
            squad.trail.clear();
            return;
        }
        let Some(&last) = squad.trail.last() else {
            squad.trail.push(pos);
            return;
        };
        let dist = (pos - last).length();
        // Teleport (leaving building, disembarking): reset trail cleanly.
        if dist > Fixed::from_num(12) {
            squad.trail.clear();
            squad.trail.push(pos);
            return;
        }
        if dist >= step.max(Fixed::ONE / 2) {
            if squad.trail.len() >= MAX_TRAIL {
                squad.trail.remove(0);
            }
            squad.trail.push(pos);
        }
    }

    /// Samples a point and forward tangent at signed arc length `s` along squad
    /// `i`'s curved path (`s > 0` ahead along its route, `s < 0` behind along
    /// its recorded breadcrumb trail).
    fn sample_squad_polyline(unit: &Unit, trail: &[Vec2], s: Fixed) -> (Vec2, Vec2) {
        let base_dir = super::heading(unit).unwrap_or(unit.facing);
        if s == Fixed::ZERO {
            return (unit.position, base_dir);
        }
        if s > Fixed::ZERO {
            if let Route::Following {
                waypoints, next, ..
            } = &unit.route
            {
                let mut left = s;
                let mut cur = unit.position;
                let mut dir = base_dir;
                for &wp in &waypoints[*next..] {
                    let seg = wp - cur;
                    let len = seg.length();
                    if len > Fixed::ZERO {
                        dir = Vec2::new(seg.x / len, seg.y / len);
                        if left <= len {
                            return (cur + dir.scale(left), dir);
                        }
                        left -= len;
                        cur = wp;
                    }
                }
                return (cur, dir);
            }
            return (unit.position + base_dir.scale(s), base_dir);
        }
        // s < 0: walk backwards along recorded breadcrumb trail.
        let mut left = -s;
        let mut cur = unit.position;
        let mut dir = base_dir;
        for &prev in trail.iter().rev() {
            let seg = cur - prev;
            let len = seg.length();
            if len > Fixed::ZERO {
                dir = Vec2::new(seg.x / len, seg.y / len);
                if left <= len {
                    return (cur - dir.scale(left), dir);
                }
                left -= len;
                cur = prev;
            }
        }
        (cur - dir.scale(left), dir)
    }

    /// Remaining length along `unit`'s active route (0 if not following).
    fn remaining_route_length(unit: &Unit) -> Fixed {
        let Route::Following {
            waypoints, next, ..
        } = &unit.route
        else {
            return Fixed::ZERO;
        };
        let mut total = Fixed::ZERO;
        let mut cur = unit.position;
        for &wp in &waypoints[*next..] {
            total += (wp - cur).length();
            cur = wp;
        }
        total
    }

    /// Computes marching column places (`1er-Reihe` or staggered `2er-Reihe`)
    /// along the squad's curved `(trail <- center -> route)` polyline when
    /// moving with no enemy in sight and not under fire. Returns `None` when
    /// the squad should use combat formation / bounds / escort instead.
    pub(super) fn march_column_places(&self, i: usize) -> Option<Vec<Vec2>> {
        let rt = self.tactics.infantry_motion;
        if !rt.enabled {
            return None;
        }
        let unit = &self.units[i];
        if !matches!(unit.route, Route::Following { .. }) {
            return None;
        }
        let squad = unit.squad.as_ref()?;
        if squad.garrison.is_some()
            || squad.tactics.bound.is_some()
            || squad.tactics.assault
            || squad.tactics.retreating
            || squad.tactics.pinned
            || squad.tactics.contact > 0
            || self.squad_under_fire(i)
            || self.escort_of(i).is_some()
            || self.squad_sees_enemy(i)
        {
            return None;
        }
        let living = squad.alive_count() as usize;
        if living == 0 {
            return None;
        }
        let profile = unit.unit_type as usize;
        let grid = &self.paths.grid;
        let map = &self.map;
        let passable = |p: Vec2| map.contains(p) && grid.passable_for(profile, p);
        let dir = super::heading(unit).unwrap_or(unit.facing);
        let right = right_of(dir);
        let probe = (rt.column_file / 2 + Fixed::ONE).max(Fixed::from_num(18) / 10);
        let narrow = near_bridge(map, unit.position)
            || near_tunnel(map, unit.position)
            || !passable(unit.position + right.scale(probe))
            || !passable(unit.position - right.scale(probe));
        let single_file = (living as u32) < rt.two_files_from || narrow;
        let hold_limit = (unit.spread - Fixed::ONE).max(Fixed::from_num(3));
        let remaining = Self::remaining_route_length(unit);
        let mut out = Vec::with_capacity(living);
        if single_file {
            let step = if living > 1 {
                let max_span = (hold_limit * 2 - Fixed::ONE).max(Fixed::ONE);
                rt.single_file
                    .min(max_span / Fixed::from_num(u32::try_from(living - 1).unwrap_or(1)))
            } else {
                Fixed::ZERO
            };
            let total_len =
                step * Fixed::from_num(u32::try_from(living.saturating_sub(1)).unwrap_or(0));
            let lead = (total_len / 2).min(remaining).min(hold_limit - Fixed::ONE);
            let micro_side = Fixed::from_num(16) / 100;
            for m in 0..living {
                let s = lead - step * Fixed::from_num(u32::try_from(m).unwrap_or(0));
                let s = s.clamp(-hold_limit + Fixed::ONE / 2, hold_limit - Fixed::ONE / 2);
                let (pt, tan) = Self::sample_squad_polyline(unit, &squad.trail, s);
                let lat = if m.is_multiple_of(2) {
                    -micro_side
                } else {
                    micro_side
                };
                let candidate = pt + right_of(tan).scale(lat);
                out.push(if passable(candidate) { candidate } else { pt });
            }
        } else {
            let rows = living.div_ceil(2);
            let row_step = if rows > 1 {
                let max_span = (hold_limit * 2 - Fixed::from_num(2)).max(Fixed::ONE);
                rt.column_row
                    .min(max_span / Fixed::from_num(u32::try_from(rows - 1).unwrap_or(1)))
            } else {
                Fixed::ZERO
            };
            let total_len = row_step
                * Fixed::from_num(u32::try_from(rows.saturating_sub(1)).unwrap_or(0))
                + rt.column_stagger;
            let lead = (total_len / 2).min(remaining).min(hold_limit - Fixed::ONE);
            let half_file = rt.column_file / 2;
            for m in 0..living {
                let row = m / 2;
                let right_file = !m.is_multiple_of(2);
                let stagger = if right_file {
                    rt.column_stagger
                } else {
                    Fixed::ZERO
                };
                let s =
                    lead - row_step * Fixed::from_num(u32::try_from(row).unwrap_or(0)) - stagger;
                let s = s.clamp(-hold_limit + Fixed::ONE / 2, hold_limit - Fixed::ONE / 2);
                let (pt, tan) = Self::sample_squad_polyline(unit, &squad.trail, s);
                let side = if right_file { half_file } else { -half_file };
                let candidate = pt + right_of(tan).scale(side);
                out.push(if passable(candidate) { candidate } else { pt });
            }
        }
        Some(out)
    }

    /// Finds the tightest passable line along one face of a box object.
    fn passable_box_face(
        &self,
        profile: usize,
        face_center: Vec2,
        normal: Vec2,
        tangent: Vec2,
        half_span: Fixed,
        min_gap: Fixed,
    ) -> Option<(Vec2, Vec2)> {
        let grid = &self.paths.grid;
        let map = &self.map;
        let passable = |p: Vec2| map.contains(p) && grid.passable_for(profile, p);
        let step_gap = Fixed::from_num(8) / 10;
        let margin = (half_span / 8).min(Fixed::ONE);
        let span = (half_span - margin).max(Fixed::ZERO);
        for attempt in 0..8 {
            let g = min_gap + step_gap * Fixed::from_num(attempt);
            let base = face_center + normal.scale(g);
            // Sample along the face (inset slightly from exact corners so a
            // single corner sticking into a passable cell never masquerades as
            // a clear wall) and require at least half the face to be passable.
            let samples: i32 = 8;
            let mut best_run: Option<(i32, i32)> = None;
            let mut cur_start: Option<i32> = None;
            for k in 0..=samples {
                let u = -span + span * 2 * Fixed::from_num(k) / Fixed::from_num(samples);
                let p = base + tangent.scale(u);
                if passable(p) {
                    if cur_start.is_none() {
                        cur_start = Some(k);
                    }
                } else if let Some(s) = cur_start.take() {
                    let e = k - 1;
                    if best_run.is_none_or(|(bs, be)| (e - s) > (be - bs)) {
                        best_run = Some((s, e));
                    }
                }
            }
            if let Some(s) = cur_start {
                let e = samples;
                if best_run.is_none_or(|(bs, be)| (e - s) > (be - bs)) {
                    best_run = Some((s, e));
                }
            }
            if let Some((s, e)) = best_run
                && (e - s) * 2 >= samples
            {
                let u0 = -span + span * 2 * Fixed::from_num(s) / Fixed::from_num(samples);
                let u1 = -span + span * 2 * Fixed::from_num(e) / Fixed::from_num(samples);
                return Some((base + tangent.scale(u0), base + tangent.scale(u1)));
            }
        }
        None
    }

    /// Finds the best sheltered face of a solid building or tall wall near
    /// `anchor` within `radius` that protects from `threat_dir` while moving
    /// roughly in `move_dir`.
    pub(super) fn best_sheltered_wall(
        &self,
        profile: usize,
        anchor: Vec2,
        radius: Fixed,
        threat_dir: Vec2,
        move_dir: Vec2,
    ) -> Option<ShelteredWall> {
        let rt = self.tactics.infantry_motion;
        if !rt.enabled || radius <= Fixed::ZERO {
            return None;
        }
        let kinds = self.map.object_kinds();
        let objects = self.map.objects();
        let leeward_cos = -Fixed::from_num(20) / 100;
        let max_side_cos = Fixed::from_num(15) / 100;
        let min_align = Fixed::from_num(50) / 100;
        let mut best: Option<(i32, Fixed, u32, ShelteredWall)> = None;

        for o in self.infantry.index.near(anchor, radius) {
            if !self.gives_cover(o) || self.object_burning(o) {
                continue;
            }
            let obj = &objects[o as usize];
            let kind = &kinds[usize::from(obj.kind)];
            if kind.deck.is_some() || !kind.blocks.large() || kind.height < rt.wall_min_height {
                continue;
            }
            let Shape::Box {
                half_length,
                half_width,
            } = kind.shape
            else {
                continue;
            };
            let is_building = self.building_capacity(o).is_some();
            // Skip tiny posts / trees; focus on genuine house walls & stone walls.
            if !is_building && half_length.max(half_width) < Fixed::from_num(15) / 10 {
                continue;
            }
            let (fwd, right) = obj.axes();
            let faces = [
                (
                    obj.position + fwd.scale(half_length),
                    fwd,
                    right,
                    half_width,
                ),
                (
                    obj.position - fwd.scale(half_length),
                    Vec2::ZERO - fwd,
                    right,
                    half_width,
                ),
                (
                    obj.position + right.scale(half_width),
                    right,
                    fwd,
                    half_length,
                ),
                (
                    obj.position - right.scale(half_width),
                    Vec2::ZERO - right,
                    fwd,
                    half_length,
                ),
            ];
            for (fc, normal, raw_tan, half_span) in faces {
                if half_span < Fixed::ONE {
                    continue;
                }
                let facing_threat = dot(normal, threat_dir);
                if facing_threat > max_side_cos {
                    // Exposed side facing into enemy fire: never use.
                    continue;
                }
                let leeward = facing_threat <= leeward_cos;
                // Orient tangent along `move_dir`.
                let tan = if dot(raw_tan, move_dir) >= Fixed::ZERO {
                    raw_tan
                } else {
                    Vec2::ZERO - raw_tan
                };
                let align = dot(tan, move_dir);
                if !leeward && align < min_align {
                    // Tangential wall is only useful if it runs along our travel line.
                    continue;
                }
                let Some((a, b)) =
                    self.passable_box_face(profile, fc, normal, tan, half_span, rt.wall_gap)
                else {
                    continue;
                };
                let (proj, _) = project_segment(anchor, a, b);
                let dist = (proj - anchor).length();
                if dist > radius {
                    continue;
                }
                let len = (b - a).length();
                // Lower priority tier is better:
                // 0 = leeward building wall, 1 = leeward wall,
                // 2 = side building wall along travel, 3 = side wall along travel.
                let tier = match (leeward, is_building) {
                    (true, true) => 0,
                    (true, false) => 1,
                    (false, true) => 2,
                    (false, false) => 3,
                };
                let wall = ShelteredWall {
                    object: o,
                    start: a,
                    end: b,
                    tangent: tan,
                    length: len,
                };
                let key = (tier, dist, o);
                if best.as_ref().is_none_or(|b| key < (b.0, b.1, b.2)) {
                    best = Some((tier, dist, o, wall));
                }
            }
        }
        best.map(|(_, _, _, w)| w)
    }

    /// Projects a moving squad under fire into a tight single-file line hugging
    /// a sheltered wall of a nearby building or tall wall.
    pub(super) fn wall_hug_places(&self, i: usize) -> Option<(Vec<Vec2>, u32)> {
        let rt = self.tactics.infantry_motion;
        if !rt.enabled {
            return None;
        }
        let unit = &self.units[i];
        if !matches!(unit.route, Route::Following { .. }) {
            return None;
        }
        let squad = unit.squad.as_ref()?;
        if squad.garrison.is_some()
            || squad.order != StanceOrder::Auto
            || squad.tactics.bound.is_some()
            || squad.tactics.assault
            || squad.tactics.retreating
            || !self.squad_under_fire(i)
            || self.escort_of(i).is_some()
            || near_bridge(&self.map, unit.position)
            || near_tunnel(&self.map, unit.position)
        {
            return None;
        }
        let threat_dir = self.squad_threat_dir(i)?;
        let move_dir = super::heading(unit).unwrap_or(unit.facing);
        let hold_limit = (unit.spread - Fixed::ONE).max(Fixed::from_num(3));
        let search = rt.wall_search.min(hold_limit);
        let wall = self.best_sheltered_wall(
            unit.unit_type as usize,
            unit.position,
            search,
            threat_dir,
            move_dir,
        )?;
        let living = squad.alive_count() as usize;
        if living == 0 {
            return None;
        }
        let (_, center_t) = project_segment(unit.position, wall.start, wall.end);
        let step = if living > 1 {
            let avail = wall.length.max(Fixed::from_num(2));
            let fit_wall = avail / Fixed::from_num(u32::try_from(living - 1).unwrap_or(1));
            let fit_spread = (hold_limit * 2 - Fixed::from_num(2)).max(Fixed::ONE)
                / Fixed::from_num(u32::try_from(living - 1).unwrap_or(1));
            rt.single_file.min(fit_wall.max(Fixed::ONE)).min(fit_spread)
        } else {
            Fixed::ZERO
        };
        let span = step * Fixed::from_num(u32::try_from(living.saturating_sub(1)).unwrap_or(0));
        let half = span / 2;
        let profile = unit.unit_type as usize;
        let grid = &self.paths.grid;
        let map = &self.map;
        let mut out = Vec::with_capacity(living);
        for m in 0..living {
            let offset = half - step * Fixed::from_num(u32::try_from(m).unwrap_or(0));
            let t = (center_t + offset).clamp(Fixed::ZERO, wall.length);
            let mut p = wall.start + wall.tangent.scale(t);
            // Keep strictly inside `hold_limit` so combat hit broadphase never misses.
            let rel = p - unit.position;
            let d = rel.length();
            if d > hold_limit && d > Fixed::ZERO {
                p = unit.position + Vec2::new(rel.x / d, rel.y / d).scale(hold_limit);
            }
            if !map.contains(p) || !grid.passable_for(profile, p) {
                p = unit.position;
            }
            out.push(p);
        }
        Some((out, wall.object))
    }

    /// Bends a moving squad's active route behind or along a sheltered wall of
    /// a nearby building when under enemy fire.
    pub(super) fn try_wall_detour(&mut self, i: usize) {
        let rt = self.tactics.infantry_motion;
        if !rt.enabled || rt.detour_max_extra <= Fixed::ZERO {
            return;
        }
        let unit = &self.units[i];
        let Some(squad) = &unit.squad else {
            return;
        };
        if squad.order != StanceOrder::Auto
            || squad.garrison.is_some()
            || squad.enter.is_some()
            || squad.tactics.retreating
            || squad.tactics.assault
            || squad.tactics.detour_cooldown > 0
            || !self.squad_under_fire(i)
            || self.escort_of(i).is_some()
            || self.has_work_job(i)
            || self.transport_task_name(unit.id).is_some()
            || near_bridge(&self.map, unit.position)
            || near_tunnel(&self.map, unit.position)
        {
            return;
        }
        let Some(threat_dir) = self.squad_threat_dir(i) else {
            return;
        };
        let Route::Following {
            waypoints, next, ..
        } = &unit.route
        else {
            return;
        };
        let Some(&wp) = waypoints.get(*next) else {
            return;
        };
        let from = unit.position;
        let leg = wp - from;
        let leg_len = leg.length();
        if leg_len < Fixed::from_num(8) {
            return;
        }
        let move_dir = Vec2::new(leg.x / leg_len, leg.y / leg_len);
        let probe_len = leg_len.min(Fixed::from_num(32));
        let probe_mid = from + move_dir.scale(probe_len / 2);
        let profile = unit.unit_type as usize;
        let Some(wall) =
            self.best_sheltered_wall(profile, probe_mid, rt.wall_search, threat_dir, move_dir)
        else {
            return;
        };
        // If already hugging this wall closely, no detour needed.
        let (cur_proj, _) = project_segment(from, wall.start, wall.end);
        if (cur_proj - from).length() <= Fixed::from_num(3) {
            if let Some(s) = &mut self.units[i].squad {
                s.tactics.wall_cover = Some(wall.object);
            }
            return;
        }
        // Choose entry and exit points along the sheltered wall that progress
        // forward along `move_dir`.
        let along_a = dot(wall.start - from, move_dir);
        let along_b = dot(wall.end - from, move_dir);
        let mut pts = Vec::with_capacity(2);
        if along_a >= -Fixed::from_num(2) && along_a < leg_len {
            pts.push(wall.start);
        }
        if along_b > Fixed::from_num(2)
            && along_b <= leg_len + Fixed::from_num(4)
            && pts
                .last()
                .is_none_or(|&p| (wall.end - p).length() >= Fixed::from_num(3))
        {
            pts.push(wall.end);
        }
        if pts.is_empty() {
            let (mid_proj, _) = project_segment(probe_mid, wall.start, wall.end);
            let along_m = dot(mid_proj - from, move_dir);
            if along_m > Fixed::ZERO && along_m < leg_len {
                pts.push(mid_proj);
            }
        }
        if pts.is_empty() {
            return;
        }
        // Check line-of-sight and detour cost budget.
        let grid = &self.paths.grid;
        let map = &self.map;
        let mut detour_len = Fixed::ZERO;
        let mut prev = from;
        for &p in &pts {
            if !map.contains(p) || !grid.line_of_sight_for(profile, prev, p) {
                return;
            }
            detour_len += (p - prev).length();
            prev = p;
        }
        if !grid.line_of_sight_for(profile, prev, wp) {
            return;
        }
        detour_len += (wp - prev).length();
        if detour_len > leg_len + rt.detour_max_extra {
            return;
        }
        let unit = &mut self.units[i];
        if let Route::Following {
            waypoints,
            next,
            best,
            stalled,
        } = &mut unit.route
        {
            let idx = *next;
            for (k, p) in pts.into_iter().enumerate() {
                waypoints.insert(idx + k, p);
            }
            *best = Fixed::MAX;
            *stalled = 0;
        }
        if let Some(s) = &mut unit.squad {
            s.tactics.detour_cooldown = rt.detour_cooldown.max(1);
            s.tactics.wall_cover = Some(wall.object);
            // Duck straight into a crouch-jog behind the wall without pausing
            // upright in the street.
            if s.order == StanceOrder::Auto {
                s.stance = Stance::Kneel;
                s.changing = 0;
            }
        }
    }

    /// Whether at least half of squad `i`'s living soldiers already stand in
    /// heavy cover (grade >= 2).
    fn squad_well_covered(&self, i: usize) -> bool {
        let unit = &self.units[i];
        let Some(squad) = &unit.squad else {
            return false;
        };
        let mut alive = 0u32;
        let mut heavy = 0u32;
        for s in &squad.soldiers {
            if !s.alive() {
                continue;
            }
            alive += 1;
            if s.at_spot() {
                let g = s.cover.map_or(0, |o| self.object_cover_grade(o));
                if g >= 2 || self.near_sandbag(s.position) {
                    heavy += 1;
                }
            }
        }
        alive > 0 && heavy * 2 >= alive
    }

    /// Finds the nearest safe, unburnt, non-enemy, non-ruin building within
    /// `shelter_radius` that has room for squad `i`, together with the closest
    /// reachable passable perimeter point to approach.
    fn find_shelter_building(&self, i: usize) -> Option<(u32, Vec2)> {
        let rt = self.tactics.infantry_motion;
        let unit = &self.units[i];
        let squad = unit.squad.as_ref()?;
        let need = squad.alive_count();
        if need == 0 || rt.shelter_radius <= Fixed::ZERO {
            return None;
        }
        let pos = unit.position;
        let profile = unit.unit_type as usize;
        let enter_dist = mm(self.infantry.rules.building.enter_mm);
        let threat_dir = self.squad_threat_dir(i);
        let objects = self.map.objects();
        let kinds = self.map.object_kinds();
        let mut best: Option<(u8, Fixed, u32, Vec2)> = None;

        for b in self.infantry.index.near(pos, rt.shelter_radius) {
            if Some(b) == squad.tactics.left_building {
                continue;
            }
            let Some(cap) = self.building_capacity(b) else {
                continue;
            };
            if self.building_condition(b) == BuildingCondition::Ruin || self.object_burning(b) {
                continue;
            }
            let (owner, inside) = self.building_occupants(b);
            if owner.is_some_and(|o| o != unit.owner) || inside + need > cap {
                continue;
            }
            let obj = &objects[b as usize];
            let shape = kinds[usize::from(obj.kind)].shape;
            let d = distance_to_shape(pos, obj, shape);
            if d > rt.shelter_radius {
                continue;
            }
            // Never dash straight toward incoming enemy fire to reach a house.
            if let Some(td) = threat_dir
                && crate::formation::normalized(obj.position - pos)
                    .is_some_and(|to_obj| dot(to_obj, td) > Fixed::from_num(35) / 100)
            {
                continue;
            }
            // Pick the closest reachable passable perimeter point within entry
            // distance, preferring sheltered sides over the fire-facing face.
            let approach = if d <= enter_dist {
                pos
            } else {
                let (fwd, right) = obj.axes();
                let (hl, hw) = match shape {
                    Shape::Box {
                        half_length,
                        half_width,
                    } => (half_length, half_width),
                    Shape::Feet {
                        half_length,
                        half_width,
                        ..
                    } => (half_length, half_width),
                    Shape::Circle { radius } => (radius, radius),
                };
                let fire_bias = Fixed::from_num(4);
                let mut best_pt: Option<(Fixed, Fixed, Vec2)> = None;
                let extras = [
                    Fixed::from_num(15) / 10,
                    Fixed::from_num(25) / 10,
                    Fixed::from_num(35) / 10,
                    Fixed::from_num(45) / 10,
                ];
                for extra in extras {
                    let faces = [
                        (fwd, right, hl, hw),
                        (Vec2::ZERO - fwd, right, hl, hw),
                        (right, fwd, hw, hl),
                        (Vec2::ZERO - right, fwd, hw, hl),
                    ];
                    for (normal, tangent, h_n, h_t) in faces {
                        let base = obj.position + normal.scale(h_n + extra);
                        let exposed = threat_dir
                            .is_some_and(|td| dot(normal, td) > Fixed::from_num(35) / 100);
                        for frac in [-Fixed::ONE / 2, Fixed::ZERO, Fixed::ONE / 2] {
                            let p = base + tangent.scale(h_t * frac);
                            if self.map.contains(p)
                                && distance_to_shape(p, obj, shape) <= enter_dist
                                && self.paths.grid.passable_for(profile, p)
                                && self.paths.grid.reachable(profile, pos, p)
                            {
                                let pd = (p - pos).length();
                                let score = if exposed { pd + fire_bias } else { pd };
                                if best_pt.is_none_or(|(bs, bd, _)| (score, pd) < (bs, bd)) {
                                    best_pt = Some((score, pd, p));
                                }
                            }
                        }
                    }
                }
                let Some((_, _, p)) = best_pt else {
                    continue;
                };
                p
            };
            // Prefer buildings that are perpendicular or away from incoming fire.
            let toward_fire = threat_dir.is_some_and(|td| {
                crate::formation::normalized(approach - pos)
                    .is_some_and(|to_b| dot(to_b, td) > Fixed::from_num(25) / 100)
            });
            let penalty = u8::from(toward_fire && d > enter_dist);
            let key = (penalty, d, b);
            if best.is_none_or(|(bp, bd, bb, _)| key < (bp, bd, bb)) {
                best = Some((penalty, d, b, approach));
            }
        }
        best.map(|(_, _, b, p)| (b, p))
    }

    /// Under heavy or sustained fire, automatically dashes a squad with
    /// automatic stance into a nearby safe building ("im Haus verstecken").
    /// Returns `true` if shelter was initiated.
    pub(super) fn try_auto_shelter(&mut self, i: usize) -> bool {
        let rt = self.tactics.infantry_motion;
        if !rt.shelter_enabled {
            return false;
        }
        let unit = &self.units[i];
        let Some(squad) = &unit.squad else {
            return false;
        };
        if squad.order != StanceOrder::Auto
            || squad.garrison.is_some()
            || squad.enter.is_some()
            || squad.tactics.retreating
            || squad.tactics.assault
            || squad.tactics.shelter_cooldown > 0
            || self.escort_of(i).is_some()
            || self.has_work_job(i)
            || self.transport_task_name(unit.id).is_some()
            || self.has_indirect_order(i)
            || near_bridge(&self.map, unit.position)
            || near_tunnel(&self.map, unit.position)
        {
            return false;
        }
        let moving = unit.route != Route::None;
        let pts = squad.tactics.points();
        let pressing_attack = unit.combat.attack.is_some() || unit.drill.cautious_advance();
        let triggered = if pressing_attack {
            // Respect explicit Attack and cautious Attack-Move orders unless
            // the squad is genuinely pinned down by heavy fire.
            squad.tactics.pinned
        } else if moving {
            squad.tactics.pinned || pts >= rt.shelter_moving_suppression
        } else {
            squad.tactics.pinned
                || pts >= rt.shelter_moving_suppression
                || (pts >= rt.shelter_standing_suppression && !self.squad_well_covered(i))
        };
        if !triggered {
            return false;
        }
        let Some((building, approach)) = self.find_shelter_building(i) else {
            return false;
        };
        let obj = self.map.objects()[building as usize];
        let shape = self.map.object_kinds()[usize::from(obj.kind)].shape;
        let near = distance_to_shape(self.units[i].position, &obj, shape)
            <= mm(self.infantry.rules.building.enter_mm);
        let unit = &mut self.units[i];
        unit.combat.attack = None;
        unit.drill = super::drill::Drill::default();
        if let Some(s) = &mut unit.squad {
            s.enter = Some(building);
            s.stance = Stance::Stand;
            s.changing = 0;
            s.tactics.bound = None;
            s.tactics.wall_cover = None;
            for soldier in &mut s.soldiers {
                soldier.down = 0;
            }
        }
        if near {
            stop(unit);
        } else {
            let id = self.paths.request(
                (&self.map, &self.terrain),
                unit.position,
                approach,
                unit.unit_type as usize,
                vec![(unit.id, Vec2::ZERO)],
            );
            unit.target = Some(approach);
            unit.route = Route::Waiting(id);
            unit.replans = 0;
        }
        true
    }

    /// Re-orients a standing squad under fire toward the incoming threat so its
    /// soldiers move onto the sheltered side of nearby walls and buildings.
    pub(super) fn orient_standing_cover_to_fire(&mut self, i: usize) {
        let rt = self.tactics.infantry_motion;
        if !rt.enabled {
            return;
        }
        let unit = &self.units[i];
        let Some(squad) = &unit.squad else {
            return;
        };
        if unit.route != Route::None
            || squad.garrison.is_some()
            || squad.order != StanceOrder::Auto
            || unit.alert.hold_active()
            || unit.drill.facing_pending()
            || unit.combat.attack.is_some()
            || !self.squad_under_fire(i)
        {
            return;
        }
        let Some(threat_dir) = self.squad_threat_dir(i) else {
            return;
        };
        // Only re-orient if facing is more than ~45° off from the threat.
        let cos_45 = Fixed::from_num(70) / 100;
        if dot(unit.facing, threat_dir) >= cos_45 {
            return;
        }
        let unit = &mut self.units[i];
        unit.facing = threat_dir;
        if let Some(s) = &mut unit.squad {
            s.spots_at = None;
        }
    }

    /// Notes that squad `i` deliberately left `building` (by player order),
    /// starting the automatic shelter cooldown so it does not jump back in.
    pub(super) fn note_left_building(&mut self, i: usize, building: Option<u32>) {
        let cooldown = self.tactics.infantry_motion.shelter_cooldown;
        if let Some(s) = &mut self.units[i].squad {
            s.tactics.shelter_cooldown = s.tactics.shelter_cooldown.max(cooldown);
            if let Some(b) = building {
                s.tactics.left_building = Some(b);
            }
        }
    }
}

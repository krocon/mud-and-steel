//! Tracked armored vehicle kinematics and defensive maneuvers:
//! - heavy, sluggish acceleration from standstill (scaled by combat mass, with
//!   a lower breakaway pull at low speed) and smooth braking into halts/turns;
//! - damped hull turning with angular acceleration and deadzone so tanks never
//!   snap sideways or wobble left and right from separation jitter;
//! - defensive front-armor facing and optional slow tactical reverse when
//!   attacked by penetrating or heavy anti-armor fire.
//!
//! Rules: `[tank_motion]` in `data/tactics.toml`
//! (`crate::tactics::TankMotionRules`).

use super::{Moved, Route, Sim, Unit, advance_route, angled, ground_speed, near_bridge};
use crate::catalog::Category;
use crate::combat::{Face, deg_to_rad, fixed_sqrt, sin_cos_rad};
use crate::command::UnitId;
use crate::data::UnitType;
use crate::hash::StableHasher;
use crate::map::Map;
use crate::math::{Fixed, Vec2};
use crate::objects::sin_cos_deg;
use crate::tactics::TankMotionRules;
use crate::terrain::TerrainRules;
use serde::{Deserialize, Serialize};

/// Per-unit kinematic and defensive-reverse state (hashed when non-default).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Motion {
    /// Current travel speed along the hull (meters per tick, >= 0).
    pub(super) speed: Fixed,
    /// Current hull angular velocity (radians per tick; +CCW, -CW).
    pub(super) yaw_rate: Fixed,
    /// Committed turn direction (+1 CCW, -1 CW, 0 none) to avoid 180° flip-flop.
    pub(super) turn_dir: i8,
    /// Pivoting in place until hull aligns within `pivot_exit`.
    pub(super) pivoting: bool,
    /// Remaining meters of an active defensive slow reverse (0 = none).
    pub(super) reverse_left: Fixed,
    /// Unit-length direction the front armor should face while reversing.
    pub(super) reverse_face: Vec2,
    /// Ticks remaining before another automatic defensive reverse may begin.
    pub(super) reverse_cooldown: u32,
}

impl Motion {
    pub(super) fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub(super) fn reversing(&self) -> bool {
        self.reverse_left > Fixed::ZERO
    }

    /// Stops forward/reverse movement cleanly (e.g. halted or arrived).
    pub(super) fn halt(&mut self) {
        self.speed = Fixed::ZERO;
        self.pivoting = false;
    }

    /// Cancels an active defensive reverse (e.g. on a new player command).
    pub(super) fn cancel_reverse(&mut self) {
        if self.reverse_left > Fixed::ZERO {
            self.reverse_left = Fixed::ZERO;
            self.reverse_face = Vec2::ZERO;
            self.speed = Fixed::ZERO;
        }
    }

    pub(super) fn hash_into(&self, h: &mut StableHasher) {
        h.write_i64(self.speed.to_bits());
        h.write_i64(self.yaw_rate.to_bits());
        h.write_u8(self.turn_dir.cast_unsigned());
        h.write_u8(u8::from(self.pivoting));
        h.write_i64(self.reverse_left.to_bits());
        h.write_i64(self.reverse_face.x.to_bits());
        h.write_i64(self.reverse_face.y.to_bits());
        h.write_u32(self.reverse_cooldown);
    }
}

/// `[tank_motion]` rules converted to per-tick fixed-point constants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct TankMotionRt {
    pub(super) enabled: bool,
    pub(super) reverse_enabled: bool,
    tick_hz: u32,
    accel_mm_per_s2: u32,
    ref_mass_kg: u32,
    min_accel_mm_per_s2: u32,
    max_accel_mm_per_s2: u32,
    start_accel_pct: u32,
    /// Braking deceleration in meters per tick².
    decel: Fixed,
    turn_deg_per_s: u32,
    min_turn_deg_per_s: u32,
    max_turn_deg_per_s: u32,
    /// Angular acceleration in radians per tick².
    yaw_accel: Fixed,
    /// Straight-driving steering deadzone in radians.
    deadzone_rad: Fixed,
    /// Pivot entry/exit thresholds in radians.
    pivot_enter_rad: Fixed,
    pivot_exit_rad: Fixed,
    /// Minimum speed factor (percent) at the edge of the driving turn envelope.
    turn_min_speed_pct: u32,
    /// Defensive front-facing alignment tolerance in radians.
    defend_align_rad: Fixed,
    /// Reverse speed as percent of cross-country speed.
    reverse_speed_pct: u32,
    /// Reverse distance in meters.
    reverse_distance: Fixed,
    /// Minimum ticks between automatic defensive reverses.
    reverse_cooldown: u32,
    /// Cosine of max angle off front before defensive reversing starts.
    reverse_max_angle_cos: Fixed,
}

impl TankMotionRt {
    pub(super) fn new(rules: &TankMotionRules, tick_hz: u32, ticks: impl Fn(u32) -> u32) -> Self {
        let hz = Fixed::from_num(tick_hz.max(1));
        let hz2 = hz * hz;
        let decel = Fixed::from_num(rules.decel_mm_per_s2) / 1000 / hz2;
        let yaw_accel = deg_to_rad(Fixed::from_num(rules.turn_accel_deg_per_s2)) / hz2;
        Self {
            enabled: rules.enabled == 1,
            reverse_enabled: rules.enabled == 1 && rules.reverse_enabled == 1,
            tick_hz: tick_hz.max(1),
            accel_mm_per_s2: rules.accel_mm_per_s2,
            ref_mass_kg: rules.ref_mass_kg.max(1),
            min_accel_mm_per_s2: rules.min_accel_mm_per_s2,
            max_accel_mm_per_s2: rules.max_accel_mm_per_s2,
            start_accel_pct: rules.start_accel_pct.clamp(10, 100),
            decel,
            turn_deg_per_s: rules.turn_deg_per_s,
            min_turn_deg_per_s: rules.min_turn_deg_per_s,
            max_turn_deg_per_s: rules.max_turn_deg_per_s,
            yaw_accel,
            deadzone_rad: deg_to_rad(Fixed::from_num(rules.deadzone_deg_x10) / 10),
            pivot_enter_rad: deg_to_rad(Fixed::from_num(rules.pivot_enter_deg)),
            pivot_exit_rad: deg_to_rad(Fixed::from_num(rules.pivot_exit_deg)),
            turn_min_speed_pct: rules.turn_min_speed_pct.clamp(1, 100),
            defend_align_rad: deg_to_rad(Fixed::from_num(rules.defend_align_deg)),
            reverse_speed_pct: rules.reverse_speed_pct.clamp(5, 100),
            reverse_distance: Fixed::from_num(rules.reverse_distance_mm) / 1000,
            reverse_cooldown: ticks(rules.reverse_cooldown_ms),
            reverse_max_angle_cos: sin_cos_deg(
                u16::try_from(rules.reverse_max_angle_deg.min(180)).unwrap_or(180),
            )
            .1,
        }
    }

    /// Forward acceleration (m / tick²) for a vehicle of `mass_kg`.
    fn accel_for(&self, mass_kg: u32) -> Fixed {
        let mass = u64::from(if mass_kg == 0 {
            self.ref_mass_kg
        } else {
            mass_kg
        });
        let scaled = u64::from(self.accel_mm_per_s2) * u64::from(self.ref_mass_kg) / mass;
        let clamped = u32::try_from(scaled)
            .unwrap_or(self.max_accel_mm_per_s2)
            .clamp(self.min_accel_mm_per_s2, self.max_accel_mm_per_s2);
        let hz = Fixed::from_num(self.tick_hz);
        Fixed::from_num(clamped) / 1000 / (hz * hz)
    }

    /// Maximum hull turn rate (rad / tick) for a vehicle of `mass_kg`.
    fn max_yaw_rate_for(&self, mass_kg: u32) -> Fixed {
        let mass = u64::from(if mass_kg == 0 {
            self.ref_mass_kg
        } else {
            mass_kg
        });
        let scaled = u64::from(self.turn_deg_per_s) * u64::from(self.ref_mass_kg) / mass;
        let clamped = u32::try_from(scaled)
            .unwrap_or(self.max_turn_deg_per_s)
            .clamp(self.min_turn_deg_per_s, self.max_turn_deg_per_s);
        deg_to_rad(Fixed::from_num(clamped)) / Fixed::from_num(self.tick_hz)
    }
}

/// Tracked armored vehicles that use heavy tracked kinematics.
pub(super) fn is_tracked_armor(ty: &UnitType) -> bool {
    match ty.combat.category {
        Some(
            Category::TankLight
            | Category::TankMedium
            | Category::TankHeavy
            | Category::TankDestroyer
            | Category::AssaultGun
            | Category::SelfPropelled
            | Category::Bridgelayer,
        ) => true,
        Some(Category::RocketLauncher) => ty.mass_kg >= 15_000,
        _ => false,
    }
}

/// Armored combat tanks, tank destroyers and assault guns that angle their
/// front armor toward incoming anti-armor threats and may slowly reverse.
pub(super) const fn is_combat_tank(ty: &UnitType) -> bool {
    matches!(
        ty.combat.category,
        Some(
            Category::TankLight
                | Category::TankMedium
                | Category::TankHeavy
                | Category::TankDestroyer
                | Category::AssaultGun
        )
    )
}

fn dot(a: Vec2, b: Vec2) -> Fixed {
    a.x * b.x + a.y * b.y
}

fn cross(a: Vec2, b: Vec2) -> Fixed {
    a.x * b.y - a.y * b.x
}

/// Approximation of `atan(x)` for `x >= 0, x <= 1`, accurate within 0.3° and
/// strictly monotonic.
fn atan_01(x: Fixed) -> Fixed {
    // x / (1 + 9/32 * x^2)
    let x2 = x * x;
    x / (Fixed::ONE + x2 * Fixed::from_num(9) / 32)
}

/// Signed angle from unit vector `current` to unit vector `want` in `[-PI, PI]`.
/// Near 180°, `turn_dir` (+1 or -1) breaks the tie so a turning tank never
/// reverses its spin direction.
pub(super) fn signed_angle_rad(current: Vec2, want: Vec2, turn_dir: i8) -> Fixed {
    let c = dot(current, want).clamp(-Fixed::ONE, Fixed::ONE);
    let s = cross(current, want).clamp(-Fixed::ONE, Fixed::ONE);
    let abs_s = s.abs();
    let half_pi = Fixed::PI / 2;
    if c >= Fixed::ZERO {
        let mag = if abs_s <= c {
            if c == Fixed::ZERO {
                Fixed::ZERO
            } else {
                atan_01(abs_s / c)
            }
        } else {
            half_pi - atan_01(c / abs_s)
        };
        if s < Fixed::ZERO { -mag } else { mag }
    } else {
        let ac = -c;
        let mag = if abs_s <= ac {
            Fixed::PI - atan_01(abs_s / ac)
        } else {
            half_pi + atan_01(ac / abs_s)
        };
        let positive = if turn_dir > 0 {
            true
        } else if turn_dir < 0 {
            false
        } else {
            s >= Fixed::ZERO
        };
        if positive { mag } else { -mag }
    }
}

/// Rotates unit vector `v` by small signed angle `rad` and re-normalizes.
fn rotate_by(v: Vec2, rad: Fixed) -> Vec2 {
    if rad == Fixed::ZERO {
        return v;
    }
    let (s, c) = sin_cos_rad(rad);
    let r = Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
    let len = r.length();
    if len > Fixed::ZERO {
        Vec2::new(r.x / len, r.y / len)
    } else {
        v
    }
}

/// Smoothly steers `unit.facing` toward `want` using damped angular inertia.
/// `rate_pct` scales the vehicle's maximum hull turn rate (100 = full driving
/// turn rate, lower for deliberate stationary defensive angling).
/// Returns the remaining absolute angular error (radians) after this tick.
fn steer_hull(
    facing: &mut Vec2,
    motion: &mut Motion,
    want: Vec2,
    rt: &TankMotionRt,
    mass_kg: u32,
    deadzone_rad: Fixed,
    rate_pct: u32,
) -> Fixed {
    let err = signed_angle_rad(*facing, want, motion.turn_dir);
    let abs_err = err.abs();
    // Commit turn direction when nearly opposite so 180° turns never jitter.
    let commit_hi = Fixed::PI * 3 / 4;
    let commit_lo = Fixed::PI / 4;
    if abs_err > commit_hi {
        if motion.turn_dir == 0 {
            motion.turn_dir = if err >= Fixed::ZERO { 1 } else { -1 };
        }
    } else if abs_err < commit_lo {
        motion.turn_dir = 0;
    }

    let max_rate = rt.max_yaw_rate_for(mass_kg) * Fixed::from_num(rate_pct) / 100;
    let desired = if abs_err <= deadzone_rad {
        Fixed::ZERO
    } else {
        // Overdamped proportional rate: converges smoothly without overshoot.
        (err * 3 / Fixed::from_num(rt.tick_hz)).clamp(-max_rate, max_rate)
    };

    if desired > motion.yaw_rate {
        motion.yaw_rate = (motion.yaw_rate + rt.yaw_accel).min(desired);
    } else if desired < motion.yaw_rate {
        motion.yaw_rate = (motion.yaw_rate - rt.yaw_accel).max(desired);
    }

    if motion.yaw_rate != Fixed::ZERO {
        let same_sign =
            err != Fixed::ZERO && (motion.yaw_rate > Fixed::ZERO) == (err > Fixed::ZERO);
        if same_sign && motion.yaw_rate.abs() >= abs_err {
            *facing = want;
            motion.yaw_rate = Fixed::ZERO;
            return Fixed::ZERO;
        }
        *facing = rotate_by(*facing, motion.yaw_rate);
    }
    signed_angle_rad(*facing, want, motion.turn_dir).abs()
}

/// Smoothly decays `motion.yaw_rate` toward 0 when no turning is requested.
pub(super) fn settle_yaw(motion: &mut Motion, rt: &TankMotionRt) {
    if motion.yaw_rate > Fixed::ZERO {
        motion.yaw_rate = (motion.yaw_rate - rt.yaw_accel).max(Fixed::ZERO);
    } else if motion.yaw_rate < Fixed::ZERO {
        motion.yaw_rate = (motion.yaw_rate + rt.yaw_accel).min(Fixed::ZERO);
    }
    if motion.yaw_rate == Fixed::ZERO {
        motion.turn_dir = 0;
    }
}

/// Integrates `motion.speed` toward `target_speed` with heavy breakaway
/// acceleration and firmer track braking.
fn step_speed(
    motion: &mut Motion,
    target_speed: Fixed,
    ref_speed: Fixed,
    rt: &TankMotionRt,
    mass_kg: u32,
) {
    if motion.speed < target_speed {
        let base_accel = rt.accel_for(mass_kg);
        let ratio = if ref_speed > Fixed::ZERO {
            (motion.speed / ref_speed).clamp(Fixed::ZERO, Fixed::ONE)
        } else {
            Fixed::ONE
        };
        let start = Fixed::from_num(rt.start_accel_pct);
        let pct = start + (Fixed::from_num(100) - start) * ratio;
        let accel = (base_accel * pct / 100).max(Fixed::from_bits(1));
        motion.speed = (motion.speed + accel).min(target_speed);
    } else if motion.speed > target_speed {
        motion.speed = (motion.speed - rt.decel).max(target_speed);
    }
}

/// Moves a tracked armored vehicle one tick along its route with heavy
/// startup inertia, damped hull steering (pivoting in place on sharp turns)
/// and exact corridor tracking so narrow roads, dikes, bridges and ramps stay
/// passable without wobbling.
pub(super) fn move_tracked_unit(
    unit: &mut Unit,
    mass_kg: u32,
    (push, cap): (Vec2, Option<Fixed>),
    map: &Map,
    ground: (&TerrainRules, &[u32]),
    rt: &TankMotionRt,
    clear: impl Fn(Vec2) -> bool,
) -> Moved {
    let (rules, ground_pct) = ground;
    // Waiting at a bridge/tunnel or intentionally halted: brake to a stop.
    if cap == Some(Fixed::ZERO) || unit.speed_pct == 0 {
        step_speed(
            &mut unit.motion,
            Fixed::ZERO,
            unit.speed_offroad,
            rt,
            mass_kg,
        );
        settle_yaw(&mut unit.motion, rt);
        unit.motion.pivoting = false;
        return Moved::Ok;
    }
    let Route::Following {
        waypoints, next, ..
    } = &unit.route
    else {
        unit.motion.halt();
        return Moved::Ok;
    };
    let (waypoint, last) = (waypoints[*next], *next + 1 == waypoints.len());
    let delta = waypoint - unit.position;
    let dist = delta.length();
    if dist == Fixed::ZERO {
        if last {
            unit.motion.halt();
            settle_yaw(&mut unit.motion, rt);
        }
        return advance_route(unit, waypoint, last);
    }
    let direction = Vec2::new(delta.x / dist, delta.y / dist);
    // Look ahead to the next waypoint when close to an intermediate corner so
    // the hull curves smoothly instead of stopping to pivot toward a point
    // right beside it.
    let lookahead_dir = if !last && dist < Fixed::from_num(3) {
        let next_delta = waypoints[*next + 1] - unit.position;
        let next_len = next_delta.length();
        if next_len > Fixed::ZERO {
            Vec2::new(next_delta.x / next_len, next_delta.y / next_len)
        } else {
            direction
        }
    } else {
        direction
    };
    let left = Vec2::new(direction.y, -direction.x);

    // Decompose separation push into forward progress and lateral sidestep:
    // never push a forward-driving tank backward, keep bridges strictly in
    // column, and preserve lateral bypass around stopped units ahead so tanks
    // do not stall-abort behind a halted teammate.
    let on_bridge = near_bridge(map, unit.position);
    let along = dot(push, direction);
    let side = if on_bridge {
        Fixed::ZERO
    } else {
        dot(push, left)
    };
    let fwd = (Fixed::ONE + along).max(Fixed::ZERO);
    let sep_vec = direction.scale(fwd) + left.scale(side);
    let sep_len = sep_vec.length();
    let queue_factor = sep_len.min(Fixed::ONE);
    let move_want = if sep_len > Fixed::ZERO {
        Vec2::new(sep_vec.x / sep_len, sep_vec.y / sep_len)
    } else {
        direction
    };
    let max_steer = if on_bridge {
        Fixed::ZERO
    } else {
        Fixed::from_num(6) / 10
    };
    let steer_side = side.clamp(-max_steer, max_steer);
    let raw_want = direction + left.scale(steer_side);
    let want_len = raw_want.length();
    let want = if want_len > Fixed::ZERO {
        Vec2::new(raw_want.x / want_len, raw_want.y / want_len)
    } else {
        direction
    };
    let hull_want = if !last && dist < Fixed::from_num(3) {
        lookahead_dir
    } else {
        want
    };

    // Pivot hysteresis against the route leg `lookahead_dir` (not separation
    // push) so a tank turns heavily onto sharp new headings without stopping
    // dead in the middle of a crowd or spinning on the final 2 m of arrival.
    let route_err = signed_angle_rad(unit.facing, lookahead_dir, unit.motion.turn_dir).abs();
    let near_final = last && dist < Fixed::from_num(2);
    if unit.motion.pivoting {
        if route_err <= rt.pivot_exit_rad || near_final {
            unit.motion.pivoting = false;
        }
    } else if !near_final && route_err > rt.pivot_enter_rad {
        unit.motion.pivoting = true;
    }

    let steer_target = if unit.motion.pivoting {
        lookahead_dir
    } else {
        hull_want
    };
    let steer_dz = if unit.motion.pivoting {
        deg_to_rad(Fixed::ONE / 2)
    } else {
        rt.deadzone_rad
    };
    let err = steer_hull(
        &mut unit.facing,
        &mut unit.motion,
        steer_target,
        rt,
        mass_kg,
        steer_dz,
        100,
    );

    let capped = |speed: Fixed| cap.map_or(speed, |c| speed.min(c));
    let (from, from_height) = (unit.position, unit.height);
    let max_grade = Fixed::from_num(rules.slope.max_grade_pct) / 100;
    let valid = |p: Vec2| {
        map.contains(p)
            && !map.blocked_by_collapsed_portal(p)
            && rules.types[usize::from(map.terrain_at(p))].passable
            && map.deck_step_ok(from, p)
            && (map.height_at(p) - from_height).abs() <= (p - from).length() * max_grade
    };
    let off_grid = !clear(unit.position);
    let detour_ok = |p: Vec2| off_grid || clear(p);

    // Pivoting in place: brake to a halt without drifting off narrow roads or
    // incrementing the stall counter.
    if unit.motion.pivoting {
        step_speed(
            &mut unit.motion,
            Fixed::ZERO,
            unit.speed_offroad,
            rt,
            mass_kg,
        );
        let crawl = unit.motion.speed.min(dist);
        if crawl > Fixed::ZERO {
            let p = unit.position + direction.scale(crawl);
            if detour_ok(p) && valid(p) {
                unit.position = p;
                unit.height = map.height_at(p);
            } else {
                unit.motion.speed = Fixed::ZERO;
            }
        }
        return Moved::Turning;
    }

    let ahead = ground_speed(unit, direction, map, rules, ground_pct).map(capped);
    let turn_factor = if rt.pivot_enter_rad > Fixed::ZERO && err > Fixed::ZERO {
        let frac = (err / rt.pivot_enter_rad).min(Fixed::ONE);
        let min_f = Fixed::from_num(rt.turn_min_speed_pct) / 100;
        Fixed::ONE - (Fixed::ONE - min_f) * frac
    } else {
        Fixed::ONE
    };

    let prev_speed = unit.motion.speed;
    let straight = ahead.and_then(|base_speed| {
        let mut target_speed = base_speed * queue_factor * turn_factor;
        // Smooth braking into the final destination.
        if last && rt.decel > Fixed::ZERO {
            let min_creep = Fixed::from_num(4) / 10 / Fixed::from_num(rt.tick_hz);
            let brake_speed = fixed_sqrt(rt.decel * 2 * dist).max(min_creep);
            target_speed = target_speed.min(brake_speed);
        }
        if queue_factor < Fixed::ONE && unit.motion.speed > target_speed {
            unit.motion.speed = (unit.motion.speed - rt.decel / 2).max(target_speed);
        } else {
            step_speed(&mut unit.motion, target_speed, base_speed, rt, mass_kg);
        }
        let speed = unit.motion.speed;
        if speed <= Fixed::ZERO {
            return Some(unit.position);
        }
        let candidates = if dist <= speed {
            [Some(waypoint), None, None, None]
        } else {
            let step = direction.scale(speed);
            let pushed = unit.position + move_want.scale(speed);
            let long = |d: Fixed| d.abs() * 4 >= speed;
            let slide_x = long(step.x).then_some(unit.position + Vec2::new(step.x, Fixed::ZERO));
            let slide_y = long(step.y).then_some(unit.position + Vec2::new(Fixed::ZERO, step.y));
            [
                Some(pushed).filter(|&p| detour_ok(p)),
                Some(unit.position + step).filter(|&p| detour_ok(p)),
                slide_x.filter(|&p| detour_ok(p)),
                slide_y.filter(|&p| detour_ok(p)),
            ]
        };
        candidates.into_iter().flatten().find(|&p| valid(p))
    });

    let next_position = straight.or_else(|| {
        angled(direction).into_iter().find_map(|d| {
            let base = capped(ground_speed(unit, d, map, rules, ground_pct)?);
            let mut m = unit.motion;
            m.speed = prev_speed;
            step_speed(&mut m, base * turn_factor, base, rt, mass_kg);
            let speed = m.speed;
            let p = unit.position + d.scale(speed);
            if speed > Fixed::ZERO && detour_ok(p) && valid(p) {
                unit.motion.speed = speed;
                Some(p)
            } else {
                None
            }
        })
    });
    let Some(next_position) = next_position else {
        unit.motion.speed = Fixed::ZERO;
        return Moved::Blocked;
    };
    unit.position = next_position;
    unit.height = map.height_at(next_position);
    if last && next_position == waypoint {
        unit.motion.halt();
    }
    advance_route(unit, waypoint, last)
}

impl Sim {
    /// Replaces the tank motion rules of the match (for tests comparing with
    /// the rule off). Not a player command.
    pub fn set_tank_motion_rules(&mut self, rules: TankMotionRules) {
        self.tactics.rules.tank_motion = rules;
        let tick_hz = self.tick_hz;
        let ratio = self
            .unit_types
            .iter()
            .find(|t| t.combat.is_infantry())
            .or_else(|| self.unit_types.first())
            .map_or((1, 1), |t| t.combat.time_ratio);
        self.tactics.tank_motion = TankMotionRt::new(&rules, tick_hz, |ms| {
            super::tactics::ticks_of(ms, tick_hz, ratio)
        });
    }

    /// Whether unit `i` is a combat tank / TD / assault gun that angles its
    /// front armor and may slowly reverse under fire.
    pub(super) fn combat_tank(&self, i: usize) -> bool {
        self.tactics.tank_motion.enabled
            && self.units[i].squad.is_none()
            && is_combat_tank(&self.unit_types[self.units[i].unit_type as usize])
    }

    /// Called when an enemy round hits unit `j`: a standing combat tank hit by
    /// a penetrating shot, or by a heavy round from its flank/rear or an unseen
    /// shooter, schedules a slow tactical reverse while keeping its front armor
    /// turned toward the threat.
    pub(super) fn tank_under_fire(
        &mut self,
        j: usize,
        back: Vec2,
        shooter: UnitId,
        face: Face,
        penetrated: bool,
        heavy: bool,
    ) {
        let rt = self.tactics.tank_motion;
        if !rt.reverse_enabled || rt.reverse_distance <= Fixed::ZERO || !self.combat_tank(j) {
            return;
        }
        if !penetrated && !heavy {
            return;
        }
        if self.vehicle_stranded(j) {
            return;
        }
        let unit = &self.units[j];
        if !unit.alive()
            || unit.link.is_some()
            || unit.speed_offroad <= Fixed::ZERO
            || unit.speed_pct == 0
            || unit.route != Route::None
            || unit.target.is_some()
            || !unit.orders.is_empty()
            || unit.combat.attack.is_some()
            || unit.drill.facing_pending()
            || unit.alert.hold_active()
            || unit.motion.reverse_cooldown > 0
            || unit.motion.reversing()
        {
            return;
        }
        let shooter_idx = self.units.binary_search_by_key(&shooter, |u| u.id).ok();
        let shooter_seen = shooter_idx.is_some_and(|k| self.sees_unit(j, k));
        let unit = &self.units[j];
        let max_hp = self.types[unit.unit_type as usize].max_hp;
        // Reverse when genuinely endangered without abandoning an active
        // head-on firefight: hit in flank/rear, ambushed by an unseen enemy,
        // or penetrated while badly hurt or unable to shoot back.
        let endangered = face != Face::Front
            || !shooter_seen
            || (penetrated && (unit.combat.auto_target.is_none() || unit.hp * 2 <= max_hp));
        if !endangered {
            return;
        }
        let Some(threat_dir) = crate::formation::normalized(back) else {
            return;
        };
        let m = &mut self.units[j].motion;
        m.reverse_left = rt.reverse_distance;
        m.reverse_face = threat_dir;
        m.reverse_cooldown = rt.reverse_cooldown.max(1);
    }

    /// Defensive hull facing for standing combat tanks under anti-armor fire.
    /// Runs after combat and drills, before movement.
    pub(super) fn update_tank_defense(&mut self) {
        let rt = self.tactics.tank_motion;
        if !rt.enabled {
            return;
        }
        for i in 0..self.units.len() {
            let stranded = self.vehicle_stranded(i);
            let unit = &mut self.units[i];
            if unit.motion.reverse_cooldown > 0 {
                unit.motion.reverse_cooldown -= 1;
            }
            if !unit.alive() {
                unit.motion = Motion::default();
                continue;
            }
            if unit.squad.is_some() {
                continue;
            }
            let ty = &self.unit_types[unit.unit_type as usize];
            if !is_combat_tank(ty) {
                continue;
            }
            let busy = stranded
                || unit.route != Route::None
                || unit.target.is_some()
                || unit.link.is_some()
                || unit.drill.facing_pending()
                || unit.alert.hold_active()
                || unit.combat.attack.is_some()
                || unit.speed_offroad <= Fixed::ZERO
                || unit.speed_pct == 0;
            if busy {
                unit.motion.cancel_reverse();
                continue;
            }
            let threat = unit.alert.anti_armor_threat();
            if let Some((dir, _)) = threat
                && unit.motion.reversing()
            {
                unit.motion.reverse_face = dir;
            }
            let want = match threat {
                Some((dir, true)) => Some(dir),
                _ if unit.motion.reversing() && !unit.alert.delayed() => {
                    Some(unit.motion.reverse_face)
                }
                _ => None,
            };
            let Some(want) = want else {
                // Nothing asking the hull to turn: settle yaw rate smoothly.
                settle_yaw(&mut unit.motion, &rt);
                continue;
            };
            // Casemates with a visible target already turn their hull in
            // `turn_to`; turreted tanks (and casemates without a target whose
            // alert aligns front armor) smoothly rotate their hull front here.
            let casemate_fighting = self.types[unit.unit_type as usize].arc_cos.is_some()
                && unit.combat.auto_target.is_some();
            if !casemate_fighting {
                let mass_kg = ty.mass_kg;
                steer_hull(
                    &mut unit.facing,
                    &mut unit.motion,
                    want,
                    &rt,
                    mass_kg,
                    rt.defend_align_rad,
                    45,
                );
            }
        }
    }

    /// Executes one tick of slow defensive reverse for standing combat tanks
    /// that are reversing under fire, keeping their front armor toward the
    /// enemy. Returns `Some(distance_moved)` if the unit reversed.
    pub(super) fn step_tank_reverse(&mut self, i: usize, near: &mut Vec<u32>) -> Option<Fixed> {
        let rt = self.tactics.tank_motion;
        if !rt.reverse_enabled {
            return None;
        }
        let unit = &self.units[i];
        if !unit.alive()
            || self.vehicle_stranded(i)
            || unit.route != Route::None
            || unit.target.is_some()
            || !unit.motion.reversing()
            || (unit.alert.delayed() && unit.motion.speed == Fixed::ZERO)
            || unit.speed_pct == 0
            || unit.link.is_some()
        {
            if self.vehicle_stranded(i) {
                self.units[i].motion.cancel_reverse();
            }
            return None;
        }
        // Never reverse on a bridge deck or inside a tunnel.
        if self.map.deck_at(unit.position).is_some()
            || near_bridge(&self.map, unit.position)
            || (!self.map.tunnels().is_empty() && self.map.tunnel_at(unit.position).is_some())
        {
            self.units[i].motion.cancel_reverse();
            return None;
        }
        // Turn front armor toward the threat before starting to back up.
        if dot(unit.facing, unit.motion.reverse_face) < rt.reverse_max_angle_cos {
            let mass_kg = self.unit_types[unit.unit_type as usize].mass_kg;
            let offroad = unit.speed_offroad;
            step_speed(
                &mut self.units[i].motion,
                Fixed::ZERO,
                offroad,
                &rt,
                mass_kg,
            );
            return None;
        }
        // Do not back straight into a visible armed enemy behind us.
        let back_dir = Vec2::new(-unit.facing.x, -unit.facing.y);
        let rear_threat = (0..self.units.len()).any(|k| {
            if k == i {
                return false;
            }
            let other = &self.units[k];
            if !other.alive()
                || self.teams.allied(other.owner, unit.owner)
                || other.link.is_some()
                || self.types[other.unit_type as usize].max_range <= Fixed::ZERO
                || !self.sees_unit(i, k)
            {
                return false;
            }
            let d = other.position - unit.position;
            let len = d.length();
            len > Fixed::ZERO && len <= Fixed::from_num(150) && dot(d, back_dir) > len / 2
        });
        if rear_threat {
            self.units[i].motion.cancel_reverse();
            return None;
        }

        let profile = unit.unit_type as usize;
        let mass_kg = self.unit_types[profile].mass_kg;
        let back_dir = Vec2::new(-unit.facing.x, -unit.facing.y);
        let ground_pct = self.paths.grid.ground_pct(profile);
        let Some(base) = ground_speed(unit, back_dir, &self.map, &self.terrain, ground_pct) else {
            self.units[i].motion.cancel_reverse();
            return None;
        };
        let max_rev = base * Fixed::from_num(rt.reverse_speed_pct) / 100;
        let min_creep = Fixed::from_num(3) / 10 / Fixed::from_num(rt.tick_hz);
        let brake_speed = if rt.decel > Fixed::ZERO {
            fixed_sqrt(rt.decel * 2 * unit.motion.reverse_left).max(min_creep)
        } else {
            max_rev
        };
        let target_speed = max_rev.min(brake_speed);
        let remaining = unit.motion.reverse_left;
        step_speed(
            &mut self.units[i].motion,
            target_speed,
            max_rev,
            &rt,
            mass_kg,
        );
        let step_len = self.units[i].motion.speed.min(remaining);
        if step_len <= Fixed::ZERO {
            return None;
        }
        let from = self.units[i].position;
        let from_height = self.units[i].height;
        let next_pos = from + back_dir.scale(step_len);
        // Do not back out of our own weapon range while actively fighting a
        // visible target.
        if let Some(tid) = self.units[i].combat.auto_target
            && let Ok(t) = self.units.binary_search_by_key(&tid, |u| u.id)
            && self.units[t].alive()
            && self.sees_unit(i, t)
        {
            let max_range = self.types[profile].max_range;
            let next_dist = (self.units[t].position - next_pos).length();
            if max_range > Fixed::ZERO && next_dist * 100 > max_range * 85 {
                self.units[i].motion.cancel_reverse();
                return None;
            }
        }
        let max_grade = Fixed::from_num(self.terrain.slope.max_grade_pct) / 100;
        let ok = self.map.contains(next_pos)
            && !self.map.blocked_by_collapsed_portal(next_pos)
            && self.terrain.types[usize::from(self.map.terrain_at(next_pos))].passable
            && self.map.deck_step_ok(from, next_pos)
            && (self.map.height_at(next_pos) - from_height).abs() <= step_len * max_grade
            && self.paths.grid.passable_for(profile, next_pos);
        if !ok {
            self.units[i].motion.cancel_reverse();
            return None;
        }
        // Check that no living unit sits directly behind us.
        let r = self.units[i].spread + self.unit_grid.max_spread;
        let r_vec = Vec2::new(r, r);
        self.unit_grid
            .query(next_pos - r_vec, next_pos + r_vec, near);
        let blocked_by_unit = near.iter().any(|&j| {
            let j = j as usize;
            if j == i {
                return false;
            }
            let other = &self.units[j];
            if !other.alive() || super::infantry::inside(other) || other.link.is_some() {
                return false;
            }
            let reach = (self.units[i].spread + other.spread) / 2;
            let rel = other.position - next_pos;
            rel.length() < reach && dot(other.position - from, back_dir) > Fixed::ZERO
        });
        if blocked_by_unit {
            self.units[i].motion.cancel_reverse();
            return None;
        }

        let unit = &mut self.units[i];
        unit.position = next_pos;
        unit.height = self.map.height_at(next_pos);
        unit.motion.reverse_left = (unit.motion.reverse_left - step_len).max(Fixed::ZERO);
        if unit.motion.reverse_left == Fixed::ZERO {
            unit.motion.reverse_face = Vec2::ZERO;
            unit.motion.speed = Fixed::ZERO;
        }
        Some(step_len)
    }

    /// Cancels any active defensive reverse for units receiving a new order.
    pub(super) fn drop_tank_reverse(&mut self, command: &crate::command::PlayerCommand) {
        if !matches!(
            command.command,
            crate::command::Command::MoveTo { .. }
                | crate::command::Command::Stop { .. }
                | crate::command::Command::Attack { .. }
                | crate::command::Command::AttackGround { .. }
                | crate::command::Command::AttackObject { .. }
                | crate::command::Command::QueueMove { .. }
                | crate::command::Command::Patrol { .. }
                | crate::command::Command::FormationMove { .. }
                | crate::command::Command::Secure { .. }
                | crate::command::Command::Embark { .. }
                | crate::command::Command::Tow { .. }
                | crate::command::Command::LayBridge { .. }
                | crate::command::Command::PickUpBridge { .. }
                | crate::command::Command::Retreat { .. }
        ) {
            return;
        }
        for i in self.owned_indices(command.player, command.command.units()) {
            self.units[i].motion.cancel_reverse();
        }
    }

    /// Hashes non-empty kinematic state of units.
    pub(super) fn hash_motions(&self, h: &mut StableHasher) {
        for unit in self.units.iter().filter(|u| !u.motion.is_empty()) {
            h.write_u8(0x7a);
            h.write_u32(unit.id.0);
            unit.motion.hash_into(h);
        }
    }
}

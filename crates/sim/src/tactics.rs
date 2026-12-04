//! Infantry tactics rules (`data/tactics.toml`, prompt 047): fire teams and
//! bounds, suppression, close firefights, blind fire, mortar teams and
//! weapon jams; since prompt 110 also how standing vehicles and guns react
//! to fire from the flank (`[flank]`). The update itself lives in `sim/tactics.rs`. See
//! docs/INFANTRY.md "Tactics (prompt 047)".

use crate::hash::StableHasher;
use serde::{Deserialize, Serialize};
use std::fmt;

/// The tactics rules compiled into the simulation.
pub const BUILTIN_TACTICS: &str = include_str!("../../../data/tactics.toml");

/// Highest suppression of a squad.
pub const MAX_SUPPRESSION: u32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FireTeamRules {
    pub min_size: u32,
    pub bound_min_mm: u32,
    pub bound_max_mm: u32,
    pub sample_mm: u32,
    pub cover_radius_mm: u32,
    pub settle_ms: u32,
    pub timeout_ms: u32,
    pub overwatch_ms: u32,
    pub contact_ms: u32,
    pub contact_range_pct: u32,
    pub advance_at: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuppressionRules {
    pub near_miss: u32,
    pub heavy_near_miss: u32,
    pub heavy_caliber_mm_x10: u32,
    pub hit: u32,
    pub blast: u32,
    pub prone_pct: u32,
    pub recover_delay_ms: u32,
    pub recover_per_s: u32,
    pub pinned_at: u32,
    pub unpinned_at: u32,
    pub pinned_fire_pct: u32,
    pub dispersion_pct: u32,
    pub speed_pct: u32,
}

impl SuppressionRules {
    /// Dispersion of a squad with `suppression` in percent of the normal
    /// one (100 without suppression).
    pub const fn dispersion_factor_pct(&self, suppression: u32) -> u32 {
        100 + self.dispersion_pct * min(suppression, MAX_SUPPRESSION) / 100
    }

    /// Speed of a squad with `suppression` in percent of its stance speed.
    pub const fn speed_factor_pct(&self, suppression: u32) -> u32 {
        100 - min(self.speed_pct * min(suppression, MAX_SUPPRESSION) / 100, 99)
    }
}

const fn min(a: u32, b: u32) -> u32 {
    if a < b { a } else { b }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloseRules {
    pub prone_within_mm: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlindFireRules {
    pub remember_ms: u32,
    pub fire_pct: u32,
    pub dispersion_pct: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MortarRules {
    pub spotted_targets: u32,
    pub halt_on_attack_move: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JamRules {
    pub enabled: u32,
    pub per_100k: u32,
    pub clear_ms: u32,
}

/// Reaction of standing vehicles and guns to fire from a direction they
/// do not look at (prompt 110, `[flank]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlankRules {
    pub enabled: u32,
    pub remember_ms: u32,
    pub switch_ms: u32,
    pub react_ms: u32,
    pub shaken_ms: u32,
    pub shaken_max_ms: u32,
    pub near_miss_mm: u32,
    pub same_deg: u32,
    pub ordered_hold_ms: u32,
}

impl FlankRules {
    /// The reaction switched off (saved games from before prompt 110).
    pub const OFF: Self = Self {
        enabled: 0,
        remember_ms: 0,
        switch_ms: 0,
        react_ms: 0,
        shaken_ms: 0,
        shaken_max_ms: 0,
        near_miss_mm: 0,
        same_deg: 0,
        ordered_hold_ms: 0,
    };
}

impl Default for FlankRules {
    fn default() -> Self {
        Self::OFF
    }
}

/// All tactics rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TacticsRules {
    pub fire_teams: FireTeamRules,
    pub suppression: SuppressionRules,
    pub close: CloseRules,
    pub blind_fire: BlindFireRules,
    pub mortar: MortarRules,
    pub jams: JamRules,
    /// Prompt 110; missing in saved games from before (then off).
    #[serde(default)]
    pub flank: FlankRules,
    /// Prompt 176; missing in saved games from before (then off).
    #[serde(default)]
    pub discipline: DisciplineRules,
    /// Prompt 187; missing in saved games from before (then off).
    #[serde(default)]
    pub march: MarchRules,
    /// Prompt 196; missing in saved games from before (then off).
    #[serde(default)]
    pub rush: RushRules,
    /// Prompt 196; missing in saved games from before (then off).
    #[serde(default)]
    pub drop: DropRules,
    /// Prompt 198; missing in saved games from before (then off).
    #[serde(default)]
    pub escort: EscortRules,
    /// Prompt 234; missing in saved games from before (then off).
    #[serde(default)]
    pub retreat: RetreatRules,
    /// Tracked armored vehicle kinematics and defensive maneuvers; missing
    /// in saved games from before (then off).
    #[serde(default)]
    pub tank_motion: TankMotionRules,
    /// Realistic infantry march columns, wall-hugging, automatic building
    /// shelter and individual soldier kinematics; missing in older saves.
    #[serde(default)]
    pub infantry_motion: InfantryMotionRules,
}

/// Realistic infantry march columns, wall cover under fire, automatic shelter
/// and organic individual soldier locomotion (`[infantry_motion]` in
/// `data/tactics.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InfantryMotionRules {
    pub enabled: u32,
    pub two_files_from: u32,
    pub column_row_mm: u32,
    pub single_file_mm: u32,
    pub column_file_mm: u32,
    pub column_stagger_mm: u32,
    pub trail_step_mm: u32,
    pub enemy_alert_mm: u32,
    pub threat_remember_ms: u32,
    pub wall_search_mm: u32,
    pub wall_min_height_mm: u32,
    pub wall_gap_mm: u32,
    pub detour_max_extra_mm: u32,
    pub detour_cooldown_ms: u32,
    pub shelter_enabled: u32,
    pub shelter_radius_mm: u32,
    pub shelter_moving_suppression: u32,
    pub shelter_standing_suppression: u32,
    pub shelter_cooldown_ms: u32,
    pub personal_space_mm: u32,
    pub jitter_mm: u32,
    pub pace_var_pct: u32,
    pub start_lag_ms: u32,
    pub soldier_accel_mm_per_s2: u32,
}

impl InfantryMotionRules {
    /// Off (saved games from before `[infantry_motion]`).
    pub const OFF: Self = Self {
        enabled: 0,
        two_files_from: 5,
        column_row_mm: 2000,
        single_file_mm: 1600,
        column_file_mm: 1300,
        column_stagger_mm: 650,
        trail_step_mm: 1500,
        enemy_alert_mm: 160_000,
        threat_remember_ms: 14_000,
        wall_search_mm: 16_000,
        wall_min_height_mm: 1000,
        wall_gap_mm: 850,
        detour_max_extra_mm: 18_000,
        detour_cooldown_ms: 10_000,
        shelter_enabled: 0,
        shelter_radius_mm: 20_000,
        shelter_moving_suppression: 45,
        shelter_standing_suppression: 25,
        shelter_cooldown_ms: 15_000,
        personal_space_mm: 950,
        jitter_mm: 300,
        pace_var_pct: 8,
        start_lag_ms: 360,
        soldier_accel_mm_per_s2: 9000,
    };
}

impl Default for InfantryMotionRules {
    fn default() -> Self {
        Self::OFF
    }
}

/// Tracked armored vehicle kinematics and defensive maneuvers
/// (`[tank_motion]` in `data/tactics.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TankMotionRules {
    pub enabled: u32,
    pub accel_mm_per_s2: u32,
    pub ref_mass_kg: u32,
    pub min_accel_mm_per_s2: u32,
    pub max_accel_mm_per_s2: u32,
    pub start_accel_pct: u32,
    pub decel_mm_per_s2: u32,
    pub turn_deg_per_s: u32,
    pub min_turn_deg_per_s: u32,
    pub max_turn_deg_per_s: u32,
    pub turn_accel_deg_per_s2: u32,
    pub deadzone_deg_x10: u32,
    pub pivot_enter_deg: u32,
    pub pivot_exit_deg: u32,
    pub turn_min_speed_pct: u32,
    pub defend_align_deg: u32,
    pub reverse_enabled: u32,
    pub reverse_speed_pct: u32,
    pub reverse_distance_mm: u32,
    pub reverse_cooldown_ms: u32,
    pub reverse_max_angle_deg: u32,
}

impl TankMotionRules {
    /// Off (saved games from before `[tank_motion]`).
    pub const OFF: Self = Self {
        enabled: 0,
        accel_mm_per_s2: 1400,
        ref_mass_kg: 25_000,
        min_accel_mm_per_s2: 750,
        max_accel_mm_per_s2: 2400,
        start_accel_pct: 45,
        decel_mm_per_s2: 4000,
        turn_deg_per_s: 38,
        min_turn_deg_per_s: 22,
        max_turn_deg_per_s: 55,
        turn_accel_deg_per_s2: 120,
        deadzone_deg_x10: 15,
        pivot_enter_deg: 42,
        pivot_exit_deg: 22,
        turn_min_speed_pct: 40,
        defend_align_deg: 12,
        reverse_enabled: 0,
        reverse_speed_pct: 30,
        reverse_distance_mm: 14_000,
        reverse_cooldown_ms: 18_000,
        reverse_max_angle_deg: 50,
    };
}

impl Default for TankMotionRules {
    fn default() -> Self {
        Self::OFF
    }
}

/// Infantry retreat order (prompt 234, `[retreat]` in `data/tactics.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetreatRules {
    pub enabled: u32,
    pub speed_pct: u32,
    pub hit_pct: u32,
    pub arrive_mm: u32,
    pub fallback_mm: u32,
    pub lock_ms: u32,
    pub recover_pct: u32,
}

impl RetreatRules {
    /// Off (saved games from before prompt 234).
    pub const OFF: Self = Self {
        enabled: 0,
        speed_pct: 100,
        hit_pct: 100,
        arrive_mm: 15_000,
        fallback_mm: 150_000,
        lock_ms: 0,
        recover_pct: 100,
    };
}

impl Default for RetreatRules {
    fn default() -> Self {
        Self::OFF
    }
}

/// Squads advance behind the tanks of their group (prompt 198, `[escort]`
/// in `data/tactics.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EscortRules {
    pub enabled: u32,
    pub behind_mm: u32,
    pub rank_mm: u32,
    pub file_mm: u32,
    pub row_mm: u32,
    pub ahead_mm: u32,
    pub slow_mm: u32,
    pub slow_pct: u32,
    pub wait_mm: u32,
    pub leash_mm: u32,
    pub kneel: u32,
    pub contact_mm: u32,
}

impl EscortRules {
    /// Off (saved games from before prompt 198): squads take formation
    /// slots of their own.
    pub const OFF: Self = Self {
        enabled: 0,
        behind_mm: 0,
        rank_mm: 0,
        file_mm: 0,
        row_mm: 0,
        ahead_mm: 0,
        slow_mm: 0,
        slow_pct: 100,
        wait_mm: 0,
        leash_mm: 0,
        kneel: 0,
        contact_mm: 0,
    };
}

impl Default for EscortRules {
    fn default() -> Self {
        Self::OFF
    }
}

/// Running in an assault and in a bound, with exhaustion (prompt 196,
/// `[rush]` in `data/tactics.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RushRules {
    pub enabled: u32,
    pub speed_pct: u32,
    pub assault_within_mm: u32,
    pub run_ms: u32,
    pub rest_ms: u32,
    pub walk_rest_pct: u32,
    pub rested_pct: u32,
    pub tired_speed_pct: u32,
    pub tired_dispersion_pct: u32,
}

impl RushRules {
    /// Off (saved games from before prompt 196): nobody runs.
    pub const OFF: Self = Self {
        enabled: 0,
        speed_pct: 100,
        assault_within_mm: 0,
        run_ms: 0,
        rest_ms: 0,
        walk_rest_pct: 0,
        rested_pct: 0,
        tired_speed_pct: 100,
        tired_dispersion_pct: 100,
    };
}

impl Default for RushRules {
    fn default() -> Self {
        Self::OFF
    }
}

/// Soldiers throw themselves down under close fire (prompt 196, `[drop]` in
/// `data/tactics.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropRules {
    pub enabled: u32,
    pub blast_mm_per_mm: u32,
    pub blast_max_mm: u32,
    pub burst_mm: u32,
    pub down_ms: u32,
    pub again_ms: u32,
    pub halt_pct: u32,
}

impl DropRules {
    /// Off (saved games from before prompt 196).
    pub const OFF: Self = Self {
        enabled: 0,
        blast_mm_per_mm: 0,
        blast_max_mm: 0,
        burst_mm: 0,
        down_ms: 0,
        again_ms: 0,
        halt_pct: 100,
    };

    /// Radius in mm within which a high-explosive charge of `caliber_mm_x10`
    /// throws soldiers to the ground (0 when off).
    pub fn blast_mm(&self, caliber_mm_x10: u32) -> u32 {
        if self.enabled == 0 {
            return 0;
        }
        (caliber_mm_x10.saturating_mul(self.blast_mm_per_mm) / 10).min(self.blast_max_mm)
    }
}

impl Default for DropRules {
    fn default() -> Self {
        Self::OFF
    }
}

/// Groups drive together (prompt 187, `[march]` in `data/tactics.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarchRules {
    pub enabled: u32,
    pub lead_mm: u32,
    pub slow_pct: u32,
    pub far_mm: u32,
    pub far_pct: u32,
    pub catch_up_mm: u32,
    pub min_speed_mm_per_s: u32,
    pub gate_mm: u32,
    pub gap_mm: u32,
}

impl MarchRules {
    /// Off (saved games from before prompt 187): every member drives at
    /// its own speed.
    pub const OFF: Self = Self {
        enabled: 0,
        lead_mm: 0,
        slow_pct: 100,
        far_mm: 0,
        far_pct: 100,
        catch_up_mm: 0,
        min_speed_mm_per_s: 0,
        gate_mm: 0,
        gap_mm: 0,
    };
}

impl Default for MarchRules {
    fn default() -> Self {
        Self::OFF
    }
}

/// Fire discipline and unarmed vehicles under fire (prompt 176,
/// `[discipline]` in `data/tactics.toml`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DisciplineRules {
    pub return_near_mm: u32,
    pub return_remember_ms: u32,
    pub close_range_pct: u32,
    pub unarmed_retreat: u32,
    pub retreat_mm: u32,
    pub retreat_cooldown_ms: u32,
}

impl DisciplineRules {
    /// Everything off (saved games from before prompt 176): no attacker
    /// is remembered, close range means the whole range, no retreat.
    pub const OFF: Self = Self {
        return_near_mm: 0,
        return_remember_ms: 0,
        close_range_pct: 100,
        unarmed_retreat: 0,
        retreat_mm: 0,
        retreat_cooldown_ms: 0,
    };
}

impl Default for DisciplineRules {
    fn default() -> Self {
        Self::OFF
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TacticsError(pub String);

impl fmt::Display for TacticsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid tactics rules: {}", self.0)
    }
}

impl std::error::Error for TacticsError {}

impl TacticsRules {
    pub fn parse(text: &str) -> Result<Self, TacticsError> {
        let rules: Self = toml::from_str(text).map_err(|e| TacticsError(e.to_string()))?;
        let check = |name: &str, value: u32, lo: u32, hi: u32| {
            if (lo..=hi).contains(&value) {
                Ok(())
            } else {
                Err(TacticsError(format!(
                    "{name} = {value} outside {lo}..={hi}"
                )))
            }
        };
        let f = &rules.fire_teams;
        check("fire_teams.min_size", f.min_size, 2, 100)?;
        check("fire_teams.bound_min_mm", f.bound_min_mm, 1000, 200_000)?;
        check(
            "fire_teams.bound_max_mm",
            f.bound_max_mm,
            f.bound_min_mm,
            200_000,
        )?;
        check("fire_teams.sample_mm", f.sample_mm, 500, 50_000)?;
        check("fire_teams.cover_radius_mm", f.cover_radius_mm, 0, 50_000)?;
        check("fire_teams.settle_ms", f.settle_ms, 0, 60_000)?;
        check("fire_teams.timeout_ms", f.timeout_ms, 1000, 600_000)?;
        check("fire_teams.overwatch_ms", f.overwatch_ms, 0, 60_000)?;
        check("fire_teams.contact_ms", f.contact_ms, 0, 600_000)?;
        check("fire_teams.contact_range_pct", f.contact_range_pct, 0, 100)?;
        check("fire_teams.advance_at", f.advance_at, 0, MAX_SUPPRESSION)?;
        let s = &rules.suppression;
        for (name, v) in [
            ("near_miss", s.near_miss),
            ("heavy_near_miss", s.heavy_near_miss),
            ("hit", s.hit),
            ("blast", s.blast),
            ("recover_per_s", s.recover_per_s),
        ] {
            check(&format!("suppression.{name}"), v, 0, MAX_SUPPRESSION)?;
        }
        check(
            "suppression.heavy_caliber_mm_x10",
            s.heavy_caliber_mm_x10,
            1,
            10_000,
        )?;
        check(
            "suppression.recover_delay_ms",
            s.recover_delay_ms,
            0,
            600_000,
        )?;
        check("suppression.prone_pct", s.prone_pct, 0, 100)?;
        check("suppression.pinned_at", s.pinned_at, 1, MAX_SUPPRESSION)?;
        check("suppression.unpinned_at", s.unpinned_at, 0, s.pinned_at)?;
        check("suppression.pinned_fire_pct", s.pinned_fire_pct, 0, 100)?;
        check("suppression.dispersion_pct", s.dispersion_pct, 0, 1000)?;
        check("suppression.speed_pct", s.speed_pct, 0, 99)?;
        check(
            "close.prone_within_mm",
            rules.close.prone_within_mm,
            0,
            1_000_000,
        )?;
        let b = &rules.blind_fire;
        check("blind_fire.remember_ms", b.remember_ms, 0, 600_000)?;
        check("blind_fire.fire_pct", b.fire_pct, 0, 100)?;
        check("blind_fire.dispersion_pct", b.dispersion_pct, 100, 2000)?;
        let m = &rules.mortar;
        check("mortar.spotted_targets", m.spotted_targets, 0, 1)?;
        check("mortar.halt_on_attack_move", m.halt_on_attack_move, 0, 1)?;
        let j = &rules.jams;
        check("jams.enabled", j.enabled, 0, 1)?;
        check("jams.per_100k", j.per_100k, 0, 100_000)?;
        check("jams.clear_ms", j.clear_ms, 0, 600_000)?;
        let k = &rules.flank;
        check("flank.enabled", k.enabled, 0, 1)?;
        for (name, v) in [
            ("remember_ms", k.remember_ms),
            ("switch_ms", k.switch_ms),
            ("react_ms", k.react_ms),
            ("shaken_ms", k.shaken_ms),
            ("ordered_hold_ms", k.ordered_hold_ms),
        ] {
            check(&format!("flank.{name}"), v, 0, 600_000)?;
        }
        check("flank.shaken_max_ms", k.shaken_max_ms, k.react_ms, 600_000)?;
        check("flank.near_miss_mm", k.near_miss_mm, 0, 100_000)?;
        check("flank.same_deg", k.same_deg, 0, 180)?;
        let d = &rules.discipline;
        check("discipline.return_near_mm", d.return_near_mm, 0, 100_000)?;
        check(
            "discipline.return_remember_ms",
            d.return_remember_ms,
            0,
            600_000,
        )?;
        check("discipline.close_range_pct", d.close_range_pct, 1, 100)?;
        check("discipline.unarmed_retreat", d.unarmed_retreat, 0, 1)?;
        check("discipline.retreat_mm", d.retreat_mm, 0, 1_000_000)?;
        check(
            "discipline.retreat_cooldown_ms",
            d.retreat_cooldown_ms,
            0,
            600_000,
        )?;
        let w = &rules.march;
        check("march.enabled", w.enabled, 0, 1)?;
        check("march.lead_mm", w.lead_mm, 0, 1_000_000)?;
        check("march.slow_pct", w.slow_pct, 1, 100)?;
        check("march.far_mm", w.far_mm, w.lead_mm, 1_000_000)?;
        check("march.far_pct", w.far_pct, 1, w.slow_pct)?;
        check("march.catch_up_mm", w.catch_up_mm, 0, 1_000_000)?;
        check("march.min_speed_mm_per_s", w.min_speed_mm_per_s, 0, 100_000)?;
        check("march.gate_mm", w.gate_mm, 0, 200_000)?;
        check("march.gap_mm", w.gap_mm, 0, 200_000)?;
        let r = &rules.rush;
        check("rush.enabled", r.enabled, 0, 1)?;
        check("rush.speed_pct", r.speed_pct, 100, 500)?;
        check("rush.assault_within_mm", r.assault_within_mm, 0, 1_000_000)?;
        check("rush.run_ms", r.run_ms, 0, 600_000)?;
        check("rush.rest_ms", r.rest_ms, 0, 600_000)?;
        check("rush.walk_rest_pct", r.walk_rest_pct, 0, 100)?;
        check("rush.rested_pct", r.rested_pct, 0, 100)?;
        check("rush.tired_speed_pct", r.tired_speed_pct, 1, 100)?;
        check(
            "rush.tired_dispersion_pct",
            r.tired_dispersion_pct,
            100,
            1000,
        )?;
        let d = &rules.drop;
        check("drop.enabled", d.enabled, 0, 1)?;
        check("drop.blast_mm_per_mm", d.blast_mm_per_mm, 0, 10_000)?;
        check("drop.blast_max_mm", d.blast_max_mm, 0, 1_000_000)?;
        check("drop.burst_mm", d.burst_mm, 0, 100_000)?;
        check("drop.down_ms", d.down_ms, 0, 60_000)?;
        check("drop.again_ms", d.again_ms, 0, 600_000)?;
        check("drop.halt_pct", d.halt_pct, 1, 100)?;
        let e = &rules.escort;
        check("escort.enabled", e.enabled, 0, 1)?;
        check("escort.behind_mm", e.behind_mm, 0, 100_000)?;
        check("escort.rank_mm", e.rank_mm, 0, 100_000)?;
        check("escort.file_mm", e.file_mm, 0, 20_000)?;
        check("escort.row_mm", e.row_mm, 0, 20_000)?;
        check("escort.ahead_mm", e.ahead_mm, 0, 100_000)?;
        check("escort.slow_mm", e.slow_mm, 0, 1_000_000)?;
        check("escort.slow_pct", e.slow_pct, 1, 100)?;
        check("escort.wait_mm", e.wait_mm, e.slow_mm, 1_000_000)?;
        check("escort.leash_mm", e.leash_mm, 0, 1_000_000)?;
        check("escort.kneel", e.kneel, 0, 1)?;
        check("escort.contact_mm", e.contact_mm, 0, 10_000_000)?;
        let q = &rules.retreat;
        check("retreat.enabled", q.enabled, 0, 1)?;
        check("retreat.speed_pct", q.speed_pct, 100, 300)?;
        check("retreat.hit_pct", q.hit_pct, 1, 100)?;
        check("retreat.arrive_mm", q.arrive_mm, 1_000, 100_000)?;
        check("retreat.fallback_mm", q.fallback_mm, 10_000, 1_000_000)?;
        check("retreat.lock_ms", q.lock_ms, 0, 600_000)?;
        check("retreat.recover_pct", q.recover_pct, 100, 500)?;
        let tm = &rules.tank_motion;
        check("tank_motion.enabled", tm.enabled, 0, 1)?;
        check(
            "tank_motion.accel_mm_per_s2",
            tm.accel_mm_per_s2,
            100,
            50_000,
        )?;
        check("tank_motion.ref_mass_kg", tm.ref_mass_kg, 1_000, 200_000)?;
        check(
            "tank_motion.min_accel_mm_per_s2",
            tm.min_accel_mm_per_s2,
            100,
            50_000,
        )?;
        check(
            "tank_motion.max_accel_mm_per_s2",
            tm.max_accel_mm_per_s2,
            tm.min_accel_mm_per_s2,
            50_000,
        )?;
        check("tank_motion.start_accel_pct", tm.start_accel_pct, 10, 100)?;
        check(
            "tank_motion.decel_mm_per_s2",
            tm.decel_mm_per_s2,
            100,
            50_000,
        )?;
        check("tank_motion.turn_deg_per_s", tm.turn_deg_per_s, 5, 360)?;
        check(
            "tank_motion.min_turn_deg_per_s",
            tm.min_turn_deg_per_s,
            5,
            360,
        )?;
        check(
            "tank_motion.max_turn_deg_per_s",
            tm.max_turn_deg_per_s,
            tm.min_turn_deg_per_s,
            360,
        )?;
        check(
            "tank_motion.turn_accel_deg_per_s2",
            tm.turn_accel_deg_per_s2,
            10,
            3600,
        )?;
        check("tank_motion.deadzone_deg_x10", tm.deadzone_deg_x10, 0, 100)?;
        check("tank_motion.pivot_enter_deg", tm.pivot_enter_deg, 10, 170)?;
        check(
            "tank_motion.pivot_exit_deg",
            tm.pivot_exit_deg,
            5,
            tm.pivot_enter_deg,
        )?;
        check(
            "tank_motion.turn_min_speed_pct",
            tm.turn_min_speed_pct,
            1,
            100,
        )?;
        check("tank_motion.defend_align_deg", tm.defend_align_deg, 0, 90)?;
        check("tank_motion.reverse_enabled", tm.reverse_enabled, 0, 1)?;
        check(
            "tank_motion.reverse_speed_pct",
            tm.reverse_speed_pct,
            5,
            100,
        )?;
        check(
            "tank_motion.reverse_distance_mm",
            tm.reverse_distance_mm,
            0,
            100_000,
        )?;
        check(
            "tank_motion.reverse_cooldown_ms",
            tm.reverse_cooldown_ms,
            0,
            600_000,
        )?;
        check(
            "tank_motion.reverse_max_angle_deg",
            tm.reverse_max_angle_deg,
            5,
            180,
        )?;
        let im = &rules.infantry_motion;
        check("infantry_motion.enabled", im.enabled, 0, 1)?;
        check("infantry_motion.two_files_from", im.two_files_from, 2, 30)?;
        check(
            "infantry_motion.column_row_mm",
            im.column_row_mm,
            500,
            10_000,
        )?;
        check(
            "infantry_motion.single_file_mm",
            im.single_file_mm,
            500,
            10_000,
        )?;
        check(
            "infantry_motion.column_file_mm",
            im.column_file_mm,
            400,
            6_000,
        )?;
        check(
            "infantry_motion.column_stagger_mm",
            im.column_stagger_mm,
            0,
            im.column_row_mm,
        )?;
        check(
            "infantry_motion.trail_step_mm",
            im.trail_step_mm,
            300,
            10_000,
        )?;
        check(
            "infantry_motion.enemy_alert_mm",
            im.enemy_alert_mm,
            0,
            1_000_000,
        )?;
        check(
            "infantry_motion.threat_remember_ms",
            im.threat_remember_ms,
            0,
            600_000,
        )?;
        check(
            "infantry_motion.wall_search_mm",
            im.wall_search_mm,
            0,
            60_000,
        )?;
        check(
            "infantry_motion.wall_min_height_mm",
            im.wall_min_height_mm,
            200,
            10_000,
        )?;
        check("infantry_motion.wall_gap_mm", im.wall_gap_mm, 200, 4_000)?;
        check(
            "infantry_motion.detour_max_extra_mm",
            im.detour_max_extra_mm,
            0,
            100_000,
        )?;
        check(
            "infantry_motion.detour_cooldown_ms",
            im.detour_cooldown_ms,
            0,
            600_000,
        )?;
        check("infantry_motion.shelter_enabled", im.shelter_enabled, 0, 1)?;
        check(
            "infantry_motion.shelter_radius_mm",
            im.shelter_radius_mm,
            0,
            100_000,
        )?;
        check(
            "infantry_motion.shelter_moving_suppression",
            im.shelter_moving_suppression,
            1,
            MAX_SUPPRESSION,
        )?;
        check(
            "infantry_motion.shelter_standing_suppression",
            im.shelter_standing_suppression,
            1,
            MAX_SUPPRESSION,
        )?;
        check(
            "infantry_motion.shelter_cooldown_ms",
            im.shelter_cooldown_ms,
            0,
            600_000,
        )?;
        check(
            "infantry_motion.personal_space_mm",
            im.personal_space_mm,
            0,
            3_000,
        )?;
        check("infantry_motion.jitter_mm", im.jitter_mm, 0, 1_500)?;
        check("infantry_motion.pace_var_pct", im.pace_var_pct, 0, 35)?;
        check("infantry_motion.start_lag_ms", im.start_lag_ms, 0, 5_000)?;
        check(
            "infantry_motion.soldier_accel_mm_per_s2",
            im.soldier_accel_mm_per_s2,
            500,
            100_000,
        )?;
        Ok(rules)
    }

    /// The rules from `data/tactics.toml`, compiled in.
    /// Borrowed reference to the built-in rules, parsed once.
    pub fn builtin_ref() -> Result<&'static Self, &'static TacticsError> {
        static CACHE: std::sync::OnceLock<Result<TacticsRules, TacticsError>> =
            std::sync::OnceLock::new();
        CACHE.get_or_init(|| Self::parse(BUILTIN_TACTICS)).as_ref()
    }

    pub fn builtin() -> Result<Self, TacticsError> {
        Self::builtin_ref().cloned().map_err(Clone::clone)
    }

    pub(crate) fn hash_into(&self, h: &mut StableHasher) {
        let f = &self.fire_teams;
        let s = &self.suppression;
        let b = &self.blind_fire;
        let m = &self.mortar;
        let j = &self.jams;
        let k = &self.flank;
        for v in [
            f.min_size,
            f.bound_min_mm,
            f.bound_max_mm,
            f.sample_mm,
            f.cover_radius_mm,
            f.settle_ms,
            f.timeout_ms,
            f.overwatch_ms,
            f.contact_ms,
            f.contact_range_pct,
            f.advance_at,
            s.near_miss,
            s.heavy_near_miss,
            s.heavy_caliber_mm_x10,
            s.hit,
            s.blast,
            s.prone_pct,
            s.recover_delay_ms,
            s.recover_per_s,
            s.pinned_at,
            s.unpinned_at,
            s.pinned_fire_pct,
            s.dispersion_pct,
            s.speed_pct,
            self.close.prone_within_mm,
            b.remember_ms,
            b.fire_pct,
            b.dispersion_pct,
            m.spotted_targets,
            m.halt_on_attack_move,
            j.enabled,
            j.per_100k,
            j.clear_ms,
            k.enabled,
            k.remember_ms,
            k.switch_ms,
            k.react_ms,
            k.shaken_ms,
            k.shaken_max_ms,
            k.near_miss_mm,
            k.same_deg,
            k.ordered_hold_ms,
            self.discipline.return_near_mm,
            self.discipline.return_remember_ms,
            self.discipline.close_range_pct,
            self.discipline.unarmed_retreat,
            self.discipline.retreat_mm,
            self.discipline.retreat_cooldown_ms,
            self.march.enabled,
            self.march.lead_mm,
            self.march.slow_pct,
            self.march.far_mm,
            self.march.far_pct,
            self.march.catch_up_mm,
            self.march.min_speed_mm_per_s,
            self.march.gate_mm,
            self.march.gap_mm,
        ] {
            h.write_u32(v);
        }
        // Prompt 196: only when on, so rule files without them hash as
        // before.
        let r = &self.rush;
        if r.enabled == 1 {
            for v in [
                r.speed_pct,
                r.assault_within_mm,
                r.run_ms,
                r.rest_ms,
                r.walk_rest_pct,
                r.rested_pct,
                r.tired_speed_pct,
                r.tired_dispersion_pct,
            ] {
                h.write_u32(v);
            }
        }
        let d = &self.drop;
        if d.enabled == 1 {
            for v in [
                d.blast_mm_per_mm,
                d.blast_max_mm,
                d.burst_mm,
                d.down_ms,
                d.again_ms,
                d.halt_pct,
            ] {
                h.write_u32(v);
            }
        }
        // Prompt 198: only when on, as above.
        let e = &self.escort;
        if e.enabled == 1 {
            for v in [
                e.behind_mm,
                e.rank_mm,
                e.file_mm,
                e.row_mm,
                e.ahead_mm,
                e.slow_mm,
                e.slow_pct,
                e.wait_mm,
                e.leash_mm,
                e.kneel,
                e.contact_mm,
            ] {
                h.write_u32(v);
            }
        }
        // Prompt 234: only when on, as above.
        let q = &self.retreat;
        if q.enabled == 1 {
            for v in [
                q.speed_pct,
                q.hit_pct,
                q.arrive_mm,
                q.fallback_mm,
                q.lock_ms,
                q.recover_pct,
            ] {
                h.write_u32(v);
            }
        }
        let tm = &self.tank_motion;
        if tm.enabled == 1 {
            for v in [
                tm.accel_mm_per_s2,
                tm.ref_mass_kg,
                tm.min_accel_mm_per_s2,
                tm.max_accel_mm_per_s2,
                tm.start_accel_pct,
                tm.decel_mm_per_s2,
                tm.turn_deg_per_s,
                tm.min_turn_deg_per_s,
                tm.max_turn_deg_per_s,
                tm.turn_accel_deg_per_s2,
                tm.deadzone_deg_x10,
                tm.pivot_enter_deg,
                tm.pivot_exit_deg,
                tm.turn_min_speed_pct,
                tm.defend_align_deg,
                tm.reverse_enabled,
                tm.reverse_speed_pct,
                tm.reverse_distance_mm,
                tm.reverse_cooldown_ms,
                tm.reverse_max_angle_deg,
            ] {
                h.write_u32(v);
            }
        }
        let im = &self.infantry_motion;
        if im.enabled == 1 {
            for v in [
                im.two_files_from,
                im.column_row_mm,
                im.single_file_mm,
                im.column_file_mm,
                im.column_stagger_mm,
                im.trail_step_mm,
                im.enemy_alert_mm,
                im.threat_remember_ms,
                im.wall_search_mm,
                im.wall_min_height_mm,
                im.wall_gap_mm,
                im.detour_max_extra_mm,
                im.detour_cooldown_ms,
                im.shelter_enabled,
                im.shelter_radius_mm,
                im.shelter_moving_suppression,
                im.shelter_standing_suppression,
                im.shelter_cooldown_ms,
                im.personal_space_mm,
                im.jitter_mm,
                im.pace_var_pct,
                im.start_lag_ms,
                im.soldier_accel_mm_per_s2,
            ] {
                h.write_u32(v);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_rules_parse_and_bad_values_fail() {
        let rules = TacticsRules::builtin().unwrap();
        assert_eq!(rules.fire_teams.min_size, 6);
        assert_eq!(rules.suppression.dispersion_factor_pct(0), 100);
        assert_eq!(rules.suppression.dispersion_factor_pct(100), 250);
        assert_eq!(rules.suppression.speed_factor_pct(100), 50);
        assert_eq!(rules.suppression.speed_factor_pct(500), 50);
        let bad = BUILTIN_TACTICS.replace("unpinned_at = 30", "unpinned_at = 70");
        assert!(TacticsRules::parse(&bad).is_err());
        let bad = BUILTIN_TACTICS.replace("enabled = 1", "enabled = 2");
        assert!(TacticsRules::parse(&bad).is_err());
        assert_eq!(rules.flank.enabled, 1);
        let bad = BUILTIN_TACTICS.replace("same_deg = 30", "same_deg = 200");
        assert!(TacticsRules::parse(&bad).is_err());
        assert_eq!(rules.march.enabled, 1);
        let bad = BUILTIN_TACTICS.replace("far_mm = 30000", "far_mm = 100");
        assert!(TacticsRules::parse(&bad).is_err());
        assert_eq!(rules.rush.enabled, 1);
        assert_eq!(rules.drop.enabled, 1);
        // 8 cm mortar 12 m, 15 cm 22.5 m.
        assert_eq!(rules.drop.blast_mm(810), 12_150);
        assert_eq!(rules.drop.blast_mm(1500), 22_500);
        assert_eq!(DropRules::OFF.blast_mm(1500), 0);
        assert_eq!(rules.escort.enabled, 1);
        let bad = BUILTIN_TACTICS.replace("wait_mm = 20000", "wait_mm = 1000");
        assert!(TacticsRules::parse(&bad).is_err());
        let bad = BUILTIN_TACTICS.replace("tired_speed_pct = 70", "tired_speed_pct = 0");
        assert!(TacticsRules::parse(&bad).is_err());
        let unknown = format!("{BUILTIN_TACTICS}\n[extra]\nx = 1\n");
        assert!(TacticsRules::parse(&unknown).is_err());
    }
}

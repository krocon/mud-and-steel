//! `SimHost` functions for units that get stuck (prompt 173). The
//! simulation stops a unit that makes no progress and reports it
//! (`sim::MoveEvent::Stuck`); Godot shows a feed message and an alarm
//! (`scenes/hud/alerts.gd`) and a state mark (`scenes/hud/state_marks.gd`)
//! until the unit gets a new order.

use crate::helpers::push_capped;
use crate::{SimHost, ground_to_godot};
use godot::prelude::*;
use sim::{MoveEvent, RouteView, Sim, UnitId};
use std::collections::BTreeSet;

/// Events kept for Godot at most (if it stops taking them).
const MAX_PENDING_EVENTS: usize = 1024;

/// Appends the movement events of the latest tick and remembers the
/// stuck units.
pub(crate) fn collect_events(
    pending: &mut Vec<(u64, MoveEvent)>,
    stuck: &mut BTreeSet<u32>,
    sim: &Sim,
) {
    let tick = sim.tick().saturating_sub(1);
    push_capped(
        pending,
        sim.move_events().iter().map(|&e| {
            let MoveEvent::Stuck { unit, .. } = e;
            stuck.insert(unit.0);
            (tick, e)
        }),
        MAX_PENDING_EVENTS,
    );
    // A unit counts as stuck until it moves again (a new order).
    if !stuck.is_empty() {
        stuck.retain(|&id| sim.route_of(UnitId(id)) == Some(RouteView::Idle));
    }
}

/// Prompt 151: a target counts as cut off when the point the unit still
/// reaches lies farther from it than this (m; the order preview's rule).
const CUT_OFF_M: i32 = 6;

/// Prompt 151: when a bridge collapsed in the latest tick (blown, shot
/// down), the units of `player` whose target the path grid no longer
/// reaches (the point they still reach lies more than [`CUT_OFF_M`] from
/// it) are reported with the bridge's place: the HUD says "Route cut".
/// Presentation only (the simulation already re-planned them to the
/// nearest point they reach).
pub(crate) fn collect_route_cuts(
    pending: &mut Vec<(u64, UnitId, sim::Vec2)>,
    sim: &Sim,
    player: sim::PlayerId,
) {
    let fallen: Vec<sim::Vec2> = sim
        .crossing_events()
        .iter()
        .filter_map(|e| match e {
            sim::CrossingEvent::Collapsed { at, .. } => Some(at.ground()),
            _ => None,
        })
        .collect();
    let Some(&at) = fallen.first() else {
        return;
    };
    let tick = sim.tick().saturating_sub(1);
    let limit = sim::Fixed::from_num(CUT_OFF_M);
    let cut: Vec<(u64, UnitId, sim::Vec2)> = sim
        .snapshot()
        .units
        .iter()
        .filter(|u| u.owner == player && u.hp > 0)
        .filter_map(|u| {
            let target = u.target?;
            let reach = sim.reachable_point(u.id, target)?;
            ((reach - target).length() > limit).then_some((tick, u.id, at))
        })
        .collect();
    push_capped(pending, cut, MAX_PENDING_EVENTS);
}

#[godot_api(secondary)]
impl SimHost {
    /// Movement events since the last call, one dictionary each: `tick`,
    /// `type` ("stuck"; prompt 151: "route_cut", an own unit whose target a
    /// fallen bridge cut off, `at` the bridge), `unit` and `at` (Vector3 on
    /// the ground). Stuck units of every player: callers filter by owner.
    #[func]
    fn take_move_events(&mut self) -> Array<VarDictionary> {
        let events = std::mem::take(&mut self.move_events);
        let mut out = Array::new();
        let Some(game) = &self.game else {
            return out;
        };
        let map = game.map();
        for (tick, event) in events {
            let MoveEvent::Stuck { unit, at } = event;
            let mut d = VarDictionary::new();
            d.set("tick", i64::try_from(tick).unwrap_or(i64::MAX));
            d.set("type", "stuck");
            d.set("unit", i64::from(unit.0));
            d.set("at", ground_to_godot(at, map.height_at(at)));
            out.push(&d);
        }
        // Prompt 151: own units cut off from their target by a bridge
        // that fell (`at`: the bridge).
        for (tick, unit, at) in std::mem::take(&mut self.route_cuts) {
            let mut d = VarDictionary::new();
            d.set("tick", i64::try_from(tick).unwrap_or(i64::MAX));
            d.set("type", "route_cut");
            d.set("unit", i64::from(unit.0));
            d.set("at", ground_to_godot(at, map.height_at(at)));
            out.push(&d);
        }
        out
    }

    /// Ids of the units that stopped because they got stuck and have not
    /// been given a new order since.
    #[func]
    fn stuck_units(&self) -> PackedInt64Array {
        self.stuck_units.iter().map(|&id| i64::from(id)).collect()
    }
}

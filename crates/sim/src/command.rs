//! Player commands: the only way to change the simulation from outside.

use crate::air::AirMission;
use crate::combat::FireMode;
use crate::formation::{Engage, Formation};
use crate::infantry::StanceOrder;
use crate::math::Vec2;
use crate::works::{DigKind, LayKind};
use serde::{Deserialize, Serialize};

/// Stable identifier of a unit. Assigned by the simulation in spawn order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct UnitId(pub u32);

/// Player slot in a match. Owns units and determines the order in which
/// commands of the same tick are applied (ascending), so it must be identical
/// on all peers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlayerId(pub u8);

/// A command issued by a player (human or AI) for one tick.
///
/// Commands are exchanged over the network in lockstep, so the enum must stay
/// serializable and its meaning must not depend on local state. A command
/// never names its issuer: the player comes from the lockstep frame (see
/// [`PlayerCommand`]). Units that do not exist or belong to another player are
/// ignored, as are duplicates in `units`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    /// Drive `units` in a straight line to a grid formation around `target`.
    MoveTo { units: Vec<UnitId>, target: Vec2 },
    /// `units` stop where they are (and drop an attack order).
    Stop { units: Vec<UnitId> },
    /// `units` drive into range of `target` and fire at it until it is
    /// destroyed. Ignored for own targets.
    Attack { units: Vec<UnitId>, target: UnitId },
    /// `units` drive into range of the ground point `target` and fire at it.
    AttackGround { units: Vec<UnitId>, target: Vec2 },
    /// Whether `units` pick targets on their own.
    SetFireMode { units: Vec<UnitId>, mode: FireMode },
    /// The issuing player gives up and is defeated (prompt 027).
    Surrender,
    /// Stance of infantry squads (prompt 022); ignored by vehicles.
    SetStance {
        units: Vec<UnitId>,
        stance: StanceOrder,
    },
    /// Infantry squads walk to the building (index into
    /// [`crate::Map::objects`]) and occupy it if there is room and no enemy
    /// inside (prompt 022). Ignored for vehicles and objects that are no
    /// buildings.
    Garrison { units: Vec<UnitId>, building: u32 },
    /// Places a construction site of the structure type `unit_type` (index
    /// into `SimConfig::unit_types`) at `position` and pays for it (prompt
    /// 023). Ignored where `Sim::placement` says no.
    Build { unit_type: u32, position: Vec2 },
    /// Queues a unit of `unit_type` in the own completed `building` and pays
    /// for it (prompt 023).
    Produce { building: UnitId, unit_type: u32 },
    /// Removes the last order of `building`'s queue with a full refund.
    CancelProduction { building: UnitId },
    /// Produced units of `building` drive to `point`.
    SetRallyPoint { building: UnitId, point: Vec2 },
    /// Units with an indirect weapon (prompt 032) fire `salvos` rounds
    /// each at random points within `radius_m` of `target` (a barrage),
    /// smoke shells if `smoke` (units without smoke ammunition ignore it).
    /// Salvos and radius are capped by `data/indirect.toml`.
    Barrage {
        units: Vec<UnitId>,
        target: Vec2,
        radius_m: u16,
        salvos: u16,
        smoke: bool,
    },
    /// Appends a waypoint: `units` drive to a formation around `target`
    /// once they are done with their current order (prompt 031). Like
    /// `MoveTo` if all of them are idle.
    QueueMove { units: Vec<UnitId>, target: Vec2 },
    /// `units` drive to `target`, then back and forth between their start
    /// and the target (prompt 031).
    Patrol { units: Vec<UnitId>, target: Vec2 },
    /// Calls air support on the ground point `target` (prompt 033): the
    /// aircraft of the player's faction for `mission` fly in from the map
    /// edge. Ignored while the mission cools down or the player cannot
    /// pay (`data/air.toml`).
    CallAir { mission: AirMission, target: Vec2 },
    /// Marks `target` on the map of the issuer's allies (prompt 037). Has
    /// no effect on the simulation; it travels through the lockstep session
    /// (and into the replay) so that every ally's game can show it.
    Ping { target: Vec2 },
    /// Infantry squads walk to the own vehicle `carrier` (truck, halftrack,
    /// or a tank for riders) and mount it if its seats suffice (prompt
    /// 034).
    Embark { units: Vec<UnitId>, carrier: UnitId },
    /// Passengers dismount once their vehicle stands: listed vehicles
    /// unload everybody, listed passengers get off alone (prompt 034).
    Disembark { units: Vec<UnitId> },
    /// The nearest free vehicle of `units` that can pull the own towed gun
    /// `gun` drives to it and hitches it (prompt 034).
    Tow { units: Vec<UnitId>, gun: UnitId },
    /// Towed guns are unhitched and brought into action: listed vehicles
    /// drop their gun, listed guns are dropped by their tractor (prompt
    /// 034).
    Unlimber { units: Vec<UnitId> },
    /// Starts repairing the own completed, damaged `building` (paid while
    /// it is repaired), or stops a running repair (prompt 036).
    Repair { building: UnitId },
    /// Sells the own completed `building` (part of its price back) or
    /// cancels the own construction site (prompt 036).
    Sell { building: UnitId },
    /// Engineer squads among `units` lay mines, wire or anti-tank obstacles
    /// along the line `from`..`to` (a point if both are equal), piece by
    /// piece, and pay for every piece (prompt 035).
    Lay {
        units: Vec<UnitId>,
        kind: LayKind,
        from: Vec2,
        to: Vec2,
    },
    /// Engineer squads dig a foxhole at `from` or a trench along
    /// `from`..`to` (prompt 035).
    Dig {
        units: Vec<UnitId>,
        kind: DigKind,
        from: Vec2,
        to: Vec2,
    },
    /// Engineer squads clear the known mines, wire and obstacles around
    /// `target` (prompt 035).
    Clear { units: Vec<UnitId>, target: Vec2 },
    /// Engineer squads blow up the intact bridge `bridge` (index into
    /// [`crate::Map::bridges`], prompt 035).
    DemolishBridge { units: Vec<UnitId>, bridge: u32 },
    /// Engineer squads rebuild the destroyed bridge `bridge` (prompt 035).
    RepairBridge { units: Vec<UnitId>, bridge: u32 },
    /// `units` drive to `formation` around `target`, turned so that the
    /// formation's front points along `facing` (default: the direction of
    /// travel), and turn their hulls that way once they stand. `engage`
    /// picks who halts to fight enemies in range on the way (attack-move,
    /// prompt 046).
    FormationMove {
        units: Vec<UnitId>,
        target: Vec2,
        formation: Formation,
        facing: Option<Vec2>,
        engage: Engage,
    },
    /// `units` take up `formation` around `center` and hold the circle of
    /// `radius_m` meters: they attack enemies inside it, do not chase them
    /// out of it, and return to their places (prompt 046).
    Secure {
        units: Vec<UnitId>,
        center: Vec2,
        radius_m: u16,
        formation: Formation,
        facing: Option<Vec2>,
    },
    /// Bridge-laying tanks among `units` drive to the narrow gap (water,
    /// ditch) nearest to `target` that their bridge spans and lay it across
    /// (prompt 055). Ignored for tanks whose bridge is already laid.
    LayBridge { units: Vec<UnitId>, target: Vec2 },
    /// Bridge-laying tanks among `units` drive to the bridge they laid and
    /// take it up again once nobody is on it (prompt 055).
    PickUpBridge { units: Vec<UnitId> },
    /// Vehicles and guns among `units` put up branches and nets (`on`,
    /// takes a while) or take them off (prompt 055).
    SetCamouflage { units: Vec<UnitId>, on: bool },
    /// [`Command::CallAir`] aimed by dragging (prompt 055): the aircraft
    /// fly along `from` → `to` over its middle; bombers lay a carpet and
    /// transports drop their paratroopers along the line.
    CallAirLine {
        mission: AirMission,
        from: Vec2,
        to: Vec2,
    },
    /// The player's rocket battery position fires a heavy strike on the
    /// ground point `target` after a warning time (prompt 054,
    /// `data/strike.toml`). Ignored while it is locked, cools down, another
    /// strike of the player is under way, or the player cannot pay.
    HeavyStrike { target: Vec2 },
    /// The human player's presentation reports something the simulation
    /// cannot see (camera moved, units selected) to the mission script
    /// (prompt 039). Ignored without a mission, from other players and for
    /// names longer than `crate::mission::MAX_SIGNAL_LEN`.
    MissionSignal { name: String },
    /// `units` drive into range of the map object `object` (index into
    /// [`crate::Map::objects`]: a building, a wall, a tree) and shell it
    /// with the weapons that damage objects until it is destroyed (prompt
    /// 093). Ignored for objects that cannot be shot to pieces or are
    /// destroyed already, and by units without such a weapon.
    AttackObject { units: Vec<UnitId>, object: u32 },
    /// Limits of automatic fire of `units` (prompt 176): `close_only`
    /// takes automatic targets only within half the range
    /// (`[discipline] close_range_pct`), `vehicles_only` none among
    /// infantry. Attack orders are never limited.
    SetFireLimits {
        units: Vec<UnitId>,
        close_only: bool,
        vehicles_only: bool,
    },
    /// Boats among `units` drive to the open water off the shore point
    /// `target` and run onto the beach there: they ground where the water
    /// under the bow gets shallower than their draft, lower the ramp, and
    /// can then be loaded and unloaded (prompt 119). A boat aground backs
    /// off first.
    Land { units: Vec<UnitId>, target: Vec2 },
    /// Boats among `units` that lie on a beach raise the ramp and back off
    /// onto open water (prompt 119).
    Retract { units: Vec<UnitId> },
    /// Infantry squads among `units` break off combat (leaving buildings,
    /// bounds and escorts), stop firing and sprint toward their own
    /// headquarters, start point or rear (prompt 234). Ignored for vehicles
    /// and units aboard a carrier.
    Retreat { units: Vec<UnitId> },
    /// One suitable infantry squad among `units` throws a fragmentation hand
    /// grenade at `target`, advancing into throw range first if needed
    /// (prompt 232).
    ThrowGrenade { units: Vec<UnitId>, target: Vec2 },
    /// One suitable infantry squad among `units` throws a smoke hand grenade
    /// at `target`, advancing into throw range first if needed (prompt 232).
    ThrowSmokeGrenade { units: Vec<UnitId>, target: Vec2 },
    /// Infantry squads among `units` move into cover at `target` facing
    /// `facing` (or looking across the nearest cover object; clicking within
    /// 2 m of own position with `facing: None` finds the nearest cover within
    /// 25 m deterministically, prompt 233).
    TakeCover {
        units: Vec<UnitId>,
        target: Vec2,
        facing: Option<Vec2>,
    },
    /// Engineer squads collapse `portal` (0 or 1) of `tunnel` (prompt 148).
    DemolishTunnel {
        units: Vec<UnitId>,
        tunnel: u32,
        portal: u8,
    },
    /// Engineer squads clear a collapsed `portal` (0 or 1) of `tunnel` (prompt 148).
    ClearTunnel {
        units: Vec<UnitId>,
        tunnel: u32,
        portal: u8,
    },
    /// Engineer squads blow a gap in the barrier `object` (index into
    /// [`crate::Map::objects`]: a hedgerow bank, hedge, wall or railing,
    /// prompt 147): they lay a charge at it, run back and it goes off.
    /// Ignored for other objects and destroyed ones.
    DemolishObject { units: Vec<UnitId>, object: u32 },
}

impl Command {
    /// The units the command is for.
    pub fn units(&self) -> &[UnitId] {
        match self {
            Self::MoveTo { units, .. }
            | Self::Stop { units }
            | Self::Attack { units, .. }
            | Self::AttackGround { units, .. }
            | Self::AttackObject { units, .. }
            | Self::SetFireMode { units, .. }
            | Self::SetFireLimits { units, .. }
            | Self::SetStance { units, .. }
            | Self::Garrison { units, .. }
            | Self::Barrage { units, .. }
            | Self::QueueMove { units, .. }
            | Self::Patrol { units, .. }
            | Self::Embark { units, .. }
            | Self::Disembark { units }
            | Self::Tow { units, .. }
            | Self::Unlimber { units }
            | Self::Lay { units, .. }
            | Self::Dig { units, .. }
            | Self::Clear { units, .. }
            | Self::DemolishBridge { units, .. }
            | Self::RepairBridge { units, .. }
            | Self::FormationMove { units, .. }
            | Self::Secure { units, .. }
            | Self::LayBridge { units, .. }
            | Self::PickUpBridge { units }
            | Self::SetCamouflage { units, .. }
            | Self::Land { units, .. }
            | Self::Retract { units }
            | Self::Retreat { units }
            | Self::ThrowGrenade { units, .. }
            | Self::ThrowSmokeGrenade { units, .. }
            | Self::TakeCover { units, .. }
            | Self::DemolishTunnel { units, .. }
            | Self::ClearTunnel { units, .. }
            | Self::DemolishObject { units, .. } => units,
            Self::Surrender
            | Self::Build { .. }
            | Self::Produce { .. }
            | Self::CancelProduction { .. }
            | Self::SetRallyPoint { .. }
            | Self::CallAir { .. }
            | Self::Ping { .. }
            | Self::Repair { .. }
            | Self::Sell { .. }
            | Self::CallAirLine { .. }
            | Self::HeavyStrike { .. }
            | Self::MissionSignal { .. } => &[],
        }
    }
}

/// A command together with the player that issued it, as the simulation
/// consumes it. Built by the lockstep layer from the frame's sender.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerCommand {
    pub player: PlayerId,
    pub command: Command,
}

impl PlayerCommand {
    pub const fn new(player: PlayerId, command: Command) -> Self {
        Self { player, command }
    }
}

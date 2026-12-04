# Computer opponent

Prompt 024. A computer player (`crates/ai`) commands the enemy in single player.
It is a normal player (rule 5 of `CLAUDE.md`): it sees only what its player may
see and acts only through ordinary `sim::Command`s.

## Where the AI runs

**On one machine, outside the simulation, as a player of the lockstep session.**
In single player the local `SimHost` runs it; in a LAN or online match the
host runs the computer slots of the lobby (prompt 037, [TEAMS.md](TEAMS.md)).
Its commands travel through
`net::LockstepSession` in frames like a human's and are recorded in the replay.

| Criterion | AI in lockstep on every peer | AI on one machine (chosen) |
|---|---|---|
| Replays | Hold no AI commands: every AI change alters old replays and the golden hash. | Hold the AI's commands; they play back without AI code, also after AI changes. |
| Desync risk | Every line of AI code becomes protocol: no floats, fixed order, the same AI version everywhere. An AI bug is a desync. | None from the AI: peers apply only transmitted commands. |
| LAN | No traffic for the AI. | The host sends frames for each AI player; if the host leaves, the match ends anyway (star topology, no reconnect). |
| Computing time | On every peer, inside the tick budget. | On one machine; commands take effect `input_delay` ticks later anyway. |
| Fog of war | The AI would sit inside the full state. | The same, solved by the filtered `PlayerView`. |
| Effort | Small for single player, but golden hash, replay format and lockstep rules would be touched by every AI tweak. | A little lockstep code (hosted players), then the AI can change freely. |

The AI still follows the simulation's rules (no floats, no hash iteration, no
clocks, its own `sim::Rng`; same lints as `sim`), so tournaments give the same
results on every platform. That is for reproducible measurements, not for sync.

## Building blocks

```
SimHost (bridge/ai_funcs.rs) or ai::game::Game (CLI, tests)
   │ every tick, for every hosted player:
   │   PlayerView::new(&sim, player)     fog-of-war filter (Sim::snapshot_for)
   │   Ai::think(&view) -> Vec<Command>  usually empty; acts every N ticks
   ▼
LockstepSession::submit_hosted(player, commands)   same tick as the local frame
   ▼
frames → peers, replay, Sim::step
```

- **`PlayerView`** (`crates/ai/src/view.rs`) is the AI's only input: own units
  completely (position, move target, hit points, fire mode), enemy units only
  while the player sees them, and only what one sees from outside (position,
  type, hull and turret direction, hit points; not their orders or fire mode).
  Map and config are public (size, start positions, unit types). A test builds
  two matches that differ only in where a hidden enemy stands and checks that
  views and decisions are identical.
- **Hosted players** (`LockstepSession::host_player`, `submit_hosted`): a peer
  sends the frames of further players for the tick of its own last frame, and
  their hash reports (other peers cannot tell hosted players from peers).
  Frames from other peers for a hosted player are rejected. Single player with
  an AI therefore has two players but no remote one: no hash exchange, not
  "networked" (pausing works).
- **`ai::game::Game`**: a headless match in which every player is an AI, through a
  lockstep session (one AI local, the others hosted) with a replay recorder. The
  CLI tournament and the tests use it.

## Behavior

Every role of unit is commanded as one group: armor and infantry (prompt 022)
with the same rules, except that armor attacks enemy armor first, infantry
attacks only enemy infantry (small arms cannot hurt tanks) and stops when it
sees nothing but enemy armor; unarmed units stay where they are. Per group, every think:

1. **Memory:** enemies in sight are remembered with position and tick; wrecks are
   forgotten, and so are sightings an own unit comes close to without seeing
   the enemy there.
2. **Retreat** (Hard): units below 30 % hit points pull back 80 m behind the
   group while enemies are in sight, and keep firing at will; they rejoin when
   no enemy is in sight.
3. **Engage** enemies within sight range of the group's center:
   - focus fire: the whole group gets one `Attack` order on the nearest enemy
     (Normal, Easy) or on the weakest enemy in range (Hard). The target is kept
     while it is in sight. Attack orders let the simulation drive the units into
     range (90 % of the gun's range) and fire from standing.
   - orders are repeated every 100 ticks (5 s): units drop attack orders on
     targets they lose sight of.
   - **stalled fight:** if the visible enemies lose no hit points for the
     patience time, the group drives to a point beside them (70° off the line
     of fire, at 60 % of its range), alternating sides, then attacks again.
     Wrecks stop rounds and units do not fire through comrades, so two lines
     can otherwise shoot into wrecks forever.
4. **Advance** with nothing in sight: gather stragglers first (Normal, Hard: all
   within 60 m + 8 m per unit of the center), then drive as one group (`MoveTo`
   with formation) to the freshest sighting, else to the enemy's start position
   (from the map), else to random points. A move is repeated only when its
   target moved by more than 40 m or the group stopped early. Normal and
   Hard advance with attack-move (prompt 046: `FormationMove` with
   `engage = All`, formation Auto): every unit halts while an enemy is in
   its range and drives on afterwards; at the rally point of a base match
   the group faces the enemy's home. Easy keeps plain `MoveTo`
   [provisional].
5. At its first think the AI sets all own units to fire at will.

## Commander (prompt 051)

Normal and Hard lead their army as a commander (`crates/ai/src/commander.rs`,
`intel.rs`, `scout.rs`, `surrender.rs`); Easy keeps the group logic above.
`Difficulty::HardOld` (`--a hard-old`, not in the menus) is Hard without
the commander, the behavior of prompts 024–055, kept for tournaments. The
commander still reads only the `PlayerView`: sightings of its own (and
allied) units and its own losses.

**Situation picture** (`intel.rs`):

- Sightings carry type, owner, hit points and hull direction. Knowledge
  ages: full weight for 30 s, then fading to nothing at 4 minutes; mobile
  units older than that are forgotten (buildings do not move and are kept).
  A separate list of every enemy ever seen and not seen destroyed gives the
  enemy's composition (counter-production) and known strength (surrender).
- **Danger** at a point: the value of own units lost within 120 m (full for
  2 minutes, fading over 2 more) plus the value of freshly seen enemies whose
  weapons reach the point. Staging points and scouting goals avoid it.
- **Fronts:** fresh sightings within 160 m of each other form one front with
  a center, strength (price × hit point share × freshness), anti-tank and
  overall weapon reach, and the mean hull direction of its vehicles.
- Unit value is the price of `data/economy.toml` (sum of the three
  resources).

**Army plan** (the lead group is armor while any armor can still fight,
else infantry; infantry follows 50 m behind the armor while enemy armor is
known, else it hunts on its own; prompt 198: in the assault, with an enemy
in sight within 300 m and no support vehicle in the army, the squads within
90 m of the armor go along in its order and advance behind the tanks,
docs/INFANTRY.md "Infantry behind tanks"):

1. **Stage:** against the nearest front (before anything is seen: the
   enemy's home, assumed to face the own home) the army gathers on a
   staging point 70 m outside the front's reach (before any anti-tank weapon
   was seen: 1.5 × the own range). The axis is chosen among 0, ±30, ±60, ±90°
   (Normal 0, ±45°): flank or rear of the hulls seen, little danger, short
   way round, not an axis that failed; the way leads round the front in
   legs of 45° at that distance. Armor that clearly outranges the front's
   anti-tank weapons stages and fights at 85 % of its own range instead.
2. **Assault:** gathered (or after 30 s there, 3 minutes at most) the army
   drives in line with attack-move to 60 % of its range; while nothing comes
   into sight it creeps 60 m closer every 10 s; after a minute without
   contact the group logic leads for two minutes (attack-move to the
   sightings, buildings included).
3. **Fight:** the focus fire of prompt 024. Armor first closes in to 45 % of
   its range when it stands beyond 60 % of it (dispersion grows with the
   distance), except when it outranges the enemy; with no anti-tank weapon
   at the front it drives to 60 m (machine guns). Every 15 s the fight is
   reviewed: losing more than twice what it inflicts, the army moves round
   to another axis at 85 % of its range; clearly outmatched (30 % of its
   strength lost and below 60 % (Normal 40 %) of the front's) it
   **withdraws** 150 m beyond the front's reach and attacks again over
   another axis.
4. **Hold:** when the front comes 12 m closer within 3 s (the enemy
   advances), the army stops in line facing it and lets it come.
5. **Maneuvering enemy:** once a known enemy unit was seen 8 m away from
   where it was seen before (within the last 2 minutes), the army stops
   going round fronts: it holds against an advance and otherwise advances
   with the group logic (attack-move), and in the fight it neither closes
   in nor moves round a flank (driving under fire lost the exchange
   against the old Hard). Staged flank attacks are for static defenses.

[provisional] all distances and shares above; they were tuned against the
passive enemy and the old Hard on the ten maps of the tournament.

**Typical combat distances (prompt 067).** The AI's fighting distances are
shares of the weapon ranges it reads from the unit types (90 %, 85 %, 60 %
of the range, 1.5 × the own range before anything was seen) and of the
sight ranges, so they followed the shorter ranges without a change in
`crates/ai`: armor that fought from 225–340 m now fights from 105–160 m
(75 mm guns reach 175 m instead of 250–375 m). The fixed distances (staging
70 m outside the front's reach, fronts of 160 m, danger within 120 m,
scouts turning back 200 m) are map distances, not weapon ranges, and were
kept; the battle tournament of [BALANCE.md](BALANCE.md) was measured with
them. The numbers quoted below from prompts 024–051 are from before
prompt 067 (Panzer IV 375 m, T-34 250 m).

**Vehicle speed and ranges after a reference video (prompt 097).** Ground
vehicles drive their real speed (half of before), direct fire and sight
are compressed 1/8 instead of 1/4 ([SCALE.md](SCALE.md)). The shares of
the ranges follow by themselves; what did not:

- **Closing in keeps the group's places.** `close_in` sent the armor into
  a line formation; a line of eight tanks is about 85 m wide at full size,
  and at 87.5 m gun range the outer tanks drove across the front for
  twice as long (in real distance) as before, under fire. Normal and Hard
  then lost 40 % of their attacks on a passive army of Panzer IV with
  T-34s (60 games on `test_small`; before 4 % and 15 %). Now every tank
  drives the same way forward (`MoveTo` per tank): Hard and Normal win
  100 % against Passive again.
- **Stalled fights.** Wrecks are full size and block the line of fire;
  at the short ranges they often stand between the last tanks of both
  sides, which then fire into the wrecks for minutes. A fight in which
  neither the enemies in sight nor the own army lose hit points for
  `STALL_TICKS` (160 ticks, longer than the slowest reload) makes the
  commander's armor step 20 m to the side (`sidestep`, alternating). The
  group logic's patience move (Easy) goes round the same way every time
  instead of alternating sides (which swung back behind the same wrecks),
  and its flank point lies at least 30 m (was 60 m) from the enemy.
- **Halved with the ranges:** `OVERRUN_M` 60 → 30 m (inside the 50 m of the
  vehicles' machine guns: tanks stopped at 60 m beside the last enemy squad
  and could not reach it), `STAGE_MARGIN_M` 70 → 35, `WITHDRAW_M` 150 → 75,
  `CREEP_M` 60 → 30, `FRONT_LINK_M` 160 → 80, `LOSS_RADIUS_M` 120 → 60,
  scouts turn back at 175 m (half their sight; was 350 m), passengers get
  off 90 m short of the enemy (was 180 m, beyond every gun then and now).
- **Strike evasion:** supply and transport no longer send a unit back into
  the area of an enemy heavy strike while it leaves it (the slower trucks
  made this visible).

**Scouting** (`scout.rs`): reconnaissance vehicles (catalog category
`recon_vehicle`) are their own role. They drive to the 200 m cell the
player saw longest ago (nearer to the enemy's home and to the scout first,
no cell with known danger) and turn back 200 m once an enemy is within
350 m. Base matches build one whenever none is left (every sixth vehicle
at most). Air reconnaissance (prompt 033) stays as it was.

**Counter-production** (`economy.rs`): from the enemies seen, mostly armor
(at least half the value): rifle squads become AT squads and every other
medium tank a tank destroyer; mostly infantry (at most 30 % armor): AT
squads become MG teams, tank destroyers medium tanks, every third rifle
squad a mortar team. Flak after enemy aircraft as before. When the next
unit of the mix waits 30 s for one resource (ammunition ran dry while
manpower piled up), the commander builds the first affordable unit of
rifle squad / MG / AT squad (vehicles: medium tank / tank destroyer /
reconnaissance car) meanwhile.

**Supply:** waves take the free supply points near the own base first (as
before); the second depot and the bunker are built from 100 m in front of
the headquarters towards the map center (`PlayerView::forward_sites`, the
placement check of the simulation), i.e. towards the front. From the fourth
vehicle on, a supply truck is built whenever none is left; the transport
logic carries infantry with it and it refills units within 40 m near the
front [provisional: a forward depot on wheels; depots far forward are not
possible, buildings need an own building within 60–120 m]. With no enemy
armor near, the commander's armor shoots enemy trucks and halftracks first
(raids on the enemy's supply). Protecting own trucks beyond keeping them
behind the army is open.

**All-in:** in base matches the army stops waiting for waves once its
armed units are worth twice every enemy unit known.

**Other systems:** formations and attack-move (046) for every move, the
artillery's smoke screen also when an assault begins (032), air support
(033), transport (034), engineers (035), teams through shared vision (037),
the heavy strike (054) and bridges (055) as before; fire and movement of
squads (047) and wounds (049) are the simulation's.

**Surrender** (`surrender.rs`, Easy, Normal, Hard; not `HardOld`): after a
minute of a hopeless situation the AI sends `Command::Surrender`. Hopeless
[provisional]: no completed barracks or vehicle works (or production but
no headquarters), and either none of its armed units with ammunition can
hurt any enemy unit it knows to be alive (rifle squads against tanks), or
its armed units are worth less than 15 % (without headquarters 10 %) of
the known enemies. Reason: a lost match should end instead of running out
the clock, but never because of units the AI could not see; 15 % is about
one tank against seven.

Tests: `crates/ai/tests/commander.rs` (Hard surrenders when its rifles see
only tanks, the old Hard does not; Hard attacks a passive tank platoon from
the flank, not along the direct line).

## Base building (prompt 023)

In matches with buildings ([GAME_DESIGN.md](GAME_DESIGN.md)) the AI also plays
the economy (`crates/ai/src/economy.rs`), with the same commands as a human:

- `PlayerView` adds the account, the own structures with their queues, the
  supply points (public) and, for every structure type the player can build
  now, the first free spot around its headquarters (`Sim::find_site`, the
  placement check of the simulation). The check sees units the player does
  not see; a construction site cannot go where one stands, which a human
  learns from the red preview as well.
- **Build order:** barracks, depot, vehicle works, depot, MG bunker of the
  faction (the AT gun position of Hard went with prompt 034). One step at a
  time; the price of the
  missing step is kept in reserve before anything is produced, otherwise
  infantry eats the manpower and the vehicle works is never built.
- **Production:** every think, completed barracks and vehicle works get an
  order while their queue is shorter than 1 (Hard 2), from a mix per
  difficulty (indices into the faction's list in `data/economy.toml`:
  Normal infantry rifle, MG, rifle, AT and vehicles medium, medium, tank
  destroyer, light (de/us: the halftrack), AT gun (prompt 034); Hard more
  AT and heavy tanks; Easy cheaper units). The AI
  saves up for the next unit of the mix instead of skipping it. Rally points
  are set once to a point 45 m in front of the headquarters.
- **Waves:** with a base, a group with nothing in sight goes to the nearest
  supply point it does not hold (if that is nearer to its base than to the
  enemy's), else to the rally point, until it has the wave size (Easy 8,
  Normal 6, Hard 5); then it attacks as before until it shrinks below half.
- **Targets:** buildings are attacked last: armor fights armor, then other
  units, then buildings; infantry groups with a weapon of 20 mm or more (AT
  squads) also take on armor and buildings once no enemy infantry is near.
  With only buildings near, the headquarters, barracks and vehicle works
  come first (decision 6 of prompt 045: a player without them is
  defeated; `[defeat] base_buildings`).
- The enemy's home is the enemy's first building if the scenario places one.

`just ai-tournament --mode base` plays the base-building skirmish. Results
(10 games per pairing, at most 24 000 ticks = 20 min, test_small, seeds
1–10, Apple M1 Max, release, 16 s together; prompt 034: halftracks carry
infantry, Normal builds an AT gun, Hard no gun position; before in
brackets, measured with the code of prompt 038):

| Pairing (A vs B) | A wins | B wins | timeouts | mean decided |
|---|---|---|---|---|
| hard vs passive | 100 % (100) | 0 % | 0 | 218 s |
| normal vs passive | 100 % (100) | 0 % | 0 | 215 s |
| easy vs passive | 100 % (100) | 0 % | 0 | 216 s |
| hard vs normal | 30 % (10) | 10 % (10) | 6 (8) | 614 s |
| hard vs easy | 60 % (20) | 0 % (10) | 4 (7) | 591 s |
| normal vs easy | 0 % (50) | 20 % (20) | 8 (3) | 733 s |

Normal against Easy got worse: both lose their halftrack to transport duty
(Easy builds halftracks too) and Normal spends on an AT gun; with 10 games
and many timeouts the numbers are noisy. [provisional]

Against the passive enemy every level builds, produces and razes the base.
On `test_small` the bases stand only about 180 m apart (the free ground of
the start meadow; `start_distance_pct` finds no clear spot farther out), so
both bases are in sight and range of each other, armies meet in the middle
and replace their losses, and many games between two AIs end undecided:
after the first base falls the remaining units and fortifications are not
hunted down. Tuning the end game (attacking with everything at the unit
limit, hunting the last units) and measuring on `test_large` (bases 0.9 and
1.4 km from the center) are open. Thinking costs about 5–20 µs per tick on
average, at most a few milliseconds (the free-spot search of the view).

## Teams (prompt 037)

[TEAMS.md](TEAMS.md) has the rules. For the AI:

- `PlayerView::allies` holds the allied units (always visible),
  `PlayerView::enemies` only enemies; `enemy_players` lists the enemy
  players and whether they are defeated.
- Every enemy has a home (its first building, else its map start, else the
  centroid of its spawns). The AI heads for the nearest home of an
  undefeated enemy that it has not searched yet, then the next.
- Helping allies is kept simple: with shared vision the enemies an ally
  fights are sightings of the AI too, so its groups advance there.
  Barrages keep their safety distance from allied units as well.
- End game of base matches: with 85 % of the unit limit (68 units) the AI
  attacks without waiting for waves; with nothing left to search it goes
  for the supply points enemies hold before random points.

`just ai-tournament --teams 2v2` (map `twin_meadow`) or `--teams 3v3`
(`test_large`): A plays every slot of one team, B the other's; A plays
team 0 (players 0, 2, …) in even games, team 1 in odd ones. Since prompt
143 also `4v4` to `6v6` (`test_huge`) and more than two teams (`4x3`,
`3x4`, see [Twelve players](#twelve-players-prompt-143)). Results
(seeds 1–20 or 1–10, Apple M1 Max, release):

| Pairing (A vs B) | Mode, factions | Games | A wins | B wins | timeouts |
|---|---|---|---|---|---|
| hard vs passive | 2v2 battle, de vs su (scenario) | 20 | 40 % | 50 % | 2 |
| normal vs passive | 2v2 battle, de vs su | 20 | 30 % | 55 % | 3 |
| hard vs normal | 2v2 battle, de vs su | 20 | 30 % | 40 % | 6 |
| hard vs passive | 2v2 battle, su vs su | 20 | 5 % | 40 % | 11 |
| hard vs passive | 3v3 battle, de vs su, `test_large` | 10 | 50 % | 50 % | 0 |
| normal vs passive | 2v2 base, 24 000 ticks | 10 | 100 % | 0 % | 0 |
| hard vs normal | 2v2 base, 24 000 ticks | 10 | 40 % | 0 % | 6 |

**Reading the numbers.** In base matches the AIs play the teams as
intended (every one builds, the passive team falls every time). In the
battle mode the side decides, not the level: the attacking AI loses
against armies that stand and fire, and many games end with a few units
that are never found. The same happens without teams on `twin_meadow`
(1 vs 1, hard vs passive, su vs su: 50 % wins, 45 % timeouts, before and
after this prompt): the battle AI was tuned on `test_small`, where the
armies start inside each other's range. Tuning the approach (stopping at
the own range, moving as one front with the ally) and the hunt for the
last units is open.

## Transport (prompt 034)

`crates/ai/src/transport.rs`. Trucks and halftracks are the role
`Transport`, towed guns the role `Gun` (both not commanded as groups;
squads aboard or on their way to a carrier are left out of the infantry
group):

- An empty carrier first fetches a towed gun that stands more than 150 m
  from its place (`Tow`, if the carrier is strong enough), else takes the
  idle squads within 120 m that are more than 200 m from the objective
  (`Embark`, as many as its seats hold).
- A loaded carrier leaves once nobody is still walking up to it (with a
  base: once the infantry or armor wave has left), drives to 180 m short of
  the objective (the visible enemies' center, else the freshest sighting,
  else the enemy start) and unloads there (`Disembark`), or at once when an
  enemy comes within 180 m.
- A tractor with a gun drives to the guns' place (the base's gathering
  point, else 60 m behind the army towards home) and unlimbers there; the
  gun then fires at will.
- Boarding and towing jobs are given up after 600 ticks.

Tank riders are not used by the AI (players only). Test:
`ai_rides_trucks_and_tows_guns` (`crates/ai/tests/ai.rs`).

Prompt 110: the guns of one place stand side by side, 20 m apart across the
direction of the enemy home (by unit id), and once set up each turns to a
facing whose aim point lies 100 m ahead and twice its side offset off the
center line (`FormationMove` on the spot with a facing): the outer guns look
outwards, so the arcs cover each other's flanks. Not for `HardOld`.

## Fire from the flank (prompt 110)

`crates/ai/src/flank.rs`, Easy, Normal and Hard (not `HardOld`). The
simulation turns every standing vehicle and gun towards hits on its own
(`[flank]` in `data/tactics.toml`, GAME_DESIGN.md "Fire from the flank");
the view gives the AI the hull direction and the remembered direction of
fire of its own units (`OwnUnit::facing`, `OwnUnit::alert`). The AI only
decides when a position is lost:

- Who: own guns and armored vehicles (roles `Gun`, `Armor`) that stand
  (no move target), tow nothing and lost hit points since the last think,
  with fire remembered from more than 60° off the hull front.
- When: they cannot answer (no enemy seen within their range within 45° of
  that direction) or are below 40 % of their hit points.
- What: a vehicle with smoke rounds lays two smoke salvos 40 m towards the
  fire (within its ranges); other armor backs off 40 m away from the fire
  (`MoveTo`) and its group leaves it alone for 20 s; a gun is towed 40 m
  back by the nearest free tractor within 250 m that can pull it, and set
  up there facing the fire (the transport keeps the new place until the gun
  is unlimbered). A gun without a tractor stays and keeps turning (the
  simulation has no crew that leaves its gun for cover).
- At most once per minute per unit, so the AI does not regroup at every
  shot.

Tests: `crates/ai/src/flank.rs` (a tank hit from the side by an unseen
enemy backs off, not again within the cooldown; fire from the front or from
a seen enemy changes nothing; a flanked gun is towed away by a nearby
truck, without one it stays). Test scenario with numbers: BALANCE.md
"Fire from the flank (prompt 110)".

## Stances and positions (prompt 178)

`crates/ai/src/posture.rs`. The simulation's automatic stance (prompt 047)
already kneels squads that stand, fight or are fired at while moving, lays
them down when pinned or in a close fight and lets their fire teams bound;
the AI keeps attacking squads on it. A first rule that ordered a fixed
kneel whenever an enemy came within twice the range switched the bounds off
and stalled attacks (village scenario below, Hard: 30 of 108 defenders
killed before, none with the rule), so it was dropped.

The AI adds, on Normal and Hard: a squad that stands without an order within
80 m of an own supply point or building (it defends) and sees an enemy
within twice its range occupies the nearest enterable building within 30 m
(`Garrison`, at most once a minute); without one it kneels, or lies down
when its suppression is 30 or more; it returns to the automatic stance 10 s
after the last enemy. A stance holds at least 5 s. The view gives the
squads' stance, building and suppression (`OwnUnit::stance`, `garrison`,
`suppression`); the buildings come from the map (public).

Checked, already in place: carriers unload 90 m short of seen enemies
(`transport.rs`), unarmed units stay at home, and since prompt 176 unarmed
vehicles drive out of fire by themselves. Defenders do not leave a point
for a single enemy out of range only as far as the group logic keeps them
(no separate rule yet).

**Infantry retreat (prompt 234, `posture.rs`):** on Normal and Hard (not
`HardOld`), squads farther than 80 m from home are rescued via
`Command::Retreat` when heavily depleted (`<= 35 %` HP, veterans `<= 45 %`)
under threat (enemy within 120 m or suppressed `>= 30`), or when pinned and
isolated (fewer than 2 healthy friendlies within 60 m, below `65 %` HP or
veteran). Retreating squads are skipped by group orders until they arrive.
[provisional]

Scenarios (`crates/ai/tests/posture.rs`): two AI rifle squads attack the
village of `test_small` held by three passive squads (4 seeds each):
defenders killed Easy 0, Normal 9, Hard 30 of 108 before and after (the
attack is unchanged). In a base match against Hard, the Normal AI gives
21 house and stance orders, Easy none. Tournament: battle mode unchanged;
base mode between two AIs now all 10-game series end in timeouts (before:
1 of 10 and 2 of 10 decided): defenders in houses hold longer. The AI's
think time per tick is unchanged (about 10 µs).

## Fire discipline (prompt 176)

Every AI (also `HardOld`) sets its towed anti-tank guns (category `gun_at`)
to "vehicles only" (`Command::SetFireLimits`) when it sees one without
that limit, also guns produced later: they do not give their position away
to infantry. Direct-fire support vehicles return fire only (prompt 195,
"Support from the second line"). The other units keep firing at will;
close range is not used by the AI yet (finding for prompt 178: defenders in
woods could wait with "close range only").

## Target choice (prompt 188)

The AI does not pick its units' targets: the simulation's score
(ARCHITECTURE.md "Combat") does it for every player alike. With it the
tournament shifted little (BALANCE.md "Target choice by score").

## Support from the second line (prompt 195)

`crates/ai/src/support.rs`, every level but `HardOld`. Support vehicles
are a property of the unit's kind, not of one id (`TypeInfo::support`): an
assault gun whose main gun has at least 100 mm (Sturmtiger, Sturmpanzer IV,
StuIG 33B, SU-122, M4A3 (105)) and an indirect-fire vehicle that the level
does not lead as artillery (Wespe, Priest, Calliope on Easy and Normal).
They leave the armor group (the commander's lead role and strength ignore
them) and get, per vehicle and think, ordinary `MoveTo`, `Attack` and
`SetFireMode` commands:

- **Escort:** at least 2 effective own armor or infantry units within
  80 m (a squad and a tank, or two squads). Without them it drives back to
  the gathering point (base) or the own start and waits there.
- **Second line:** its distance to the objective (nearest enemy in sight,
  else the nearest remembered one, else for 60 s the last of these, else
  the escorts' move goals, else the enemy home) stays at least 12 m more
  than the foremost escort's; farther forward it backs off, more than 40 m
  behind it moves up. For a shot it may come up to 5 m behind the lead.
- **Targets:** direct-fire support vehicles fire only in return
  (`ReturnFire`; the simulation's score of prompt 188 picks among those
  that fire at it) and get `Attack` orders only on targets within 95 % of
  their range from where they stand: buildings and fortifications, towed
  guns, squads within 15 m of a house, groups of 3 enemies within 25 m;
  never lone squads, trucks, halftracks or scout cars. A worthy target out
  of range is approached to 90 % of the range if that stays behind the
  lead. Indirect support keeps firing at will (`indirect_min_soldiers`).
- **Reload:** after a shot (ammunition went down) it backs off 15 m more
  until the main gun is loaded (Sturmtiger 600 ticks).

[provisional] all distances. They are game meters: the Sturmtiger's 38 cm
reaches 62.5 m in the game (`range_typical_m` 500 m × 1/8), shorter than a
Panzer IV's 87.5 m, so the prompt's 80–150 m (real) would put it out of
range. From the second line it therefore fires mostly when the escorts
close in (infantry in the village); against an anti-tank gun that the
tanks fight from 65 m it does not reach.

Measured (`crates/ai/tests/support.rs`, two Panzer IV, two rifle squads
and a Sturmtiger starting in front of them against two rifle squads beside
houses, an MG team and a ZiS-3 in the `test_small` village, Normal and
Hard, two seeds each): after its first decisions the Sturmtiger is never
nearer the defenders than the foremost escort while they are in contact;
it fires one to three rounds per game (ammunition 100 → 78–92 %) and
backs off to reload. With only the two squads as escorts they fall in 3 of
4 games and the Sturmtiger drives back 80–90 m within 20–25 s, to its
start (escorts in fog of war are compared with every defender, also
unseen ones, so the table can show it a few meters nearer a hidden MG
team than its escort). Tournament: the battle and base matrices
(6 000 ticks) are unchanged to the hash (no support vehicle is built that
early); base matches de vs us over 24 000 ticks, 20 games: hard vs normal
55/35 % (2 timeouts) → 60/35 % (1), hard and normal vs passive 100 % as
before; think time unchanged (51–52 µs per tick).

## Supply and repair (prompt 036)

`crates/ai/src/supply.rs`, all difficulties. The view carries every own
unit's stocks (`OwnUnit::stock`) and the own and allied suppliers and
repairers (`PlayerView::sources`).

- Armor, infantry, artillery and transports with ammunition or fuel at or
  below the low marks of `data/logistics.toml` (25 % / 20 %), and mobile
  vehicles at or below half their hit points, drive to the nearest source
  that serves them (half way into its radius). Their group leaves them
  alone until they are back at 90 % (or the trip is given up after three
  minutes, or the unit is stranded); the order is repeated every 400 ticks
  while the unit stands outside the radius.
- Immobilized or dry units are not moved; trucks are not sent to them
  (open).
- Completed buildings below 70 % of their hit points are ordered repaired
  when every resource is at least 200 (production first). The AI never
  sells.

Test: `ai_sends_empty_units_to_resupply` (`crates/ai/tests/ai.rs`).

## Experience (prompt 050)

`OwnUnit::rank` carries the rank of every own unit. Normal and Hard pull a
damaged unit of rank veteran or better (index 2 of `data/experience.toml`)
back out of the fight earlier than others (Normal below 40 %, Hard below
50 % of its hit points; for squads the hit points are the living
soldiers), once per fight, while healthier units of the group stay;
recruits are pulled back as before (Hard below 30 %, Normal never). Test:
`normal_pulls_back_hurt_veterans` (`crates/ai/tests/ai.rs`). [provisional]

## Bailed-out crews (prompt 049)

Crews that bailed out of destroyed vehicles (catalog `inf_crew`) are no
target and no objective for the AI (`TypeInfo::crew`: left out of the
enemies of a group and of the memory of sightings), and its own crews have
the role `Unarmed` and walk back home. Without that, tanks spent minutes
firing at prone crews in the AI tests while the real enemy waited. The
simulation itself lets crews withdraw 150 m from the fight: crews left
between the lines caught the rounds meant for the tanks behind them
(Easy against Passive won only 65 % of 40 games instead of 92 %; with the
withdrawal 97 %).
Crews do not count for elimination either. [provisional]

## Engineers (prompt 035)

`crates/ai/src/engineers.rs`, Normal and Hard only. Engineer squads have
their own role (not part of the infantry group). With a base the AI
produces one engineer squad once its vehicle works stand (earlier it
starved the build order of Hard). Chokepoints come from the public map when
the AI starts: the own end of every intact bridge on the own half (16 m
beyond the deck, nearest to the line between both homes first), then the
points at 30 % and 40 % of the way to the enemy. The engineers lay one
anti-tank section at the next chokepoint whenever they have no site under
way, at most two per match. Hostile mines the player knows
(`PlayerView::mines`) within 150 m of the army or the home are cleared
first. Units avoid known hostile fields by themselves (path search). Test:
`crates/ai/tests/ai.rs::ai_lays_mines_that_the_enemy_does_not_see`.
[provisional]

Positions (prompt 052): once its mines are laid (or while it has no
ammunition for them) the AI defends its chokepoints: at the next one it
digs a 16 m zigzag trench across the way to the enemy 20 m behind the
point, then 24 m of wire 12 m in front of the trench, an MG nest and a
camouflage net, one step whenever no site is under way and it can pay six
pieces; at most two positions per match. Test:
`ai_digs_a_position_after_its_mines`. [provisional]

## Bridge-laying tanks (prompt 055)

`crates/ai/src/bridgelayer.rs`, Normal and Hard only. When the AI starts it
looks for deep water on the line from its home to the enemy (public map):
the first river there and points along it (every 40 m, up to 200 m to both
sides). While no bridge of the map stands within 150 m of the crossing
(`PlayerView::bridges_intact`), it builds one bridge-laying tank of its
faction in the vehicle works (at most two per match; the US has none) and
sends it `LayBridge` at these points in turn until one leads to a laid
bridge (`PlayerView::layers`). The army uses the bridge through the path
search. The tank has no weapon (role `Unarmed`) and stays out of the attack
waves. The AI does not call paratroopers. Test:
`crates/ai/tests/bridgelayer.rs`. [provisional]

## Tunnels (prompt 148)

The AI uses open tunnels automatically through the simulation's pathfinding (and
routes oversized vehicles or units facing collapsed portals over alternate pass
roads), and engages enemies visible down a bore or portal mouth.
Demolishing and clearing tunnel portals by AI engineers is not implemented yet
(open point).

## Difficulties

| | Passive | Easy | Normal | Hard |
|---|---|---|---|---|
| Orders | none (units only fire at will) | yes | yes | yes |
| Reaction (thinks every) | – | 80 ticks (4 s) | 20 ticks (1 s) | 10 ticks (0.5 s) |
| Common target | – | nearest | nearest | weakest in range |
| Gathers stragglers | – | no | yes | yes |
| Pulls back damaged units | – | no | no | below 30 % |
| Pulls back veterans (prompt 050) | – | no | below 40 % | below 50 % |
| Patience before flanking | – | 1600 ticks | 800 ticks | 800 ticks |
| Artillery (prompt 032) | – | with the group | rocket launchers only (prompt 062) | own role: barrages, smoke |
| Commander (prompt 051) | – | no | yes, axes 0/±45° | yes, axes 0/±30/±60/±90° |
| Withdraws below (share of the front) | – | – | 40 % | 60 % |
| Surrenders when hopeless | no | yes | yes | yes (`HardOld`: no) |
| Squads defending own points take houses, kneel, lie down (prompt 178) | – | no | yes | yes |

`Passive` is the baseline of the tournament and the enemy of the matches
before prompt 024; the self-test's first two matches use it.

## Artillery (prompt 032)

Units with an indirect weapon (mortar teams, self-propelled guns) are their
own role for Hard (`crates/ai/src/artillery.rs`); the other difficulties
command them with their infantry or armor group, and the simulation turns
their attack orders into indirect fire.

- With no enemy in sight the artillery stays 80 m behind the army (towards
  home), or at the gathering point of the base.
- When enemies come into sight after a quiet spell, smoke-capable units fire
  two salvos of smoke 40 m in front of the enemy towards the army (at most
  every 800 ticks).
- Every 200 ticks the units in range fire a barrage (3 salvos, 15 m) on the
  largest visible enemy group (most enemies within 25 m of one).
- Hard builds a mortar team in its infantry mix. Not the self-propelled gun:
  with it in the vehicle mix, saving up for it starved the tank production
  and Hard lost 4 of 8 base matches against Normal (before: 8 timeouts).
- Rocket launchers (prompt 062) are artillery on Normal too. Their barrage
  is one salvo of all tubes, and its target keeps 120 m (instead of 60 m)
  from own and allied troops: the rockets scatter ±55 m at the longest
  range. Normal and Hard build a rocket launcher and an assault howitzer
  (Sturmpanzer IV, M4A3 (105); the Soviet list has none, so the IS-2) once
  per two rounds of their vehicle mix: the mix entries `ROCKETS` and
  `ASSAULT_HOWITZER` find them by catalog category wherever they stand in
  the list (`crates/ai/src/economy.rs`). [provisional]

## Air support (prompt 033)

Normal and Hard call aircraft with `Command::CallAir`
(`crates/ai/src/air.rs`); the view carries the player's air options
(`Sim::air_options`: price, cooldown, why blocked) and the number of enemy
aircraft in sight.

- At most one call every 400 ticks. Target: the largest visible enemy group
  (as for the artillery), with no own unit within 150 m (the aircraft need
  10–30 s to arrive, and bombs and strafing hurt friends too). Five or more
  units: bombers, else ground attack, else fighters, whichever is ready.
  Fewer than three units: no attack.
- After 1200 ticks (60 s) without any enemy in sight: a reconnaissance
  flight on the newest remembered enemy position (else the enemy's start).
- In base matches a call needs twice its price in the account, so the
  economy keeps its resources.
- Once enemy aircraft appeared, the AI builds the faction's light flak in its
  base (one, needs barracks).
- Easy and Passive never call aircraft.

## Heavy strike (prompt 054)

Normal and Hard use the rocket strike of `data/strike.toml`
(`crates/ai/src/strike.rs`); the view carries the player's strike option
(`Sim::strike_option`) and every called strike (`Sim::strikes`, public).

- In base matches the battery position is placed once the vehicle works
  stand and the strike unlocks within 120 s.
- A call needs twice its price in the account. Target: the largest visible
  enemy group of four or more (as for the artillery), else a visible enemy
  building, else the enemy's base; never within the strike radius + 60 m of
  own or allied units.
- Against an enemy strike, own units within its radius + 40 m move out of
  the marked area (busy for the warning time + 30 s: the groups leave them
  alone); the Hard AI also sends its four nearest tanks against the
  revealed battery position.
- Easy and Passive never use it. On `test_small` AI matches are usually
  decided before the unlock (about 8 minutes), so the tournament rarely sees
  a strike. [provisional]

## Game and menu

- Single-player setup: **Opponent** Passive / Easy / Normal (default) / Hard
  (`menu/match_setup.gd` `OPPONENTS`). `main.gd` sets
  `SimHost.ai_opponent` before `start_match`; direct starts take
  `--ai=<level>` (`just run --skip-menu --ai=hard`), default none.
- `SimHost.ai_status()`: difficulty, number of AI players, decisions so far.
- The AI uses the match seed for its random choices, so a single-player match
  with the same seed and the same own orders plays the same.

## Tournament

```bash
just ai-tournament                                  # every difficulty against every lower one, 40 games each
just ai-tournament --a hard --b normal --games 100  # one pairing
just ai-tournament --factions su,su --verbose       # mirror match, every game printed
```

Prompt 051: `--a hard-old` plays the Hard before the commander;
`--verbose` also lists the living units of every timeout (why a game did
not end); `--trace N` (with `--games 1`) prints every N ticks the living
units, the commander's plan and every player's account and buildings.

Which maps need a tournament: those tagged `multiplayer` (prompt 247,
[MAPS.md](MAPS.md#map-tags-prompt-247)), with a west/east (or north/south)
evaluation of the sides; for `mission`, `demo`, `learning` and `test` maps
it is optional.

`cli ai-tournament` plays the demo scenario (eight tanks per side, 60 m apart since prompt 097)
on `test_small` (`--map` for others). Game *i* uses seed *seed + i*; A plays
player 0 in even games and player 1 in odd ones, so with the scenario's
factions each AI plays both Germany and the Soviet Union. A game not decided
after 6000 ticks (5 min) is a timeout. Games run on all cores; every game is its
own deterministic simulation, so the **result hash** over all games is the same
for any number of threads and on every run (checked: `--jobs 1` and parallel
give `0xc9539c0a6296c902` for the default matrix, measured with prompt 110).

Results (40 games per pairing, seeds 1–40, Apple M1 Max, release; all
pairings of all four faction settings take about 3 s together):

| Pairing (A vs B) | de vs su (scenario) | de vs de | su vs su | us vs us |
|---|---|---|---|---|
| hard vs passive | 100 % | 100 % | 100 % | 100 % |
| normal vs passive | 100 % | 100 % | 100 % | 100 % |
| easy vs passive | 100 % | 100 % | 100 % | 100 % |
| hard vs normal | 50 % | 60 % | 57 % | 62 % |
| hard vs easy | 90 % | 95 % | 72 % | 62 % |
| normal vs easy | 50 % | 97 % | 50 % | 67 % |

(Win rate of A; no draws, no timeouts.) Matches against the passive enemy last
14–16 s (Easy 38 s) with 6–8 of 8 tanks left. The AI needs about 1 µs per
tick on average; a think costs at most a few milliseconds (path-free, but
cloning the snapshot).

**Reading the numbers.** With the scenario's factions, pairings of near-equal
AIs end 50 %: the Panzer IV side wins (range 375 m against 250 m, 130 mm
penetration against 109 mm), whoever plays it. The mirror matches show the
order Hard ≥ Normal ≥ Easy; on a 120 m start distance the fight starts at
once, so reaction time and target choice decide little. Larger maps with
starts far apart (meeting engagements) should separate the levels more.

**Measured and rejected:**

- *Flanking early* (patience 200–300 ticks): lost up to 18 % of the games
  against the passive enemy (driving sideways under fire, flanks exposed).
- *Backing off to the own range* when it exceeds the enemy's (Panzer IV against
  T-34): the tanks turn round and show their rear armor; Hard won 4 of 60
  instead of 30 of 60 against Normal.
- *Splitting fire* (two or three attackers per target to avoid overkill):
  clearly worse than one common target (5–9 of 60 against Normal).
- *Every unit at its own nearest enemy* (old Easy): lost every game as the
  Soviet side against the passive Germans.

### Results of the commander (prompt 051)

Measured on the merged code of prompts 043/049 (Apple M1 Max, release, all
cores; the machine was shared with other builds, so the times are upper
bounds). Battle mode: the demo armies (eight tanks and two rifle squads,
de vs su) on the map's starts, 20 games, a game not decided after 12 000
ticks (10 min) is a timeout (`--max-ticks 12000`; on 1–2 km maps the
approach alone takes minutes). "Old" is `hard-old`, the Hard of prompts
024–055 on the same code. Win rate of A / of B / timeouts:

| Map | hard vs passive | old hard vs passive |
|---|---|---|
| test_small | 100 / 0 / 0 | 100 / 0 / 0 |
| skirmish | 75 / 0 / 5 | 55 / 0 / 9 |
| twin_meadow | 45 / 55 / 0 | 60 / 30 / 2 |
| test_large | 100 / 0 / 0 | 100 / 0 / 0 |
| mountain_pass | 80 / 0 / 4 | 40 / 0 / 12 |
| winter_village | 85 / 5 / 2 | 25 / 0 / 15 |
| farms | 75 / 0 / 5 | 15 / 0 / 17 |
| river_land | 45 / 25 / 6 | 50 / 0 / 10 |
| town_small | 35 / 40 / 5 | 35 / 0 / 13 |
| desert_village | 40 / 10 / 10 | 20 / 0 / 16 |

Normal / Easy vs passive (battle): test_small 100/0/0 and 100/0/0,
skirmish 50/50/0 and 25/60/3, farms 0/40/12 and 15/60/5, river_land
60/10/6 and 45/50/1. "B wins" against the passive enemy are surrenders:
the AI's armor is gone and its rifle squads face tanks they cannot hurt.

Hard against the old Hard (battle, 20 games; scenario factions de vs su,
A plays both sides): test_small 40 / 60 / 0, skirmish 40 / 50 / 2,
twin_meadow 50 / 50 / 0, test_large 50 / 50 / 0, mountain_pass
20 / 45 / 7, winter_village 55 / 30 / 3, farms 55 / 40 / 1, river_land
35 / 50 / 3, town_small 35 / 25 / 8, desert_village 10 / 65 / 5. Mirror
matches: skirmish su,su 25 / 65 / 2 and de,de 10 / 50 / 8, farms su,su
40 / 55 / 1 and de,de 15 / 75 / 2, twin_meadow su,su 30 / 70 / 0 and
de,de 15 / 80 / 1.

Base mode (`--mode base`, 10 games, 24 000 ticks = 20 min; "before" =
the code of prompt 056 before this prompt):

| Pairing | test_small | skirmish | test_large |
|---|---|---|---|
| hard vs passive | 90 / 0 / 1 (before 100 / 0 / 0) | 100 / 0 / 0 (80 / 0 / 2) | 90 / 0 / 1 (0 / 0 / 10) |
| normal vs passive | 100 / 0 / 0 (100 / 0 / 0) | 100 / 0 / 0 (40 / 0 / 6) | 100 / 0 / 0 (0 / 0 / 10) |
| easy vs passive | 100 / 0 / 0 (100 / 0 / 0) | 100 / 0 / 0 (100 / 0 / 0) | 100 / 0 / 0 (100 / 0 / 0) |
| hard vs normal | 50 / 50 / 0 (60 / 10 / 3) | 0 / 0 / 10 (0 / 0 / 10) | – (0 / 0 / 10) |
| hard vs old hard | 40 / 60 / 0 | 0 / 0 / 10 | – |
| old hard vs normal | 50 / 40 / 1 | 0 / 0 / 10 | – |

(test_large normal and easy vs passive were measured before the merge of
prompts 043/049; "–": not measured again, every game of these pairings
ran out of time before.)

AI time per tick (both AIs, `--jobs 1`): battle (skirmish, hard vs passive, 4 games) 9 µs on average, at most 0.7 ms; base match (skirmish, hard vs normal, 20 minutes) 104 µs on average, at most 2.3 ms (the free-spot searches of the view and the scouting grid).

**Reading the numbers.**

- Against static defenses the commander wins clearly more often than the
  old Hard (farms 15 → 75 %, winter_village 25 → 85 %, mountain_pass
  40 → 80 %, skirmish 55 → 75 %) and base matches against the passive
  enemy on the 2.8 km map `test_large` are decided now (0 → 90–100 %).
  The target of 90 % against the passive enemy on every map is **not**
  reached: as the Soviet side (T-34, 250 m against the Panzer IV's 375 m)
  on small maps where no flank lies outside the enemy's reach
  (`twin_meadow`, starts 170 m apart; `town_small`, 600 m square;
  `river_land`) the passive Germans win the slugfest, and the AI then
  surrenders instead of running out the clock.
- Against the old Hard (an enemy that attacks) the commander is even at
  best, not better: the staged flank approach is caught on the move by an
  enemy that drives straight at it, most clearly in mirror matches.
  Measured and rejected: advancing straight until the first contact
  (mirror matches 45–55 % against the old Hard, but against the passive
  enemy farms 30 %, winter_village 15 %), a probe tank 300 m ahead of the
  army (worse against both), holding against any moving front (no
  effect). [provisional] The trade-off is the user's call: the current
  setting favors beating defenses.
- Base matches between two AIs on 1–2 km maps stay undecided within 20
  minutes (skirmish: all pairings 10 timeouts of 10, before and after):
  ammunition is the bottleneck of both economies (resupply costs it),
  armies rebuild faster than they die, and the old Hard never gives up.
  The commander builds substitutes when one resource is short, attacks with
  everything when twice as strong and surrenders when crushed, which
  decides some games on `test_small`, but the economy balance (prompt 045)
  decides the rest.

### The large city (prompt 079)

`city_large` (3 km, starts 2.26 km apart, a block quarter between them)
needed no AI change. Battle mode, 20 games each, `--max-ticks 18000`
(15 min), win rate A / B / timeouts: hard vs normal 60 / 20 / 4, hard vs
easy 50 / 50 / 0, hard vs passive 5 / 50 / 9, normal vs passive
5 / 35 / 12. Base mode (6 games, 30 000 ticks = 25 min): hard vs passive
100 / 0 / 0 (about 11 minutes each), hard vs normal 0 / 0 / 6 (as on
`skirmish`). The armies take the main streets through the city (the three
routes and the square) and meet in the block quarter and the suburb; the
traces show tanks fighting on the square, on the avenues and at the
suburb rings. Every timeout ends with tanks out of fuel or immobile
against rifle squads that cannot hurt them (both armies drive more than
2 km); no unit stood stuck. Before the suburb streets were widened from
8 to 12 m, three tanks stayed 12 minutes between wrecks in one of them
(prompt 079, decision 4). Against the passive enemy the attacker loses
the slugfest at the enemy start, as on `town_small` and `river_land`.

### The harbor city (prompt 081)

`harbor_city` (3.6 km × 2.4 km from real geodata, a third of the land
too steep for anyone, starts about 3 km apart at the ends of the coastal
strip) needed no AI change. Battle mode, `--max-ticks 18000` (15 min),
win rate A / B / timeouts (scenario factions, de west / su east): hard vs
normal 20 / 20 / 6 of 10, hard vs passive 40 / 0 / 6 of 10, normal vs
easy 50 / 10 / 4 of 10; 2v2 hard vs normal 50 / 0 / 3 of 6. Mirror
matches over 20 games (who wins by side): Germans on both sides west 5,
east 8, 7 timeouts; Soviets on both sides west 14, east 1, 5 timeouts.
Base mode (30 000 ticks): hard vs passive 4 of 4 (about 13 minutes each), hard vs normal 0 / 0 / 4 (as on `skirmish` and `city_large`). The armies
take the coast road and the streets of the town and meet around the
harbor and in the east town; the traces show no column waiting in front
of a slope.

How unreachable goals are handled today: a move order's goal in another
part of the path grid (on a slope too steep, on a plateau no road leads
to) is moved by the simulation to the nearest cell of the start's part
(`PathGrid`, components), so the units drive there and stop; the
commander's staging points only avoid water (`intel::Ground`). A ground
model from the path grid (grade and objects, largest connected part) was
tried: it did not change the stalemates on this map and moved results
on `skirmish`, so it was dropped [provisional]. What did hang on an
early version of the map was a tank at a house corner next to a street
(the house box closed the street's edge cell); buildings now keep a path
cell (4 m) off every road. Every timeout ends with tanks out of
ammunition or out of sight of each other (buildings, terrain) and rifle
squads that cannot hurt tanks; the infantry needs more than the 15
minutes to walk the 3 km between the starts.

### The brick quarter (prompt 112)

`brick_quarter` (3.2 km × 2.2 km from real geodata, closed street walls,
starts about 2.8 km apart at the north and south ends) needed no AI
change. Battle mode, `--max-ticks 18000` (15 min), 10 games each, sides
alternating, win rate A / B / timeouts: hard vs normal 10 / 50 / 4, hard
vs passive 50 / 10 / 4, normal vs easy 20 / 70 / 1. Base mode
(30 000 ticks): hard vs passive 4 of 4 (20–22 minutes each).
`just stuck-audit --map brick_quarter`: 55 group orders, 176 units, none
stuck.

The battle results are upside down: the side that attacks into the
streets loses. Easy and normal (and passive) hold their start while the
more active AI drives its small battle army through 2 km of street
walls, where it meets the defender one street at a time (games end
after 4–6 minutes with 2–9 units left). As on `town_small` and
`river_land` the attacker loses the slugfest at the enemy start; here it
happens against every lower level. Units do not hang in the narrow
streets (the stuck audit shows none); the timeouts were not traced one by
one.
Open: the AI should not attack into a dense town without infantry ahead
and enough superiority (prompt 198's escort may help); not changed
within prompt 112 [provisional].

### The coastal heights (prompt 113)

`coastal_heights` (6.0 km × 3.4 km from real geodata, grass ridges up to
334 m, the starts 5.3 km apart at the forts in the west and east; the
routes between them go over the ridge roads since the tunnels are
missing) needed no AI change. Battle mode, `--max-ticks 18000` (15 min),
10 games each, sides alternating, win rate A / B / timeouts: hard vs
normal 10 / 0 / 9, hard vs passive 0 / 0 / 10, normal vs easy 50 / 40 / 1.
Two hard vs passive games with 36 000 ticks (30 min) also timed out. Base
mode (30 000 ticks): hard vs passive 0 of 4, all timeouts with the
passive side down to 3 units. `just stuck-audit --map coastal_heights`:
50 group orders, 160 units, none stuck (no column hangs at the hairpins
of the ridge roads).

What the AI does on the heights (traces of the long games):

- It reaches the heights and crosses them: the armies get to the far
  side over the ridges (there is no other way); reconnaissance cars
  spread over ridges and valleys.
- The hard attacker stops short or burns out: in one game its eight
  tanks halted on the east ridge about 900 m before the passive start
  and stayed there; in the other its tanks drove into the defended start
  one group at a time and were lost, the crews left on foot. Passive
  defenders behind the fort wait; the games run into the timeout.
- In base mode the hard AI wins the field but does not finish: a few
  enemy units (squads at low strength, a tank crew on the beach below the
  west fort) stay alive next to its armored cars.
- Guns and mortars are not set up on the heights: mortars and rocket
  launchers stay at or near the own base (no towed gun showed up in the
  traces); the AI has no notion of gun positions or of observers
  (`height_*` markers are for the tools and tests only).

Open (not changed within prompt 113) [provisional]: the attacker should
push on from a held ridge or pull back instead of halting in sight of the
enemy; finishing off stragglers in awkward places (beach, cliff foot);
artillery positions on the heights with observers in front (prompt 113
section 8: observers and forward artillery spotting as a rule, if guns do
little on this map); longer `--max-ticks` for maps of this size.

### The dune coast (prompt 114)

`dune_coast` (4.6 km × 3.2 km from real geodata, dunes of 10–50 m along
the cliff and in the north, heath and the village in the middle, mud
flats along the east shore; starts 4.2 km apart at the south and north
ends) needed no AI change. Battle mode, `--max-ticks 18000` (15 min), 10
games each, sides alternating, win rate A / B / timeouts: hard vs normal
40 / 40 / 2, hard vs passive 0 / 30 / 7, normal vs easy 80 / 20 / 0. Base
mode (30 000 ticks): hard vs passive 0 of 4, all timeouts.
`just stuck-audit --map dune_coast`: 60 group orders, 192 units, all
arrived, none stuck (in the dunes, on the sand of the beach or in the mud
of the flats).

What the AI does here (one traced game hard vs passive):

- No sand traps and no endless detours: the attacking armor takes the
  main road along the island through the village (half way after about
  5 minutes, at the enemy start after about 7.5 minutes); the dunes are
  open enough that paths cross them where the road bends, and nothing
  waited in front of a steep lee side.
- The attacker loses the tank fight at the defended start, as on
  `brick_quarter` and `town_small`: its eight tanks arrive one after the
  other in sight of eight waiting tanks, the crews stay on foot near the
  start, the game runs into the timeout. That is why passive "wins"
  three of ten games and hard none.
- The short sight (dunes, village) does not change the AI's behaviour:
  it has no notion of ambush positions in dune valleys; infantry walks
  the 4 km too slowly to matter within 15 minutes.

Open (not changed within prompt 114) [provisional]: the attacker should
not drive into a defended start without superiority (the same point as
on `brick_quarter`); ambushes from dune valleys and anti-tank guns behind
crests as an AI tactic; longer `--max-ticks` for maps of this size.

### The archipelago (prompt 122)

`archipelago` (3.6 km × 2.4 km sketch map: eight islands around a ring
island with a lagoon, six long stone bridges and a short one, fords
between the islands of a side; team 0 on the west and south-west island,
team 1 on the north-east and south-east island) needed no AI change.
Battle mode, `--max-ticks 18000` (15 min), sides alternating, `--jobs 4`,
win rate A / B / timeouts. 1v1 (start 0 west island against start 1
north-east island, 2.8 km apart): hard vs normal 50 / 20 / 3, hard vs
passive 10 / 30 / 6, normal vs easy 60 / 30 / 1, normal vs normal
50 / 20 / 3 (10 games each). 2v2 (6 games): hard vs normal 33 / 33 / 2,
normal vs normal 50 / 33 / 1. `just stuck-audit --map archipelago`: 125
group orders, 400 units, 395 arrived; two trucks with towed guns gave up
at the east end of the north-west bridge (slope beside the ramp, one with
407 re-plans) [open, like the deck end of `river_crossing`].

What the AI does here: the armies meet on the ring island and at the
bridgeheads; the columns cross the long bridges (no unit stuck on a
deck in the tournament). Many games run out of time: the fights at the
bridges wear both armies down. Against the passive AI the attacker loses
more often than it wins: it has to cross two bridges and the ring into a
start that holds its whole army, and the defender fires first
[provisional: small series; a decision whether attacking AIs should wait
for more strength on bridge maps is left open].

### Rubble town (prompt 172)

`rubble_town` (2.4 km × 2.4 km late-winter ruined town, point-symmetric about
`(1, 1)` on a Z-shaped river with 3 main stone bridges, 6 side-arm bridges, and
zero fords; team 0 north, team 1 south) needed no AI change; measured on
03.12.2026. Battle mode, `--max-ticks 36000` (30 min), sides alternating every
game, equal AIs (`normal vs normal`) and equal factions:

| Mode | Pairing | Games | A wins | B wins | Timeout | Mean time |
|---|---|---:|---:|---:|---:|---:|
| 1v1 | normal vs normal (`us`) | 20 | 8 (40 %) | 10 (50 %) | 2 | 901 s |
| 1v1 | normal vs normal (`su`) | 20 | 9 (45 %) | 11 (55 %) | 0 | 398 s |
| 2v2 | normal vs normal (`us`) | 12 | 2 (16 %) | 10 (83 %) | 0 | 753 s |
| 2v2 | normal vs normal (`su`) | 12 | 4 (33 %) | 7 (58 %) | 1 | 682 s |

Combined 1v1 (38 decided): A 17 (44.7 %) vs B 21 (55.3 %). Because the map is
bit-exact point-symmetric (`rubble_town_is_point_symmetric`: 0 asymmetric path
cells), the 2v2 B-side tilt stems from outside-the-map AI/slot asymmetry as on
`clock_tower` [open: AI urban bridgehead coordination]. `just stuck-audit
--map=rubble_town`: 140 orders, 448 units, **446 arrived (0.7 % stuck on center
bridge deck spawn)**.

### Island town (prompt 170)

`island_town` (2.8 km × 2.4 km asymmetric urban map: North factories & rail
yard vs South fortified gun hill & farmland around an Old Town island with
seven bridges and zero fords) needed no AI change; measured on 03.12.2026.
Battle mode, `--max-ticks 36000` (30 min), sides alternating every game, equal
AIs (`normal vs normal`) and equal factions:

| Mode | Pairing | Games | A wins | B wins | Timeout | Mean time |
|---|---|---:|---:|---:|---:|---:|
| 1v1 | normal vs normal (`us`) | 20 | 11 (55 %) | 8 (40 %) | 1 | 546 s |
| 1v1 | normal vs normal (`su`) | 20 | 9 (45 %) | 11 (55 %) | 0 | 419 s |
| 2v2 | normal vs normal (`us`) | 12 | 9 (75 %) | 3 (25 %) | 0 | 746 s |
| 2v2 | normal vs normal (`su`) | 12 | 5 (41 %) | 6 (50 %) | 1 | 570 s |

Across 39 decided 1v1 games A won 20 (51.3 %) and B won 19 (48.7 %); across
all 62 decided games A won 34 (54.8 %) and B won 28 (45.2 % — within the ≤ 55 %
goal despite the deliberate North/South asymmetry). `just stuck-audit
--map=island_town`: 115 orders, 368 units, **364 arrived (0.9 % stuck, 0
vehicle stalls)**.

### Cliff island (prompt 171)

`cliff_island` (3.2 km × 3.2 km sea map with a ~2.56 km sixfold rotationally
symmetric cliff island, three stacked mesa tiers, 18 vehicle ramps, 6 starts,
13 supply points) needed no AI change; measured on 03.12.2026. Battle mode,
`--max-ticks 36000` (30 min), sides alternating every game, equal AIs
(`normal vs normal`, `us`):

| Mode | Pairing | Games | A wins | B wins | Timeout | Mean time |
|---|---|---:|---:|---:|---:|---:|
| 1v1 | normal vs normal (`us`) | 20 | 11 (55 %) | 9 (45 %) | 0 | 1 140 s |
| 3v3 | normal vs normal (`us`) | 12 | 6 (50 %) | 4 (33 %) | 2 | 959 s |
| 6x1 FFA | normal vs normal (`us`) | 12 | 1 (8 %) | 2 (16 %) | 9 | 984 s |

1v1 is tightly balanced (**55 % vs 45 %**, 0 timeouts) and 3v3 decides 10 of 12
games cleanly. In 6-player FFA, remaining skirmishers often time out at 30 min
(expected for battle-mode FFA on a 2.56 km multi-tier island). `just stuck-audit
--map=cliff_island`: 95 orders, 304 units, **304 arrived (0.0 % stuck)**.

### Four forts (prompt 169)

`four_forts` (4.0 km × 2.248 km sketch map, point-symmetric about `(1, 1)`,
summer hill country with four fortified hills ringed by trenches and dragon's
teeth, winding brook with three stone bridges and two swampy fords; team 0
west, team 1 east) needed no AI change; measured on 03.12.2026. Battle mode,
`--max-ticks 36000` (30 min), sides alternating every game, equal AIs
(`normal vs normal`) and equal factions:

| Mode | Pairing | Games | A wins | B wins | Timeout | Mean time |
|---|---|---:|---:|---:|---:|---:|
| 1v1 | normal vs normal (`us`) | 20 | 13 (65 %) | 7 (35 %) | 0 | 733 s |
| 1v1 | normal vs normal (`su`) | 20 | 8 (40 %) | 11 (55 %) | 1 | 654 s |
| 2v2 | normal vs normal (`us`) | 12 | 5 (41 %) | 5 (41 %) | 2 | 752 s |
| 2v2 | normal vs normal (`su`) | 12 | 6 (50 %) | 3 (25 %) | 3 | 807 s |

Across 39 decided 1v1 games A won 21 (53.8 %) and B won 18 (46.2 %); across
all 58 decided games A won 32 (55.2 %) and B won 26 (44.8 %). The AI uses all
three road routes cleanly and bypasses the dragon's-teeth-ringed fort fronts
(battle-mode AI rarely storms inside the rear fort courtyards — noted as an
open point without changing the AI). `just stuck-audit --map=four_forts`: 105
orders, 336 units, **336 arrived (0.0 % stuck)**.

### Western front (prompt 168)

`western_front` (4.0 km × 2.0 km sketch map, point-symmetric about `(1, 1)`,
foggy mud positional front with trench rings, cratered no man's land, winding
brook with three stone bridges and two swampy fords; team 0 west, team 1 east)
needed no AI change; measured on 03.12.2026. Battle mode, `--max-ticks 36000`
(30 min), sides alternating every game, equal AIs (`normal vs normal`) and
equal factions:

| Mode | Pairing | Games | A wins | B wins | Timeout | Mean time |
|---|---|---:|---:|---:|---:|---:|
| 1v1 | normal vs normal (`us`) | 20 | 10 (50 %) | 10 (50 %) | 0 | 448 s |
| 1v1 | normal vs normal (`su`) | 20 | 10 (50 %) | 8 (40 %) | 2 | 696 s |
| 2v2 | normal vs normal (`us`) | 12 | 7 (58 %) | 3 (25 %) | 2 | 630 s |
| 2v2 | normal vs normal (`su`) | 12 | 5 (41 %) | 7 (58 %) | 0 | 914 s |

Across all 60 decided games A won 32 (53.3 %) and B won 28 (46.7 % — within the
≤ 55 % balance goal); 1v1 `us` is an exact 50/50 split with zero timeouts. The
AI advances cleanly through the trench-ring vehicle gates and fights across all
three bridges and the swampy fords (`just stuck-audit --map=western_front`: 105
orders, 336 units, **336 arrived = 0.0 % stuck**). The swampy fords are kept
because they preserve vehicle flanking after bridge demolition without stalling
or unbalancing AI battles.

### Model railway valley (prompt 159)

`railway_valley` (1.2 km × 0.8 km sketch map, deliberately asymmetric Village
vs Castle with turquoise river, mountain lake, two stone road bridges, a ford,
and a closed outer ring railway with a viaduct, rail bridge, and two mountain
rail tunnels; team 0 west, team 1 east) needed no AI change; measured on
03.12.2026 after adding east-bank bridgehead cover and balancing start
positions (drive-time sum diff 8.7 %). Battle mode, `--max-ticks 18000`
(15 min), sides alternating, `--jobs 8`, equal AIs (`normal vs normal`) and
equal factions:

| Mode | Pairing | Games | West (side 0) | East (side 1) | Timeout | Mean time |
|---|---|---|---|---|---|---|
| 1v1 | normal vs normal (`de`) | 20 | 6 | 13 | 1 | 488 s |
| 1v1 | normal vs normal (`su`) | 20 | 9 | 7 | 4 | 359 s |
| 1v1 | normal vs normal (`us`) | 20 | 7 | 6 | 7 | 536 s |
| 1v1 | normal vs normal (`uk`) | 20 | 10 | 9 | 1 | 373 s |
| 2v2 | normal vs normal (`de`) | 20 | 8 | 10 | 2 | 349 s |
| 2v2 | normal vs normal (`su`) | 20 | 11 | 7 | 2 | 384 s |

Across all 67 decided 1v1 games West won 47.8 % and East won 52.2 %; across 36
decided 2v2 games West won 52.8 % and East won 47.2 % (**49.5 % vs 50.5 %**
overall — well within the ≤ 60 % goal for an asymmetric map). Mean game length
is brisk (5.8–8.9 min).

**Routes used.** Traced games (`--trace 600`): in 2v2 battle mode (`su`, 307
unit-samples) 33.6 % of living-unit samples fight in the half-timbered town,
3.3 % at the mill, 1.3 % on the outer ring railway / tunnels, and 0.3 % at the
castle; in 1v1 base mode (`su`, 24 000 ticks, 3 798 unit-samples) 6.2 % travel
the ring railway & tunnels, 1.9 % contest the mill, and 0.8 % climb to the
castle [open: in battle mode the AI concentrates on the town and east bridge
rather than storming the castle or flanking via the rail tunnels].
`just stuck-audit --map=railway_valley`: 80 group orders, 256 units, **256
arrived (0.0 % stuck)**.

### Skerry fjord (prompt 154)

`skerry_fjord` (2.4 km × 2.4 km sketch map, point-symmetric about `(1, 1)`,
deep fjord with three two-bridge island routes — north fort, middle castle ruin,
south fort — plus infantry-only skerry shoals over two lighthouse islands; team
0 west, team 1 east) needed no AI change; measured on 03.12.2026. Battle mode,
`--max-ticks 18000` (15 min), sides alternating, `--jobs 8`, equal AIs
(`normal vs normal`) and equal factions:

| Mode | Pairing | Games | A wins | B wins | Timeout | Mean time |
|---|---|---|---|---|---|---|
| 1v1 | normal vs normal (`de`) | 20 | 0 % (0) | 0 % (0) | 20 | – |
| 1v1 | normal vs normal (`su`) | 20 | 10 % (2) | 0 % (0) | 18 | 864 s |
| 1v1 | normal vs normal (`us`) | 20 | 50 % (10) | 40 % (8) | 2 | 505 s |
| 1v1 | normal vs normal (`uk`) | 20 | 55 % (11) | 45 % (9) | 0 | 364 s |
| 2v2 | normal vs normal (`de`) | 20 | 0 % (0) | 0 % (0) | 20 | – |
| 2v2 | normal vs normal (`su`) | 20 | 45 % (9) | 35 % (7) | 4 | 474 s |

Across the 40 decided 1v1 games (`us`, `uk`, `su`), A won 57.5 % and B won
42.5 % (`us` 10–8, `uk` 11–9); in 2v2 `su` A won 9 and B won 7 (56 % / 44 %).
German (`de`) matches time out in both 1v1 and 2v2 (and 18/20 in 1v1 `su`):
slow heavy columns stalemate at the long single-lane bridge approaches across
the fjord [open: bridge-chokepoint stalemates for heavy-tank armies; no AI
changes in prompt 154].

**Routes used.** Traced games (`--trace 600`): in 2v2 battle mode (`su`, 417
unit-samples) teams split almost evenly across the flanking island routes
(30.2 % north fort route, 31.9 % south fort route, 0.0 % middle castle); in
1v1 base mode (`su`, 24 000 ticks, 3 710 unit-samples) units contest all three
routes (north 1.1 %, middle castle 0.8 %, south 0.9 %) [open: in 2v2 battle
mode the AI bypasses the middle castle island in favor of the two outer fort
routes].
`just stuck-audit --map=skerry_fjord`: 100 group orders, 320 units, 318 arrived
(0 vehicle stalls, 1 infantry squad stopped on a bridge approach slope).

### River spit (prompt 153)

`river_spit` (2.0 km × 2.0 km sketch map, strictly mirror-symmetric across the
NW–SE diagonal `y = x`, river hook with central peninsula of four walled hills,
SE town, NW farmland behind two stone bridges, two 16 t wooden bridges and two
shallow fords; team 0 SW, team 1 NE) needed no AI change; measured on
03.12.2026. Battle mode, `--max-ticks 18000` (15 min), sides alternating,
`--jobs 8`, equal AIs (`normal vs normal`) and equal factions:

| Mode | Pairing | Games | A wins | B wins | Timeout | Mean time |
|---|---|---|---|---|---|---|
| 1v1 | normal vs normal (`de`) | 20 | 35 % (7) | 45 % (9) | 4 | 675 s |
| 1v1 | normal vs normal (`su`) | 20 | 35 % (7) | 45 % (9) | 4 | 499 s |
| 1v1 | normal vs normal (`us`) | 20 | 50 % (10) | 35 % (7) | 3 | 446 s |
| 1v1 | normal vs normal (`uk`) | 20 | 30 % (6) | 45 % (9) | 5 | 405 s |
| 2v2 | normal vs normal (`de`) | 20 | 50 % (10) | 40 % (8) | 2 | 557 s |
| 2v2 | normal vs normal (`su`) | 20 | 30 % (6) | 60 % (12) | 2 | 510 s |

Across all 64 decided 1v1 games A won 47 % and B won 53 %; across 36 decided
2v2 games A won 44 % and B won 56 %.

**Routes used.** Traced games (`--trace 600`): in 2v2 battle mode (`su`, 668
unit-samples) 28.6 % of living-unit samples lie on the central peninsula
(fighting around the center square and walled hills), 9.1 % in the south-east
town, and 6.3 % across in the north-west farmland. In 1v1 base mode (`su`,
24 000 ticks, 3 684 unit-samples) 8.5 % lie in the farmland capturing the
village and bridgehead supply points while the rest contest the flanks and gun
rings [open: in base mode the AI sends fewer forces onto the central peninsula
and SE town than in battle mode; no AI changes in prompt 153].
`just stuck-audit --map=river_spit`: 95 group orders, 304 units, 303 arrived
(0 vehicle stalls, 1 infantry squad stopped beside another unit).

### The omega bend (prompt 130)

`omega_bend` (2.0 km × 2.0 km sketch map, mirror-symmetric west against
east, a river with an omega loop and a peninsula in the north, four long
stone bridges, wood strips and a pond in the meadow of the south; team 0
west, team 1 east; 1v1 start 0 west against start 1 east) needed no AI
change; measured on 24.11.2026. Battle mode, `--max-ticks 18000` (15 min),
sides alternating, `--jobs 4`, `--verbose` (winning side). Equal AIs and
equal factions on both sides, wins west / east / timeouts:

| Pairing | de | su | us | uk | west share of decided games |
|---|---|---|---|---|---|
| normal vs normal, 40 games each (seed 101) | 7 / 13 / 20 | 18 / 22 / 0 | 21 / 17 / 2 | 24 / 16 / 0 | 51 % (138 decided) |
| hard vs hard, 2 × 20 each (seeds 201, 401) | 23 / 14 / 3 | 27 / 11 / 2 | 20 / 20 / 0 | 23 / 17 / 0 | 60 % (155 decided) |

Over all 293 decided games 56 % west (the 1v1 starts: west is player 0).
With normal AIs the sides are even (de leans east, 7 of 20, but half the
de games time out); with hard AIs su (71 %) and de (62 %) lean west, us is
even [open: as on `kessel_lake` and `pit_hill` hard AIs win more often
from the west start; not a property of this map's layout, which is a
mirror image].

**Wood strips, neck, bridges.** In battle mode the armies meet in the
meadow of the south: of the positions of four traced games (normal su and
uk, hard de and su, `--trace 300`) 10–20 % lie in the wood strips (the
armies pass through them and fight at their edges) and up to 14 % round
the pond; none at the neck, on the peninsula, at a bridge or in the north
quarters. In base mode (normal vs normal, `--trace 600`, 36 000 ticks)
units go everywhere: wood strips 3 %, neck 2 %, south bridges 1.6 %,
peninsula, loop bridges and north quarters below 1 % of the positions
(the AI takes the supply points there); the game timed out with 86 units
a side. [open: in battle mode the AI does not fight for the neck and the
bridges; no AI changes in prompt 130]
`just stuck-audit --map omega_bend`: 115 group orders, 368 units, 365
arrived, two Panzer IV gave up beside the north ramp of the west south
bridge (embankment slope, as on `archipelago`).

### The pit hill (prompt 129)

`pit_hill` (2.0 km × 2.0 km sketch map, point-symmetric, a terraced hill in
the middle reached by vehicles only over two winding ramps, side ridges,
mountain ranges north and south; team 0 west, team 1 east; 1v1 start 0
west against start 1 east) needed no AI change; measured on 24.11.2026.
Battle mode, `--max-ticks 18000` (15 min), sides alternating, `--jobs 4`,
`--verbose` (winning side). Equal AIs and equal factions on both sides,
wins west / east / timeouts:

| Pairing | de | su | us | uk | west share of decided games |
|---|---|---|---|---|---|
| normal vs normal, 40 games each (seed 101) | 0 / 0 / 40 | 20 / 19 / 1 | 20 / 19 / 1 | 15 / 18 / 7 | 50 % (111 decided) |
| hard vs hard, 2 × 20 each (seeds 201, 401) | 0 / 6 / 34 | 23 / 10 / 7 | 16 / 8 / 16 | 19 / 19 / 2 | 57 % (101 decided) |

Over all 212 decided games 53 % west. su, us and uk are even with normal
AIs; with hard AIs su (70 %) and us (67 %) lean west, uk is even, de east
(6 of 6). **de against de rarely decides**: the two tank armies take
images of the same route round the hill on the ring track (west army
north, east army south, traced), so they circle in the same sense and
pass each other on the far side of the hill; each reaches the enemy start
after about 9 000 ticks and finds little there. Faster or mixed armies
(su, us, uk) meet. [open: a symmetric map with identical deterministic AIs
lets the armies chase each other; not changed (no AI changes in prompt
129)]

**Ramps, top, rock bands.** In battle mode the AI does not climb the hill:
six traced games (normal su, us, uk; hard uk, su, de; `--trace 300`) had
no unit on the top or the upland ring at any traced tick; the armies stay
on the ring track and in the valley. In base mode (two traced games,
normal vs normal, `--trace 600`) engineers and infantry go up onto the top
over the open slopes (12 of about 2 000 positions on the top); no vehicle
used a ramp. Nobody stood stuck at a rock band or boulder row;
`just stuck-audit --map pit_hill` sends 65 group orders (208 units) to
starts, supply points and bridges: all arrived (one of them is the top,
reached only over the ramps). [open: the AI neither takes the contested top in
battle mode nor uses heights for observers; as on `kessel_lake` and
`mesa_desert`]

### The Kessel lake (prompt 128)

`kessel_lake` (2.0 km × 2.0 km sketch map, point-symmetric, a rock ring
with two passages in the middle, lakes with fords north-west and
south-east; team 0 west and south, team 1 east and north; 1v1 start 0
west against start 1 east) needed no AI change; measured on 24.11.2026.
Battle mode, `--max-ticks 18000` (15 min), sides alternating, `--jobs 4`,
`--verbose` (winning side). Equal AIs and equal factions on both sides,
wins west / east / timeouts:

| Pairing | de | su | us | uk | west share of decided games |
|---|---|---|---|---|---|
| normal vs normal, 40 games each (seed 101; uk also 501, 701) | 19 / 19 / 2 | 18 / 22 / 0 | 25 / 15 / 0 | 26 / 14 / 0, 16 / 24 / 0, 22 / 18 / 0 | 53 % (238 decided) |
| hard vs hard, 2 × 20 each (seeds 201, 401; us and uk also 601) | 13 / 16 / 11 | 21 / 19 / 0 | 24 / 11 / 5, 11 / 6 / 3 | 32 / 8 / 0, 13 / 7 / 0 | 63 % (181 decided) |

Over all 419 decided games 57 % west (the 1v1 starts: west is player 0). de and su are even; us and uk lean
west, with normal AIs only on some seeds (uk 65 % on seed 101, 40 % on
501, 55 % on 701), with hard AIs on every seed (us and uk together 71 %
west over 112 decided games). The map is point-symmetric (heights,
terrain, objects, path cells and path costs checked by
`kessel_lake_is_point_symmetric`); two things are not: the AI plans
around the map center (0, 0), not the symmetry point (1, 1) (traced: the
staging points of the two sides differ by about 1.3 m from each other's
image), and the 8 m vision cells start at the map edge, so sight is
symmetric only to within a cell (as on `river_front`). Whether the lean
of hard us / uk comes from these or from the deterministic growth of a
small difference is open [open: a series of the same pairing on a mirrored
copy of the map, and AI planning about the symmetry point].

**Kessel, fords, passages.** In battle mode the AI does not fight for the
Kessel: ten traced games (hard uk and de, normal us and su over four
seeds, `--trace 600`) sent every army from the start along the ring track
around the ring to the enemy start; no unit stood inside the ring or on a
ford at any traced tick, one once in a passage (about half of all unit
positions of the normal games lay on or beside the ring track). In base mode (two traced games, normal
vs normal) units enter the Kessel late (from tick 9 600 and 12 000),
through the passages and partly over the climbs, without a jam; the
fords stay unused there too. `just stuck-audit --map kessel_lake` sends
45 group orders (144 units) to every start and supply point: all arrived,
none stuck in a passage. [open: the AI does not take the contested
centre in battle mode and never chooses the fords (they are slower than
the lake way); not part of prompt 128]

### The mesa desert (prompt 126)

`mesa_desert` (2.4 km × 2.4 km sketch map, point-symmetric, mesas with
cliffs and ramps rising from open basins; team 0 in the north-west and
north-east corner, team 1 in the south-east and south-west; 1v1 start 0
north-west against start 1 south-east) needed no AI change; measured on
24.11.2026. Battle mode, `--max-ticks 18000` (15 min), sides alternating,
`--jobs 4`, `--verbose` (winning side). Equal AIs and equal factions on
both sides, wins north / south / timeouts:

| Pairing | de | su | us | uk | north share of decided games |
|---|---|---|---|---|---|
| normal vs normal, 40 games each (seed 101) | 7 / 19 / 14 | 19 / 17 / 4 | 23 / 7 / 10 | 13 / 10 / 17 | 54 % (115 decided) |
| hard vs hard, 2 × 20 each (seeds 201, 401) | 11 / 22 / 7 | 18 / 18 / 4 | 21 / 12 / 7 | 7 / 22 / 11 | 44 % (131 decided) |

Over all 246 decided games 48 % north: the map is even, single factions
lean one way or the other between seeds (de 7 / 19 with normal, us 23 /
7), as on `river_fork_front`: the games are deterministic and a slightly
different first contact grows. Other pairings (default armies, de north
and su south, which favour the north as on the other maps): hard vs
normal 40 / 60 / 0 (win rate A / B / timeouts; 16 of 20 won by the
north), normal vs normal 16 / 3 / 1 (north / south / timeouts), normal vs
easy 65 / 35 / 0, hard vs passive 50 / 0 / 5 (five of ten run out of
time); 2v2 hard vs normal 20 / 50 / 3 (all seven decided games won by the
north), 2v2 normal vs normal de 50 / 40 / 1.

**Ramps, heights, cliffs.** The path search finds the ramps: the AI takes
the supply points on the plateaus (the big butte, the hollows) up their
ramps, and `just stuck-audit --map mesa_desert` sends 55 group orders (176
units) to every start and supply point, all arrived, none stuck at the
foot of a cliff. The AI does not occupy heights on purpose: two traced
games (hard vs hard, `--trace 1200`) kept every unit in the basins and
lanes between the supply points, and of 1 657 survivors at the end of
timeout games 59 stood on a plateau (nearly all on the big butte and its
ramp: supply points). Many timeouts end with tank crews and stragglers
spread over the basins. [open: using heights for guns and observers,
attacking up a ramp; a prompt of its own (not part of prompt 126)]


### Polder medium and large (prompt 152)

`polder_medium` (2 × 2 km, eight players, 4 against 4 west against east:
an island town, a ring canal, the main canal and a cross canal per side,
four polders; fourteen crossings) and `polder_large` (4 × 4 km, twelve
players, 6 against 6: a fortress with gates and posterns, the main canal
with four long bridges, two cross canals per side, six polders; 21
crossings) needed no AI change and got none (the prompt says not to
change the AI). Measured on 30.11.2026 on the Mac mini (M1), battle mode,
`--max-ticks 36000` (30 minutes), `--jobs 7`, `--verbose`, normal against
normal, equal factions, sides alternating every game; wins west / east /
timeouts (logs `build/polder_medium/ai/`, `build/polder_large/ai/`, not in
the repository; script `build/polder_medium/ai/run_tournaments.sh`).

**polder_medium:**

| Pairing | de | su | us | uk | west share of decided games | mean length of decided games |
|---|---|---|---|---|---|---|
| 4v4, 10 games each (seed 1521) | 4 / 3 / 3 | 5 / 3 / 2 | 4 / 4 / 2 | 3 / 5 / 2 | **52 %** (16 : 15, 9 timeouts) | 11–16 min |
| 2v2, 20 games each (seed 1523) | 2 / 12 / 6 | 17 / 0 / 3 | 5 / 13 / 2 | 7 / 11 / 2 | **46 %** (31 : 36, 13 timeouts) | 10–15 min |
| 1v1, 20 games each (seed 1525) | 5 / 13 / 2 | 9 / 9 / 2 | 11 / 9 / 0 | 12 / 7 / 1 | **49 %** (37 : 38, 5 timeouts) | 5–11 min |

Even over all factions; single factions spread widely (2v2 su 17 : 0, de
2 : 12), as on the other west-against-east maps since prompt 136; the map
is mirror-symmetric (test) and was not bent for it. A first series on an
earlier state of the map (the tree rows of the avenues 3 m closer to the
roads) and with a movement rule tried and dropped in this prompt
(PERFORMANCE.md, "Polder small") gave 4v4 60 %, 2v2 67 %, 1v1 37 % west:
the shares swing with small changes. The computer players think 16–24 µs
a tick for all eight on average (peaks up to 29 ms), 5–7 µs for four, 2 µs
for two.

Four games were traced (`--trace 600`; 4v4 de seed 1521, 4v4 su seed 1522,
2v2 us seed 1523, 1v1 uk seed 1525 (a timeout); positions classified by
`build/polder_medium/design/trace_places.py`):

- **Several fronts:** in 4v4 the armies spread over all four polders and
  the island (de: 250–270 positions in each polder, 570 on the island);
  in 2v2 the island and all four polders, in 1v1 the two north polders and
  the island. The armies meet on the island, its four stone bridges carry
  most of the traffic; the north and south bridges over the main canal are
  used in both 4v4 games, the east cross canal's stone bridge in one, the
  timber bridge onto the island once by a squad; lock, weir and the cross
  canals' timber bridges never.
- **Jams at bridges:** none in these games (once tanks stood at the
  north-east bridge for 90 s while fighting). In the first series a player's
  T-34 halted on the deck of a cross canal's stone bridge to fight and stood
  there, several at one point of the one-lane deck, for the last 15 minutes
  of a timed-out game, shutting the bridge [open: the AI halts tanks to fight
  on a deck].
- **Help across the cross canals:** rare: one or two players a game crossed
  into their side's other polder.
- **Standstill at the main canal:** none: at the end 0–9 units stood within
  90 m of the main canal's axis.

**polder_large:**

| Pairing | de | su | us | uk | west share of decided games | mean length of decided games |
|---|---|---|---|---|---|---|
| 6v6, 10 games each (seed 1521) | 3 / 1 / 6 | 0 / 4 / 6 | 3 / 2 / 5 | 6 / 1 / 3 | 60 % (12 : 8, **20 timeouts**) | 19–27 min |
| 3v3, 20 games each (seed 1523) | 3 / 7 / 10 | 4 / 8 / 8 | 3 / 4 / 13 | 5 / 3 / 12 | **41 %** (15 : 22, 43 timeouts) | 14–22 min |
| 1v1, 20 games each (seed 1525) | 7 / 3 / 10 | 3 / 10 / 7 | 0 / 18 / 2 | 8 / 10 / 2 | **31 %** (18 : 41, 21 timeouts) | 10–20 min |

The computer players think 32–42 µs a tick for all twelve (peaks up to
14 ms), 9–11 µs for six, 1–2 µs for two. **Half the 6v6 games time out**
(20 of 40), as on the other twelve-player maps (prompts 143, 150: twelve
AIs on a 4–6 km map), and half the 3v3 games. 1v1 leans east (us 0 : 18);
the first series on the earlier map state gave 75 % west (su 17 : 0, us
18 : 0): on this map the side that wins a faction's 1v1 series turns with
small changes, so it does not come from the ground (mirror-symmetric,
test) [open; not bent into the map].

Four games were traced (`--trace 600`; 6v6 de seed 1521 and 6v6 su seed
1522 (both timeouts), 3v3 us seed 1523, 1v1 uk seed 1525):

- **Several fronts:** in 6v6 and 3v3 the armies spread over all six
  polders (6v6 de: 720–1 430 positions in each), north, middle and south
  fronts at once; they cross the main canal over the first, second and
  fourth bridge, the third hardly. The fortress stays almost empty in the
  team games (0–6 positions; a crew at the west gate); in 1v1 both armies
  meet in the middle polders and pass through the fortress.
- **Jams at bridges:** none (once a tank stood 90 s at a cross canal's
  stone bridge).
- **Help across the cross canals:** yes: in both 6v6 games six to eight
  players sent units into another polder of their side over the cross
  canals' stone bridges (up to 16 positions of one player on the
  south-west one), in 3v3 three. The timber bridges and the works' bridge
  carried only crews; lock, weir and the posterns were never used.
- **Standstill at the main canal:** none at a bridge; at the end of the
  6v6 su game 44 of 208 units stood within 90 m of the main canal's axis
  (both teams in the north-east polder and on the dikes), in the others
  0–2; the timeouts end with the remains spread over the polders.

[open: half the 6v6 and 3v3 games undecided after 30 minutes (prompt 143);
the 1v1 side share swings between series; the AI uses neither lock, weir,
the works' bridge, timber bridges nor posterns, enters the fortress only in
1v1 and may halt tanks to fight on a one-lane bridge deck (`polder_medium`,
first series); no AI changes in prompt 152]

### Polder small (prompt 151)

`polder_small` (1.0 km × 1.0 km, four players, 2 against 2 west against
east, mirror-symmetric: an island town in the middle reached only over two
stone bridges, a ring canal and the main canal on the axis with a lock and
a weir for up to 10 t; dikes, polders; docs/MAPS.md) needed no AI change
and got none (the prompt says not to change the AI). Measured on
30.11.2026 on the Mac mini (M1), battle mode, `--max-ticks 24000` (20
minutes), `--jobs 8`, `--verbose`, 20 games per series, sides
alternating, normal against normal, equal factions (logs
`build/polder_small/ai/`):

| Faction | 1v1 west / east / timeouts | 1v1 mean length | 2v2 west / east / timeouts | 2v2 mean length |
|---|---|---|---|---|
| de (seeds 1550, 1570) | 8 / 11 / 1 | 7.8 min | 8 / 8 / 4 | 6.3 min |
| su (1590, 1610) | 4 / 12 / 4 | 6.6 min | 11 / 7 / 2 | 5.4 min |
| us (1630, 1650) | 15 / 5 / 0 | 8.1 min | 3 / 16 / 1 | 7.8 min |
| uk (1670, 1690) | 12 / 8 / 0 | 8.7 min | 11 / 8 / 1 | 9.0 min |
| **all** | **39 / 36 / 5 (52 % west)** | | **33 / 39 / 8 (46 % west)** | |

Even over all factions (52 % and 46 % west of the decided games); single
factions spread (su 1v1 25 %, us 2v2 16 % west, us 1v1 75 %), as on the
other west-against-east maps; the map is mirror-symmetric (test), so the
spread is not bent into it (the east bias below). Games are short: 5.4–9
minutes on average, about as long as on `height_steps` (1.2 km).

**Crossings** (two traced games, `--trace 200`: 1v1 su seed 1700, 2v2 de
seed 1701; positions within 22 m of a crossing, script
`build/polder_small/design/trace_places.py`): both armies drive over their
own stone bridge into the town and fight on the island (209 and 409
positions on the island, 10–31 at the bridges); some tanks cross the
island and the enemy's bridge. Nobody used the lock or the weir: the
battle armies are tanks and rifle squads that keep together, and the tanks
(25–32 t) may not take them. No unit stood still at a bridge (no jam), no
game ended in a stalemate at the canals (timeouts 6 % in 1v1, 10 % in
2v2: armies whittled down to a few units elsewhere). The AI neither blows
up nor repairs bridges (`crates/ai` issues no `DemolishBridge` /
`RepairBridge`; only the bridge-laying tank lays bridges), so a fallen
bridge happens only through the players or heavy fire [open: the AI's use
of lock and weir with light units, bridges as objectives].

### Snow pass (prompt 150)

`snow_pass` (6.0 km × 4.0 km, a high mountain map for twelve players, not
symmetric; team 0 west (even players), team 1 east (odd players); valleys
cut into a range, a basin with the village west of a gorge, two steel arch
viaducts, four road tunnels with a pass round each, four heights; 1v1
player 0 at the west edge by the sawmill against player 1 at the east edge
by the works, 5.4 km apart; docs/MAPS.md) needed no AI change and got none
(the prompt says not to change the AI). Measured on 30.11.2026 on the Mac
mini (M1) of the session, alone on the machine, battle mode, `--max-ticks
36000` (30 min), `--jobs 7`, `--verbose`, normal against normal, equal
factions, sides alternating every game (A plays team 0 in even games, team
1 in odd ones); wins west / east / timeouts:

| Pairing | de | su | us | uk | west share of decided games | mean length of decided games |
|---|---|---|---|---|---|---|
| 6v6, 10 games each (seed 1501) | 0 / 0 / 10 | 0 / 1 / 9 | 0 / 0 / 10 | 1 / 0 / 9 | 1 : 1 (2 decided) | 29 min |
| 3v3, 10 games each (seed 1503) | 1 / 0 / 9 | 2 / 1 / 7 | 1 / 3 / 6 | 4 / 1 / 5 | 62 % (13 decided) | 23–28 min |
| 1v1, 20 games each (seed 1505) | 11 / 1 / 8 | 11 / 8 / 1 | 6 / 3 / 11 | 8 / 6 / 6 | **67 %** (54 decided) | 11–15 min |

The computer players think 39–52 µs per tick on average for all twelve
(peaks of 5.5–6.5 ms, once 63 ms), 11–15 µs for six (peaks up to 166 ms)
and 2 µs for two. Six games were traced (`--trace`, the living units and every
AI's plan every minute, in 1v1 every 30 s; `build/snow_pass/ai/`, not in
the repository; the unit positions classified by
`build/snow_pass/design/trace_ways.py`: in a bore, on a viaduct, above +90 m
by the nearest saddle or height, in the village): 6v6 su seed 1501, 6v6 de
seed 1502, 3v3 de seed 1503, 1v1 us seed 1505, 1v1 su seed 1506, and a 1v1
de game the east won in the field but not in the end (seed 1509).

**Most team games time out.** 38 of 40 games of 6v6 and 27 of 40 of 3v3
run into the 30-minute limit, as on `red_canyon` and `test_huge_city`
(twelve AIs on a 6 km map with the starts at the edges: the choice of
target of prompt 143). The teams do meet: in the traced 6v6 games the two
northern inner camps (8 and 9) fight on the monastery's corridor between
them and lose most of their units; the western camps 2, 4 and 8 come over
the north pass, 0, 6 and 10 over the south pass and through the south
tunnel; the eastern camps 1, 7 and 11 cross the south viaduct to the
village, camp 3 drives through the east and the north tunnel (over the
north viaduct's head) into the basin.

**Tunnels, passes, viaducts, heights.** The AI takes every tunnel where
it is its shortest way (in the traced games all four: the west tunnel by
the western edge camps and in 3v3 by both western camps, the north and the
east tunnel by camp 3, the south tunnel by camp 10), the north and the
south pass and the monastery's corridor (positions above +90 m: 750–970 a
game of 6v6), the south viaduct (the eastern camps' way to the village)
and the north viaduct hardly (one position). Nobody took the west or the
east pass (their tunnels are shorter), nor the mountain house, the weather
house or the fortress as positions; the monastery only on the way along
its corridor. No unit was seen stuck at a portal; the AI neither blows nor
clears a portal (prompt 148). Whether the passes and viaducts end in a
standstill: the team games time out with both teams' remains spread over
the valleys, not at one crossing.

**1v1: the west wins 67 % of the decided games**, but not the battles. In
1v1 both armies meet in the basin after 9–12 minutes (the west through the
west tunnel, the east over the south viaduct); counted by who won that
battle (a timeout in which one side kept only its two rifle squads counts
for the other), the **field battles are even: west 36, east 39 (48 %)**.
All 21 timeouts after a won battle are the east's: the west's last two
rifle squads follow their army into the west tunnel, and in 19 of the 21
they are still inside the bore at the end (as far as 900 m in), where no
surface viewshed sees them (prompt 148). In the traced game (de, seed
1509) the east's three remaining tanks drive from the village to the
tunnel's east portal and 200 m into the bore and back, again and again for
18 minutes, without seeing the squads 500–700 m further in, which move
through the bore at about 0.5 m/s; the game times out. The east's own last
squads stay in the open east valley by the works, where the west's tanks
find them: the west's wins end after 9–19 minutes. So the side bias comes from the
tunnel on the west's way to the basin together with the AI, which neither
hunts units it cannot see nor keeps its rear squads out of a bore [open: an
AI matter; the map was not changed for it; on the other West-against-East
maps the tournaments since prompt 136 lean east].

[open: most team games undecided after 30 minutes (prompt 143); 1v1 67 %
west from the west's last squads hidden in the west tunnel (the battles
themselves 48 % west); the AI takes neither the west nor the east pass,
nor the heights as positions, and the north viaduct hardly; no AI changes
in prompt 150]

### Height steps (prompt 149)

`height_steps` (1.2 km × 1.0 km, four players, 2 against 2 west against
east, mirror-symmetric: a valley with village and mine, two plateaus at
+25 m, the summit at +48 m reached by vehicles only over two serpentines,
stair paths and climbs for infantry, a road tunnel under each plateau's
rock flank; docs/MAPS.md) needed no AI change and got none (the prompt says
not to change the AI). Measured on 30.11.2026 on the Mac mini (M1),
battle mode, `--max-ticks 24000` (20 minutes), `--jobs 6`, `--verbose`,
40 games per series, sides alternating, normal against normal unless named:

| Pairing | 1v1 west / east / timeouts | 1v1 mean length | 2v2 west / east / timeouts | 2v2 mean length |
|---|---|---|---|---|
| de against de (seeds 2001, 2161) | 15 / 19 / 6 | 9.0 min | 21 / 9 / 10 | 8.5 min |
| su against su (2041, 2201) | 12 / 28 / 0 | 4.8 min | 19 / 13 / 8 | 5.4 min |
| us against us (2081, 2241) | 22 / 16 / 2 | 8.1 min | 20 / 15 / 5 | 7.4 min |
| uk against uk (2121, 2281) | 25 / 15 / 0 | 5.1 min | 29 / 9 / 2 | 4.2 min |
| **equal factions, all** | **74 / 78 (49 % west)** | | **89 / 46 (66 % west)** | |
| de (west) against su (1491, 1651) | 9 / 30 / 1 | 5.8 min | 18 / 20 / 2 | 5.8 min |
| su (west) against de (1531, 1691) | 25 / 12 / 3 | 6.7 min | 22 / 10 / 8 | 8.9 min |
| us against de, uk against su, us against uk (2v2) | 17 / 21 / 2; 31 / 6 / 3 | 8.0; 5.9 min | 22 / 14 / 4 | 6.1 min |
| hard: de against su (1v1, 1771), su against de (2v2, 1811) | 15 / 23 / 2 | 8.5 min | 23 / 7 / 10 | 9.9 min |

With mixed factions the faction decides (the Soviet army beats the German
one from either side, the British the Soviet), not the side. With equal
factions **1v1 is even** (49 % west over 152 decided games), but the
factions spread (su 30 % west, uk 63 %); **2v2 leans west** (66 % over 135
games, every faction 57–76 % west). The map is mirror-symmetric (test:
heights, terrain, objects, path cells, path costs within 2 %) and the
north and south camps of a team are the images of the other team's; the
lean comes from outside the map (on the other west-against-east maps the
tournaments since prompt 136 lean east, here in 2v2 west: the order of the
players and the 8 m vision cells, which lie 2 m off the axis, are the
known asymmetries) [open: not bent into the map, as the user decided].

**Length** (the prompt's aim: clearly shorter than on the 2 km maps): the
same seeds and factions on the 2 km maps with four camps, normal against
normal, 20 minutes:

| Map | 1v1 su / uk | 2v2 su / uk |
|---|---|---|
| `height_steps` (1.2 × 1.0 km) | 4.8 / 5.1 min | 5.4 / 4.2 min |
| `pit_hill` (2.0 × 2.0 km) | 8.9 / 7.4 min | 6.4 / 7.9 min |
| `kessel_lake` (2.0 × 2.0 km) | 8.6 / 7.0 min | 6.8 / 6.2 min |

A decided game takes 17–47 % less time than on the 2 km maps (about a
third less on average); de against de lasts longest here too (9 min; on
the 2 km maps such games often run into the time limit).

**Ways, levels** (traced games, `--trace 200`, five pairs of games: 1v1 su,
1v1 hard de/su, 2v2 de, 2v2 uk, base mode de/su with `--trace 600`; unit
positions classified by level and way, script in
`build/height_steps/design/trace_levels.py`):

- *The camps' ledges* are the AI's only regular climb: every army drives
  down the two ledges of its pulpit (70–170 positions a player on them).
- *Plateaus*: in battle mode rarely (22 of 1 793 positions in one 2v2 uk
  pair, none in the others); in base mode 17 / 20 positions a player (the
  plateau serpentine). The AI does not hold a plateau.
- *Summit*: never on the top; three positions of one player on a
  serpentine in a 2v2 de game (passing). The AI does not take the summit
  or its fortress, as on `pit_hill` and `red_canyon` (heights and their
  supply points).
- *Tunnel*: used through the path search: 2 positions in the bore in a 2v2
  uk game (the north-west player on his way south), 22 / 12 in base mode.
  The AI neither blows nor clears portals (prompt 148).
- *Stair paths and climbs*: infantry on the summit's stair path in base
  mode (14 positions); in battle mode none.
- Fighting happens in the valley between the camps and the village and on
  the mine's knoll; no unit stuck at a wall, a ford or in the tunnel was
  seen.

[open: the AI takes neither summit nor plateaus nor uses the heights for
observers, and drives through the tunnel only when it is its shortest way;
2v2 leans west (outside the map); no AI changes in prompt 149]

### Red canyon (prompt 146)

`red_canyon` (6.0 km × 4.0 km, a red rock upland cut by a forked canyon
for twelve players, not symmetric; team 0 west (even players), team 1 east
(odd players); four steel bridges, three fords in the canyon floor, 14
descents, every table reached over two ledges; 1v1 player 0 at the west
edge against player 1 at the east edge, 5.35 km apart) needed no AI
change; measured on 29.11.2026 on the Mac mini (M1) of the session, battle
mode, `--max-ticks 36000` (30 min), `--jobs 7`, `--verbose`, sides
alternating every game (A plays team 0 in even games, team 1 in odd ones),
equal AIs and equal factions, wins west / east / timeouts:

| Pairing | de | su | us | uk | west share of decided games | mean length of decided games |
|---|---|---|---|---|---|---|
| 6v6 normal vs normal, 10 games each (seed 1461) | 0 / 0 / 10 | 1 / 0 / 9 | – | – | 1 decided | 20 min |
| 3v3 normal vs normal, 10 games each (seed 1463) | 0 / 0 / 10 | 5 / 1 / 4 | – | – | 83 % (6 decided) | 22 min |
| 1v1 normal vs normal, 20 games each (seed 1465) | 7 / 6 / 7 | 6 / 2 / 12 | 14 / 1 / 5 | 9 / 5 / 6 | **72 %** (50 decided) | 19 min |

The 6v6 and 3v3 series with US and British armies were left out: a series
of ten games of 6v6 or 3v3 takes six minutes of the machine, which the
session shared with two others (one lock for heavy work), and with every
German game of both undecided they would have added timeouts, not balance
[open]. The AI thinks 35–54 µs per tick on average for all twelve (de /
su), 13–15 µs for six and 3 µs for two. Five games were traced (`--trace`,
the living units and every AI's plan every 1–4 minutes;
`build/red_canyon/perf/`, not in the repository): 6v6 su seed 1461, 3v3 de
seed 1463, 1v1 su seed 1465, 1v1 us seed 1472 (also its first seven
minutes every 20 s).

**Most games time out.** 19 of 20 games of 6v6, 14 of 20 of 3v3 and 30 of
80 of 1v1 run into the 30-minute limit; the decided ones take 16–22
minutes on average. The camps lie at the edges of a 6 km map and the
armies move slowly: in the traced 1v1 games each army needs 8–12 minutes
from its camp table to the island (about 2.2 km: down a ledge, staging, a
line attack on the enemy's start, then marching towards it); in the traced
German 3v3 the tanks of the west's first camp covered 1.3 km in 24
minutes, from minute 16 in the phase `Stage` towards enemy camps 5 km
away, and no unit of either team crossed the canyon (in all ten German 3v3
games not one unit stood on the other side at the end, and the teams lost
12 of 600 units). This is the open point of prompt 143 (twelve AIs on a
6 km map with the starts at the edges do not meet), here also with six.

**6v6: the teams split and meet at the north and the south bridge.** In
the traced game every AI attacks the nearest enemy camp, and those are the
inner camps by the canyon: players 0, 4 and 8 (west) go for camp 9
(south-east), players 2, 6 and 10 for camp 11 (north-east), the east's
players for camps 8 and 10 in mirror. So both teams' halves converge on
the south and the north bridge; from minute 12 the southern halves fight
round the south bridge (every southern AI's target within 200 m of it for
the last 18 minutes), the northern halves 350–650 m east of the north
bridge. Units take the descents (34 of each team on the canyon floor at
minute 28) and the east reaches the island (20 units). The outer camps are
never attacked: in the German series the six outer camps 0–5 kept all ten
units in every game, the losses fell on camps 6–11, the ones nearer the
north and the south bridge.

**1v1: the west wins 72 % of the decided games**, beyond the 60 % of the
prompt and opposite to the east bias of the other West-against-East maps.
The US series (14 / 1 / 5) shows how: 12 of the 14 western wins came after
14–15 minutes, each with 9–11 of 11 units left against none of the east's
tanks (two more after 21–23 minutes). In the traced game (seed 1472) both
armies come down the inner ledge of their camp table; the ledges are
point-mirrored and free of objects, but the eastern column needs about
170 s from the top to the foot, the western one about 110 s. After seven
minutes without contact both AIs send a reconnaissance flight to the
enemy's start (prompt 033): the west's finds the whole eastern army still
500–700 m from its camp, the east's only the two rifle squads the west
left at home, because the western tanks are already 1 km out. From then on
the western army's front follows the eastern army (phase `Hold`), while
the eastern one marches on towards the western camp (`Free`) and runs into
the waiting Shermans on the island south of the summit: nine tanks lost
against one. The traced Soviet game starts the same way (the west knows
12 eastern units, the east 2) and ends in a standoff at the west bridge:
from minute 22 the rest of both armies stand on either side of it (the
western one partly down on the floor under the bridge, the eastern one on
the island), neither crosses. So the side bias here comes from the first
minutes (who is off its table first), multiplied by the reconnaissance
flight; why the eastern column is slower on its ledge was not found (the
camp objects on the table, the order in which the tanks take the ledge)
[open]. The map was not changed for it.

**Ledges, bridges, canyon, edges.** The path search and the AI use every
way of the map: the armies leave their tables over the ledges, cross all
four bridges, go down the descents to the terraces and the floor (at the
end of the nine Soviet 6v6 timeouts 87 units, crews not counted, stood on
the floor) and cross the island; fights happen at the bridges and on the
island between the arm bridges, and many timeouts end with the remains of
both sides facing each other at a bridge head. The AI does not seek the
edges, the summit or the tables as positions: at the end of all timeouts
242 units (crews not counted) stood on their own camp table, 41 on an
enemy camp table they had attacked and none on the summit or a ruin table,
as on `mesa_desert` and `taunus_fever`. [open: most games undecided after
30 minutes on this 6 km map (the choice of target of prompt 143, the
armies' slow staging); 1v1 72 % west (the slower eastern ledge descent and
the reconnaissance flight that follows it); 6v6 and 3v3 with US and
British armies not played; the AI does not take the summit, the edges or
the bridge heads as positions; no AI changes in prompt 146]

### Twelve players (prompt 143)

`just ai-tournament --teams 6v6` (two teams of six; the default map for
more than six players is `test_huge`), `--teams 4x3` (four teams of three)
or `--teams 3x4`: player p is on team p % teams, A plays the team of player
0 (even games) or 1 (odd games), B every other team; `--verbose` names the
winning team per game. No AI change was needed: twelve AIs already think
in turns (`Ai::wants_think`, player p when `tick + 3 p` is a multiple of
the interval: at most two of twelve hard AIs in the same tick, normal ones
never), and the allies, homes and barrages work per team. Measured on
29.11.2026 on the Mac mini (M1), release, normal against normal, all
Soviet (`--factions su,su,su,su,su,su`), `--max-ticks 36000`, `--jobs 6`:

| Map, teams | Games | Wins by team (team of the map's starts) | Timeouts | Mean length | AI per tick, all twelve |
|---|---|---|---|---|---|
| `test_huge` 6v6 (seed 1001) | 20 | south (players 0, 2, …) 14, north 6 | 0 | 295 s | 89 µs |
| `test_huge` 4x3 (seed 1101) | 20 | team 1 (0, 4, 8) 2, team 2 (1, 5, 9) 2, team 3 (2, 6, 10) 8, team 4 (3, 7, 11) 5 | 3 | 593 s | 43 µs |
| `test_huge` 3x4 (seed 1201) | 20 | team 1 (0, 3, 6, 9) 1, team 2 (1, 4, 7, 10) 4, team 3 (2, 5, 8, 11) 15 | 0 | 309 s | 61 µs |
| `test_huge` 6v6, hard against hard (seed 1401) | 10 | south 2, north 8 | 0 | 241 s | 156 µs |
| `test_huge_city` 6v6, west against east (seed 1301) | 20 | – | **20** (after 30 min, almost no losses) | – | 51 µs |
| `test_huge_city` 1v1 (seed 1501, for comparison) | 4 | east 4 | 0 | 713 s | 7 µs |

**Reading the numbers.** `test_huge` is a measuring map: all twelve starts
lie within 150 m of the center (six per side in two rows), so the demo
armies meet at once. Every game but the timeouts ended with one team left
and no AI ordered an attack on an ally (`crates/ai/tests/twelve_players.rs`
plays twelve hard AIs to a win in two, three and four teams). Who wins
follows the starts, not the teams: with four teams of three, teams 3 and 4
(the second rows) won 13 of 17 decided games, because the front rows
fight first; with three teams of four the team with players on both rows
of both sides (2, 5, 8, 11) won 15 of 20. The south side of `test_huge`
won 14 of 20 in 6v6: the map is generated, not mirrored (the river and the
woods differ north and south of the meadow); nothing was changed for it
[open: a twelve-player map for play needs its own balance, prompt 145].
The AI thinks 43–156 µs per tick for all twelve on average, peaks of a
few milliseconds when several plan at once (the tournament ran beside
other work, so the peaks are not clean).

**Twelve AIs on a 6 km map with the starts at the edges do not meet.** On
`test_huge_city` (six starts at the west edge, six at the east edge, 5 km
apart) all 20 games of 6v6 ran into the 30-minute limit with almost every
unit alive, while 1v1 on the same map is decided within 8–22 minutes. A
traced game (`--games 1 --trace 6000`) shows why: every AI of a team
heads for the same nearest enemy home (team west for the south-east
corner, team east for the north-west), so the two masses cross the map on
different ways, miss each other, find the enemy starts empty and turn to
the next home. This is the AI's choice of target, not the time budget or
the path search [open, before prompt 145: on a large map the AIs of a
team should go for the enemy armies they know, or the team should split
its targets; prompt 145 also asks for a tournament].

### Hedgerow coast (prompt 147)

`hedgerow_coast` (6.0 km × 4.0 km, twelve players, 6 against 6 west
against east, mirror-symmetric: a beach under a dune step, behind it the
bocage of 275 fields a side enclosed by hedgerow banks that vehicles pass
only through their gaps; docs/MAPS.md) needed no AI change and got none
(the prompt says not to change the AI). The AI drives through the bocage
with the ordinary path search: the path grid closes every cell a bank
overlaps, so a planned route for a tank is a route through gaps, and its
infantry walks straight over the banks (at 15 % speed in them). Measured
on 29.11.2026 on the Mac mini (M1) of the session, battle mode (the demo
armies at the starts), `--max-ticks 36000` (30 minutes), `--jobs 6`,
`--verbose`, sides alternating every game (every pairing also played with
swapped sides):

| Pairing | Games | Wins west / east / timeouts | West share of decided games | Mean length of decided games | Units left per game, west / east | AI per tick |
|---|---|---|---|---|---|---|
| 6v6 normal, de against su (seed 1471) | 12 | 0 / 0 / **12** | – | – | 42.1 / 47.2 | 68 µs (max 7.9 ms) |
| 3v3 normal, de against su (seed 1571) | 16 | 3 / 4 / 9 | 43 % | 24 min | 10.2 / 14.9 | 24 µs |
| 3v3 hard, su against us (seed 1871) | 10 | 3 / 6 / 1 | 33 % | 19 min | 11.7 / 14.7 | 45 µs |
| 2v2 normal, de against su (seed 2071) | 16 | 9 / 3 / 4 | 75 % | 22 min | 9.8 / 6.7 | 14 µs |
| 1v1 normal, de against su (seed 1671) | 20 | 11 / 8 / 1 | 58 % | 9 min | 4.1 / 4.8 | 6 µs |
| 1v1 normal, us against de (seed 1771) | 12 | 2 / 7 / 3 | 22 % | 15 min | 3.4 / 6.2 | 6 µs |
| 1v1 hard, de against su (seed 1971) | 20 | 2 / 6 / 12 | 25 % | 23 min | 4.7 / 5.2 | 12 µs (max 26 ms) |

Over all decided games the west wins 30 and the east 34 (47 %), but the
pairings spread widely: 2v2 normal leans west (75 %), 1v1 hard (25 %),
1v1 normal with the Americans (22 %) and 3v3 hard (33 %) lean east, as on
the other West-against-East maps. The map was not changed for it (the
user's decision on the east side bias: report it, do not bend maps).

**What the games show** (where the units stand at the end of every game,
from the `--verbose` positions and the map's terrain):

- *The AI finds the gaps.* In 6v6, 188 of the 801 tanks left stood in
  bocage fields at the end, 415 on roads and lanes, 192 on grass (camps,
  the strip behind the dune, meadows), 6 on the open fields: the tanks
  leave the ways through the gaps. In 3v3 they stay on the ways (117 of
  173 on roads and lanes, 2 in bocage fields).
- *Tanks do not jam at the gaps, they fight on the ways.* 79 of the 801
  tanks left in 6v6 were immobile, all from hits on their tracks; most
  fights run along the coast road between the camps behind the beach (a
  western Panzer IV group ended at x = 373 on the coast road beside the
  eastern camp). No count of stuck units was traced.
- *The infantry does not use the banks on purpose.* It walks the straight
  line over banks and fields and ends on grass and lanes as often as in
  the fields (6v6: 126 of 608 squads and crews in bocage fields); it does
  not take cover behind a bank or wait at a gap.
- *Nobody blasts gaps:* the engineers' `DemolishObject` order of prompt
  147 is the player's only.
- *6v6 ends in a stalemate* (12 of 12 games after 30 minutes, every
  player still with units, as on `test_huge_city`): the twelve AIs spread
  over the map in small fights and do not concentrate; 3v3 half the time;
  1v1 is decided in 9 minutes on average (camps 0 and 1, 1.6 km apart over
  the coast road).

[open: the AI does not wait in ambush at gaps or use the banks as cover,
does not blast gaps, and twelve AIs do not decide a game in 30 minutes;
the east bias of 1v1 hard and 3v3 hard (outside the map); no AI changes
in prompt 147]

### Alpine city (prompt 142)

`alpine_city` (4.0 km × 2.664 km, a town in an alpine valley for six
players, deliberately not symmetric: a river in a great bend under seven
bridges, no fords; each team holds camps on both banks: team 0 west
(players 0 west, 2 south-west across the river, 4 north-west), team 1
east (1 east, 3 south-east, 5 north-east on the north strip across the
river); the west holds the airfield and the shorter way to the fortress,
the east the old town and the station) needed no AI change; measured on
29.11.2026 on the Mac mini (M1) of the session, battle mode, `--max-ticks
36000` (30 min), `--jobs 6`, `--verbose`, sides alternating every game
(every pairing also played with swapped sides). Equal AIs and equal
factions, wins west / east / timeouts:

| Pairing | de | su | us | uk | west share of decided games | mean length of decided games |
|---|---|---|---|---|---|---|
| 3v3 normal vs normal, 20 games each (seed 601) | 5 / 10 / 5 | 7 / 9 / 4 | 6 / 9 / 5 | 3 / 7 / 10 | 38 % (56 decided) | 12 min |
| 3v3 hard vs hard, 10 games each (seed 701) | 3 / 1 / 6 | 3 / 4 / 3 | 5 / 3 / 2 | 3 / 5 / 2 | 52 % (27 decided) | 12 min |
| 2v2 normal vs normal, 20 games each (seed 201) | 9 / 9 / 2 | 1 / 12 / 7 | 14 / 3 / 3 | 8 / 8 / 4 | 50 % (64 decided) | 14 min |
| 1v1 normal vs normal, 20 games each (seed 101) | 8 / 12 / 0 | 10 / 9 / 1 | 15 / 3 / 2 | 11 / 8 / 1 | 58 % (76 decided) | 8 min |
| 1v1 hard vs hard, 10 games each (seed 301) | 6 / 2 / 2 | 0 / 10 / 0 | 1 / 7 / 2 | 3 / 6 / 1 | 29 % (35 decided) | 10 min |

2v2 and 1v1 normal lie within the prompt's 60 % for one side; 3v3 hard
too (52 %); **3v3 normal leans east (62 % of the decided games, 2 points
beyond the target)**, 1v1 hard leans east as on `clock_tower` (35 %),
`taunus_fever` (33 %) and `iron_tower`. The map was not changed for
balance (the user's decision on the east side bias: report it, do not
bend maps). What the 3v3 games show (two traced games, normal, seeds 619
de and 602 su, `--trace`): the allies work across the river: the
north-east player (east) walks along the north bank to the west quarter
without a bridge while the east's main army crosses at the fortress
bridge to join it, so in seed 619 two eastern armies met the north-west
player (west) alone on the north bank (the units left at the end confirm
the pattern over all 80 games: in the east's wins the north-east player
keeps 6.5 units on average, in the west's wins the north-west player only
2.7); the west player waited at the middle bridge, the south-west player
(west, on the east's bank) went to the middle bridge's east end. Both
sides cross over the three middle bridges and the bend bridge and fight
in and round the old town (up to 19 units of a team in it); no unit stood
in the fortress at any traced tick, the serpentine and the north drive
were not used (the AI does not seek the heights, as on `taunus_fever`).
Many 3v3 games time out (24 of 80 normal) with stragglers spread over both
banks. [open: 3v3 normal 62 % east (whether the joining of the north-east
player is the map's or the AI's, a series with the north camps moved
would tell); the AI does not take the fortress or put guns on it; 1v1
hard east bias (outside the map); no AI changes in prompt 142]

### Ochre city (prompt 145)

`ochre_city` (6.0 km × 4.0 km, the first map for twelve players: team 0
north-west (even players: north 1–4, west 1 and 2) against team 1 south-east
(odd players: south 1–4, east 1 and 2), the camps point-symmetric, the land
not; a river in a C round the inner city with eight bridges and the
avenue's bridge, no ford) needed no AI change; measured on 30.11.2026 on
the Mac mini (M1) of the session, battle mode (the demo armies: per player
eight tanks, two squads and two trucks), `--max-ticks 36000` (30 min),
`--jobs 6`, `--verbose`, sides alternating every game, equal AIs and equal
factions, 10 games per row. Wins north-west / south-east / timeouts:

| Pairing | su | de | north-west share of decided games | mean length of decided games | AI per tick, all players (max) | wall time per 10 games |
|---|---|---|---|---|---|---|
| 6v6 normal (seed 145601) | 4 / 4 / 2 | 0 / 2 / 8 | 40 % (10 decided) | 25 min | 29–41 µs (2.0–9.1 ms) | 290–360 s |
| 6v6 hard (seed 145701) | 4 / 3 / 3 | – | 57 % (7 decided) | 20 min | 65 µs (3.0 ms) | 240 s |
| 3v3 normal (seed 145301) | 4 / 4 / 2 | 4 / 4 / 2 | 50 % (16 decided) | 22 min | 12 µs (5.9–6.4 ms) | 160–210 s |
| 1v1 normal (seed 145101) | 5 / 0 / 5 | 3 / 5 / 2 | 62 % (13 decided) | 17 min | 2 µs | 100–130 s |
| 1v1 hard (seed 145201) | 1 / 3 / 6 | – | 25 % (4 decided) | 26 min | 4 µs | 120 s |

**Reading the numbers.** Unlike `test_huge_city` (prompt 143: 20 of 20
games 6v6 undecided, the two teams missed each other), the twelve AIs of
`ochre_city` meet and decide most 6v6 games with Soviet armies (8 of 10
normal, 7 of 10 hard, 20–25 minutes): the river lets both teams into the
city only over its bridges, so the armies that head for the enemy homes
cross at the same few places and run into each other. With German armies
8 of 10 games 6v6 normal ran into the time limit, mostly with every army
reduced to its two trucks or a tank or two (units left 2–10 per player):
the remnants do not find each other's camps 2–5 km apart in time.
Two traced games (`--games 1 --trace 1200`, 6v6 normal; positions per
minute, `build/ochre_city/trace_areas.py`, not in the repository): in seed
145601 (Soviet, the south-east won after 16 minutes) the armies of south 3
and south 4 (on the north-west's land) and the main armies of the
south-east enter the inner city within 5–8 minutes and go on over the
stadium and west bridges onto the west bank, where they beat the armies of
west 1 and west 2; the army of north 4 waits on the north strip, and the
north-west's armies cross the river only briefly (10 units in the inner
city in minutes 10–12). In seed 145603 (German, timeout) both teams keep
their armies at home for ten minutes, then meet in the inner city (8–25
units of each team there from minute 13 to 25), move on to the other
side's camps across the river (the north-west into the south-west quarter,
the south-east onto the west bank) and end with 50 / 47 units spread over
four areas. So six AIs of a team do not work together beyond heading for
the same enemy homes; they get over the bridges; the fighting gathers in
the inner city and on the west bank, not at a single bridge; standstills
come from armies that wait at home and from remnants wandering between the
far camps.

The sides are even in 3v3 (50 %) and 6v6 (40 % and 57 %); 1v1 normal leans
to the north-west (62 %, 2 points over the target of 60 %, 13 decided
games) and 1v1 hard to the south-east (1 of 4 decided games north-west,
six timeouts); with ten games per row both lie within what chance gives.
The map was not changed for balance (the user's decision on the east side
bias: report it, do not bend maps; here the south-east is the "east").
[open: 6v6 timeouts with German armies (remnants do not find the far
camps); larger series per pairing; no AI changes in prompt 145]

### Taunus fever (prompt 140)

`taunus_fever` (3.6 km × 2.4 km, a spa town in wooded low mountains,
deliberately not symmetric: the west holds the high mountain with its
serpentine and the shorter way to the castle ruin, the east the old town,
the station and the main road; team 0 west, team 1 east; 1v1 player 0
north-west against player 1 north-east) needed no AI change; measured on
29.11.2026, battle mode, `--max-ticks 36000` (30 min), `--jobs 4`,
`--verbose`, sides alternating every game (every pairing also played with
swapped sides). Equal AIs and equal factions, wins west / east / timeouts:

| Pairing | de | su | us | uk | west share of decided games |
|---|---|---|---|---|---|
| 1v1 normal vs normal, 20 games each (seed 101) | 8 / 9 / 3 | 8 / 9 / 3 | 8 / 11 / 1 | 13 / 7 / 0 | 51 % (73 decided) |
| 2v2 normal vs normal, 10 games each (seed 201) | 7 / 1 / 2 | 4 / 5 / 1 | 2 / 3 / 5 | 3 / 6 / 1 | 52 % (31 decided) |
| 1v1 hard vs hard, 10 games each (seed 301) | 7 / 2 / 1 | 2 / 8 / 0 | 3 / 7 / 0 | 1 / 9 / 0 | 33 % (39 decided) |

1v1 normal and 2v2 lie within the prompt's 60 % for one side, so the map
was not changed for balance (the one balance change was made before: a
forest road from the north-east camp into the old town, so that the first
east start reaches the castle gate at most 15 % later than the first west
start; test `taunus_fever_drive_test`). Hard against hard leans east (26 of
39 decided games), the same 1v1 hard east bias as on `clock_tower` (35 %
west) and `iron_tower`, which was larger still on a fully symmetric
variant of that map: it comes from outside the map, not from the town or
the mountain. 2v2 games are decided after 10–20 minutes. The AI drives the
serpentine and the castle drive like any road when its orders lead there,
but it does not seek the heights: at the timeouts no unit stood on the
summit, the ridge's shoulder or in the castle; the fights run along the
heights road, the old town and the north quarter. [open: the AI does not
take the castle, the summit or the ridge as positions and does not put
its guns on the heights; 1v1 hard east bias (outside the map); no AI
changes in prompt 140]

### The clock tower (prompt 138)

`clock_tower` (3.6 km × 2.4 km city map, point-symmetric but for the
landmarks: council hall, palace and church in the west against station,
big wheel and power station in the east; a river in a Z with five bridges
and a strip of each land beyond the other's flank; team 0 west, team 1
east; 1v1 player 0 north-west corner against player 1 south-east corner)
needed no AI change; measured on 29.11.2026, battle mode, `--max-ticks
36000` (30 min), `--jobs 4`, `--verbose`, sides alternating every game
(so every pairing is also played with swapped sides). Equal AIs and equal
factions, wins west / east / timeouts:

| Pairing | de | su | us | uk | west share of decided games |
|---|---|---|---|---|---|
| 1v1 normal vs normal, 20 games each (seed 101) | 2 / 5 / 13 | 8 / 10 / 2 | 7 / 6 / 7 | 10 / 2 / 8 | 54 % (50 decided) |
| 1v1 hard vs hard, 10 games each (seed 301) | 3 / 1 / 6 | 3 / 3 / 4 | 0 / 2 / 8 | 0 / 5 / 5 | 35 % (17 decided) |
| 2v2 normal vs normal, 10 games each (seed 201) | 3 / 3 / 4 | 3 / 4 / 3 | 4 / 6 / 0 | 4 / 3 / 3 | 47 % (30 decided) |

1v1 normal and 2v2 lie within the prompt's 60 % for one side: neither the
west's landmarks (palace, council hall, church) nor the east's (station,
power station) decide the games. Hard against hard leans east (11 of 17
decided games), like the 1v1 east bias of `iron_tower`, which was larger
still on a fully symmetric variant of that map (prompt 136): it does not
come from the landmarks. Many 1v1 games end in a timeout: the starts lie
3.2 km apart diagonally behind the river (on `iron_tower` the armies were
traced passing each other on different bridges; here not traced). The
AI gets over the bridges and through the ring and grid streets (2v2 games
are decided in 10–19 minutes); it has no notion of the strips and does
not take houses or landmarks. [open: the AI neither uses the strips as a
flank nor secures them; 1v1 hard east bias (also on `iron_tower`, outside
the map); no AI changes in prompt 138]

### The iron tower (prompt 136)

`iron_tower` (3.6 km × 2.4 km city map, point-symmetric but for the
landmarks: palace and garden in the west, tower, park and quadrangle in the
east; team 0 west, team 1 east; 1v1 player 0 north-west against player 1
south-east) needed no AI change; measured on 29.11.2026, battle mode,
`--max-ticks 36000` (30 min; at 18 000 nearly every game timed out),
`--jobs 4`, `--verbose`, sides alternating. Equal AIs and equal factions,
wins west / east / timeouts:

| Pairing | de | su | us | uk | west share of decided games |
|---|---|---|---|---|---|
| 1v1 normal vs normal, 20 games each (seed 101) | 12 / 6 / 2 | 6 / 11 / 3 | 1 / 18 / 1 | 5 / 15 / 0 | 32 % (74 decided) |
| 1v1 hard vs hard, 10 games each (seed 301) | 1 / 9 / 0 | 2 / 8 / 0 | 5 / 1 / 4 | 7 / 3 / 0 | 42 % (36 decided) |
| 2v2 normal vs normal, 10 games each (seed 201) | 1 / 7 / 2 | 4 / 2 / 4 | 5 / 1 / 4 | 4 / 3 / 3 | 52 % (27 decided) |
| 1v1 normal on a fully symmetric variant (no `[[unmirrored]]`: the north halves of garden and park turned onto the south), 20 games each | 0 / 19 / 1 | 0 / 17 / 3 | 0 / 13 / 7 | 8 / 11 / 1 | 12 % (68 decided) |

2v2 is even. In 1v1 the east start wins about two thirds, more than the
60 % the prompt allows; but on the variant without the landmark exception
(every part of the map the image of another) the east wins 88 %, so the
east's edge does not come from the tower and the park: the landmarks even
narrow it. The 1v1 armies do not meet in the middle: both take their ring
boulevard over a ring bridge (north army y = −551, south army y = 553),
pass each other on the far bank and drive round the rings to the other
start; the side whose army turns back first fights at home (traced, us
seed 102: the west army arrived 570 m earlier at the east start, the east
army turned back and won in its own quarter). [open: the 1v1 side bias
lies outside the map (player order, the vision grid's 2 m offset against
the symmetry in narrow streets); the AI does not fight for the middle
bridge, the islands or the landmarks in battle mode, and its squads did
not take houses (they stay in the start parks, no house within 30 m); no
AI changes in prompt 136]

### The desert plateau (prompt 133)

`desert_plateau` (4 km × 4 km, point-symmetric, nine plateaus with ramps,
two wadis with bridges and fords) needed no AI change; measured on
25.11.2026, `--jobs 4`, sides alternating, wins A / B / timeouts:

| Pairing | Games | Result | Side |
|---|---|---|---|
| battle, hard vs normal, default armies (`--max-ticks 18000`) | 10 | 0 / 0 / 10 | all timeouts, 5–10 units a side left |
| battle, normal vs normal, us against us | 10 | 1 / 0 / 9 | nine timeouts |
| battle 2v2, normal vs normal | 6 | 3 / 3 / 0 | the west team wins all six in 5 min (default armies: de west) |
| base, normal vs normal (`--max-ticks 36000`) | 4 | 0 / 0 / 4 | all timeouts, 82–88 units a side |

In 1v1 the armies hardly meet on the open 4 km plain within 15 minutes
(the first starts lie diagonally 4.0 km apart, behind the wadis); in 2v2
the default factions decide. The AI drives over bridges and fords (the
2v2 games are fought in the middle strip) but does not take plateaus or
oases. Both starts of a team were not compared with equal factions [open:
whether the start behind the wadi and the one in the open middle strip
are equally strong; AI for ramps, plateaus and fords is not part of
prompt 133].

### The meander valley (prompt 132)

`meander_valley` (4 km × 4 km, point-symmetric, a river in tight loops
between two groups of mesas with winding ramps) needed no AI change;
measured on 25.11.2026 (before the bunkers moved to the valley edges),
`--jobs 4`, sides alternating, wins A / B / timeouts:

| Pairing | Games | Result | Side |
|---|---|---|---|
| battle, hard vs normal, default armies (`--max-ticks 18000`) | 10 | 2 / 7 / 1 | north-west (de) 7, south-east 2 |
| battle, normal vs normal, us against us | 10 | 5 / 2 / 3 | north-west 4, south-east 3 |
| battle 2v2, normal vs normal | 6 | 1 / 0 / 5 | five timeouts |
| base, normal vs normal (`--max-ticks 36000`) | 4 | 0 / 0 / 4 | all timeouts, 81–87 units a side |

The default armies lean to the north-west (faction), equal factions are
even; 2v2 and base games end without a decision in 15 and 30 minutes. The
AI drives over the bridges (the decided games are fights in the valley),
but it does not take the mesas: it knows neither the ramps as places nor
the gun rings on the tops [open: AI for ramps, tops and river crossings
is not part of prompt 132].

### The battery heights (prompt 131)

`battery_heights` (4 km × 4 km sketch map, point-symmetric, west against
east, a river with three bridges between two pairs of wooded heights with
prepared gun positions) needed no AI change; measured on 25.11.2026,
`--jobs 4`, sides alternating, wins A / B / timeouts:

| Pairing | Games | Result | Side |
|---|---|---|---|
| battle, hard vs normal, default armies (`--max-ticks 18000`) | 10 | 5 / 5 / 0 | side 0 (west, de) wins all ten in 6–13 min |
| battle, normal vs normal, us against us | 10 | 5 / 3 / 2 | west 4, east 4 |
| battle, normal vs normal, de against de | 10 | 0 / 1 / 9 | nine timeouts with 4–10 units a side left |
| battle 2v2, normal vs normal | 6 | 2 / 4 / 0 | west 5, east 1 |
| base, normal vs normal (`--max-ticks 36000`, 30 min) | 6 | 0 / 0 / 6 | all timeouts, 85–88 units a side left |

So the default armies (de west, su east) decide the battle by faction,
not by the map; with equal factions the sides are even (us) or no side
gets across (de). In base games both AIs build up to about 87 units and
never attack within 30 minutes. They build some artillery (a game traced
at the end: the west 6 medium mortars, a Panzerwerfer, a Sturmpanzer, 3
PaK 40; the east 8 medium mortars, a Katyusha, two ZiS-3) but no field
howitzers, and they do not move guns to the prepared positions on the
heights (the AI knows no gun positions) [open: AI for artillery positions,
observers and river crossings is not part of prompt 131].

### The river fork front (prompt 125)

(Measured on the first layout of the map; the second layout of 24.11.2026,
with the west front along the main river, has not been measured.)
`river_fork_front` (3.6 km × 2.0 km sketch map, **deliberately not
symmetric**: team 0 north-east on wavy heights, team 1 south-west on the
plain, two trench systems across a fork of three rivers) needed no AI
change; measured on 24.11.2026. Battle mode, `--max-ticks 18000`
(15 min), sides alternating every game, `--jobs 4`. Since prompt 125 the
`--verbose` lines of `ai-tournament` name the winning side (`side 0` /
`side 1`), so equal AIs measure the map's side balance.

The default armies (de north, su south) carry a faction bias (as on
`river_front`), so the balance was measured with equal factions on both
sides, equal AIs, wins north / south / timeouts:

| Version | normal vs normal, 4 factions × 40 games (de, su, us, uk each on both sides) | hard vs hard, 4 × 20 | north share of decided games |
|---|---|---|---|
| first draft (crest 26 m, south starts y = 900; 20 games each) | 35 / 18 / 27 | 12 / 7 / 21 | 66 % (normal), default factions 17 / 0 |
| crest 18 m | 63 / 37 / 60 (seed 101) | 35 / 23 / 22 | 62 % |
| crest 18 m, south starts y = 760 | 24 / 46 / 90 | 3 / 23 / 54 | 28 % |
| **final**: crest 18 m, south starts y = 830 | 51 / 54 / 55 (seed 101), 54 / 46 / 60 (seed 901), de and uk 41 / 8 / 31 (seed 501) | 18 / 14 / 48 | **57 %** (normal, 254 decided), 56 % (hard) |

So no side wins clearly over 60 % over all factions, but single factions
lean one way: us north 36 / 11, su south 23 / 47, uk north 51 / 20, de
even 36 / 30 [provisional; the outcome reacts strongly to small changes:
moving the south starts by 70 m turned 61 % north into 72 % south, the
games are deterministic and a slightly different first contact grows].
Other pairings (final map): hard vs normal 9 / 5 / 6 (wins north /
south / timeouts; hard won 50 %, normal 20 %), normal vs easy 14 / 4 / 2
(normal 60 %, easy 30 %), hard vs passive 4 / 0 / 6 (the attacker only
wins from the heights; 6 timeouts), default armies normal vs normal
14 / 3 / 3; 2v2 normal vs normal de 1 / 2 / 7, uk 3 / 5 / 2, hard vs
normal 3 / 0 / 3. Many games run out of time: the armies take routes
through different sectors between the rivers (the north tanks down the
east lane, the south ones up through the west), meet late and the
attacker of a start fails against the defender. [open: AI for attacks
over rivers and against heights, and for the trenches and gun positions,
is a prompt of its own (not part of prompt 125)]
`just stuck-audit --map river_fork_front`: 145 group orders, 464 units,
all arrived.

### The trench line (prompt 124)

> Measured on the first layout of the map (two straight trench lines). The
> second layout (ring, diagonal brook, jagged trenches; docs/MAPS.md) is not
> measured again yet.

`trench_line` (2.4 km × 2.0 km sketch map, point-symmetric, two trench
systems with wire and a cratered no man's land between them, two lanes
for vehicles; team 0 north, team 1 south) needed no AI change; measured on
23.11.2026. Battle mode, `--max-ticks 18000` (15 min), sides
alternating, `--jobs 4`, win rate A / B / timeouts, 1v1 (start 0
north-west against start 1 south-east): hard vs normal 50 / 40 / 1, hard
vs passive 50 / 20 / 3, normal vs easy 60 / 40 / 0, normal vs normal
(20 games) 40 / 55 / 1; 2v2 hard vs normal (6 games) 16 / 50 / 2. The
attacker has a hard time: even against the passive AI three games of ten
run out of time. The armies cross no man's land through the lanes (the
path search takes the firm grass: a traced game sends the tanks of
both sides down the west lane) and the infantry through the wire gaps;
nobody uses the trenches as positions on purpose. Base mode (hard vs
normal, 2 games of 30 minutes) ends in a **standstill** (both timeouts),
as on `river_front`. [open: AI for trench fighting, breakthroughs and
the gun positions is a prompt of its own (not part of prompt 124)]
`just stuck-audit --map trench_line`: 95 group orders, 304 units, all
arrived.

### The river front (prompt 123)

`river_front` (3.6 km × 2.0 km sketch map, mirror-symmetric north against
south over a broad river with three islands and ten long stone bridges,
four prepared gun positions per side; team 0 north, team 1 south) needed
no AI change; measured on 23.11.2026. Battle mode, `--max-ticks 18000`
(15 min), sides alternating, `--jobs 4`, win rate A / B / timeouts. 1v1
(start 0 north-west against start 1 south-west, 1.6 km apart): hard vs
normal 50 / 50 / 0, hard vs passive 70 / 30 / 0, normal vs easy
60 / 40 / 0, normal vs normal 50 / 40 / 1 (10 games each). 2v2 (6
games): hard vs normal 50 / 50 / 0, normal vs normal 66 / 33 / 0. The
battle armies (eight tanks and two rifle squads, no artillery) cross
over the west island (both its bridges) and fight at the bridgeheads;
games end after 4–8 minutes. `just stuck-audit --map river_front`: 110
group orders, 352 units, 348 arrived, 3 still on the way, one rifle
squad gave up at the south end of the west end bridge (another unit in
the way).

Base mode (hard vs normal, 4 games of 30 minutes, `--max-ticks 36000`)
ends in a **standstill**: every game ran out of time with 74–87 units a
side, and each side kept 94 % of its units on its own bank (north 296
of 315 counted units, south 301 of 319). The AI builds mortars and
rocket launchers (no howitzers) and keeps them with the army on its own
bank (26 and 37 indirect units, none on the islands); it does not use
the prepared gun positions (the artillery follows the army at 80 m,
`crates/ai/src/artillery.rs`) and fires no counter-battery. [open: AI
for gun positions, counter-battery fire and river crossings is a prompt
of its own]

**Side bias of equal AIs.** Although map, open path cells and path
costs are mirrored exactly (test), equal AIs do not win equally often on
both sides, and the side depends on the factions: normal vs normal, 20
games each, wins north / south: default armies (de north, su south)
2 / 16, `--factions de,su` 18 / 2, `su,de` 11 / 9, `de,de` 10 / 9,
`su,su` 8 / 10; `us,us` (40 games) 31 / 9, while `us,us` on
`test_small`, `city_large` and `river_fields` gives 15 / 25, 17 / 22
and 16 / 24 for player 0 / 1. The map is not the cause; small
differences (the vision grid lies 2 m off the mirror axis, the path
search may pick another of two nearly equal routes on the mirrored side,
units act in id order) grow in the deterministic games. [open: worth a
look at the AI's choice of crossing per side]

### The castle rock (prompt 127)

`castle_rock` (3.6 km × 3.4 km, a city on volcanic rocks: the castle on
its rock in the west, the old town on the ridge, the valley with the
railway, the new town, two hills in the east, a small river in the north;
starts **north against south-east**: team 0 in the parks beyond the river,
team 1 in the park at the foot of the big hill, 3.2–3.4 km apart) needed
no AI change. Battle mode, `--max-ticks 18000` (15 min), sides
alternating, `--jobs 4`, `--verbose` (win rate A / B / timeouts). 1v1:
hard vs normal 60 / 30 / 1, normal vs normal 50 / 30 / 2, hard vs passive
10 / 0 / 9, normal vs easy 50 / 50 / 0 (10 games each). 2v2 normal vs
normal 33 / 50 / 1 (6 games). Base mode (30 000 ticks): hard vs passive
0 of 4 won, 4 timeouts (the attacker does not finish the defender in 25
minutes). `just stuck-audit --map=castle_rock`: 130 group orders, 416
units, 415 arrived, one rifle squad gave up at the deck of a stone bridge
over the river.

What the AI does here: **the side decides, not the difficulty.** Of the
36 decided games the north (player 0) won 31: hard/normal 6 of 9,
normal/normal 8 of 8, normal/easy 10 of 10 (the easy AI wins every game
it plays from the north), 2v2 5 of 5. It is not the factions: with the
factions swapped (`--factions su,de`, normal vs normal) the north still
won 7 of 9. The path lengths to the supply points are even (0.5 km over
eight points), so the advantage lies in where the armies meet: in the
parks and the street grid between the river and the new town, nearer to
the north start, where the south-east arrives in columns through the
narrow streets of the old town, round the small hill and over the steel
bridge. No column was seen hanging in the valley or in the closes (the
stuck audit above; the closes are foot ways, not streets, and the valley
floor is open ballast and park, cut only under the steel bridge). The
castle and the summit play no part in battle mode. Against the passive AI
the hard attacker halts before the south-east start in nine of ten games
(the known pattern of the coastal heights). [provisional; open: move the
south-east start west or nearer to the old town and measure again]

### The landing gulf (prompt 121)

`landing_gulf` (5.0 km × 4.4 km, a gulf in the middle, a village at its
head, a plain behind it, hills on both sides; starts **hinterland against
coast**: team 0 on the plain in the north, team 1 west of the village and
on the coast plain) needed no AI change. Battle mode, `--max-ticks 18000`
(15 min), sides alternating, `--jobs 4`, win rate A / B / timeouts. 1v1
(start 0 on the plain against start 1 west of the village, 2.0 km
apart): hard vs normal 50 / 50 / 0, hard vs passive 80 / 10 / 1, normal
vs easy 80 / 20 / 0, normal vs normal 70 / 30 / 0 (10 games each; equal
AIs on alternating sides, so the side does not decide). 2v2 (6 games):
hard vs normal 50 / 50 / 0, normal vs normal 50 / 50 / 0. Base mode
(30 000 ticks): hard vs passive 3 of 4 won, 1 timeout. `just stuck-audit
--map landing_gulf`: 50 group orders, 160 units, all arrived (0 stuck).

What the AI does here: decided games end after 5–8 minutes on average
(mean 282–489 s); the beach plays no special part (there are no boats in
free play). Hard against normal is even here (10 and 6 games), where it
wins on most maps [provisional: small series].

### The rhine bridge (prompt 118)

`rhine_bridge` (3.0 km × 3.2 km, a town north of a river 140–160 m wide
with one steel bridge, the polder in the south; starts on both banks as
on `river_crossing`: team 0 west, team 1 east) needed no AI change.
Battle mode, `--max-ticks 18000` (15 min), sides alternating, `--jobs 4`,
win rate A / B / timeouts. 1v1 (both starts in the town north of the
river, 2.3 km apart): hard vs normal 60 / 30 / 1, hard vs passive
70 / 10 / 2, normal vs easy 50 / 40 / 1, normal vs normal 40 / 60 / 0
(10 games each). 2v2 (each team one start on each bank, 6 games): hard
vs normal 33 / 50 / 1, normal vs normal 50 / 33 / 1. Base mode (30 000
ticks): hard vs passive 4 of 4 won. `just stuck-audit --map
rhine_bridge`: 110 group orders, 352 units, all arrived (0 stuck).

What the AI does here: the 1v1 games end after 5–7 minutes of fighting
in the town; in 2v2 games the AIs use the bridge in both directions.
Hard vs normal in 2v2 is lost more often than won (6 games; the polder
starts are far from the town fight) [provisional]. Open: the computer
player does not hold or blow the bridge on purpose (as on
`river_crossing`).

### The river crossing (prompt 116)

`river_crossing` (3.6 km × 3.2 km, a town on a terrace, a river 250–400 m
wide with one long steel bridge, polder and meadows; starts on both
banks: team 0 west, team 1 east) needed no AI change. Battle mode,
`--max-ticks 18000` (15 min), sides alternating, win rate A / B /
timeouts. 1v1 (both starts on the south bank, 2.4 km apart): hard vs
normal 10 / 50 / 4, hard vs passive 70 / 30 / 0, normal vs easy
60 / 40 / 0, normal vs normal 30 / 30 / 4 (10 games each). 2v2 (each
team one start on each bank, 6 games): hard vs normal 16 / 33 / 3,
normal vs normal 33 / 0 / 4. Base mode (30 000 ticks): hard vs passive
4 of 4 won (the first geodata map where the attacker wins every base
game). `just stuck-audit --map river_crossing`: 100 group orders, 320
units, 317 arrived; one Tiger of a heavy group turned back beside the
south end of the bridge deck (it tried to get onto the deck from the
ramp road beside it, 204 re-plans) [provisional, open].

What the AI does here: games end early (mean 5–9 minutes in 1v1): the
two sides meet in the town and on the meadows south of the river; with
four players the AIs drive over the bridge in both directions (tank
crews of both teams at the bridgeheads after the games), so holding it
does not lock a team out (each team has a start on each bank).
Equal AIs (normal vs normal): of 10 games the west won 3, the east 1,
6 timeouts [provisional: the west's supply points are a little closer].

Open (not changed within prompt 116): the computer player does not
demolish or defend bridges on purpose, has no boats and sends no
paratroopers over the river; the hard AI loses more 1v1 games against
normal here than on other maps (the town fight, not the bridge).

### Balance (prompt 045)

Prompt 045 changed rule values the AI plays with (income, start account,
resupply cost, unit prices by range, a truck as start vehicle, more Soviet
and US tanks in battle mode when factions are chosen); the tables above
were measured before. Faction balance with equal AIs, the statistics per
unit type and the new tools (`just balance`, `just duel`) are in
[BALANCE.md](BALANCE.md). The AI weaknesses the statistics showed are
listed there under "Open" (useless Soviet AT squads built against armor,
lost engineers rebuilt again and again).

## Tests

- `crates/ai/tests/ai.rs`: Normal and Hard beat Passive in 6 of 6 games (both
  sides), Easy in 4 of 4; Passive gives no command; tournaments are
  reproducible; only own living units are commanded; a replay of an AI match
  plays back without the AI to the same end hash; the view leaks no hidden
  units.
- `crates/net/tests/hosted.rs`: a peer hosting a second player plays in sync
  with another peer (the result equals the scripted demo), frames from
  another peer for a hosted player are rejected, and single player with a
  hosted AI needs no peer.
- `just selftest` (flow test, match 3): the hard computer opponent beats tanks
  that hold fire; matches 1 and 2 play against the passive opponent; match 4
  (prompt 023) checks that the normal opponent builds in a base match.
- `crates/ai/tests/air.rs` (prompt 033): Normal calls bombers on a large
  group far from its own units, Easy does not; Hard builds light flak once
  it saw enemy aircraft.
- `crates/ai/tests/commander.rs` (prompt 051): Hard surrenders when its
  rifles see only tanks, the old Hard does not; Hard attacks a passive
  tank platoon from the flank, not along the direct line.
- `crates/ai/src/flank.rs` (prompt 110): flanked guns and tanks; the
  measurement `crates/ai/tests/flank_scenario.rs` (ignored, prints a
  table).
- `crates/ai/tests/economy.rs` (prompt 023): every level builds barracks
  and depot and produces units against the passive enemy; base matches
  between two AIs are reproducible and both sides build.
- `crates/ai/tests/twelve_players.rs` (prompt 143): twelve hard AIs on
  `test_huge` in two, three and four teams fight until one team has won,
  never attack an ally; the same match twice gives the same hashes.
- `crates/ai/src/support.rs` and `crates/ai/tests/support.rs` (prompt
  195): support vehicles hold behind their escorts, back off from the
  front, drive back without escorts, spare lone squads, fire at squads in
  houses and back off to reload; the village attack prints a table.

## Great Britain (prompt 117)

The computer plays `uk` with the same code as the other factions: its
production lists in `data/economy.toml` keep the slots the mixes index
(0 armoured car, 1 carrier, 2 medium tank, 3 tank destroyer, 4 heavy tank,
5 self-propelled gun, 6 truck, 7 AT gun, 8 howitzer). `uk` has no rocket
launcher, so the mixes build the heavy tank (Churchill VII) in its place.
British transports drop the airborne section (`paratroopers`,
`data/air.toml`).

`just balance --pairs uk-de,uk-su,uk-us` (hard vs hard, 20 games per row,
X / Y / undecided in percent), the final settings (Firefly in slot 2,
battle groups `uk = 112 %`):

| Mode | Map | uk – de | uk – su | uk – us |
|---|---|---|---|---|
| battle | test_small | 55 / 45 / 0 | 50 / 50 / 0 | 0 / 100 / 0 |
| battle | skirmish | 50 / 30 / 20 | 45 / 55 / 0 | 10 / 90 / 0 |
| base | test_small | 70 / 20 / 10 | 45 / 55 / 0 | 50 / 35 / 15 |
| base | skirmish | undecided (as every pairing, docs/BALANCE.md) | | |

Adjusted **[provisional]**: with the Cromwell in slot 2 the British won
only 13 % of the base matches (10 / 2 / 4 of 20 against de / su / us; the
Cromwell took 1.4 enemies per loss, the M4A3 4.6): the Sherman Firefly
(17-pounder) is in slot 2 now, the Cromwell further back. Battle groups of
118 % and 125 % were measured and rejected (uk–de 75 %, uk–su 95 %).
**Known imbalance:** in battle mode the Cromwell loses to the M4A3 (its
64 mm front is vertical, the Sherman's sloped); the catalog values stay.
Mirror tournament `--factions uk,uk`: hard vs passive 82 % (3 timeouts),
hard vs normal 35 / 65 (us,us for comparison: 57 % and 47 / 52).

## Open

- Twelve players on large maps (prompt 143): with the starts at the edges
  of a 6 km map the two teams miss each other (every AI of a team marches
  to the same enemy home on its own way; `test_huge_city` 6v6: 20 of 20
  games undecided after 30 minutes, 1v1 decided; `hedgerow_coast` 6v6
  (prompt 147): 12 of 12, with fights but without a decision). The choice of target
  needs to follow the enemy armies a team knows, or split the team's
  targets, before the twelve-player maps (prompts 145–147, 150). On
  `ochre_city` (prompt 145) the river funnels both teams over the same
  bridges and most 6v6 games are decided (8 of 10 with Soviet armies);
  with German armies 8 of 10 still time out, the remnants not finding the
  far camps.
  `red_canyon` (prompt 146, 6 × 4 km with a canyon and four bridges): 19
  of 20 games of 6v6, 14 of 20 of 3v3 and 30 of 80 of 1v1 undecided after
  30 minutes; the halves of the teams meet at the bridges and stand there.

- Red canyon 1v1 west bias (prompt 146): 72 % of the decided 1v1 games for
  the west (US 14 / 1), the opposite of the east bias below. The eastern
  column comes down its camp table's ledge slower (about 170 s against
  110 s on point-mirrored ledges), and the first reconnaissance flight
  (after seven minutes) then finds the eastern army near its camp and the
  western one gone, so the west waits for the east on the island. Why the
  column is slower is open; the map was not changed for it.

- Polder small (prompt 151): the AI fights over the stone bridges and in the
  town only; lock and weir (10 t) stay unused, the AI neither blows nor
  repairs bridges (as before). Equal-faction series are even overall
  (1v1 52 %, 2v2 46 % west), single factions spread from 16 to 75 % west.

- East side bias (since prompt 136): the tournaments on the West-against-East
  maps favor the east start in 1v1 (`iron_tower` 1v1 normal 32 % west and
  only 12 % on a fully symmetric variant, `clock_tower` 1v1 hard 35 %,
  `taunus_fever` 1v1 hard 33 %, `alpine_city` 1v1 hard 29 % and 3v3 normal
  38 %, `hedgerow_coast` 1v1 hard 25 % and 3v3 hard 33 %, `ochre_city`
  1v1 hard 25 % north-west with only 4 of 10 games decided), while 2v2
  stays near even on the others (`hedgerow_coast` 2v2 normal: 75 % west).
  Some 1v1 normal series lean the other way (`red_canyon` 72 % west, a
  slower east column on its ledge, cause not found; `ochre_city` 62 %
  north-west). The symmetric
  variant shows that it does not come from the maps; suspects are player
  order (who thinks and moves first in a tick), the vision grid's 2 m
  offset against the map symmetry, and tie-breaks in the AI's target and
  path choice. Decision of the user (29.11.2026): record it per map and
  find the cause outside the maps; do not bend maps to hide it.

- Commander (prompt 051): 90 % against the passive enemy on every map and
  a clear win against the old Hard are not reached (see "Results of the
  commander"); base matches between two AIs on 1–2 km maps stay
  undecided (economy balance, prompt 045). Protecting own trucks beyond
  keeping them behind the army, observers for the artillery, terrain
  (crests, woods, houses) in the choice of axes, and coordinating allies
  beyond shared sightings are open.

- Infantry tactics (prompt 178 did stances and houses for defenders):
  moving from cover to cover, buildings and wood edges as intermediate
  goals, fire and movement of two squads, positions of tanks and guns by
  the enemy's approach. Decide after more tournament numbers whether that
  is worth a prompt; base matches between two AIs are now even more often
  undecided. The end game of base matches (see above),
  using terrain (hull-down positions, woods, crests). Artillery (prompt
  032) is Hard only and simple: no observers sent forward, no
  counter-battery, smoke only when the enemy first appears.
- Air support (prompt 033) is simple: no recon before attacks, no flak
  placed by threat direction, no heavy flak, no call on structures.
- Meeting engagements on large maps for a better spread of the levels.
- Formation facing and speed matching (pathfinding, see ARCHITECTURE.md).

//! Twelve players (prompt 143) on the 6 km × 4 km map `test_huge`: twelve
//! computer players in two, three and four teams fight until one team has
//! won, no computer ever orders an attack on an ally, and the same match
//! twice gives the same hashes.

use ai::Difficulty;
use ai::game::Game;
use sim::scenario::{DEMO_SCENARIO, SlotSetup, parse_scenario_for_slots};
use sim::{Command, Map, PlayerId, SimConfig, UnitId};
use std::path::Path;
use std::sync::{Arc, OnceLock};

fn test_huge() -> Arc<Map> {
    static MAP: OnceLock<Arc<Map>> = OnceLock::new();
    MAP.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/maps/test_huge");
        let read = |f: &str| std::fs::read(dir.join(f)).unwrap();
        let mut map = Map::load(
            &String::from_utf8(read("map.toml")).unwrap(),
            &read("height.png"),
            &read("terrain.png"),
        )
        .unwrap();
        map.add_objects(&String::from_utf8(read("objects.csv")).unwrap())
            .unwrap();
        Arc::new(map)
    })
    .clone()
}

/// Twelve players of the demo battle, player p on team p % `teams`, all
/// Soviet (a mirror match), shared vision.
fn twelve(teams: u8, map: &Map) -> SimConfig {
    let slots: Vec<SlotSetup> = (0..12)
        .map(|p| SlotSetup {
            player: PlayerId(p),
            team: p % teams,
            faction: Some("su".into()),
        })
        .collect();
    parse_scenario_for_slots(
        DEMO_SCENARIO,
        &slots,
        true,
        &sim::Catalog::builtin().unwrap(),
        &sim::Scale::builtin().unwrap(),
        &sim::TerrainRules::builtin().unwrap(),
        map,
    )
    .unwrap()
}

#[test]
fn twelve_computer_players_play_to_a_win_in_two_three_and_four_teams() {
    let map = test_huge();
    for teams in [2u8, 3, 4] {
        let config = twelve(teams, &map);
        assert_eq!(config.players().len(), 12);
        let owner = |id: UnitId| config.spawns[id.0 as usize].owner;
        let levels: Vec<(PlayerId, Difficulty)> =
            (0..12).map(|p| (PlayerId(p), Difficulty::Hard)).collect();
        let mut game = Game::new(&config, map.clone(), u64::from(teams), &levels).unwrap();
        while game.sim().outcome().is_none() && game.sim().tick() < 24_000 {
            let decisions = game.think();
            for (ai, commands) in game.ais().iter().zip(&decisions) {
                for command in commands {
                    if let Command::Attack { target, .. } = command {
                        assert!(
                            !config.teams.allied(ai.player(), owner(*target)),
                            "{teams} teams: player {} attacks an ally",
                            ai.player().0
                        );
                    }
                }
            }
            game.step(decisions);
        }
        let outcome = game.sim().outcome().unwrap_or_else(|| {
            panic!("{teams} teams: undecided after {} ticks", game.sim().tick())
        });
        let winner = outcome.winner.expect("a winner");
        let winners = game.sim().winners();
        // The whole team of the winner wins, nobody else.
        let team_of = |p: PlayerId| p.0 % teams;
        assert_eq!(
            winners,
            (0..12)
                .map(PlayerId)
                .filter(|&p| team_of(p) == team_of(winner))
                .collect::<Vec<_>>(),
            "{teams} teams"
        );
        // Every player of the other teams is defeated, the winner is not.
        for s in game.sim().standings() {
            if team_of(s.player) != team_of(winner) {
                assert!(s.defeat.is_some(), "{teams} teams: {s:?}");
            } else if s.player == winner {
                assert!(s.defeat.is_none(), "{teams} teams: {s:?}");
            }
        }
    }
}

#[test]
fn a_twelve_player_match_on_the_largest_map_is_deterministic() {
    let map = test_huge();
    let config = twelve(2, &map);
    let levels: Vec<(PlayerId, Difficulty)> =
        (0..12).map(|p| (PlayerId(p), Difficulty::Hard)).collect();
    let run = || {
        let mut game = Game::new(&config, map.clone(), 7, &levels).unwrap();
        let mut hashes = Vec::new();
        for _ in 0..6 {
            game.run(game.sim().tick() + 100);
            hashes.push(game.sim().state_hash());
        }
        hashes
    };
    let first = run();
    assert_eq!(first, run());
    // The match moved on: the hashes differ from tick to tick.
    assert!(first.windows(2).all(|w| w[0] != w[1]));
}

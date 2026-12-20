//! Gives every variable its starting value.

use ow_workshop::actions::{set_global_variable, set_player_variable};
use ow_workshop::values::{empty_array, event_player, null, vector};
use ow_workshop::{BasicRule, Event, Rule};

use super::{SpawnPointsGlobals, SpawnPointsPlayers};

pub fn rules(g: &SpawnPointsGlobals, p: &SpawnPointsPlayers) -> Vec<Box<dyn Rule>> {
    let origin = || vector(0, 0, 0);
    let globals = BasicRule {
        actions: vec![
            set_global_variable(&g.i, 0),
            set_global_variable(&g.array_points_team1, empty_array()),
            set_global_variable(&g.array_points_team2, empty_array()),
            set_global_variable(&g.array_points_all, empty_array()),
            set_global_variable(&g.obj_pos, origin()),
            set_global_variable(&g.n0, 0),
            set_global_variable(&g.n1, 0),
            set_global_variable(&g.n2, 0),
            set_global_variable(&g.player, null()),
            set_global_variable(&g.avg0, origin()),
            set_global_variable(&g.avg1, origin()),
            set_global_variable(&g.avg2, origin()),
            set_global_variable(&g.show_instructions, true),
        ],
        ..BasicRule::new("Initialize global variables", Event::OngoingGlobal)
    };
    let players = BasicRule {
        actions: vec![
            set_player_variable(event_player(), &p.is_changing_hero, false),
            set_player_variable(event_player(), &p.pos, origin()),
            set_player_variable(event_player(), &p.rot, origin()),
        ],
        ..BasicRule::new("Initialize player variables", Event::each_player())
    };
    vec![Box::new(globals), Box::new(players)]
}

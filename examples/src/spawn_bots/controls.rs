//! Practice-range controls: change hero in place, reset cooldowns, skip
//! the pre-game and end the match.

use ow_workshop::actions::{
    declare_round_victory, if_, set_ability_cooldown, set_facing, set_match_time,
    set_player_allowed_heroes, set_player_variable, set_ultimate_charge, teleport, wait,
};
use ow_workshop::data::{Button, Gamemode, Relativity, Team, Wait};
use ow_workshop::values::{
    all_heroes, all_players, button, current_game_mode, event_player, facing_direction_of,
    game_mode, has_spawned, hero_of, is_assembling_heroes, is_button_held, is_dummy_bot,
    is_in_setup, position_of, remove_from_array, team_of,
};
use ow_workshop::{BasicRule, Condition, Event, Global, Rule, Value};

use super::{SpawnBotsGlobals, SpawnBotsPlayers};

pub fn rules(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(change_hero(g, p)),
        Box::new(restore_position(p)),
        Box::new(reset_cooldowns(&g.keybind_reset_cooldowns)),
        Box::new(skip_match_time(
            "Skip Assemble Heroes",
            is_assembling_heroes().is_true(),
        )),
        Box::new(skip_match_time("Skip Setup", is_in_setup().is_true())),
        Box::new(end_match()),
    ]
}

fn held(b: impl Into<Value>) -> Condition {
    is_button_held(event_player(), b).is_true()
}

fn change_hero(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> BasicRule {
    BasicRule {
        conditions: vec![
            is_dummy_bot(event_player()).is_false(),
            held(&g.keybind_change_hero),
        ],
        actions: vec![
            wait(1, Wait::AbortWhenFalse),
            set_player_variable(event_player(), &p.pos, position_of(event_player())),
            set_player_variable(event_player(), &p.rot, facing_direction_of(event_player())),
            set_player_allowed_heroes(
                event_player(),
                remove_from_array(all_heroes(), hero_of(event_player())),
            ),
            set_player_allowed_heroes(event_player(), all_heroes()),
            wait(0.016, Wait::IgnoreCondition),
            set_player_variable(event_player(), &p.is_changing_hero, true),
        ],
        ..BasicRule::new("Change Hero Anywhere", Event::each_player())
    }
}

fn restore_position(p: &SpawnBotsPlayers) -> BasicRule {
    BasicRule {
        conditions: vec![
            is_dummy_bot(event_player()).is_false(),
            p.is_changing_hero.of(event_player()).is_true(),
            has_spawned(event_player()).is_true(),
        ],
        actions: vec![
            wait(0.016, Wait::IgnoreCondition),
            teleport(event_player(), p.pos.of(event_player())),
            set_facing(
                event_player(),
                p.rot.of(event_player()),
                Relativity::ToWorld,
            ),
            set_player_variable(event_player(), &p.is_changing_hero, false),
        ],
        ..BasicRule::new("Restore Position and Facing", Event::each_player())
    }
}

fn reset_cooldowns(keybind: &Global) -> BasicRule {
    let everyone = || all_players(Team::All);
    let mut actions = vec![set_ultimate_charge(everyone(), 100)];
    actions.extend(
        [
            Button::Ability1,
            Button::Ability2,
            Button::SecondaryFire,
            Button::Crouch,
            Button::Jump,
        ]
        .map(|b| set_ability_cooldown(everyone(), button(b), 0)),
    );
    BasicRule {
        conditions: vec![held(keybind)],
        actions,
        ..BasicRule::new("Reset All Cooldowns", Event::each_player())
    }
}

fn skip_match_time(name: &str, when: Condition) -> BasicRule {
    BasicRule {
        conditions: vec![when],
        actions: vec![set_match_time(0)],
        ..BasicRule::new(name, Event::OngoingGlobal)
    }
}

fn end_match() -> BasicRule {
    BasicRule {
        conditions: [Button::Crouch, Button::Melee, Button::Interact]
            .map(|b| held(button(b)))
            .into(),
        actions: vec![
            wait(0.5, Wait::AbortWhenFalse),
            if_(
                current_game_mode().equals(game_mode(Gamemode::Control)),
                [declare_round_victory(team_of(event_player()))],
            )
            .or_else([set_match_time(5)]),
        ],
        ..BasicRule::new("End Match & Save Replay", Event::each_player())
    }
}

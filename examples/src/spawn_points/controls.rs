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
use ow_workshop::{BasicRule, CompareOp, Condition, Event, Rule};

use super::SpawnPointsPlayers;

pub fn rules(p: &SpawnPointsPlayers) -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(change_hero(p)),
        Box::new(restore_position(p)),
        Box::new(reset_cooldowns()),
        Box::new(skip_match_time(
            "Skip Assemble Heroes",
            is_assembling_heroes().is_true(),
        )),
        Box::new(skip_match_time("Skip Setup", is_in_setup().is_true())),
        Box::new(ten_minute_timer()),
        Box::new(end_match()),
    ]
}

fn held(b: Button) -> Condition {
    is_button_held(event_player(), button(b)).is_true()
}

fn change_hero(p: &SpawnPointsPlayers) -> BasicRule {
    BasicRule {
        conditions: vec![is_dummy_bot(event_player()).is_false(), held(Button::Melee)],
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

fn restore_position(p: &SpawnPointsPlayers) -> BasicRule {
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

fn reset_cooldowns() -> BasicRule {
    let everyone = || all_players(Team::All);
    BasicRule {
        conditions: vec![held(Button::Melee)],
        actions: vec![
            set_ultimate_charge(everyone(), 100),
            set_ability_cooldown(everyone(), button(Button::Ability1), 0),
            set_ability_cooldown(everyone(), button(Button::Ability2), 0),
            set_ability_cooldown(everyone(), button(Button::SecondaryFire), 0),
        ],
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

fn ten_minute_timer() -> BasicRule {
    BasicRule {
        conditions: vec![held(Button::Reload)],
        actions: vec![wait(1, Wait::AbortWhenFalse), set_match_time(600)],
        ..BasicRule::new("Set Timer to 10 Minutes", Event::each_player())
    }
}

fn end_match() -> BasicRule {
    BasicRule {
        conditions: vec![
            held(Button::Crouch),
            held(Button::Melee),
            held(Button::Interact),
        ],
        actions: vec![
            if_(
                current_game_mode().compare(CompareOp::Eq, game_mode(Gamemode::Control)),
                [declare_round_victory(team_of(event_player()))],
            )
            .or_else([set_match_time(5)]),
        ],
        ..BasicRule::new("End Match & Save Replay", Event::each_player())
    }
}

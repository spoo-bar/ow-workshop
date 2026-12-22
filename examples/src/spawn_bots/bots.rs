//! Creates and destroys the dummy bots and makes them press their button.

use ow_workshop::actions::{
    call_subroutine, create_dummy_bot, destroy_all_dummy_bots, destroy_dummy_bot,
    disable_movement_collision_with_players, for_global_variable, if_, press_button, set_facing,
    set_player_variable, start_holding_button, stop_holding_button, wait,
};
use ow_workshop::data::{Button, Hero, Relativity, Team, Wait};
use ow_workshop::values::{
    all_heroes, all_players, and, array, array_contains, button, count_of, event_player,
    eye_position, facing_direction_of, has_spawned, hero, hero_of, if_then_else, is_button_held,
    is_dummy_bot, is_using_ultimate, last_created_entity, null, position_of, ray_cast_hit_player,
    slot_of, team_of, value_in_array,
};
use ow_workshop::{BasicRule, CompareOp, Event, Rule};

use super::{BUILD_BOT_ARRAY, SpawnBotsGlobals, SpawnBotsPlayers};

pub fn rules(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(create_bot(g, p)),
        Box::new(set_bot_facing(p)),
        Box::new(destroy_bot(g, p)),
        Box::new(detect_hold(g, p)),
        Box::new(start_hold(g, p)),
        Box::new(stop_hold(g, p)),
    ]
}

fn create_bot(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> BasicRule {
    let me = event_player;
    let team = if_then_else(
        &g.is_ffa,
        Team::All,
        value_in_array(
            array([Team::One.into(), Team::Two.into()]),
            p.team_index.of(me()),
        ),
    );
    BasicRule {
        conditions: vec![
            is_dummy_bot(me()).is_false(),
            p.mode.of(me()).is(CompareOp::Eq, 1),
            is_button_held(me(), &g.keybind_create_bot).is_true(),
        ],
        actions: vec![
            create_dummy_bot(
                value_in_array(all_heroes(), p.hero_index.of(me())),
                team,
                -1,
                position_of(me()),
                facing_direction_of(me()),
            ),
            set_player_variable(
                last_created_entity(),
                &p.button_to_press,
                value_in_array(&g.buttons, p.button_index.of(me())),
            ),
            set_player_variable(
                last_created_entity(),
                &p.spawn_facing,
                facing_direction_of(me()),
            ),
            disable_movement_collision_with_players(last_created_entity()),
            call_subroutine(BUILD_BOT_ARRAY),
        ],
        ..BasicRule::new("Create Bot", Event::each_player())
    }
}

fn set_bot_facing(p: &SpawnBotsPlayers) -> BasicRule {
    BasicRule {
        conditions: vec![
            is_dummy_bot(event_player()).is_true(),
            has_spawned(event_player()).is_true(),
        ],
        actions: vec![
            wait(0.1, Wait::IgnoreCondition).commented(
                "bots always spawn with a neutral pitch, so we need to set it again shortly after spawning",
            ),
            set_facing(
                event_player(),
                p.spawn_facing.of(event_player()),
                Relativity::ToWorld,
            ),
        ],
        ..BasicRule::new("Set Bot Facing Direction", Event::each_player())
    }
}

fn destroy_bot(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> BasicRule {
    let me = event_player;
    let hit = || p.entity_hit.of(me());
    BasicRule {
        conditions: vec![
            is_dummy_bot(me()).is_false(),
            p.mode.of(me()).is(CompareOp::Eq, 1),
            is_button_held(me(), &g.keybind_destroy_bot).is_true(),
        ],
        actions: vec![
            set_player_variable(
                me(),
                &p.entity_hit,
                ray_cast_hit_player(
                    eye_position(me()),
                    eye_position(me()) + facing_direction_of(me()) * 100,
                    all_players(Team::All),
                    me(),
                    false,
                ),
            )
            .commented("BUGBUG: raycast does not hit players in spawn rooms (intangibility?)"),
            destroy_dummy_bot(team_of(hit()), slot_of(hit())),
            set_player_variable(me(), &p.entity_hit, null()),
            call_subroutine(BUILD_BOT_ARRAY),
            wait(3, Wait::AbortWhenFalse)
                .commented("if the delete button is held, delete them all"),
            destroy_all_dummy_bots(),
            call_subroutine(BUILD_BOT_ARRAY),
        ],
        ..BasicRule::new("Destroy Bot", Event::each_player())
    }
}

fn detect_hold(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> BasicRule {
    BasicRule {
        conditions: vec![
            is_dummy_bot(event_player()).is_false(),
            p.mode.of(event_player()).is(CompareOp::Eq, 0),
            is_button_held(event_player(), &g.keybind_menu).is_false(),
            is_button_held(event_player(), &g.keybind_press_button).is_true(),
        ],
        actions: vec![set_player_variable(&g.dummies, &p.press_button, true)],
        ..BasicRule::new("Detect Start Holding Button", Event::each_player())
    }
}

fn start_hold(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> BasicRule {
    let me = event_player;
    let wanted = || p.button_to_press.of(me());
    let places_ult = and(
        array_contains(&g.buildable_ults, hero_of(me())),
        wanted().equals(button(Button::Ultimate)),
    );
    let transformed = and(
        array_contains(&g.transformative_ults, hero_of(me())),
        is_using_ultimate(me()),
    );
    let attack = if_then_else(
        hero_of(me()).equals(hero(Hero::Sojourn)),
        button(Button::SecondaryFire),
        button(Button::PrimaryFire),
    );
    BasicRule {
        conditions: vec![
            is_dummy_bot(me()).is_true(),
            p.press_button.of(me()).is_true(),
        ],
        actions: vec![
            if_(
                places_ult,
                [
                    press_button(me(), button(Button::Ultimate)),
                    wait(1, Wait::IgnoreCondition),
                    press_button(me(), button(Button::PrimaryFire)),
                ],
            )
            .or_else([if_(transformed, [start_holding_button(me(), attack)])
                .or_else([start_holding_button(me(), wanted())])
                .commented("special case: heroes with transformative ults")])
            .commented("special case: heroes who need to place ults"),
        ],
        ..BasicRule::new("Actually Start Holding Button", Event::each_player())
    }
}

fn stop_hold(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> BasicRule {
    BasicRule {
        conditions: vec![
            is_dummy_bot(event_player()).is_false(),
            p.mode.of(event_player()).is(CompareOp::Eq, 0),
            is_button_held(event_player(), &g.keybind_press_button).is_false(),
        ],
        actions: vec![
            for_global_variable(
                &g.i,
                0,
                count_of(&g.buttons),
                1,
                [stop_holding_button(
                    &g.dummies,
                    value_in_array(&g.buttons, &g.i),
                )],
            ),
            set_player_variable(&g.dummies, &p.press_button, false),
        ],
        ..BasicRule::new("Stop Holding Button", Event::each_player())
    }
}

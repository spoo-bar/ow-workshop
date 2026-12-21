//! Practice controls: skip the pre-game, pick and teleport to a setup, and
//! touch the payload when it starts rolling back.

use ow_workshop::actions::{
    call_subroutine, chase_global_variable_over_time, declare_round_victory, if_,
    modify_global_variable, set_global_variable, set_match_time, set_player_allowed_heroes,
    start_throttle_in_direction, stop_chasing_global_variable, stop_throttle_in_direction,
    teleport, wait,
};
use ow_workshop::data::{
    Button, ChaseTimeReeval, Color, Gamemode, Relativity, Throttle, ThrottleReeval, Wait,
};
use ow_workshop::values::{
    add, all_heroes, button, color, current_game_mode, direction_from_angles, event_player,
    facing_direction_of, forward, game_mode, has_spawned, horizontal_angle_from_direction,
    is_assembling_heroes, is_button_held, is_in_setup, is_on_objective, multiply, not, or,
    position_of, subtract, team_of,
};
use ow_workshop::{BasicRule, CompareOp, Condition, Event, ModifyOp, Rule, Value};

use super::{PayloadSkipsCheckpointGlobals, SETUP};

pub fn rules(g: &PayloadSkipsCheckpointGlobals) -> Vec<Box<dyn Rule + '_>> {
    vec![
        Box::new(skip_match_time(
            "Skip Assemble Heroes",
            is_assembling_heroes().is_true(),
        )),
        Box::new(skip_match_time("Skip Setup", is_in_setup().is_true())),
        Box::new(ten_minute_timer()),
        Box::new(end_match()),
        Box::new(teleport_to_setup(g)),
        Box::new(touch_payload(g)),
        Box::new(reset_hud_timer(g)),
        Box::new(cycle_setups(g)),
    ]
}

/// The disabled rules used while recording setups, and the hero reset after them.
pub fn testing() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(nudge("Testing: Nudge Forward", false)),
        Box::new(nudge("Testing: Nudge Backward", true)),
        Box::new(reenable_heroes()),
    ]
}

fn held(b: impl Into<Value>) -> Value {
    is_button_held(event_player(), b)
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
        conditions: vec![held(button(Button::Reload)).is_true()],
        actions: vec![wait(5, Wait::AbortWhenFalse), set_match_time(600)],
        ..BasicRule::new("Set Timer to 10 Minutes", Event::each_player())
    }
}

fn end_match() -> BasicRule {
    BasicRule {
        conditions: vec![
            held(button(Button::Crouch)).is_true(),
            held(button(Button::Melee)).is_true(),
            held(button(Button::Interact)).is_true(),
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

fn teleport_to_setup(g: &PayloadSkipsCheckpointGlobals) -> BasicRule {
    BasicRule {
        conditions: vec![held(&g.keybind_teleport).is_true()],
        actions: vec![call_subroutine(SETUP)],
        ..BasicRule::new("Teleport to Setup Position", Event::each_player())
    }
}

fn touch_payload(g: &PayloadSkipsCheckpointGlobals) -> BasicRule {
    BasicRule {
        conditions: vec![
            is_on_objective(event_player()).is_false(),
            held(&g.keybind_touch).is_true(),
        ],
        actions: vec![
            chase_global_variable_over_time(
                &g.timer,
                100,
                &g.roll_back_time,
                ChaseTimeReeval::None,
            )
            .commented("advance the progress bar on the HUD"),
            wait(&g.roll_back_time, Wait::AbortWhenFalse)
                .commented("lock-out until the payload begins rolling backward after 10 seconds"),
            set_global_variable(&g.bar_color, color(Color::LimeGreen))
                .commented("change the progress bar color"),
            call_subroutine(SETUP)
                .commented("touch the payload as soon as it begins rolling backward"),
            start_throttle_in_direction(
                event_player(),
                forward(),
                1,
                Relativity::ToPlayer,
                Throttle::ReplaceExisting,
                ThrottleReeval::None,
            ),
            wait(0.256, Wait::IgnoreCondition),
            stop_throttle_in_direction(event_player()),
        ],
        ..BasicRule::new("Touch Payload", Event::each_player())
    }
}

fn reset_hud_timer(g: &PayloadSkipsCheckpointGlobals) -> BasicRule {
    BasicRule {
        conditions: vec![
            or(is_on_objective(event_player()), not(held(&g.keybind_touch))).is_true(),
        ],
        actions: vec![
            stop_chasing_global_variable(&g.timer)
                .commented("reset the progress bar when the \"touch payload\" rule becomes false"),
            set_global_variable(&g.timer, 0),
            set_global_variable(&g.bar_color, color(Color::Rose)),
        ],
        ..BasicRule::new("Reset HUD Timer", Event::each_player())
    }
}

fn cycle_setups(g: &PayloadSkipsCheckpointGlobals) -> BasicRule {
    BasicRule {
        conditions: vec![
            g.setup_count.get().is(CompareOp::Gt, 1),
            held(&g.keybind_cycle).is_true(),
        ],
        actions: vec![
            modify_global_variable(&g.i, ModifyOp::Add, 1),
            if_(g.i.get().ge(&g.setup_count), [set_global_variable(&g.i, 0)])
                .commented("cycle to the beginning if the maximum is reached"),
        ],
        ..BasicRule::new("Cycle Through Setups", Event::each_player())
    }
}

/// Moves the player a hundredth of a metre along their horizontal facing.
fn nudge(name: &str, backward: bool) -> BasicRule {
    let step = multiply(
        direction_from_angles(
            horizontal_angle_from_direction(facing_direction_of(event_player())),
            0,
        ),
        0.01,
    );
    let here = position_of(event_player());
    let (crouch, to) = if backward {
        (held(button(Button::Crouch)).is_true(), subtract(here, step))
    } else {
        (held(button(Button::Crouch)).is_false(), add(here, step))
    };
    BasicRule {
        enabled: false,
        conditions: vec![crouch, held(button(Button::Ultimate)).is_true()],
        actions: vec![teleport(event_player(), to)],
        ..BasicRule::new(name, Event::each_player())
    }
}

fn reenable_heroes() -> BasicRule {
    BasicRule {
        conditions: vec![has_spawned(event_player()).is_true()],
        actions: vec![set_player_allowed_heroes(event_player(), all_heroes())],
        ..BasicRule::new("Re-enable all heroes", Event::each_player())
    }
}

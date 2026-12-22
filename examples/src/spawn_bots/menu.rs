//! Switches between play mode and the bot menu, and moves through the menu.

use ow_workshop::actions::{
    allow_button, disallow_button, modify_player_variable, set_player_variable,
};
use ow_workshop::values::{
    all_heroes, count_of, event_player, is_button_held, is_dummy_bot, modulo, subtract,
};
use ow_workshop::{
    Action, BasicRule, CompareOp, Condition, Event, Global, ModifyOp, PlayerVar, Rule, Value,
};

use super::{SpawnBotsGlobals, SpawnBotsPlayers};

const PLAY: i32 = 0;
const EDIT: i32 = 1;

pub fn rules(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> Vec<Box<dyn Rule>> {
    let last = |array: Value| subtract(count_of(array), 1);
    vec![
        Box::new(enter_mode(g, p, "Enter Play Mode", PLAY)),
        Box::new(enter_mode(g, p, "Enter Edit Mode", EDIT)),
        Box::new(toggle_mode(g, p)),
        Box::new(cycle(
            p,
            "Cycle Hero Forward",
            &g.keybind_cycle_hero_forward,
            (&p.hero_index, ModifyOp::Add),
            (CompareOp::Lt, last(all_heroes())),
        )),
        Box::new(cycle(
            p,
            "Cycle Hero Backward",
            &g.keybind_cycle_hero_back,
            (&p.hero_index, ModifyOp::Subtract),
            (CompareOp::Gt, 0.into()),
        )),
        Box::new(cycle(
            p,
            "Cycle Button Forward",
            &g.keybind_cycle_button_forward,
            (&p.button_index, ModifyOp::Add),
            (CompareOp::Lt, last((&g.buttons).into())),
        )),
        Box::new(cycle(
            p,
            "Cycle Button Backward",
            &g.keybind_cycle_button_back,
            (&p.button_index, ModifyOp::Subtract),
            (CompareOp::Gt, 0.into()),
        )),
        Box::new(swap_team(g, p)),
    ]
}

fn human() -> Condition {
    is_dummy_bot(event_player()).is_false()
}

fn in_mode(p: &SpawnBotsPlayers, mode: i32) -> Condition {
    p.mode.of(event_player()).is(CompareOp::Eq, mode)
}

fn held(keybind: &Global) -> Condition {
    is_button_held(event_player(), keybind).is_true()
}

/// Shows or hides the menu and frees or takes over the keys it uses.
fn enter_mode(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers, name: &str, mode: i32) -> BasicRule {
    let editing = mode == EDIT;
    let toggle: fn(Value, Value) -> Action = if editing {
        |player, button| disallow_button(player, button)
    } else {
        |player, button| allow_button(player, button)
    };
    let mut actions = vec![set_player_variable(event_player(), &p.show_hud, editing)];
    actions.extend(
        [
            &g.keybind_create_bot,
            &g.keybind_destroy_bot,
            &g.keybind_cycle_button_back,
            &g.keybind_cycle_button_forward,
            &g.keybind_cycle_hero_back,
            &g.keybind_cycle_hero_forward,
            &g.keybind_swap_team,
            &g.keybind_press_button,
            &g.keybind_menu,
        ]
        .map(|keybind| toggle(event_player(), keybind.into())),
    );
    BasicRule {
        conditions: vec![human(), in_mode(p, mode)],
        actions,
        ..BasicRule::new(name, Event::each_player())
    }
}

fn toggle_mode(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> BasicRule {
    BasicRule {
        conditions: vec![
            human(),
            held(&g.keybind_menu),
            held(&g.keybind_press_button),
        ],
        actions: vec![
            set_player_variable(
                event_player(),
                &p.mode,
                modulo(p.mode.of(event_player()) + 1, 2),
            ),
            set_player_variable(event_player(), &p.show_instructions, false),
        ],
        ..BasicRule::new("Toggle Mode", Event::each_player())
    }
}

/// Steps `index` by one with `keybind`, while it is within `bound`.
fn cycle(
    p: &SpawnBotsPlayers,
    name: &str,
    keybind: &Global,
    (index, op): (&PlayerVar, ModifyOp),
    (compare, bound): (CompareOp, Value),
) -> BasicRule {
    BasicRule {
        conditions: vec![
            human(),
            in_mode(p, EDIT),
            held(keybind),
            index.of(event_player()).is(compare, bound),
        ],
        actions: vec![modify_player_variable(event_player(), index, op, 1)],
        ..BasicRule::new(name, Event::each_player())
    }
}

fn swap_team(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> BasicRule {
    BasicRule {
        conditions: vec![
            human(),
            in_mode(p, EDIT),
            held(&g.keybind_swap_team),
            is_button_held(event_player(), &g.keybind_press_button).is_false(),
        ],
        actions: vec![
            set_player_variable(
                event_player(),
                &p.team_index,
                subtract(1, p.team_index.of(event_player())),
            )
            .commented("assumes only two teams"),
        ],
        ..BasicRule::new("Swap Team", Event::each_player())
    }
}

//! The instructions shown to everyone and the bot menu.

use ow_workshop::actions::create_hud_text;
use ow_workshop::data::{Color, HudPosition, HudReeval, SpecVisibility, Team};
use ow_workshop::values::{
    all_heroes, and, array, color, custom_color, custom_string, hero_icon_string, if_then_else,
    input_binding_string, local_player, not, null, value_in_array,
};
use ow_workshop::{Action, BasicRule, Event, Global, PlayerVar, Rule, Value};

use super::{SpawnBotsGlobals, SpawnBotsPlayers};

pub fn rules(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> Vec<Box<dyn Rule>> {
    vec![Box::new(instructions(g, p)), Box::new(menu(g, p))]
}

/// The local player when `condition` holds, so only they see the text.
fn visible_if(condition: impl Into<Value>) -> Value {
    if_then_else(condition, local_player(), null())
}

/// Widens a menu line, so the text does not move as its content changes.
fn padding() -> Value {
    custom_string("\u{2003}".repeat(170), [])
}

fn key(keybind: &Global) -> Value {
    input_binding_string(keybind)
}

fn grey() -> Value {
    custom_color(210, 210, 210, 255)
}

fn white() -> Value {
    custom_color(255, 255, 255, 255)
}

fn instructions(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> BasicRule {
    let visible = || visible_if(p.show_instructions.of(local_player()));
    BasicRule {
        actions: vec![
            create_hud_text(
                visible(),
                null(),
                custom_string("TOGGLE BOT MENU", []),
                null(),
                HudPosition::Top,
                98,
                null(),
                custom_color(255, 170, 30, 255),
                null(),
                HudReeval::Visibility,
                SpecVisibility::Default,
            ),
            create_hud_text(
                visible(),
                null(),
                null(),
                custom_string(
                    "[{0}] + [{1}]",
                    [key(&g.keybind_menu), key(&g.keybind_press_button)],
                ),
                HudPosition::Top,
                99,
                null(),
                null(),
                color(Color::White),
                HudReeval::VisibilityAndString,
                SpecVisibility::Default,
            ),
        ],
        ..BasicRule::new("Instructions HUD", Event::OngoingGlobal)
    }
}

/// An invisible line that spaces the menu entries apart.
fn spacer(visible: Value, sort_order: i32) -> Action {
    create_hud_text(
        visible,
        null(),
        custom_string("•", []),
        null(),
        HudPosition::Left,
        sort_order,
        null(),
        custom_color(0, 0, 0, 0),
        null(),
        HudReeval::Visibility,
        SpecVisibility::Default,
    )
}

/// A `<— [key] PREV     NEXT [key] —>` line.
fn pager(back: &Global, forward: &Global) -> Value {
    custom_string(
        "<— [{0}] PREV     NEXT [{1}] —> {2}",
        [key(back), key(forward), padding()],
    )
}

/// A plain line of the menu, such as `[key] CREATE BOT`.
fn command(p: &SpawnBotsPlayers, text: &str, keybind: &Global, sort_order: i32) -> Action {
    create_hud_text(
        visible_if(p.show_hud.of(local_player())),
        null(),
        custom_string(text, [key(keybind), padding()]),
        null(),
        HudPosition::Left,
        sort_order,
        null(),
        grey(),
        null(),
        HudReeval::VisibilityAndString,
        SpecVisibility::Default,
    )
}

/// The value of `array` at the local player's `index`.
fn selected(array: impl Into<Value>, index: &PlayerVar) -> Value {
    value_in_array(array, index.of(local_player()))
}

fn menu(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> BasicRule {
    let shown = || p.show_hud.of(local_player());
    let visible = || visible_if(shown());
    let team_visible = || visible_if(and(shown(), not(&g.is_ffa)));
    let hero = || selected(all_heroes(), &p.hero_index);
    let button = || selected(&g.buttons, &p.button_index);
    BasicRule {
        actions: vec![
            create_hud_text(
                visible(),
                hero_icon_string(hero()),
                pager(&g.keybind_cycle_hero_back, &g.keybind_cycle_hero_forward),
                hero(),
                HudPosition::Left,
                1,
                selected(&g.hero_colors, &p.hero_index),
                grey(),
                white(),
                HudReeval::VisibilityStringAndColor,
                SpecVisibility::Default,
            )
            .commented("hero selection"),
            spacer(visible(), 2),
            create_hud_text(
                visible(),
                input_binding_string(button()),
                pager(
                    &g.keybind_cycle_button_back,
                    &g.keybind_cycle_button_forward,
                ),
                button(),
                HudPosition::Left,
                3,
                grey(),
                grey(),
                white(),
                HudReeval::VisibilityAndString,
                SpecVisibility::Default,
            )
            .commented("button selection"),
            spacer(visible(), 4),
            create_hud_text(
                team_visible(),
                custom_string("♪", []),
                custom_string(
                    "[{0}] SWAP TEAM {1}",
                    [key(&g.keybind_swap_team), padding()],
                ),
                custom_string(
                    "{0}",
                    [selected(
                        array([Team::One.into(), Team::Two.into()]),
                        &p.team_index,
                    )],
                ),
                HudPosition::Left,
                5,
                if_then_else(
                    p.team_index.of(local_player()).equals(0),
                    custom_color(37, 212, 252, 255),
                    custom_color(239, 47, 82, 255),
                ),
                grey(),
                white(),
                HudReeval::VisibilityStringAndColor,
                SpecVisibility::Default,
            )
            .commented("team selection (non-FFA only)"),
            spacer(team_visible(), 6),
            command(p, "[{0}] CREATE BOT {1}", &g.keybind_create_bot, 7)
                .commented("create and destroy"),
            command(
                p,
                "[{0}] DESTROY BOT (HOLD TO DESTROY ALL) {1}",
                &g.keybind_destroy_bot,
                8,
            ),
        ],
        ..BasicRule::new("Edit Mode HUD", Event::OngoingGlobal)
    }
}

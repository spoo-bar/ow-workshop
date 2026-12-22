//! Gives every variable its starting value and reads the keybind settings.

use ow_workshop::actions::{disable_inspector_recording, set_global_variable, set_player_variable};
use ow_workshop::data::{Button, Gamemode, Hero};
use ow_workshop::values::{
    array, button, current_game_mode, custom_color, empty_array, event_player, game_mode, hero,
    null, or, value_in_array, vector, workshop_setting_combo,
};
use ow_workshop::{Action, BasicRule, Event, Global, Rule, Value};

use super::colors::HERO_COLORS;
use super::{SpawnBotsGlobals, SpawnBotsPlayers};

/// The buttons a bot can press and a keybind can use.
const BUTTONS: [(Button, &str); 10] = [
    (Button::PrimaryFire, "PRIMARY FIRE"),
    (Button::SecondaryFire, "SECONDARY FIRE"),
    (Button::Ability1, "ABILITY 1"),
    (Button::Ability2, "ABILITY 2"),
    (Button::Ultimate, "ULTIMATE"),
    (Button::Jump, "JUMP"),
    (Button::Melee, "MELEE"),
    (Button::Crouch, "CROUCH"),
    (Button::Reload, "RELOAD"),
    (Button::Interact, "INTERACT"),
];

pub fn rules(g: &SpawnBotsGlobals, p: &SpawnBotsPlayers) -> Vec<Box<dyn Rule>> {
    let inspector = BasicRule {
        actions: vec![disable_inspector_recording()],
        ..BasicRule::new("Disable Inspector", Event::OngoingGlobal)
    };
    vec![
        Box::new(globals(g)),
        Box::new(players(p)),
        Box::new(inspector),
    ]
}

fn heroes(list: &[Hero]) -> Value {
    array(list.iter().map(|&h| hero(h)))
}

/// Lets the host pick the button behind `variable` in the workshop settings.
fn keybind(
    g: &SpawnBotsGlobals,
    variable: &Global,
    category: &str,
    name: &str,
    default: i32,
    sort_order: i32,
) -> Action {
    let setting = workshop_setting_combo(
        category,
        name,
        default,
        BUTTONS.map(|(_, label)| label),
        sort_order,
    );
    set_global_variable(variable, value_in_array(&g.buttons, setting))
}

fn keybinds(g: &SpawnBotsGlobals) -> Vec<Action> {
    let menu = |variable, name, default, sort_order| {
        keybind(g, variable, "Bot Menu Keybinds", name, default, sort_order)
    };
    let utility = |variable, name, default, sort_order| {
        keybind(g, variable, "Utility Keybinds", name, default, sort_order)
    };
    vec![
        menu(&g.keybind_menu, "Toggle Bot Menu", 8, 0),
        menu(&g.keybind_create_bot, "Create Bot", 1, 1),
        menu(&g.keybind_destroy_bot, "Destroy Bot", 0, 2),
        menu(&g.keybind_cycle_hero_forward, "Cycle Hero Forward", 6, 3),
        menu(&g.keybind_cycle_hero_back, "Cycle Hero Backward", 2, 4),
        menu(
            &g.keybind_cycle_button_forward,
            "Cycle Button Forward",
            3,
            5,
        ),
        menu(&g.keybind_cycle_button_back, "Cycle Button Backward", 4, 6),
        menu(&g.keybind_swap_team, "Swap Team", 7, 7),
        menu(&g.keybind_press_button, "Press Button", 9, 8),
        utility(&g.keybind_reset_cooldowns, "Reset All Cooldowns", 6, 9),
        utility(&g.keybind_change_hero, "Change Hero (Hold)", 6, 10),
    ]
}

fn globals(g: &SpawnBotsGlobals) -> BasicRule {
    let colors = HERO_COLORS
        .iter()
        .map(|&(r, green, b)| custom_color(i32::from(r), i32::from(green), i32::from(b), 255));
    let transformative = [
        Hero::Doomfist,
        Hero::Orisa,
        Hero::Roadhog,
        Hero::Sigma,
        Hero::Bastion,
        Hero::Junkrat,
        Hero::Sojourn,
        Hero::Soldier,
        Hero::Torbjorn,
        Hero::Illari,
        Hero::Venture,
    ];
    let buildable = [Hero::Symmetra, Hero::Baptiste, Hero::Lifeweaver];
    let is_mode = |mode| current_game_mode().equals(game_mode(mode));
    let mut actions = vec![
        set_global_variable(&g.hero_colors, array(colors)),
        set_global_variable(&g.transformative_ults, heroes(&transformative)),
        set_global_variable(&g.buildable_ults, heroes(&buildable)),
        set_global_variable(&g.buttons, array(BUTTONS.map(|(b, _)| button(b)))),
    ];
    actions.extend(keybinds(g));
    actions.extend([
        set_global_variable(&g.dummies, empty_array()),
        set_global_variable(&g.i, 0),
        set_global_variable(
            &g.is_ffa,
            or(
                or(
                    is_mode(Gamemode::Deathmatch),
                    is_mode(Gamemode::SnowballFfa),
                ),
                is_mode(Gamemode::BountyHunter),
            ),
        ),
    ]);
    BasicRule {
        actions,
        ..BasicRule::new("Initialize global variables", Event::OngoingGlobal)
    }
}

fn players(p: &SpawnBotsPlayers) -> BasicRule {
    let me = event_player;
    let origin = || vector(0, 0, 0);
    BasicRule {
        actions: vec![
            set_player_variable(me(), &p.mode, 0),
            set_player_variable(me(), &p.show_hud, false),
            set_player_variable(me(), &p.show_instructions, true),
            set_player_variable(me(), &p.hero_index, 0),
            set_player_variable(me(), &p.button_index, 0),
            set_player_variable(me(), &p.team_index, 1),
            set_player_variable(me(), &p.entity_hit, null()),
            set_player_variable(me(), &p.is_changing_hero, false),
            set_player_variable(me(), &p.pos, origin()),
            set_player_variable(me(), &p.rot, origin()),
        ],
        ..BasicRule::new("Initialize player variables", Event::each_player())
    }
}

//! A port of Marblr's "Spawn Bots 2.0" script: open the bot menu to pick a
//! hero, a button and a team, then spawn dummy bots that press that button.

mod bots;
mod colors;
mod controls;
mod hud;
mod init;
mod menu;

use ow_workshop::actions::set_global_variable;
use ow_workshop::data::Team;
use ow_workshop::values::{all_players, current_array_element, filtered_array, is_dummy_bot};
use ow_workshop::{
    BasicSubroutine, Extension, Global, Globals, Hero, Lobby, Mode, PlayerVar, Players, Rule,
    Subroutine, Workshop,
};

#[derive(Globals)]
pub struct SpawnBotsGlobals {
    #[var(name = "HERO_COLORS")]
    pub hero_colors: Global,
    #[var(name = "TRANSFORMATIVE_ULTS")]
    pub transformative_ults: Global,
    #[var(name = "BUILDABLE_ULTS")]
    pub buildable_ults: Global,
    #[var(name = "BUTTONS")]
    pub buttons: Global,
    #[var(name = "KEYBIND_MENU")]
    pub keybind_menu: Global,
    #[var(name = "KEYBIND_CREATE_BOT")]
    pub keybind_create_bot: Global,
    #[var(name = "KEYBIND_DESTROY_BOT")]
    pub keybind_destroy_bot: Global,
    #[var(name = "KEYBIND_CYCLE_HERO_FORWARD")]
    pub keybind_cycle_hero_forward: Global,
    #[var(name = "KEYBIND_CYCLE_HERO_BACK")]
    pub keybind_cycle_hero_back: Global,
    #[var(name = "KEYBIND_CYCLE_BUTTON_FORWARD")]
    pub keybind_cycle_button_forward: Global,
    #[var(name = "KEYBIND_CYCLE_BUTTON_BACK")]
    pub keybind_cycle_button_back: Global,
    #[var(name = "KEYBIND_SWAP_TEAM")]
    pub keybind_swap_team: Global,
    #[var(name = "KEYBIND_PRESS_BUTTON")]
    pub keybind_press_button: Global,
    #[var(name = "KEYBIND_RESET_COOLDOWNS")]
    pub keybind_reset_cooldowns: Global,
    #[var(name = "KEYBIND_CHANGE_HERO")]
    pub keybind_change_hero: Global,
    pub dummies: Global,
    pub i: Global,
    #[var(name = "isFFA")]
    pub is_ffa: Global,
}

#[derive(Players)]
pub struct SpawnBotsPlayers {
    /// 0 is play mode, 1 is the bot menu.
    pub mode: PlayerVar,
    #[var(name = "showHUD")]
    pub show_hud: PlayerVar,
    #[var(name = "showInstructions")]
    pub show_instructions: PlayerVar,
    #[var(name = "heroIndex")]
    pub hero_index: PlayerVar,
    #[var(name = "buttonIndex")]
    pub button_index: PlayerVar,
    #[var(name = "teamIndex")]
    pub team_index: PlayerVar,
    #[var(name = "entityHit")]
    pub entity_hit: PlayerVar,
    #[var(name = "buttonToPress")]
    pub button_to_press: PlayerVar,
    #[var(name = "pressButton")]
    pub press_button: PlayerVar,
    #[var(name = "spawnFacing")]
    pub spawn_facing: PlayerVar,
    #[var(name = "isChangingHero")]
    pub is_changing_hero: PlayerVar,
    pub pos: PlayerVar,
    pub rot: PlayerVar,
}

/// The name of the subroutine that refreshes the `dummies` array.
const BUILD_BOT_ARRAY: &str = "buildBotArray";

#[derive(Default)]
pub struct SpawnBots;

impl Workshop for SpawnBots {
    const NAME: &'static str = "Spawn Bots 2.0";
    const DESCRIPTION: &'static str =
        "Create and destroy bots that press buttons.\n\nCode: C2N23\nLast updated: 2024-10-09";

    type Globals = SpawnBotsGlobals;
    type Players = SpawnBotsPlayers;

    fn lobby() -> Lobby {
        Lobby::new()
            .set("Max Team 1 Players", 5)
            .set("Max Team 2 Players", 5)
    }

    fn modes() -> Vec<Mode> {
        vec![Mode::new("Team Deathmatch").enabled_maps(["Workshop Island"])]
    }

    fn heroes() -> Vec<Hero> {
        Vec::new()
    }

    fn extensions() -> Vec<Extension> {
        vec![Extension::SpawnMoreDummyBots]
    }

    fn subroutines<'a>(
        &'a self,
        g: &'a SpawnBotsGlobals,
        _p: &'a SpawnBotsPlayers,
    ) -> Vec<Box<dyn Subroutine + 'a>> {
        vec![Box::new(build_bot_array(g))]
    }

    fn rules<'a>(
        &'a self,
        g: &'a SpawnBotsGlobals,
        p: &'a SpawnBotsPlayers,
    ) -> Vec<Box<dyn Rule + 'a>> {
        let mut rules = init::rules(g, p);
        rules.extend(controls::rules(g, p));
        rules.extend(hud::rules(g, p));
        rules.extend(menu::rules(g, p));
        rules.extend(bots::rules(g, p));
        rules
    }
}

fn build_bot_array(g: &SpawnBotsGlobals) -> BasicSubroutine {
    BasicSubroutine {
        actions: vec![set_global_variable(
            &g.dummies,
            filtered_array(
                all_players(Team::All),
                is_dummy_bot(current_array_element()),
            ),
        )],
        ..BasicSubroutine::new(BUILD_BOT_ARRAY).titled("Subroutine buildBotArray")
    }
}

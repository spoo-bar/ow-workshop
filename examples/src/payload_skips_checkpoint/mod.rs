//! A port of Marblr's "Payload Skips Checkpoint" script: teleport to a known
//! setup on the current map and touch the payload as it starts rolling back,
//! so it skips over a checkpoint.

mod controls;
mod hud;
mod init;
mod setups;

use ow_workshop::actions::{big_message, if_, set_facing, teleport};
use ow_workshop::data::Relativity;
use ow_workshop::values::{custom_string, event_player, value_in_array};
use ow_workshop::{
    BasicSubroutine, Global, Globals, Hero, Lobby, Mode, Rule, Subroutine, Workshop,
};

#[derive(Globals)]
pub struct PayloadSkipsCheckpointGlobals {
    #[var(name = "BUTTON_ARRAY")]
    pub button_array: Global,
    #[var(name = "KEYBIND_CYCLE")]
    pub keybind_cycle: Global,
    #[var(name = "KEYBIND_TELEPORT")]
    pub keybind_teleport: Global,
    #[var(name = "KEYBIND_TOUCH")]
    pub keybind_touch: Global,
    #[var(name = "ROLL_BACK_TIME")]
    pub roll_back_time: Global,
    #[var(name = "payloadPosition")]
    pub payload_position: Global,
    #[var(name = "payloadProgress")]
    pub payload_progress: Global,
    #[var(name = "setupName")]
    pub setup_name: Global,
    #[var(name = "setupPos")]
    pub setup_pos: Global,
    #[var(name = "setupRot")]
    pub setup_rot: Global,
    #[var(name = "setupCount")]
    pub setup_count: Global,
    pub i: Global,
    pub timer: Global,
    #[var(name = "barColor")]
    pub bar_color: Global,
    pub map: Global,
}

/// The name of the subroutine that moves the player to the selected setup.
const SETUP: &str = "setup";

#[derive(Default)]
pub struct PayloadSkipsCheckpoint;

impl Workshop for PayloadSkipsCheckpoint {
    const NAME: &'static str = "Payload Checkpoint Skipping";
    const DESCRIPTION: &'static str = "Reliably force the payload to skip over a checkpoint, resulting in unintended game mode behavior.\n\nCode: X1Z2T\nLast updated: 2024-10-09";

    type Globals = PayloadSkipsCheckpointGlobals;
    type Players = ();

    fn lobby() -> Lobby {
        Lobby::new()
            .set("Max Team 1 Players", 5)
            .set("Max Team 2 Players", 5)
    }

    fn modes() -> Vec<Mode> {
        vec![Mode::new("Team Deathmatch").enabled_maps(["Workshop Island"])]
    }

    fn heroes() -> Vec<Hero> {
        vec![
            Hero::general()
                .set("Spawn With Ultimate Ready", "Off")
                .set("Ultimate Generation", "100%")
                .set("Ultimate Generation - Combat", "100%")
                .set("Ultimate Generation - Passive", "100%")
                .hero("Tracer", "Blink Cooldown Time", "0%")
                .enabled_heroes(["Tracer"]),
        ]
    }

    fn subroutines<'a>(
        &'a self,
        g: &'a PayloadSkipsCheckpointGlobals,
        _p: &'a (),
    ) -> Vec<Box<dyn Subroutine + 'a>> {
        vec![Box::new(setup(g))]
    }

    fn rules<'a>(
        &'a self,
        g: &'a PayloadSkipsCheckpointGlobals,
        _p: &'a (),
    ) -> Vec<Box<dyn Rule + 'a>> {
        let mut rules = init::rules(g);
        rules.extend(controls::rules(g));
        rules.extend(hud::rules(g));
        rules.extend(controls::testing());
        rules.extend(setups::rules(g));
        rules
    }
}

fn setup(g: &PayloadSkipsCheckpointGlobals) -> BasicSubroutine {
    BasicSubroutine {
        actions: vec![
            if_(
                g.setup_count.get().gt(0),
                [
                    teleport(event_player(), value_in_array(&g.setup_pos, &g.i)),
                    set_facing(
                        event_player(),
                        value_in_array(&g.setup_rot, &g.i),
                        Relativity::ToWorld,
                    ),
                ],
            )
            .or_else([big_message(
                event_player(),
                custom_string("No setup available for {0}", [g.map.get()]),
            )])
            .commented("setup coordinates depend on the map (thanks to Coathar for help)"),
        ],
        ..BasicSubroutine::new(SETUP).titled("Setup Subroutine")
    }
}

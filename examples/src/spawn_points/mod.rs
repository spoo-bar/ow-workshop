//! A port of Marblr's "Spawn Points" script: press Interact to draw every
//! spawn point of the current map, with team averages and the objective.

mod controls;
mod display;
mod init;

use ow_workshop::{Global, Globals, Hero, Lobby, Mode, PlayerVar, Players, Rule, Workshop};

#[derive(Globals)]
pub struct SpawnPointsGlobals {
    pub i: Global,
    #[var(name = "arrayPointsTeam1")]
    pub array_points_team1: Global,
    #[var(name = "arrayPointsTeam2")]
    pub array_points_team2: Global,
    #[var(name = "arrayPointsAll")]
    pub array_points_all: Global,
    #[var(name = "objPos")]
    pub obj_pos: Global,
    pub n0: Global,
    pub n1: Global,
    pub n2: Global,
    pub player: Global,
    pub avg0: Global,
    pub avg1: Global,
    pub avg2: Global,
    #[var(name = "showInstructions")]
    pub show_instructions: Global,
}

#[derive(Players)]
pub struct SpawnPointsPlayers {
    #[var(name = "isChangingHero")]
    pub is_changing_hero: PlayerVar,
    pub pos: PlayerVar,
    pub rot: PlayerVar,
}

#[derive(Default)]
pub struct SpawnPoints;

impl Workshop for SpawnPoints {
    const NAME: &'static str = "Spawn Points";
    const DESCRIPTION: &'static str = "Draw a visualization of spawn points in the level.\n\nCode: W402R\nLast updated: 2024-10-09";

    type Globals = SpawnPointsGlobals;
    type Players = SpawnPointsPlayers;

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

    fn rules(&self, g: &SpawnPointsGlobals, p: &SpawnPointsPlayers) -> Vec<Box<dyn Rule>> {
        let mut rules = init::rules(g, p);
        rules.extend(controls::rules(p));
        rules.extend(display::rules(g));
        rules
    }
}

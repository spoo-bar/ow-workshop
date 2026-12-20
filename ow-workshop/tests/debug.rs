//! Debug instrumentation: generated in debug builds, absent from release builds.

use std::{env, fs};

use ow_workshop::{
    Action, ActionId, Event, Global, Globals, Hero, Lobby, Mode, PlayerVar, Players, Profile, Rule,
    Subroutine, Value, Workshop, WorkshopDebug, script,
};

#[derive(Globals)]
struct G {
    #[debug(label = "Wave", hud = Top, color = Yellow)]
    wave: Global,
    #[var(index = 127)]
    pinned: Global,
}

#[derive(Players)]
struct P {
    #[debug(sort_order = 2)]
    coins: PlayerVar,
}

/// A rule with two events, so two script rules share one counter.
#[derive(WorkshopDebug)]
#[debug(label = "Spawn", hud = Right, log_to_inspector)]
struct OnSpawn {
    wave: Global,
}

impl Rule for OnSpawn {
    fn name(&self) -> String {
        "On spawn".to_owned()
    }
    fn events(&self) -> Vec<Event> {
        vec![Event::each_player(), Event::OngoingGlobal]
    }
    fn actions(&self) -> Vec<Action> {
        vec![self.wave.set(1)]
    }
}

#[derive(WorkshopDebug)]
#[debug(log_to_inspector)]
struct Disabled;

impl Rule for Disabled {
    fn name(&self) -> String {
        "Disabled".to_owned()
    }
    fn enabled(&self) -> bool {
        false
    }
    fn events(&self) -> Vec<Event> {
        vec![Event::OngoingGlobal]
    }
    fn actions(&self) -> Vec<Action> {
        vec![Action::call(ActionId::Wait, [Value::from(1)])]
    }
}

#[derive(WorkshopDebug)]
#[debug(color = Aqua)]
struct NextWave;

impl Subroutine for NextWave {
    fn name(&self) -> String {
        "nextWave".to_owned()
    }
    fn actions(&self) -> Vec<Action> {
        vec![Action::call(ActionId::Wait, [Value::from(1)])]
    }
}

struct Mod;

impl Workshop for Mod {
    const NAME: &'static str = "Debug";
    const DESCRIPTION: &'static str = "";
    type Globals = G;
    type Players = P;

    fn lobby() -> Lobby {
        Lobby::new()
    }
    fn modes() -> Vec<Mode> {
        Vec::new()
    }
    fn heroes() -> Vec<Hero> {
        Vec::new()
    }
    fn subroutines(&self, _: &G, _: &P) -> Vec<Box<dyn Subroutine>> {
        vec![Box::new(NextWave)]
    }
    fn rules(&self, g: &G, _: &P) -> Vec<Box<dyn Rule>> {
        let wave = g.wave.clone();
        vec![Box::new(OnSpawn { wave }), Box::new(Disabled)]
    }
}

/// Set `UPDATE_SNAPSHOTS=1` to rewrite the snapshot after an intended change.
#[test]
fn debug_script_matches_snapshot() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/snapshots/debug.owmod");
    let generated = script(&Mod, Profile::Debug);
    if env::var_os("UPDATE_SNAPSHOTS").is_some() {
        fs::write(path, &generated).unwrap();
    }
    assert_eq!(generated, fs::read_to_string(path).unwrap());
}

#[test]
fn debug_counters_take_the_highest_free_slots() {
    let debug = script(&Mod, Profile::Debug);
    assert!(debug.contains(
        "        125: __debugLastRun__\n        126: __debugRuns__\n        127: pinned\n"
    ));
}

#[test]
fn disabled_rules_are_not_instrumented() {
    let debug = script(&Mod, Profile::Debug);
    let disabled = debug.split("disabled rule (\"Disabled\")").nth(1).unwrap();
    let disabled = &disabled[..disabled.find("\n}\n").unwrap()];
    assert!(!disabled.contains("Log To Inspector"), "{disabled}");
    assert!(!disabled.contains("__debug"), "{disabled}");
    assert!(!debug.contains("Disabled: {0} runs"));
}

#[test]
fn release_script_has_no_debug_helpers_or_variables() {
    let release = script(&Mod, Profile::Release);
    for helper in ["Debug:", "__debug", "Log To Inspector", "Create HUD Text"] {
        assert!(!release.contains(helper), "{helper} in\n{release}");
    }
    assert!(release.contains(
        "variables {\n    global:\n        0: wave\n        127: pinned\n    player:\n        0: coins\n}\n"
    ));
}

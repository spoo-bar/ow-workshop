//! Release tightening: what a release build drops, and that a debug build keeps it.

use ow_workshop::{
    Action, ActionId, BasicRule, BasicSubroutine, DebugOpts, Event, Global, Globals, Hero,
    HudLocation, Lobby, Mode, PlayerVar, Players, Profile, Rule, Subroutine, Value, Workshop,
    script, try_build,
};

#[derive(Globals)]
struct G {
    used: Global,
    unused: Global,
    later: Global,
    #[var(index = 100)]
    pinned: Global,
    #[var(index = 101)]
    pinned_unused: Global,
}

#[derive(Players)]
struct P {
    unused: PlayerVar,
    read: PlayerVar,
}

fn wait() -> Action {
    Action::call(ActionId::Wait, [Value::from(1)])
}

/// One of each item a release build drops.
struct Droppable;

impl Workshop for Droppable {
    const NAME: &'static str = "Droppable";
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
    fn subroutines(&self, g: &G, _: &P) -> Vec<Box<dyn Subroutine>> {
        vec![
            Box::new(BasicSubroutine {
                actions: vec![Action::call_subroutine("nested")],
                ..BasicSubroutine::new("called")
            }),
            Box::new(BasicSubroutine {
                actions: vec![g.later.set(1)],
                ..BasicSubroutine::new("nested")
            }),
            Box::new(BasicSubroutine {
                actions: vec![Action::call_subroutine("onlyFromUncalled")],
                ..BasicSubroutine::new("uncalled")
            }),
            Box::new(BasicSubroutine {
                actions: vec![g.unused.set(1)],
                ..BasicSubroutine::new("onlyFromUncalled")
            }),
        ]
    }
    fn rules(&self, g: &G, p: &P) -> Vec<Box<dyn Rule>> {
        vec![
            Box::new(BasicRule {
                actions: vec![
                    g.used
                        .set(p.read.of(Value::event_player()))
                        .commented("the comment"),
                    g.pinned.set(0),
                    Action::call_subroutine("called"),
                ],
                debug: Some(DebugOpts {
                    label: None,
                    hud: HudLocation::Left,
                    sort_order: 0,
                    color: None,
                    log_to_inspector: true,
                }),
                ..BasicRule::new("Kept", Event::OngoingGlobal)
            }),
            Box::new(BasicRule {
                enabled: false,
                actions: vec![g.unused.set(2)],
                ..BasicRule::new("Off", Event::OngoingGlobal)
            }),
            Box::new(BasicRule {
                events: vec![Event::OngoingGlobal, Event::each_player()],
                ..BasicRule::new("Empty", Event::OngoingGlobal)
            }),
        ]
    }
}

#[test]
fn release_drops_every_droppable_item() {
    let release = script(&Droppable, Profile::Release);
    for dropped in [
        "rule (\"Off\")",
        "the comment",
        "Debug:",
        "__debug",
        "Log To Inspector",
        "rule (\"Empty\")",
        "uncalled",
        "onlyFromUncalled",
        "unused",
    ] {
        assert!(!release.contains(dropped), "{dropped} in\n{release}");
    }
    assert!(release.contains(
        "variables {\n    global:\n        0: used\n        1: later\n        100: pinned\n    player:\n        0: read\n}\n"
    ), "{release}");
    assert!(
        release.contains("subroutines {\n    0: called\n    1: nested\n}\n"),
        "{release}"
    );
}

#[test]
fn debug_keeps_every_droppable_item() {
    let debug = script(&Droppable, Profile::Debug);
    for kept in [
        "disabled rule (\"Off\")",
        "\"the comment\"",
        "Debug: rules",
        "__debugRuns__",
        "Log To Inspector",
        "rule (\"Empty\")",
        "    2: uncalled\n    3: onlyFromUncalled\n",
        "        1: unused\n",
        "        101: pinned_unused\n",
        "        0: unused\n        1: read\n",
    ] {
        assert!(debug.contains(kept), "{kept} not in\n{debug}");
    }
}

#[test]
fn an_empty_rule_is_dropped_with_one_warning() {
    let built = try_build(&Droppable, Profile::Release).unwrap();
    assert_eq!(
        built.warnings,
        ["rule \"Empty\" has no actions and is left out of the release build"]
    );
    assert!(
        try_build(&Droppable, Profile::Debug)
            .unwrap()
            .warnings
            .is_empty()
    );
}

/// A mod with nothing to drop; `debug` turns its debug display on.
struct Tight {
    debug: bool,
}

impl Workshop for Tight {
    const NAME: &'static str = "Tight";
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
    fn subroutines(&self, g: &G, p: &P) -> Vec<Box<dyn Subroutine>> {
        vec![Box::new(BasicSubroutine {
            actions: vec![
                g.later.set(p.unused.of(Value::event_player())),
                g.unused.set(g.pinned_unused.get()),
            ],
            ..BasicSubroutine::new("sub")
        })]
    }
    fn rules(&self, g: &G, p: &P) -> Vec<Box<dyn Rule>> {
        let debug = self.debug.then(|| DebugOpts {
            label: Some("Main".to_owned()),
            hud: HudLocation::Top,
            sort_order: 1,
            color: None,
            log_to_inspector: true,
        });
        vec![Box::new(BasicRule {
            conditions: vec![p.read.of(Value::event_player()).is_true()],
            actions: vec![
                g.used.set(g.pinned.get()),
                wait(),
                Action::start_rule("sub"),
            ],
            debug,
            ..BasicRule::new("Main", Event::each_player())
        })]
    }
}

#[test]
fn release_of_a_tight_mod_is_its_debug_output_without_helpers() {
    let without_helpers = script(&Tight { debug: false }, Profile::Debug);
    assert!(!without_helpers.contains("__debug"));
    assert_eq!(
        script(&Tight { debug: true }, Profile::Release),
        without_helpers
    );
    assert_ne!(
        script(&Tight { debug: true }, Profile::Debug),
        without_helpers
    );
}

//! How control-flow actions are written: block indentation, `End;`, guards, skips and waits.

use ow_workshop::data::Wait;
use ow_workshop::{
    Action, BasicRule, BuildError, Event, Global, Globals, Guard, Hero, Lobby, Mode, Profile, Rule,
    Value, Workshop, script, try_script,
};

#[derive(Globals)]
struct G {
    i: Global,
}

struct Flow(fn(&G) -> Vec<Action>);

impl Workshop for Flow {
    const NAME: &'static str = "Flow";
    const DESCRIPTION: &'static str = "";
    type Globals = G;
    type Players = ();

    fn lobby() -> Lobby {
        Lobby::new()
    }
    fn modes() -> Vec<Mode> {
        Vec::new()
    }
    fn heroes() -> Vec<Hero> {
        Vec::new()
    }
    fn rules(&self, g: &G, (): &()) -> Vec<Box<dyn Rule>> {
        vec![Box::new(BasicRule {
            actions: (self.0)(g),
            ..BasicRule::new("Flow", Event::OngoingGlobal)
        })]
    }
}

/// The lines of the `actions` block of the only rule, under `profile`.
fn actions_with(build: fn(&G) -> Vec<Action>, profile: Profile) -> String {
    let text = script(&Flow(build), profile);
    let start = text.find("    actions {\n").unwrap() + "    actions {\n".len();
    let end = text[start..].find("    }\n}").unwrap() + start;
    text[start..end].to_owned()
}

fn actions(build: fn(&G) -> Vec<Action>) -> String {
    actions_with(build, Profile::Release)
}

#[test]
fn guards_pick_the_action() {
    let text = actions(|_| {
        let cond = || Value::from(true);
        vec![
            Action::Loop(Guard::Always),
            Action::loop_if(cond()),
            Action::Loop(Guard::ConditionIsTrue),
            Action::Loop(Guard::ConditionIsFalse),
            Action::Abort(Guard::Always),
            Action::abort_if(cond()),
            Action::Abort(Guard::ConditionIsTrue),
            Action::Abort(Guard::ConditionIsFalse),
        ]
    });
    assert_eq!(
        text,
        "        Loop;
        Loop If(True);
        Loop If Condition Is True;
        Loop If Condition Is False;
        Abort;
        Abort If(True);
        Abort If Condition Is True;
        Abort If Condition Is False;
"
    );
}

#[test]
fn skips_and_waits() {
    let text = actions(|g| {
        vec![
            Action::skip(2),
            Action::skip_if(g.i.get().equals(0), 3),
            Action::wait(0.25),
            Action::wait_with(1, Wait::AbortWhenFalse),
            Action::wait_with(1, Wait::RestartWhenTrue),
            Action::wait_until(g.i.get().gt(4), 10),
        ]
    });
    assert_eq!(
        text,
        "        Skip(2);
        Skip If(Compare(Global.i, ==, 0), 3);
        Wait(0.25, Ignore Condition);
        Wait(1, Abort When False);
        Wait(1, Restart When True);
        Wait Until(Compare(Global.i, >, 4), 10);
"
    );
}

#[test]
fn blocks_nest_and_close_with_end() {
    let text = actions(|g| {
        vec![Action::repeat_while(
            true.into(),
            [
                g.i.for_range(
                    0,
                    3,
                    1,
                    [Action::when(g.i.get().equals(1), [Action::wait(1)])
                        .or_else([Action::wait(2), Action::Loop(Guard::Always)])],
                ),
                Action::wait(0.1),
            ],
        )]
    });
    assert_eq!(
        text,
        "        While(True);
            For Global Variable(i, 0, 3, 1);
                If(Compare(Global.i, ==, 1));
                    Wait(1, Ignore Condition);
                Else;
                    Wait(2, Ignore Condition);
                    Loop;
                End;
            End;
            Wait(0.1, Ignore Condition);
        End;
"
    );
}

#[test]
fn else_if_chains_share_one_end() {
    let text = actions(|g| {
        let is = |n: i32| g.i.get().equals(n);
        vec![
            Action::when(is(0), [Action::wait(0)])
                .else_if(is(1), [Action::wait(1)])
                .else_if(is(2), [Action::wait(2)])
                .or_else([Action::wait(3)]),
        ]
    });
    assert_eq!(
        text,
        "        If(Compare(Global.i, ==, 0));
            Wait(0, Ignore Condition);
        Else If(Compare(Global.i, ==, 1));
            Wait(1, Ignore Condition);
        Else If(Compare(Global.i, ==, 2));
            Wait(2, Ignore Condition);
        Else;
            Wait(3, Ignore Condition);
        End;
"
    );
}

#[test]
fn an_else_with_more_than_an_if_stays_an_else() {
    let text = actions(|g| {
        vec![
            Action::when(g.i.get().equals(0), [Action::wait(0)]).or_else([
                Action::when(g.i.get().equals(1), [Action::wait(1)]),
                Action::wait(2),
            ]),
        ]
    });
    assert_eq!(
        text,
        "        If(Compare(Global.i, ==, 0));
            Wait(0, Ignore Condition);
        Else;
            If(Compare(Global.i, ==, 1));
                Wait(1, Ignore Condition);
            End;
            Wait(2, Ignore Condition);
        End;
"
    );
}

#[test]
fn comments_inside_blocks_follow_the_profile() {
    let build = |g: &G| vec![g.i.for_range(0, 2, 1, [Action::wait(1).commented("pause")])];
    assert!(!actions_with(build, Profile::Release).contains("pause"));
    assert!(
        actions_with(build, Profile::Debug)
            .contains("            \"pause\"\n            Wait(1, Ignore Condition);")
    );
}

#[test]
fn calls_inside_loops_are_checked() {
    let result = try_script(
        &Flow(|_| {
            vec![Action::repeat_while(
                true.into(),
                [Action::call_subroutine("missing")],
            )]
        }),
        Profile::Release,
    );
    assert!(
        matches!(result, Err(BuildError::UndeclaredSubroutine(ref e)) if e.subroutine == "missing"),
        "{result:?}"
    );
}

#[test]
#[should_panic(expected = "already has an `Else`")]
fn else_if_after_else_panics() {
    let _ = Action::when(true.into(), [])
        .or_else([Action::wait(1)])
        .else_if(false.into(), []);
}

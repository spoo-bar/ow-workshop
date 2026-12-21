//! The debug helpers appended to a debug build: HUD lines, run counters and inspector logs.

use crate::script::{RuleData, Script, Trigger};
use crate::{
    Action, ActionId, BuildError, DebugOpts, Event, Global, ModifyOp, Value, ValueId, data::Color,
};

/// Adds the debug helpers to `script`. Only enabled items are instrumented.
#[allow(clippy::result_large_err)]
pub(crate) fn apply(script: &mut Script) -> Result<(), BuildError> {
    let tracked = tracked(script);
    let mut panels = variable_panels(script);
    if !tracked.is_empty() {
        let [runs, last_run] = counters(&script.globals).ok_or(BuildError::NoDebugSlots)?;
        for rule in script.rules.iter_mut().filter(|rule| rule.enabled) {
            let Some((item, opts)) = &rule.debug else {
                continue;
            };
            let slot = tracked.iter().position(|(key, ..)| key == item);
            let slot = Value::from(i32::try_from(slot.expect("tracked")).expect("few items"));
            let mut prologue = vec![
                runs.modify_at(slot.clone(), ModifyOp::Add, 1),
                last_run.set_at(slot, Value::of(ValueId::GetTotalTimeElapsed)),
            ];
            if opts.log_to_inspector {
                let line = Value::string(rule.name.clone(), []);
                prologue.push(Action::call(ActionId::LogToInspector, [line]));
            }
            rule.actions.splice(0..0, prologue);
        }
        panels.extend(run_panel(&tracked, &runs, &last_run));
        script.globals.extend([runs, last_run]);
        script.globals.sort_by_key(|var| var.index);
    }
    script.rules.extend(panels);
    Ok(())
}

/// Each enabled item with debug options, once, with its key, name and options.
fn tracked(script: &Script) -> Vec<(usize, String, DebugOpts)> {
    let mut tracked: Vec<(usize, String, DebugOpts)> = Vec::new();
    for rule in script.rules.iter().filter(|rule| rule.enabled) {
        if let Some((item, opts)) = &rule.debug {
            if !tracked.iter().any(|(key, ..)| key == item) {
                tracked.push((*item, rule.name.clone(), opts.clone()));
            }
        }
    }
    tracked
}

/// The run-count and last-run arrays, in the two highest free global slots.
fn counters(globals: &[Global]) -> Option<[Global; 2]> {
    let mut free = (0..=127u8)
        .rev()
        .filter(|index| globals.iter().all(|var| var.index != *index));
    let mut slot = |name| {
        free.next().map(|index| Global {
            name,
            index,
            pinned: false,
            debug: None,
        })
    };
    Some([slot("__debugRuns__")?, slot("__debugLastRun__")?])
}

/// One HUD line per variable that declares debug options.
fn variable_panels(script: &Script) -> Vec<RuleData> {
    let global_lines: Vec<Action> = script
        .globals
        .iter()
        .filter_map(|var| {
            let opts = var.debug.as_ref()?;
            let text = format!("{}: {{0}}", opts.label.as_deref().unwrap_or(var.name));
            Some(hud_line(
                all_players(),
                opts,
                Value::string(text, [var.into()]),
            ))
        })
        .collect();
    let player_lines: Vec<Action> = script
        .players
        .iter()
        .filter_map(|var| {
            let opts = var.debug.as_ref()?;
            let text = format!("{}: {{0}}", opts.label.as_deref().unwrap_or(var.name));
            let value = var.of(Value::event_player());
            Some(hud_line(
                Value::event_player(),
                opts,
                Value::string(text, [value]),
            ))
        })
        .collect();
    [
        panel(
            "Debug: global variables",
            Event::OngoingGlobal,
            global_lines,
        ),
        panel(
            "Debug: player variables",
            Event::each_player(),
            player_lines,
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// One HUD line per tracked rule or subroutine: how often it ran and when it last did.
fn run_panel(
    tracked: &[(usize, String, DebugOpts)],
    runs: &Global,
    last_run: &Global,
) -> Option<RuleData> {
    let lines = tracked
        .iter()
        .zip(0..)
        .map(|((_, name, opts), slot)| {
            let at = |var: &Global| Value::call(ValueId::ValueInArray, [var.into(), slot.into()]);
            let text = format!(
                "{}: {{0}} runs, last at {{1}}s",
                opts.label.as_deref().unwrap_or(name)
            );
            hud_line(
                all_players(),
                opts,
                Value::string(text, [at(runs), at(last_run)]),
            )
        })
        .collect();
    panel("Debug: rules", Event::OngoingGlobal, lines)
}

fn panel(name: &str, event: Event, actions: Vec<Action>) -> Option<RuleData> {
    (!actions.is_empty()).then(|| RuleData {
        name: name.to_owned(),
        enabled: true,
        trigger: Trigger::Event(event),
        conditions: Vec::new(),
        actions,
        debug: None,
    })
}

fn all_players() -> Value {
    Value::call(ValueId::GetPlayers, [Value::Constant("All Teams")])
}

fn hud_line(visible_to: Value, opts: &DebugOpts, text: Value) -> Action {
    let color = || Value::from(opts.color.unwrap_or(Color::White));
    Action::call(
        ActionId::HudText,
        [
            visible_to,
            Value::null(),
            Value::null(),
            text,
            Value::Constant(opts.hud.name()),
            opts.sort_order.into(),
            color(),
            color(),
            color(),
            Value::Constant("Visible To and String"),
            Value::Constant("Default Visibility"),
        ],
    )
}

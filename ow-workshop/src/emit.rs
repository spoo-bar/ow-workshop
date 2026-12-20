//! Prints a [`Script`] as workshop text.

use std::fmt::Write as _;

use crate::script::{RuleData, Script, Trigger};
use crate::settings::{Entry, quoted};
use crate::{Action, ActionId, Chase, Event, Guard, PlayerFilter, TeamFilter, Value};

pub(crate) fn write(script: &Script) -> String {
    let mut out = String::new();
    settings(&mut out, script);
    variables(&mut out, script);
    if !script.subroutines.is_empty() {
        out.push_str("subroutines {\n");
        for (index, name) in script.subroutines.iter().enumerate() {
            let _ = writeln!(out, "    {index}: {name}");
        }
        out.push_str("}\n");
    }
    for data in &script.rules {
        rule(&mut out, data);
    }
    out
}

struct Tabbed<'a> {
    out: &'a mut String,
    depth: usize,
}

impl Tabbed<'_> {
    fn line(&mut self, text: &str) {
        let _ = writeln!(self.out, "{}{text}", "\t".repeat(self.depth));
    }

    fn block(&mut self, title: &str, body: impl FnOnce(&mut Self)) {
        self.line(title);
        self.line("{");
        self.depth += 1;
        body(self);
        self.depth -= 1;
        self.line("}");
    }

    fn entries(&mut self, entries: &[Entry]) {
        for Entry { key, value, .. } in entries {
            self.line(&format!("{key}: {value}"));
        }
    }

    fn list(&mut self, title: &str, items: &[String]) {
        if !items.is_empty() {
            self.block(title, |t| items.iter().for_each(|item| t.line(item)));
        }
    }
}

fn settings(out: &mut String, script: &Script) {
    let resolved = &script.settings;
    let mut tabbed = Tabbed { out, depth: 0 };
    tabbed.block("settings", |t| {
        t.block("main", |t| t.entries(&resolved.main));
        if !resolved.lobby.is_empty() {
            t.block("lobby", |t| t.entries(&resolved.lobby));
        }
        if !resolved.modes.is_empty() {
            t.block("modes", |t| {
                for mode in &resolved.modes {
                    let prefix = if mode.enabled { "" } else { "disabled " };
                    t.block(&format!("{prefix}{}", mode.name), |t| {
                        t.entries(&mode.entries);
                        t.list("enabled maps", &mode.enabled_maps);
                        t.list("disabled maps", &mode.disabled_maps);
                    });
                }
            });
        }
        if !resolved.heroes.is_empty() {
            t.block("heroes", |t| {
                for scope in &resolved.heroes {
                    t.block(&scope.scope, |t| {
                        t.entries(&scope.entries);
                        for (hero, entries) in &scope.heroes {
                            t.block(hero, |t| t.entries(entries));
                        }
                        t.list("enabled heroes", &scope.enabled_heroes);
                        t.list("disabled heroes", &scope.disabled_heroes);
                    });
                }
            });
        }
        if !script.extensions.is_empty() {
            t.block("extensions", |t| {
                for extension in &script.extensions {
                    t.line(extension.name());
                }
            });
        }
    });
}

fn variables(out: &mut String, script: &Script) {
    if script.globals.is_empty() && script.players.is_empty() {
        return;
    }
    out.push_str("variables {\n");
    let mut section = |title: &str, names: Vec<(u8, &str)>| {
        if names.is_empty() {
            return;
        }
        let _ = writeln!(out, "    {title}:");
        for (index, name) in names {
            let _ = writeln!(out, "        {index}: {name}");
        }
    };
    section(
        "global",
        script
            .globals
            .iter()
            .map(|var| (var.index, var.name))
            .collect(),
    );
    section(
        "player",
        script
            .players
            .iter()
            .map(|var| (var.index, var.name))
            .collect(),
    );
    out.push_str("}\n");
}

fn rule(out: &mut String, data: &RuleData) {
    let prefix = if data.enabled { "" } else { "disabled " };
    let _ = writeln!(out, "{prefix}rule ({}) {{", quoted(&data.name));
    out.push_str("    event {\n");
    for line in trigger_lines(&data.trigger) {
        let _ = writeln!(out, "        {line};");
    }
    out.push_str("    }\n");
    if !data.conditions.is_empty() {
        out.push_str("    conditions {\n");
        for condition in &data.conditions {
            let (lhs, rhs) = (value(&condition.lhs), value(&condition.rhs));
            let _ = writeln!(out, "        {lhs} {} {rhs};", condition.op.name());
        }
        out.push_str("    }\n");
    }
    out.push_str("    actions {\n");
    actions(out, &data.actions, 2);
    out.push_str("    }\n}\n\n");
}

fn trigger_lines(trigger: &Trigger) -> Vec<String> {
    match trigger {
        Trigger::Subroutine(name) => vec!["Subroutine".to_owned(), name.clone()],
        Trigger::Event(Event::OngoingGlobal) => vec!["Ongoing - Global".to_owned()],
        Trigger::Event(Event::Player { kind, team, player }) => {
            let team = match team {
                TeamFilter::All => "All",
                TeamFilter::Team1 => "Team 1",
                TeamFilter::Team2 => "Team 2",
            };
            let player = match player {
                PlayerFilter::All => "All".to_owned(),
                PlayerFilter::Slot(slot) => format!("Slot {slot}"),
                PlayerFilter::Hero(hero) => hero.name().to_owned(),
            };
            vec![kind.name().to_owned(), team.to_owned(), player]
        }
    }
}

/// One action as written at the top level of an `actions` block, without the final newline.
pub(crate) fn action(action: &Action) -> String {
    let mut out = String::new();
    actions(&mut out, std::slice::from_ref(action), 0);
    out.truncate(out.trim_end().len());
    out
}

#[allow(clippy::too_many_lines)]
fn actions(out: &mut String, list: &[Action], depth: usize) {
    let pad = "    ".repeat(depth);
    for action in list {
        match action {
            Action::Call { id, args } => {
                let _ = writeln!(out, "{pad}{};", call(id.name(), args));
            }
            Action::SetGlobal { var, value: v } => {
                let _ = writeln!(out, "{pad}Set Global Variable({}, {});", var.name, value(v));
            }
            Action::SetPlayerVar {
                player,
                var,
                value: v,
            } => {
                let (player, v) = (value(player), value(v));
                let _ = writeln!(
                    out,
                    "{pad}Set Player Variable({player}, {}, {v});",
                    var.name
                );
            }
            Action::SetGlobalAt {
                var,
                index,
                value: v,
            } => {
                let (index, v) = (value(index), value(v));
                let _ = writeln!(
                    out,
                    "{pad}Set Global Variable At Index({}, {index}, {v});",
                    var.name
                );
            }
            Action::SetPlayerVarAt {
                player,
                var,
                index,
                value: v,
            } => {
                let (player, index, v) = (value(player), value(index), value(v));
                let _ = writeln!(
                    out,
                    "{pad}Set Player Variable At Index({player}, {}, {index}, {v});",
                    var.name
                );
            }
            Action::ModifyGlobal {
                var,
                index,
                op,
                value: v,
            } => {
                let (op, v) = (op.name(), value(v));
                let _ = match index {
                    None => writeln!(out, "{pad}Modify Global Variable({}, {op}, {v});", var.name),
                    Some(index) => writeln!(
                        out,
                        "{pad}Modify Global Variable At Index({}, {}, {op}, {v});",
                        var.name,
                        value(index)
                    ),
                };
            }
            Action::ModifyPlayerVar {
                player,
                var,
                index,
                op,
                value: v,
            } => {
                let (player, op, v) = (value(player), op.name(), value(v));
                let _ = match index {
                    None => writeln!(
                        out,
                        "{pad}Modify Player Variable({player}, {}, {op}, {v});",
                        var.name
                    ),
                    Some(index) => writeln!(
                        out,
                        "{pad}Modify Player Variable At Index({player}, {}, {}, {op}, {v});",
                        var.name,
                        value(index)
                    ),
                };
            }
            Action::ChaseGlobal {
                var,
                destination,
                mode,
            } => {
                let (kind, tail) = chase(mode);
                let _ = writeln!(
                    out,
                    "{pad}Chase Global Variable {kind}({}, {}, {tail});",
                    var.name,
                    value(destination)
                );
            }
            Action::ChasePlayerVar {
                player,
                var,
                destination,
                mode,
            } => {
                let (kind, tail) = chase(mode);
                let _ = writeln!(
                    out,
                    "{pad}Chase Player Variable {kind}({}, {}, {}, {tail});",
                    value(player),
                    var.name,
                    value(destination)
                );
            }
            Action::StopChasingGlobal(var) => {
                let _ = writeln!(out, "{pad}Stop Chasing Global Variable({});", var.name);
            }
            Action::StopChasingPlayerVar { player, var } => {
                let _ = writeln!(
                    out,
                    "{pad}Stop Chasing Player Variable({}, {});",
                    value(player),
                    var.name
                );
            }
            Action::If {
                cond,
                then,
                otherwise,
            } => if_chain(out, cond, then, otherwise, depth),
            Action::While { cond, body } => {
                block(
                    out,
                    &call(ActionId::While.name(), std::slice::from_ref(cond)),
                    body,
                    depth,
                );
            }
            Action::ForGlobal {
                var,
                from,
                to,
                step,
                body,
            } => {
                let header = format!(
                    "For Global Variable({}, {}, {}, {})",
                    var.name,
                    value(from),
                    value(to),
                    value(step)
                );
                block(out, &header, body, depth);
            }
            Action::ForPlayerVar {
                player,
                var,
                from,
                to,
                step,
                body,
            } => {
                let header = format!(
                    "For Player Variable({}, {}, {}, {}, {})",
                    value(player),
                    var.name,
                    value(from),
                    value(to),
                    value(step)
                );
                block(out, &header, body, depth);
            }
            Action::Loop(guard) => {
                let ids = [
                    ActionId::Loop,
                    ActionId::LoopIf,
                    ActionId::LoopIfConditionIsTrue,
                    ActionId::LoopIfConditionIsFalse,
                ];
                let _ = writeln!(out, "{pad}{};", guarded(guard, ids));
            }
            Action::Abort(guard) => {
                let ids = [
                    ActionId::Return,
                    ActionId::AbortIf,
                    ActionId::AbortIfConditionIsTrue,
                    ActionId::AbortIfConditionIsFalse,
                ];
                let _ = writeln!(out, "{pad}{};", guarded(guard, ids));
            }
            Action::Skip { cond, count } => {
                let line = match cond {
                    None => call(ActionId::Skip.name(), std::slice::from_ref(count)),
                    Some(cond) => call(ActionId::SkipIf.name(), &[cond.clone(), count.clone()]),
                };
                let _ = writeln!(out, "{pad}{line};");
            }
            Action::Wait { seconds, behavior } => {
                let args = [seconds.clone(), (*behavior).into()];
                let _ = writeln!(out, "{pad}{};", call(ActionId::Wait.name(), &args));
            }
            Action::WaitUntil { cond, timeout } => {
                let args = [cond.clone(), timeout.clone()];
                let _ = writeln!(out, "{pad}{};", call(ActionId::WaitUntil.name(), &args));
            }
            Action::CallSubroutine(name) => {
                let _ = writeln!(out, "{pad}Call Subroutine({name});");
            }
            Action::StartRule {
                subroutine,
                if_running,
            } => {
                let _ = writeln!(out, "{pad}Start Rule({subroutine}, {});", if_running.name());
            }
            Action::Commented { comment, action } => {
                let _ = writeln!(out, "{pad}{}", quoted(comment));
                actions(out, std::slice::from_ref(action), depth);
            }
        }
    }
}

/// `header;`, the body one level deeper, and `End;`.
fn block(out: &mut String, header: &str, body: &[Action], depth: usize) {
    let pad = "    ".repeat(depth);
    let _ = writeln!(out, "{pad}{header};");
    actions(out, body, depth + 1);
    let _ = writeln!(out, "{pad}End;");
}

/// `If`, any `Else If` and `Else` branches, and one `End;` for the chain.
fn if_chain(out: &mut String, cond: &Value, then: &[Action], otherwise: &[Action], depth: usize) {
    let pad = "    ".repeat(depth);
    let _ = writeln!(out, "{pad}If({});", value(cond));
    actions(out, then, depth + 1);
    let mut rest = otherwise;
    loop {
        let (comments, branch) = else_if(rest);
        if let Some(Action::If {
            cond,
            then,
            otherwise,
        }) = branch
        {
            for comment in comments {
                let _ = writeln!(out, "{pad}{}", quoted(comment));
            }
            let _ = writeln!(out, "{pad}Else If({});", value(cond));
            actions(out, then, depth + 1);
            rest = otherwise;
        } else {
            if !rest.is_empty() {
                let _ = writeln!(out, "{pad}Else;");
                actions(out, rest, depth + 1);
            }
            break;
        }
    }
    let _ = writeln!(out, "{pad}End;");
}

/// The comments and the `If` of an `otherwise` that is a single, possibly commented, `If`.
fn else_if(otherwise: &[Action]) -> (Vec<&str>, Option<&Action>) {
    let [first] = otherwise else {
        return (Vec::new(), None);
    };
    let (mut action, mut comments) = (first, Vec::new());
    while let Action::Commented {
        comment,
        action: inner,
    } = action
    {
        comments.push(comment.as_str());
        action = inner;
    }
    match action {
        Action::If { .. } => (comments, Some(action)),
        _ => (Vec::new(), None),
    }
}

/// A `Loop` or `Abort` line, picking the action from `ids` (plain, `If`, `Is True`, `Is False`).
fn guarded(guard: &Guard, ids: [ActionId; 4]) -> String {
    match guard {
        Guard::Always => ids[0].name().to_owned(),
        Guard::If(cond) => call(ids[1].name(), std::slice::from_ref(cond)),
        Guard::ConditionIsTrue => ids[2].name().to_owned(),
        Guard::ConditionIsFalse => ids[3].name().to_owned(),
    }
}

pub(crate) fn value(v: &Value) -> String {
    match v {
        Value::Number(n) => n.to_string(),
        Value::Bool(true) => "True".to_owned(),
        Value::Bool(false) => "False".to_owned(),
        Value::Call { id, args } => call(id.name(), args),
        Value::Constant(name) => (*name).to_owned(),
        Value::CustomString { text, args } => {
            let (text, args) = crate::strings::lower(text, args);
            let mut parts = vec![quoted(&text)];
            parts.extend(args.iter().map(value));
            format!("Custom String({})", parts.join(", "))
        }
        Value::Global(var) => format!("Global.{}", var.name),
        Value::PlayerVar { player, var } => format!("({}).{}", value(player), var.name),
        Value::Compare { lhs, op, rhs } => {
            format!("Compare({}, {}, {})", value(lhs), op.name(), value(rhs))
        }
    }
}

fn call(name: &str, args: &[Value]) -> String {
    if args.is_empty() {
        return name.to_owned();
    }
    let args: Vec<String> = args.iter().map(value).collect();
    format!("{name}({})", args.join(", "))
}

/// The action-name suffix and the trailing arguments of a chase.
fn chase(mode: &Chase) -> (&'static str, String) {
    match mode {
        Chase::AtRate { rate, reevaluation } => (
            "At Rate",
            format!("{}, {}", value(rate), reevaluation.name()),
        ),
        Chase::OverTime {
            duration,
            reevaluation,
        } => (
            "Over Time",
            format!("{}, {}", value(duration), reevaluation.name()),
        ),
    }
}

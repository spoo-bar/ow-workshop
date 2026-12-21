//! The passes that tighten a release build: each drops something a shipped script does not need.

use std::collections::HashSet;

use crate::script::{Script, Trigger};
use crate::{Action, Chase, Condition, Guard, Value};

/// Applies every release pass to `script`, returning the build warnings.
pub(crate) fn tighten(script: &mut Script) -> Vec<String> {
    script.rules.retain(|rule| rule.enabled);
    for rule in &mut script.rules {
        rule.actions = strip_comments(std::mem::take(&mut rule.actions));
    }
    let warnings = drop_empty_rules(script);
    drop_uncalled_subroutines(script);
    drop_unused_variables(script);
    warnings
}

fn strip_comments(actions: Vec<Action>) -> Vec<Action> {
    actions
        .into_iter()
        .map(|action| match action {
            Action::Commented { action, .. } => strip_comments(vec![*action]).remove(0),
            block => block.map_bodies(&mut strip_comments),
        })
        .collect()
}

/// Drops event rules with no actions, warning once per rule name.
fn drop_empty_rules(script: &mut Script) -> Vec<String> {
    let mut warnings: Vec<String> = Vec::new();
    script.rules.retain(|rule| {
        let empty = rule.actions.is_empty() && matches!(rule.trigger, Trigger::Event(_));
        if empty {
            let warning = format!(
                "rule \"{}\" has no actions and is left out of the release build",
                rule.name
            );
            if !warnings.contains(&warning) {
                warnings.push(warning);
            }
        }
        !empty
    });
    warnings
}

/// Drops subroutines that no event rule reaches, directly or through other subroutines.
fn drop_uncalled_subroutines(script: &mut Script) {
    let mut called = HashSet::new();
    let mut pending: Vec<&[Action]> = script
        .rules
        .iter()
        .filter(|rule| matches!(rule.trigger, Trigger::Event(_)))
        .map(|rule| rule.actions.as_slice())
        .collect();
    while let Some(actions) = pending.pop() {
        let mut found = Vec::new();
        calls(actions, &mut found);
        for name in found {
            if called.insert(name.clone()) {
                pending.extend(script.rules.iter().filter_map(|rule| match &rule.trigger {
                    Trigger::Subroutine(sub) if *sub == name => Some(rule.actions.as_slice()),
                    _ => None,
                }));
            }
        }
    }
    script.subroutines.retain(|name| called.contains(name));
    script.rules.retain(|rule| match &rule.trigger {
        Trigger::Subroutine(name) => called.contains(name),
        Trigger::Event(_) => true,
    });
}

fn calls(actions: &[Action], out: &mut Vec<String>) {
    for action in actions {
        match action {
            Action::CallSubroutine(name)
            | Action::StartRule {
                subroutine: name, ..
            } => out.push(name.clone()),
            Action::Commented { action, .. } => calls(std::slice::from_ref(action), out),
            block => block.bodies().into_iter().for_each(|body| calls(body, out)),
        }
    }
}

/// Drops variables that no rule reads or writes, then re-indexes the unpinned ones densely.
fn drop_unused_variables(script: &mut Script) {
    let mut used = Used::default();
    for rule in &script.rules {
        rule.conditions.iter().for_each(|c| used.condition(c));
        used.actions(&rule.actions);
    }
    script.globals.retain(|var| used.globals.contains(var.name));
    script.players.retain(|var| used.players.contains(var.name));
    let globals: Vec<_> = script.globals.iter().map(|v| (v.index, v.pinned)).collect();
    for (var, index) in script.globals.iter_mut().zip(reindex(&globals)) {
        var.index = index;
    }
    let players: Vec<_> = script.players.iter().map(|v| (v.index, v.pinned)).collect();
    for (var, index) in script.players.iter_mut().zip(reindex(&players)) {
        var.index = index;
    }
    script.globals.sort_by_key(|var| var.index);
    script.players.sort_by_key(|var| var.index);
}

/// New indices for `(index, pinned)` pairs in index order: pinned ones stay,
/// the others take the lowest free slots in their current order.
fn reindex(vars: &[(u8, bool)]) -> Vec<u8> {
    let taken: HashSet<u8> = vars
        .iter()
        .filter(|(_, pinned)| *pinned)
        .map(|(index, _)| *index)
        .collect();
    let mut free = (0..=127u8).filter(|index| !taken.contains(index));
    vars.iter()
        .map(|&(index, pinned)| {
            if pinned {
                index
            } else {
                free.next().expect("at most 128 variables")
            }
        })
        .collect()
}

/// The names of the variables a script refers to.
#[derive(Default)]
struct Used {
    globals: HashSet<&'static str>,
    players: HashSet<&'static str>,
}

impl Used {
    fn condition(&mut self, condition: &Condition) {
        self.value(&condition.lhs);
        self.value(&condition.rhs);
    }

    fn values<'a>(&mut self, values: impl IntoIterator<Item = &'a Value>) {
        values.into_iter().for_each(|value| self.value(value));
    }

    fn value(&mut self, value: &Value) {
        match value {
            Value::Number(_) | Value::Bool(_) | Value::Constant(_) => {}
            Value::Call { args, .. } | Value::CustomString { args, .. } => self.values(args),
            Value::Global(var) => {
                self.globals.insert(var.name);
            }
            Value::PlayerVar { player, var } => {
                self.players.insert(var.name);
                self.value(player);
            }
            Value::Compare { lhs, rhs, .. } => self.values([&**lhs, &**rhs]),
        }
    }

    fn chase(&mut self, mode: &Chase) {
        match mode {
            Chase::AtRate { rate: speed, .. }
            | Chase::OverTime {
                duration: speed, ..
            } => self.value(speed),
        }
    }

    fn guard(&mut self, guard: &Guard) {
        if let Guard::If(cond) = guard {
            self.value(cond);
        }
    }

    fn actions(&mut self, actions: &[Action]) {
        for action in actions {
            self.action(action);
        }
    }

    fn action(&mut self, action: &Action) {
        if self.global_action(action) || self.player_action(action) {
            return;
        }
        match action {
            Action::Call { args, .. } => self.values(args),
            Action::If {
                cond,
                then,
                otherwise,
            } => {
                self.value(cond);
                self.actions(then);
                self.actions(otherwise);
            }
            Action::While { cond, body } => {
                self.value(cond);
                self.actions(body);
            }
            Action::Loop(guard) | Action::Abort(guard) => self.guard(guard),
            Action::Skip { cond, count } => self.values(cond.iter().chain([count])),
            Action::Wait { seconds, .. } => self.value(seconds),
            Action::WaitUntil { cond, timeout } => self.values([cond, timeout]),
            Action::CallSubroutine(_) | Action::StartRule { .. } => {}
            Action::Commented { action, .. } => self.action(action),
            _ => unreachable!("variable actions are handled above"),
        }
    }

    /// Records an action on a global variable. False for any other action.
    fn global_action(&mut self, action: &Action) -> bool {
        match action {
            Action::SetGlobal { var, value } => {
                self.globals.insert(var.name);
                self.value(value);
            }
            Action::SetGlobalAt { var, index, value } => {
                self.globals.insert(var.name);
                self.values([index, value]);
            }
            Action::ModifyGlobal {
                var, index, value, ..
            } => {
                self.globals.insert(var.name);
                self.values(index.iter().chain([value]));
            }
            Action::ChaseGlobal {
                var,
                destination,
                mode,
            } => {
                self.globals.insert(var.name);
                self.value(destination);
                self.chase(mode);
            }
            Action::StopChasingGlobal(var) => {
                self.globals.insert(var.name);
            }
            Action::ForGlobal {
                var,
                from,
                to,
                step,
                body,
            } => {
                self.globals.insert(var.name);
                self.values([from, to, step]);
                self.actions(body);
            }
            _ => return false,
        }
        true
    }

    /// Records an action on a player variable. False for any other action.
    fn player_action(&mut self, action: &Action) -> bool {
        match action {
            Action::SetPlayerVar { player, var, value } => {
                self.players.insert(var.name);
                self.values([player, value]);
            }
            Action::SetPlayerVarAt {
                player,
                var,
                index,
                value,
            } => {
                self.players.insert(var.name);
                self.values([player, index, value]);
            }
            Action::ModifyPlayerVar {
                player,
                var,
                index,
                value,
                ..
            } => {
                self.players.insert(var.name);
                self.values([player, value].into_iter().chain(index));
            }
            Action::ChasePlayerVar {
                player,
                var,
                destination,
                mode,
            } => {
                self.players.insert(var.name);
                self.values([player, destination]);
                self.chase(mode);
            }
            Action::StopChasingPlayerVar { player, var } => {
                self.players.insert(var.name);
                self.value(player);
            }
            Action::ForPlayerVar {
                player,
                var,
                from,
                to,
                step,
                body,
            } => {
                self.players.insert(var.name);
                self.values([player, from, to, step]);
                self.actions(body);
            }
            _ => return false,
        }
        true
    }
}

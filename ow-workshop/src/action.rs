use std::fmt;

use crate::{
    ActionId, ChaseRateReeval, ChaseTimeReeval, Global, ModifyOp, PlayerVar, StartRuleBehavior,
    Value, data,
};

/// How a chase action moves a variable toward its destination.
#[derive(Clone, Debug, PartialEq)]
pub enum Chase {
    /// `... At Rate`: change by `rate` per second.
    AtRate {
        /// Units per second.
        rate: Value,
        /// Which arguments are re-read while chasing.
        reevaluation: ChaseRateReeval,
    },
    /// `... Over Time`: arrive after `duration` seconds.
    OverTime {
        /// Seconds until arrival.
        duration: Value,
        /// Which arguments are re-read while chasing.
        reevaluation: ChaseTimeReeval,
    },
}

impl Chase {
    /// Chase at `rate` per second, re-reading destination and rate.
    pub fn at_rate(rate: impl Into<Value>) -> Self {
        Self::AtRate {
            rate: rate.into(),
            reevaluation: ChaseRateReeval::DestinationAndRate,
        }
    }

    /// Chase for `duration` seconds, re-reading destination and duration.
    pub fn over_time(duration: impl Into<Value>) -> Self {
        Self::OverTime {
            duration: duration.into(),
            reevaluation: ChaseTimeReeval::DestinationAndDuration,
        }
    }
}

/// When a `Loop` or `Abort` action fires.
#[derive(Clone, Debug, PartialEq)]
pub enum Guard {
    /// Always: `Loop` or `Abort`.
    Always,
    /// When the value is true: `Loop If(cond)` or `Abort If(cond)`.
    If(Value),
    /// When the rule's conditions hold: `... If Condition Is True`.
    ConditionIsTrue,
    /// When the rule's conditions fail: `... If Condition Is False`.
    ConditionIsFalse,
}

/// One statement in a rule's `actions` block.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// A workshop action, such as `Set Damage Dealt(Event Player, 0)`.
    Call {
        /// Which action.
        id: ActionId,
        /// Its arguments, in workshop order.
        args: Vec<Value>,
    },
    /// `Set Global Variable(var, value)`.
    SetGlobal {
        /// The variable written.
        var: Global,
        /// The new value.
        value: Value,
    },
    /// `Set Player Variable(player, var, value)`.
    SetPlayerVar {
        /// Whose variable. May be an array of players.
        player: Value,
        /// The variable written.
        var: PlayerVar,
        /// The new value.
        value: Value,
    },
    /// `Set Global Variable At Index(var, index, value)`.
    SetGlobalAt {
        /// The array variable written.
        var: Global,
        /// The element.
        index: Value,
        /// The new value.
        value: Value,
    },
    /// `Set Player Variable At Index(player, var, index, value)`.
    SetPlayerVarAt {
        /// Whose variable. May be an array of players.
        player: Value,
        /// The array variable written.
        var: PlayerVar,
        /// The element.
        index: Value,
        /// The new value.
        value: Value,
    },
    /// `Modify Global Variable(var, op, value)`, or `... At Index` when `index` is set.
    ModifyGlobal {
        /// The variable modified.
        var: Global,
        /// The element, when modifying one.
        index: Option<Value>,
        /// The operation.
        op: ModifyOp,
        /// The operand.
        value: Value,
    },
    /// `Modify Player Variable(player, var, op, value)`, or `... At Index` when `index` is set.
    ModifyPlayerVar {
        /// Whose variable. May be an array of players.
        player: Value,
        /// The variable modified.
        var: PlayerVar,
        /// The element, when modifying one.
        index: Option<Value>,
        /// The operation.
        op: ModifyOp,
        /// The operand.
        value: Value,
    },
    /// `Chase Global Variable At Rate` or `Over Time`.
    ChaseGlobal {
        /// The variable chased.
        var: Global,
        /// The value it moves toward.
        destination: Value,
        /// The speed.
        mode: Chase,
    },
    /// `Chase Player Variable At Rate` or `Over Time`.
    ChasePlayerVar {
        /// Whose variable. May be an array of players.
        player: Value,
        /// The variable chased.
        var: PlayerVar,
        /// The value it moves toward.
        destination: Value,
        /// The speed.
        mode: Chase,
    },
    /// `Stop Chasing Global Variable(var)`.
    StopChasingGlobal(Global),
    /// `Stop Chasing Player Variable(player, var)`.
    StopChasingPlayerVar {
        /// Whose variable. May be an array of players.
        player: Value,
        /// The variable no longer chased.
        var: PlayerVar,
    },
    /// `If` with an optional `Else`. The emitter writes `End`.
    ///
    /// An `otherwise` holding exactly one `If` is written as `Else If`.
    If {
        /// The condition.
        cond: Value,
        /// Actions run when the condition holds.
        then: Vec<Action>,
        /// Actions run otherwise. Empty means no `Else`.
        otherwise: Vec<Action>,
    },
    /// `While(cond)`, its body and `End`.
    While {
        /// Checked before each pass.
        cond: Value,
        /// Actions repeated while the condition holds.
        body: Vec<Action>,
    },
    /// `For Global Variable(var, from, to, step)`, its body and `End`.
    ForGlobal {
        /// The counter.
        var: Global,
        /// The first value of the counter.
        from: Value,
        /// The counter stops before reaching this value.
        to: Value,
        /// Added to the counter after each pass.
        step: Value,
        /// Actions run once per counter value.
        body: Vec<Action>,
    },
    /// `For Player Variable(player, var, from, to, step)`, its body and `End`.
    ForPlayerVar {
        /// Whose counter.
        player: Value,
        /// The counter.
        var: PlayerVar,
        /// The first value of the counter.
        from: Value,
        /// The counter stops before reaching this value.
        to: Value,
        /// Added to the counter after each pass.
        step: Value,
        /// Actions run once per counter value.
        body: Vec<Action>,
    },
    /// `Loop`, `Loop If(cond)`, `Loop If Condition Is True` or `... Is False`.
    Loop(Guard),
    /// `Abort`, `Abort If(cond)`, `Abort If Condition Is True` or `... Is False`.
    Abort(Guard),
    /// `Skip(count)`, or `Skip If(cond, count)` when `cond` is set.
    Skip {
        /// Skip only when this holds.
        cond: Option<Value>,
        /// How many of the following actions to skip.
        count: Value,
    },
    /// `Wait(seconds, behavior)`.
    Wait {
        /// How long to wait.
        seconds: Value,
        /// What the rule's conditions do during the wait.
        behavior: data::Wait,
    },
    /// `Wait Until(cond, timeout)`.
    WaitUntil {
        /// Waiting ends when this becomes true.
        cond: Value,
        /// Waiting ends after this many seconds regardless.
        timeout: Value,
    },
    /// `Call Subroutine(name)`: runs the subroutine and waits for it.
    CallSubroutine(String),
    /// `Start Rule(name, behavior)`: runs the subroutine without waiting.
    StartRule {
        /// The subroutine started.
        subroutine: String,
        /// What happens when it is already running for this player or globally.
        if_running: StartRuleBehavior,
    },
    /// An action with a comment line above it. Comments are dropped in release builds.
    Commented {
        /// The comment text.
        comment: String,
        /// The action it describes.
        action: Box<Action>,
    },
}

impl Action {
    /// A workshop action with arguments.
    pub fn call(id: ActionId, args: impl IntoIterator<Item = Value>) -> Self {
        Self::Call {
            id,
            args: args.into_iter().collect(),
        }
    }

    /// `If(cond)` followed by `then` and `End`.
    pub fn when(cond: Value, then: impl IntoIterator<Item = Action>) -> Self {
        Self::If {
            cond,
            then: then.into_iter().collect(),
            otherwise: Vec::new(),
        }
    }

    /// Appends `Else If(cond)` with `then` to this `If` chain.
    ///
    /// To comment the branch, pass a commented `If` to [`Action::or_else`] instead.
    /// Panics unless `self` is an `If` whose chain has no `Else` yet.
    #[must_use]
    pub fn else_if(mut self, cond: Value, then: impl IntoIterator<Item = Action>) -> Self {
        let tail = self.else_tail();
        assert!(tail.is_empty(), "the `If` chain already has an `Else`");
        tail.push(Self::when(cond, then));
        self
    }

    /// Gives this `If` chain a final `Else` with `actions`.
    ///
    /// Panics unless `self` is an `If` whose chain has no `Else` yet.
    #[must_use]
    pub fn or_else(mut self, actions: impl IntoIterator<Item = Action>) -> Self {
        let tail = self.else_tail();
        assert!(tail.is_empty(), "the `If` chain already has an `Else`");
        tail.extend(actions);
        self
    }

    /// The `otherwise` of the last `If` in an `Else If` chain, looking through comments.
    fn else_tail(&mut self) -> &mut Vec<Action> {
        match self {
            Self::Commented { action, .. } => action.else_tail(),
            Self::If { otherwise, .. } => {
                if matches!(otherwise.as_slice(), [only] if only.is_if()) {
                    otherwise[0].else_tail()
                } else {
                    otherwise
                }
            }
            _ => panic!("`else_if` and `or_else` need an `If`"),
        }
    }

    /// Whether this is an `If`, possibly under comments.
    fn is_if(&self) -> bool {
        match self {
            Self::Commented { action, .. } => action.is_if(),
            other => matches!(other, Self::If { .. }),
        }
    }

    /// `While(cond)` followed by `body` and `End`.
    pub fn repeat_while(cond: Value, body: impl IntoIterator<Item = Action>) -> Self {
        Self::While {
            cond,
            body: body.into_iter().collect(),
        }
    }

    /// `Wait(seconds, Ignore Condition)`.
    pub fn wait(seconds: impl Into<Value>) -> Self {
        Self::wait_with(seconds, data::Wait::IgnoreCondition)
    }

    /// `Wait(seconds, behavior)`.
    pub fn wait_with(seconds: impl Into<Value>, behavior: data::Wait) -> Self {
        Self::Wait {
            seconds: seconds.into(),
            behavior,
        }
    }

    /// `Wait Until(cond, timeout)`.
    pub fn wait_until(cond: Value, timeout: impl Into<Value>) -> Self {
        Self::WaitUntil {
            cond,
            timeout: timeout.into(),
        }
    }

    /// `Skip(count)`.
    pub fn skip(count: impl Into<Value>) -> Self {
        Self::Skip {
            cond: None,
            count: count.into(),
        }
    }

    /// `Skip If(cond, count)`.
    pub fn skip_if(cond: Value, count: impl Into<Value>) -> Self {
        Self::Skip {
            cond: Some(cond),
            count: count.into(),
        }
    }

    /// `Loop If(cond)`.
    pub fn loop_if(cond: Value) -> Self {
        Self::Loop(Guard::If(cond))
    }

    /// `Abort If(cond)`.
    pub fn abort_if(cond: Value) -> Self {
        Self::Abort(Guard::If(cond))
    }

    /// The nested action lists of a block action.
    pub(crate) fn bodies(&self) -> Vec<&[Action]> {
        match self {
            Self::If {
                then, otherwise, ..
            } => vec![then, otherwise],
            Self::While { body, .. }
            | Self::ForGlobal { body, .. }
            | Self::ForPlayerVar { body, .. } => vec![body],
            _ => Vec::new(),
        }
    }

    /// Rewrites the nested action lists of a block action with `f`.
    pub(crate) fn map_bodies(mut self, f: &mut impl FnMut(Vec<Action>) -> Vec<Action>) -> Self {
        match &mut self {
            Self::If {
                then, otherwise, ..
            } => {
                *then = f(std::mem::take(then));
                *otherwise = f(std::mem::take(otherwise));
            }
            Self::While { body, .. }
            | Self::ForGlobal { body, .. }
            | Self::ForPlayerVar { body, .. } => *body = f(std::mem::take(body)),
            _ => {}
        }
        self
    }

    /// `Call Subroutine(name)`.
    pub fn call_subroutine(name: impl Into<String>) -> Self {
        Self::CallSubroutine(name.into())
    }

    /// `Start Rule(name, Restart Rule)`.
    pub fn start_rule(name: impl Into<String>) -> Self {
        Self::StartRule {
            subroutine: name.into(),
            if_running: StartRuleBehavior::Restart,
        }
    }

    /// Puts a comment line above this action.
    #[must_use]
    pub fn commented(self, comment: impl Into<String>) -> Self {
        Self::Commented {
            comment: comment.into(),
            action: Box::new(self),
        }
    }
}

impl fmt::Display for Action {
    /// The action as written in workshop code, one line per statement.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&crate::emit::action(self))
    }
}

//! Generates `actions.rs`: one constructor per workshop action, from the
//! action table and signatures in `ow-workshop-data`.
//!
//! Most actions become `Action::Call`. Actions with a structural `Action`
//! variant (variables, control flow, subroutines) build that variant instead,
//! so the emitter sees the same data as hand-written rule code.

use std::fmt::Write as _;

use ow_workshop_data::{ActionId, Ty};

use crate::{fn_name, snake};

/// Actions written by the emitter around a block and never built alone.
const STRUCTURAL: &[ActionId] = &[ActionId::Else, ActionId::Elif, ActionId::End];

/// The generated module text.
pub fn generate() -> String {
    let mut out = String::new();
    for &id in ActionId::ALL {
        if !STRUCTURAL.contains(&id) {
            constructor(&mut out, id);
        }
    }
    out.push_str("/// Every action with a constructor in this module.\n");
    out.push_str("#[doc(hidden)]\npub const COVERED: &[ActionId] = &[\n");
    for id in ActionId::ALL.iter().filter(|id| !STRUCTURAL.contains(id)) {
        let _ = writeln!(out, "    ActionId::{id:?},");
    }
    out.push_str("];\n\n");
    out.push_str(
        "/// Actions the emitter writes for an `If` chain or a block: `Else`, `Else If`, `End`.\n",
    );
    out.push_str("#[doc(hidden)]\npub const STRUCTURAL: &[ActionId] = &[\n");
    for id in STRUCTURAL {
        let _ = writeln!(out, "    ActionId::{id:?},");
    }
    out.push_str("];\n");
    out
}

/// A parameter of a generated constructor.
struct Param {
    name: String,
    ty: String,
}

fn constructor(out: &mut String, id: ActionId) {
    let mut params = params(id);
    let n: Vec<String> = params.iter().map(|p| p.name.clone()).collect();
    let body = if let Some((body_name, body)) = block(id, &n) {
        params.push(Param {
            name: body_name.to_owned(),
            ty: "impl IntoIterator<Item = Action>".to_owned(),
        });
        body
    } else {
        statement(id, &n)
    };
    let sig: Vec<String> = params
        .iter()
        .map(|p| format!("{}: {}", p.name, p.ty))
        .collect();
    let _ = writeln!(
        out,
        "/// {}\npub fn {}({}) -> Action {{\n    {body}\n}}\n",
        doc(id),
        name(id),
        sig.join(", ")
    );
}

/// For a block action, the name of its body parameter and the constructor body.
fn block(id: ActionId, n: &[String]) -> Option<(&'static str, String)> {
    Some(match id {
        ActionId::If => ("then", format!("Action::when({}.into(), then)", n[0])),
        ActionId::While => (
            "body",
            format!("Action::repeat_while({}.into(), body)", n[0]),
        ),
        ActionId::ForGlobalVariable => (
            "body",
            format!("{}.for_range({}, {}, {}, body)", n[0], n[1], n[2], n[3]),
        ),
        ActionId::ForPlayerVariable => (
            "body",
            format!(
                "{}.for_range({}.into(), {}, {}, {}, body)",
                n[1], n[0], n[2], n[3], n[4]
            ),
        ),
        _ => return None,
    })
}

/// The constructor body of a single-statement action, given its parameter names.
fn statement(id: ActionId, n: &[String]) -> String {
    // `p(i)` passes a parameter on as is; `v(i)` where a `Value` is needed.
    let p = |i: usize| n[i].clone();
    let v = |i: usize| format!("{}.into()", n[i]);
    // A struct field set from parameter `i`, in shorthand when the names match.
    let field = |name: &str, i: usize| {
        if n[i] == name {
            n[i].clone()
        } else {
            format!("{name}: {}", n[i])
        }
    };
    match id {
        ActionId::Return => "Action::Abort(Guard::Always)".to_owned(),
        ActionId::AbortIf => format!("Action::abort_if({})", v(0)),
        ActionId::AbortIfConditionIsTrue => "Action::Abort(Guard::ConditionIsTrue)".to_owned(),
        ActionId::AbortIfConditionIsFalse => "Action::Abort(Guard::ConditionIsFalse)".to_owned(),
        ActionId::Loop => "Action::Loop(Guard::Always)".to_owned(),
        ActionId::LoopIf => format!("Action::loop_if({})", v(0)),
        ActionId::LoopIfConditionIsTrue => "Action::Loop(Guard::ConditionIsTrue)".to_owned(),
        ActionId::LoopIfConditionIsFalse => "Action::Loop(Guard::ConditionIsFalse)".to_owned(),
        ActionId::CallSubroutine => format!("Action::call_subroutine({})", p(0)),
        ActionId::StartRule => format!(
            "Action::StartRule {{ subroutine: {}, if_running: {} }}",
            v(0),
            p(1)
        ),
        ActionId::SetGlobalVariable => format!("{}.set({})", p(0), p(1)),
        ActionId::SetGlobalVariableAtIndex => format!("{}.set_at({}, {})", p(0), p(1), p(2)),
        ActionId::SetPlayerVariable => format!("{}.set({}, {})", p(1), v(0), p(2)),
        ActionId::SetPlayerVariableAtIndex => {
            format!("{}.set_at({}, {}, {})", p(1), v(0), p(2), p(3))
        }
        ActionId::ModifyGlobalVariable => format!("{}.modify({}, {})", p(0), p(1), p(2)),
        ActionId::ModifyGlobalVariableAtIndex => {
            format!("{}.modify_at({}, {}, {})", p(0), p(1), p(2), p(3))
        }
        ActionId::ModifyPlayerVariable => format!("{}.modify({}, {}, {})", p(1), v(0), p(2), p(3)),
        ActionId::ModifyPlayerVariableAtIndex => {
            format!("{}.modify_at({}, {}, {}, {})", p(1), v(0), p(2), p(3), p(4))
        }
        ActionId::ChaseGlobalVariableAtRate => format!(
            "{}.chase({}, Chase::AtRate {{ rate: {}, {} }})",
            p(0),
            p(1),
            v(2),
            field("reevaluation", 3)
        ),
        ActionId::ChaseGlobalVariableOverTime => format!(
            "{}.chase({}, Chase::OverTime {{ duration: {}, {} }})",
            p(0),
            p(1),
            v(2),
            field("reevaluation", 3)
        ),
        ActionId::ChasePlayerVariableAtRate => format!(
            "{}.chase({}, {}, Chase::AtRate {{ rate: {}, {} }})",
            p(1),
            v(0),
            p(2),
            v(3),
            field("reevaluation", 4)
        ),
        ActionId::ChasePlayerVariableOverTime => format!(
            "{}.chase({}, {}, Chase::OverTime {{ duration: {}, {} }})",
            p(1),
            v(0),
            p(2),
            v(3),
            field("reevaluation", 4)
        ),
        ActionId::StopChasingGlobalVariable => format!("{}.stop_chasing()", p(0)),
        ActionId::StopChasingPlayerVariable => format!("{}.stop_chasing({})", p(1), v(0)),
        ActionId::Skip => format!("Action::skip({})", p(0)),
        ActionId::SkipIf => format!("Action::skip_if({}, {})", v(0), p(1)),
        ActionId::Wait => format!("Action::wait_with({}, {})", p(0), p(1)),
        ActionId::WaitUntil => format!("Action::wait_until({}, {})", v(0), p(1)),
        _ => {
            let args: Vec<String> = (0..n.len()).map(v).collect();
            format!("Action::call(ActionId::{id:?}, [{}])", args.join(", "))
        }
    }
}

/// The parameters taken from the action's signature, in workshop order.
fn params(id: ActionId) -> Vec<Param> {
    let mut params: Vec<Param> = Vec::new();
    for arg in id.signature().args {
        let mut name = snake(arg.name);
        if params.iter().any(|p| p.name == name) {
            name = format!("{name}_2");
        }
        if matches!(name.as_str(), "type" | "if" | "else" | "loop") {
            name.push('_');
        }
        let ty = match arg.ty {
            Ty::GlobalVariable => "&Global".to_owned(),
            Ty::PlayerVariable => "&PlayerVar".to_owned(),
            Ty::Subroutine => "impl Into<String>".to_owned(),
            ty => constant(ty).map_or_else(
                || "impl Into<Value>".to_owned(),
                |enum_name| format!("data::{enum_name}"),
            ),
        };
        params.push(Param { name, ty });
    }
    params
}

/// The data crate enum for an argument that only takes a constant.
fn constant(ty: Ty) -> Option<&'static str> {
    Some(match ty {
        Ty::AccelReeval => "AccelReeval",
        Ty::AssistReeval => "AssistReeval",
        Ty::Beam => "Beam",
        Ty::ChaseRateReeval => "ChaseRateReeval",
        Ty::ChaseTimeReeval => "ChaseTimeReeval",
        Ty::Clip => "Clip",
        Ty::Comms => "Comms",
        Ty::DamageReeval => "DamageReeval",
        Ty::DynamicEffect => "DynamicEffect",
        Ty::Effect => "Effect",
        Ty::EffectReeval => "EffectReeval",
        Ty::FacingReeval => "FacingReeval",
        Ty::HealingReeval => "HealingReeval",
        Ty::Health => "Health",
        Ty::HudPosition => "HudPosition",
        Ty::HudReeval => "HudReeval",
        Ty::Icon => "Icon",
        Ty::IconReeval => "IconReeval",
        Ty::Impulse => "Impulse",
        Ty::Invis => "Invis",
        Ty::ModifyHealth => "ModifyHealth",
        Ty::ModifyOp => "ModifyOp",
        Ty::OutlineVisibility => "OutlineVisibility",
        Ty::ProgressHudReeval => "ProgressHudReeval",
        Ty::ProgressWorldTextReeval => "ProgressWorldTextReeval",
        Ty::Projectile => "Projectile",
        Ty::ProjectileEffectReeval => "ProjectileEffectReeval",
        Ty::Relativity => "Relativity",
        Ty::SpecVisibility => "SpecVisibility",
        Ty::StartRuleBehavior => "StartRuleBehavior",
        Ty::Status => "Status",
        Ty::Throttle => "Throttle",
        Ty::ThrottleReeval => "ThrottleReeval",
        Ty::Wait => "Wait",
        Ty::WorldTextReeval => "WorldTextReeval",
        _ => return None,
    })
}

/// The function name; Rust keywords get a `_` suffix.
fn name(id: ActionId) -> String {
    let mut name = fn_name(id.name());
    if matches!(
        name.as_str(),
        "if" | "while" | "loop" | "break" | "continue" | "return"
    ) {
        name.push('_');
    }
    name
}

/// The one-line doc: the workshop text with argument names.
fn doc(id: ActionId) -> String {
    let args: Vec<&str> = id.signature().args.iter().map(|a| a.name).collect();
    if args.is_empty() {
        format!("`{}`.", id.name())
    } else {
        format!("`{}({})`.", id.name(), args.join(", "))
    }
}

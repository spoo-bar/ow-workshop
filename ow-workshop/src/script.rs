//! Turns a [`Workshop`] into plain data, applies the build profile, and prints it.

use crate::{
    Action, BuildError, Condition, DebugOpts, Event, Extension, Global, Globals, PlayerVar,
    Players, UndeclaredSubroutine, Workshop, emit, instrument, release, settings,
};

/// Which kind of script to produce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    /// Every rule, comments, and debug helpers.
    Debug,
    /// Only what the mod needs to run.
    Release,
}

pub(crate) enum Trigger {
    Event(Event),
    Subroutine(String),
}

pub(crate) struct RuleData {
    pub name: String,
    pub enabled: bool,
    pub trigger: Trigger,
    pub conditions: Vec<Condition>,
    pub actions: Vec<Action>,
    /// The debug display of the rule or subroutine this came from, keyed by its position
    /// among the mod's items so that a rule with several events shares one counter.
    pub debug: Option<(usize, DebugOpts)>,
}

pub(crate) struct Script {
    pub settings: settings::Resolved,
    pub extensions: Vec<Extension>,
    pub globals: Vec<Global>,
    pub players: Vec<PlayerVar>,
    pub subroutines: Vec<String>,
    pub rules: Vec<RuleData>,
}

/// The workshop script for `workshop` under `profile`.
///
/// # Panics
///
/// Panics with the [`BuildError`] message, for example when two settings sources disagree
/// or a rule calls an undeclared subroutine, which makes it a build error when called from a build script.
pub fn script<M: Workshop>(workshop: &M, profile: Profile) -> String {
    try_script(workshop, profile).unwrap_or_else(|conflict| panic!("{conflict}"))
}

/// Like [`script`], returning the [`BuildError`] instead of panicking.
#[allow(clippy::result_large_err)]
pub fn try_script<M: Workshop>(workshop: &M, profile: Profile) -> Result<String, BuildError> {
    try_build(workshop, profile).map(|built| built.script)
}

/// A built script and the warnings raised while building it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Built {
    /// The workshop script.
    pub script: String,
    /// Things left out or worth a look, one line each, such as a release rule with no actions.
    pub warnings: Vec<String>,
}

/// Like [`try_script`], also returning the build warnings.
#[allow(clippy::result_large_err)]
pub fn try_build<M: Workshop>(workshop: &M, profile: Profile) -> Result<Built, BuildError> {
    let mut script = collect::<M>(workshop)?;
    check_calls(&script)?;
    let warnings = match profile {
        Profile::Debug => {
            instrument::apply(&mut script)?;
            Vec::new()
        }
        Profile::Release => release::tighten(&mut script),
    };
    Ok(Built {
        script: emit::write(&script),
        warnings,
    })
}

#[allow(clippy::result_large_err)]
fn collect<M: Workshop>(workshop: &M) -> Result<Script, BuildError> {
    let globals = M::Globals::declare();
    let players = M::Players::declare();

    let mut rules = Vec::new();
    let rule_items = workshop.rules(&globals, &players);
    for (item, rule) in rule_items.iter().enumerate() {
        let debug = rule.debug_opts().map(|opts| (item, opts));
        let actions = rule.actions();
        for event in rule.events() {
            rules.push(RuleData {
                name: rule.name(),
                enabled: rule.enabled(),
                trigger: Trigger::Event(event),
                conditions: rule.conditions(),
                actions: actions.clone(),
                debug: debug.clone(),
            });
        }
    }
    let mut subroutines = Vec::new();
    for (item, subroutine) in workshop.subroutines(&globals, &players).iter().enumerate() {
        let name = subroutine.name();
        rules.push(RuleData {
            name: subroutine.title(),
            enabled: true,
            trigger: Trigger::Subroutine(name.clone()),
            conditions: Vec::new(),
            actions: subroutine.actions(),
            debug: subroutine
                .debug_opts()
                .map(|opts| (rule_items.len() + item, opts)),
        });
        subroutines.push(name);
    }

    let mut extensions: Vec<Extension> = Vec::new();
    for extension in M::extensions() {
        if !extensions.contains(&extension) {
            extensions.push(extension);
        }
    }
    let settings = settings::resolve(
        M::NAME,
        M::DESCRIPTION,
        &[M::lobby()],
        &M::modes(),
        &M::heroes(),
    )?;

    let mut global_vars = globals.vars();
    global_vars.sort_by_key(|var| var.index);
    let mut player_vars = players.vars();
    player_vars.sort_by_key(|var| var.index);

    Ok(Script {
        settings,
        extensions,
        globals: global_vars,
        players: player_vars,
        subroutines,
        rules,
    })
}

/// Fails on the first call to a subroutine missing from the `subroutines` block.
fn check_calls(script: &Script) -> Result<(), UndeclaredSubroutine> {
    fn walk(actions: &[Action], declared: &[String]) -> Option<String> {
        actions.iter().find_map(|action| match action {
            Action::CallSubroutine(name)
            | Action::StartRule {
                subroutine: name, ..
            } => (!declared.contains(name)).then(|| name.clone()),
            Action::Commented { action, .. } => walk(std::slice::from_ref(action), declared),
            block => block
                .bodies()
                .into_iter()
                .find_map(|body| walk(body, declared)),
        })
    }
    for rule in &script.rules {
        if let Some(subroutine) = walk(&rule.actions, &script.subroutines) {
            return Err(UndeclaredSubroutine {
                subroutine,
                rule: rule.name.clone(),
            });
        }
    }
    Ok(())
}

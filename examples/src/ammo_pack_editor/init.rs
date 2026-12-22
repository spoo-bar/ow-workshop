//! Gives every variable its starting value and keeps the inspector quiet.

use ow_workshop::actions::{disable_inspector_recording, set_global_variable};
use ow_workshop::values::{empty_array, vector};
use ow_workshop::{BasicRule, Event, Rule};

use super::AmmoPackEditorGlobals;

pub fn rules(g: &AmmoPackEditorGlobals) -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(init(g)),
        Box::new(BasicRule {
            actions: vec![disable_inspector_recording()],
            ..BasicRule::new("Disable Inspector", Event::OngoingGlobal)
        }),
    ]
}

fn init(g: &AmmoPackEditorGlobals) -> BasicRule {
    let origin = || vector(0, 0, 0);
    BasicRule {
        actions: vec![
            set_global_variable(&g.initial_packs, empty_array()),
            set_global_variable(&g.allow_editing, true),
            set_global_variable(&g.is_mirror_mode, false),
            set_global_variable(&g.i, 0),
            set_global_variable(&g.v, origin()),
            set_global_variable(&g.p, origin()),
            set_global_variable(&g.n, origin()),
            set_global_variable(&g.v_mirror, origin()),
            set_global_variable(&g.vectors, empty_array()),
            set_global_variable(&g.effects, empty_array()),
            set_global_variable(&g.hud_texts, empty_array()),
            set_global_variable(&g.world_texts, empty_array()),
            set_global_variable(&g.vectors_mirror, empty_array()),
            set_global_variable(&g.effects_mirror, empty_array()),
            set_global_variable(&g.hud_texts_mirror, empty_array()),
            set_global_variable(&g.world_texts_mirror, empty_array()),
            set_global_variable(&g.selected_index, -1),
            set_global_variable(&g.export_timer, 0),
        ],
        ..BasicRule::new("Initialize global variables", Event::OngoingGlobal)
    }
}

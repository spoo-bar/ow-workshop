//! Writes the pack positions to the inspector log after a held confirmation.

use ow_workshop::Chase;
use ow_workshop::actions::{
    disable_inspector_recording, enable_inspector_recording, for_global_variable, if_,
    log_to_inspector, set_global_variable, small_message, stop_chasing_global_variable, wait,
};
use ow_workshop::data::{Button, ChaseRateReeval, Icon, Wait};
use ow_workshop::values::{
    button, count_of, current_map, custom_string, has_spawned, host_player, icon_string,
    is_button_held, not, or, value_in_array,
};
use ow_workshop::{Action, BasicRule, Event, Global, Rule};

use super::AmmoPackEditorGlobals;

pub fn rules(g: &AmmoPackEditorGlobals) -> Vec<Box<dyn Rule>> {
    vec![Box::new(export(g)), Box::new(cancel(g))]
}

/// Logs each element of `array`, one per tick.
fn log_all(g: &AmmoPackEditorGlobals, array: &Global) -> Action {
    for_global_variable(
        &g.i,
        0,
        count_of(array),
        1,
        [
            log_to_inspector(value_in_array(array, &g.i)),
            wait(0.016, Wait::IgnoreCondition),
        ],
    )
}

fn reset_timer(g: &AmmoPackEditorGlobals) -> [Action; 2] {
    [
        stop_chasing_global_variable(&g.export_timer),
        set_global_variable(&g.export_timer, 0),
    ]
}

fn export(g: &AmmoPackEditorGlobals) -> BasicRule {
    let mut actions = vec![
        g.export_timer
            .chase(
                3,
                Chase::AtRate {
                    rate: 1.into(),
                    reevaluation: ChaseRateReeval::None,
                },
            )
            .commented("hold to confirm export."),
        wait(3, Wait::AbortWhenFalse),
        enable_inspector_recording(),
        log_to_inspector(custom_string("{0}\n", [current_map()])),
        log_all(g, &g.vectors),
        if_(
            &g.is_mirror_mode,
            [
                log_to_inspector(custom_string(
                    "# Mirrored | p = {0} | n = {1}",
                    [g.p.get(), g.n.get()],
                )),
                log_all(g, &g.vectors_mirror),
            ],
        ),
        disable_inspector_recording(),
        small_message(
            host_player(),
            custom_string(
                "  {0} Successfully exported ammo packs!",
                [icon_string(Icon::Happy)],
            ),
        ),
    ];
    actions.extend(reset_timer(g));
    BasicRule {
        conditions: vec![
            has_spawned(host_player()).is_true(),
            g.vectors.get().is_true(),
            g.allow_editing.get().is_true(),
            is_button_held(host_player(), button(Button::Interact)).is_true(),
        ],
        actions,
        ..BasicRule::new("Export Ammo Pack Positions to File", Event::OngoingGlobal)
    }
}

fn cancel(g: &AmmoPackEditorGlobals) -> BasicRule {
    BasicRule {
        conditions: vec![
            has_spawned(host_player()).is_true(),
            or(
                not(is_button_held(host_player(), button(Button::Interact))),
                g.allow_editing.get().equals(false),
            )
            .is_true(),
        ],
        actions: reset_timer(g).into(),
        ..BasicRule::new("Export Canceled", Event::OngoingGlobal)
    }
}

//! Reflects points across the mirror plane and toggles mirror mode.

use ow_workshop::actions::{
    call_subroutine, destroy_effect, destroy_hud_text, destroy_in_world_text, for_global_variable,
    if_, set_global_variable, wait,
};
use ow_workshop::data::{Button, Wait};
use ow_workshop::values::{
    button, count_of, cross_product, divide, dot_product, empty_array, facing_direction_of,
    has_spawned, host_player, is_button_held, multiply, not, position_of, subtract, up,
    value_in_array,
};
use ow_workshop::{BasicRule, Event, Rule, Value};

use super::packs::{limit_warning, pack_count};
use super::{AmmoPackEditorGlobals, CREATE_MIRRORED_PACK};

/// `point` reflected across the plane through `p` with normal `n`.
pub fn mirrored(g: &AmmoPackEditorGlobals, point: Value) -> Value {
    subtract(
        point.clone(),
        multiply(
            divide(
                multiply(2, dot_product(subtract(point, &g.p), &g.n)),
                dot_product(&g.n, &g.n),
            ),
            &g.n,
        ),
    )
}

pub fn rules(g: &AmmoPackEditorGlobals) -> Vec<Box<dyn Rule>> {
    vec![Box::new(toggle(g))]
}

fn toggle(g: &AmmoPackEditorGlobals) -> BasicRule {
    let tick = || wait(0.016, Wait::IgnoreCondition);
    let mirrored_marker = |array| value_in_array(array, &g.i);
    let enable = [
        set_global_variable(&g.p, position_of(host_player())).commented(
            "TODO: it would be nice if p and n could be set independently of\ntoggling mirror mode, but I'm running out of useable keybinds lol.",
        ),
        set_global_variable(
            &g.n,
            cross_product(facing_direction_of(host_player()), up()),
        ),
        tick(),
        for_global_variable(
            &g.i,
            0,
            count_of(&g.vectors),
            1,
            [
                set_global_variable(
                    &g.v_mirror,
                    mirrored(g, value_in_array(&g.vectors, &g.i)),
                ),
                call_subroutine(CREATE_MIRRORED_PACK),
                tick(),
            ],
        ),
        if_(
            pack_count(g).gt(55),
            [limit_warning(
                g,
                "  {0} Warning — exceeded pack limit during mirroring! ({1} / {2})",
            )],
        ),
    ];
    let mut disable = vec![
        for_global_variable(
            &g.i,
            0,
            count_of(&g.vectors_mirror),
            1,
            [
                destroy_effect(mirrored_marker(&g.effects_mirror)),
                destroy_hud_text(mirrored_marker(&g.hud_texts_mirror)),
                destroy_in_world_text(mirrored_marker(&g.world_texts_mirror)),
            ],
        )
        .commented("mirror mode disabled: destroy all mirrored points and effects."),
        tick(),
    ];
    disable.extend(
        [
            &g.vectors_mirror,
            &g.effects_mirror,
            &g.hud_texts_mirror,
            &g.world_texts_mirror,
        ]
        .map(|array| set_global_variable(array, empty_array())),
    );
    BasicRule {
        conditions: vec![
            has_spawned(host_player()).is_true(),
            is_button_held(host_player(), button(Button::Ability2)).is_true(),
        ],
        actions: vec![
            set_global_variable(&g.allow_editing, false),
            set_global_variable(&g.is_mirror_mode, not(&g.is_mirror_mode)),
            if_(&g.is_mirror_mode, enable)
                .or_else(disable)
                .commented("mirror mode enabled: create mirrored points from existing points."),
            set_global_variable(&g.allow_editing, true),
            wait(1, Wait::IgnoreCondition).commented("delay before re-fire to prevent spamming."),
        ],
        ..BasicRule::new("Toggle Mirror Mode", Event::OngoingGlobal)
    }
}

//! Creating, selecting and removing ammo packs and their markers.

use ow_workshop::actions::{
    abort, call_subroutine, create_effect, create_hud_text, create_in_world_text, destroy_effect,
    destroy_hud_text, destroy_in_world_text, if_, loop_if_condition_is_true,
    modify_global_variable, set_global_variable, small_message, wait, wait_until,
};
use ow_workshop::data::{
    Button, Clip, Color, Effect, EffectReeval, HudPosition, HudReeval, Icon, ModifyOp,
    SpecVisibility, Wait, WorldTextReeval,
};
use ow_workshop::values::{
    add, array_contains, button, color, count_of, current_array_element, custom_color,
    custom_string, distance_between, evaluate_once, eye_position, facing_direction_of, first_of,
    has_spawned, host_player, icon_string, if_then_else, index_of_array_value, is_button_held,
    is_true_for_any, last_created_entity, last_text_id, local_player, multiply, null, or,
    ray_cast_hit_position, sorted_array, value_in_array, vector,
};
use ow_workshop::{
    Action, BasicRule, BasicSubroutine, CompareOp, Condition, Event, Global, Rule, Subroutine,
    Value,
};

use super::mirror::mirrored;
use super::{AmmoPackEditorGlobals, CREATE_MIRRORED_PACK, CREATE_PACK, padding};

/// The most packs, mirrored ones included, the workshop can show.
const PACK_LIMIT: i32 = 55;

pub fn subroutines(g: &AmmoPackEditorGlobals) -> Vec<Box<dyn Subroutine>> {
    vec![Box::new(create_pack(g)), Box::new(create_mirrored_pack(g))]
}

pub fn rules(g: &AmmoPackEditorGlobals) -> Vec<Box<dyn Rule>> {
    vec![Box::new(place(g)), Box::new(select(g)), Box::new(remove(g))]
}

/// The point the host is aiming at.
pub fn crosshair() -> Value {
    ray_cast_hit_position(
        eye_position(host_player()),
        add(
            eye_position(host_player()),
            multiply(facing_direction_of(host_player()), 100),
        ),
        null(),
        null(),
        false,
    )
}

/// The number of packs, mirrored ones included.
pub fn pack_count(g: &AmmoPackEditorGlobals) -> Value {
    add(count_of(&g.vectors), count_of(&g.vectors_mirror))
}

/// A warning to the host, with the pack count and limit in `{1}` and `{2}`.
pub fn limit_warning(g: &AmmoPackEditorGlobals, text: &str) -> Action {
    small_message(
        host_player(),
        custom_string(
            text,
            [icon_string(Icon::Warning), pack_count(g), PACK_LIMIT.into()],
        ),
    )
}

/// The variables holding one set of packs, and how its markers look.
struct PackSet<'a> {
    position: &'a Global,
    positions: &'a Global,
    effects: &'a Global,
    hud_texts: &'a Global,
    world_texts: &'a Global,
    ring_color: Color,
    world_text_color: Color,
    hud_order: i32,
    hud_color: Value,
}

/// Adds `position` to the set with a ring, an in-world label and a HUD line,
/// all highlighted while the pack is selected.
fn add_pack(g: &AmmoPackEditorGlobals, set: &PackSet<'_>) -> Vec<Action> {
    let index = || index_of_array_value(set.positions, evaluate_once(set.position));
    let highlight = |otherwise: Value| {
        if_then_else(
            index().equals(&g.selected_index),
            custom_color(255, 100, 110, 255),
            otherwise,
        )
    };
    vec![
        modify_global_variable(set.positions, ModifyOp::AppendToArray, set.position),
        create_effect(
            local_player(),
            Effect::Ring,
            if_then_else(
                index().equals(&g.selected_index),
                color(Color::Red),
                color(set.ring_color),
            ),
            set.position,
            0.5,
            EffectReeval::VisibilityAndColor,
        ),
        modify_global_variable(set.effects, ModifyOp::AppendToArray, last_created_entity()),
        create_in_world_text(
            if_then_else(
                is_button_held(local_player(), button(Button::Reload)),
                local_player(),
                null(),
            ),
            custom_string("[{0}]", [index()]),
            add(set.position, vector(0, 0.5, 0)),
            1,
            Clip::None,
            WorldTextReeval::VisibilityStringAndColor,
            highlight(color(set.world_text_color)),
            SpecVisibility::Always,
        ),
        modify_global_variable(set.world_texts, ModifyOp::AppendToArray, last_text_id()),
        create_hud_text(
            local_player(),
            null(),
            custom_string(
                "[{0}] {1}{2}",
                [index(), evaluate_once(set.position), padding()],
            ),
            null(),
            HudPosition::Left,
            set.hud_order,
            null(),
            highlight(set.hud_color.clone()),
            null(),
            HudReeval::VisibilityStringAndColor,
            SpecVisibility::Always,
        ),
        modify_global_variable(set.hud_texts, ModifyOp::AppendToArray, last_text_id()),
    ]
}

fn create_pack(g: &AmmoPackEditorGlobals) -> BasicSubroutine {
    let mut actions = vec![
        if_(
            pack_count(g).ge(PACK_LIMIT),
            [
                limit_warning(
                    g,
                    "  {0} Failed to create pack — reached pack limit! ({1} / {2})",
                ),
                abort(),
            ],
        ),
        if_(
            array_contains(&g.vectors, &g.v),
            [
                small_message(
                    host_player(),
                    custom_string(
                        "  {0} Failed to create pack — duplicate position! {1}",
                        [icon_string(Icon::Warning), g.v.get()],
                    ),
                ),
                abort(),
            ],
        ),
    ];
    let mut pack = add_pack(
        g,
        &PackSet {
            position: &g.v,
            positions: &g.vectors,
            effects: &g.effects,
            hud_texts: &g.hud_texts,
            world_texts: &g.world_texts,
            ring_color: Color::Orange,
            world_text_color: Color::White,
            hud_order: 0,
            hud_color: color(Color::White),
        },
    );
    pack[0] = pack[0].clone().commented("good to go!");
    actions.extend(pack);
    BasicSubroutine {
        actions,
        ..BasicSubroutine::new(CREATE_PACK).titled("Subroutine: Try to Create New Ammo Pack")
    }
}

fn create_mirrored_pack(g: &AmmoPackEditorGlobals) -> BasicSubroutine {
    BasicSubroutine {
        actions: add_pack(
            g,
            &PackSet {
                position: &g.v_mirror,
                positions: &g.vectors_mirror,
                effects: &g.effects_mirror,
                hud_texts: &g.hud_texts_mirror,
                world_texts: &g.world_texts_mirror,
                ring_color: Color::Aqua,
                world_text_color: Color::SkyBlue,
                hud_order: 1,
                hud_color: custom_color(70, 220, 255, 255),
            },
        ),
        ..BasicSubroutine::new(CREATE_MIRRORED_PACK)
            .titled("Subroutine: Try to Create New Mirrored Ammo Pack")
    }
}

/// Creates a pack at `v` and, in mirror mode, its reflection.
pub fn create_pack_and_mirror(g: &AmmoPackEditorGlobals) -> [Action; 2] {
    [
        call_subroutine(CREATE_PACK),
        if_(
            &g.is_mirror_mode,
            [
                set_global_variable(&g.v_mirror, mirrored(g, g.v.get())),
                call_subroutine(CREATE_MIRRORED_PACK),
            ],
        ),
    ]
}

/// The host is alive and may edit packs.
fn can_edit(g: &AmmoPackEditorGlobals) -> Vec<Condition> {
    vec![
        has_spawned(host_player()).is_true(),
        g.allow_editing.get().is_true(),
    ]
}

fn held(b: Button) -> Condition {
    is_button_held(host_player(), button(b)).is_true()
}

fn place(g: &AmmoPackEditorGlobals) -> BasicRule {
    let mut conditions = can_edit(g);
    conditions.push(held(Button::SecondaryFire));
    let mut actions = vec![set_global_variable(&g.v, crosshair())];
    actions.extend(create_pack_and_mirror(g));
    BasicRule {
        conditions,
        actions,
        ..BasicRule::new("Place Ammo Pack", Event::OngoingGlobal)
    }
}

fn select(g: &AmmoPackEditorGlobals) -> BasicRule {
    let distance = || distance_between(crosshair(), current_array_element());
    let mut conditions = can_edit(g);
    conditions.push(is_true_for_any(&g.vectors, distance().lt(1)).is_true());
    BasicRule {
        conditions,
        actions: vec![
            set_global_variable(
                &g.selected_index,
                index_of_array_value(&g.vectors, first_of(sorted_array(&g.vectors, distance()))),
            ),
            wait_until(
                or(
                    distance_between(crosshair(), value_in_array(&g.vectors, &g.selected_index))
                        .compare(CompareOp::Gt, 1),
                    is_button_held(host_player(), button(Button::PrimaryFire)),
                ),
                999_999_999_999_999.0,
            ),
            wait(0.016, Wait::IgnoreCondition),
            set_global_variable(&g.selected_index, -1),
            loop_if_condition_is_true(),
        ],
        ..BasicRule::new("Select Ammo Pack Near Crosshair", Event::OngoingGlobal)
    }
}

/// Destroys the selected pack's markers and drops it from the set's arrays.
fn remove_selected(
    g: &AmmoPackEditorGlobals,
    [positions, effects, hud_texts, world_texts]: [&Global; 4],
) -> Vec<Action> {
    let selected = |array: &Global| value_in_array(array, &g.selected_index);
    let mut actions = vec![
        destroy_effect(selected(effects)),
        destroy_hud_text(selected(hud_texts)),
        destroy_in_world_text(selected(world_texts)),
    ];
    actions.extend([positions, effects, hud_texts, world_texts].map(|array| {
        modify_global_variable(array, ModifyOp::RemoveFromArrayByValue, selected(array))
    }));
    actions
}

fn remove(g: &AmmoPackEditorGlobals) -> BasicRule {
    let mut conditions = can_edit(g);
    conditions.push(held(Button::PrimaryFire));
    let mut actions = remove_selected(g, [&g.vectors, &g.effects, &g.hud_texts, &g.world_texts]);
    actions[0] = actions[0].clone().commented("remove point and effects.");
    actions.push(if_(
        &g.is_mirror_mode,
        remove_selected(
            g,
            [
                &g.vectors_mirror,
                &g.effects_mirror,
                &g.hud_texts_mirror,
                &g.world_texts_mirror,
            ],
        ),
    ));
    BasicRule {
        conditions,
        actions: vec![if_(g.selected_index.get().not_equals(-1), actions)],
        ..BasicRule::new("Remove Selected Ammo Pack", Event::OngoingGlobal)
    }
}

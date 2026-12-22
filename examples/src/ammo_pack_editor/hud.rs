//! The keybind help, the mirror plane readout, the export progress bar and the
//! placement preview under the crosshair.

use ow_workshop::actions::{
    create_beam_effect, create_effect, create_hud_text, create_in_world_text,
    create_progress_bar_hud_text,
};
use ow_workshop::data::{
    Beam, Button, Clip, Color, Effect, EffectReeval, HudPosition, HudReeval, ProgressHudReeval,
    SpecVisibility, WorldTextReeval,
};
use ow_workshop::values::{
    add, button, color, cross_product, custom_color, custom_string, divide, facing_direction_of,
    host_player, if_then_else, input_binding_string, local_player, multiply, null, position_of,
    subtract, up, update_every_frame, vector, x_component_of, z_component_of,
};
use ow_workshop::{Action, BasicRule, Event, Rule, Value};

use super::mirror::mirrored;
use super::packs::crosshair;
use super::{AmmoPackEditorGlobals, padding};

pub fn rules(g: &AmmoPackEditorGlobals) -> Vec<Box<dyn Rule>> {
    vec![Box::new(hud(g)), Box::new(preview(g))]
}

/// A host-only line without header or subheader colors.
fn line(
    subheader: Value,
    location: HudPosition,
    sort_order: i32,
    text_color: Value,
    reevaluation: HudReeval,
) -> Action {
    create_hud_text(
        host_player(),
        null(),
        subheader,
        null(),
        location,
        sort_order,
        null(),
        text_color,
        null(),
        reevaluation,
        SpecVisibility::Never,
    )
}

/// One of the mirror plane's `p = ...` and `n = ...` readouts.
fn plane_readout(
    g: &AmmoPackEditorGlobals,
    text: &str,
    fixed: Value,
    live: Value,
    mirror_color: Value,
) -> Action {
    line(
        custom_string(
            text,
            [if_then_else(
                &g.is_mirror_mode,
                fixed,
                update_every_frame(live),
            )],
        ),
        HudPosition::Right,
        -10,
        if_then_else(
            &g.is_mirror_mode,
            mirror_color,
            custom_color(220, 220, 220, 255),
        ),
        HudReeval::VisibilityStringAndColor,
    )
}

fn hud(g: &AmmoPackEditorGlobals) -> BasicRule {
    let key = |b: Button| input_binding_string(button(b));
    let keybinds = custom_string(
        "{0} Create Ammo Pack\n{1} Delete Ammo Pack\n{2}",
        [
            key(Button::SecondaryFire),
            key(Button::PrimaryFire),
            custom_string(
                "{0} Export Positions to File\n{1}",
                [key(Button::Interact), padding()],
            ),
        ],
    );
    let on_off = if_then_else(
        &g.is_mirror_mode,
        custom_string("ON", []),
        custom_string("OFF", []),
    );
    BasicRule {
        actions: vec![
            line(
                keybinds,
                HudPosition::Left,
                -1,
                color(Color::White),
                HudReeval::VisibilityAndString,
            )
            .commented("ammo pack keybinds."),
            line(
                custom_string("[{0}] Mirror Mode: {1}", [key(Button::Ability2), on_off]),
                HudPosition::Right,
                -10,
                if_then_else(&g.is_mirror_mode, color(Color::Aqua), color(Color::White)),
                HudReeval::VisibilityStringAndColor,
            )
            .commented("mirror mode keybinds."),
            plane_readout(
                g,
                "p = {0}",
                g.p.get(),
                position_of(host_player()),
                custom_color(170, 140, 255, 255),
            ),
            plane_readout(
                g,
                "n = {0}",
                g.n.get(),
                cross_product(facing_direction_of(host_player()), up()),
                custom_color(120, 255, 130, 255),
            ),
            create_progress_bar_hud_text(
                if_then_else(g.export_timer.get().gt(0), host_player(), null()),
                multiply(divide(&g.export_timer, 3), 100),
                custom_string("Hold to Export Ammo Packs...", []),
                HudPosition::Top,
                10,
                custom_color(255, 160, 80, 255),
                color(Color::White),
                ProgressHudReeval::VisibilityAndValues,
                SpecVisibility::Default,
            )
            .commented("export timer."),
        ],
        ..BasicRule::new("HUD Text", Event::OngoingGlobal)
    }
}

fn preview(g: &AmmoPackEditorGlobals) -> BasicRule {
    let when_mirroring = || if_then_else(&g.is_mirror_mode, local_player(), null());
    let mirrored_crosshair = || update_every_frame(mirrored(g, crosshair()));
    let ring = |visible_to: Value, position: Value| {
        create_effect(
            visible_to,
            Effect::Ring,
            color(Color::Gray),
            position,
            0.5,
            EffectReeval::VisibilityPositionAndRadius,
        )
    };
    // The plane's normal, rotated a quarter turn to run along the mirror.
    let axis = || {
        multiply(
            vector(z_component_of(&g.n), 0, multiply(-1, x_component_of(&g.n))),
            100,
        )
    };
    BasicRule {
        actions: vec![
            ring(local_player(), update_every_frame(crosshair()))
                .commented("point under crosshair."),
            ring(when_mirroring(), mirrored_crosshair()).commented("mirrored point."),
            create_in_world_text(
                when_mirroring(),
                custom_string("•", []),
                mirrored_crosshair(),
                2,
                Clip::None,
                WorldTextReeval::VisibilityAndPosition,
                color(Color::Gray),
                SpecVisibility::Default,
            ),
            create_beam_effect(
                when_mirroring(),
                Beam::Grapple,
                subtract(&g.p, axis()),
                add(&g.p, axis()),
                color(Color::White),
                EffectReeval::VisibilityPositionAndRadius,
            )
            .commented("mirror axis (beam is rotated 90° counter-clockwise)."),
        ],
        ..BasicRule::new("Placement Preview", Event::OngoingGlobal)
    }
}

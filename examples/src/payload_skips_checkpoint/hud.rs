//! Keeps the payload readouts current and draws the debug and instruction HUD.

use ow_workshop::actions::{
    create_hud_text, create_progress_bar_hud_text, if_, loop_, set_global_variable, wait,
};
use ow_workshop::data::{
    Color, HudPosition, HudReeval, Icon, ProgressHudReeval, SpecVisibility, Wait,
};
use ow_workshop::values::{
    add, color, custom_color, custom_string, facing_direction_of, icon_string,
    input_binding_string, local_player, null, payload_position, payload_progress_percentage,
    position_of, update_every_frame, value_in_array,
};
use ow_workshop::{Action, BasicRule, Event, Rule, Value};

use super::PayloadSkipsCheckpointGlobals;

pub fn rules(g: &PayloadSkipsCheckpointGlobals) -> Vec<Box<dyn Rule + '_>> {
    vec![Box::new(variables(g)), Box::new(display(g))]
}

fn variables(g: &PayloadSkipsCheckpointGlobals) -> BasicRule {
    let unavailable = || custom_string("Unavailable", []);
    BasicRule {
        actions: vec![
            if_(
                payload_position().not_equals(null()),
                [
                    set_global_variable(&g.payload_position, payload_position()),
                    set_global_variable(
                        &g.payload_progress,
                        custom_string("{0}%", [payload_progress_percentage()]),
                    ),
                ],
            )
            .or_else([
                set_global_variable(&g.payload_position, unavailable()),
                set_global_variable(&g.payload_progress, unavailable()),
            ])
            .commented(
                "if the payload position cannot be retrieved, display a user friendly message",
            ),
            wait(0.016, Wait::IgnoreCondition).commented("loop every tick"),
            loop_(),
        ],
        ..BasicRule::new("HUD Variables", Event::OngoingGlobal)
    }
}

fn grey() -> Value {
    custom_color(200, 200, 200, 255)
}

/// One labelled readout on the left of the screen.
fn readout(icon: Icon, label: &str, text: impl Into<Value>, sort_order: i32) -> Action {
    create_hud_text(
        local_player(),
        icon_string(icon),
        custom_string(label, []),
        text,
        HudPosition::Left,
        sort_order,
        grey(),
        grey(),
        color(Color::White),
        HudReeval::VisibilityAndString,
        SpecVisibility::Never,
    )
}

fn display(g: &PayloadSkipsCheckpointGlobals) -> BasicRule {
    let instructions = custom_string(
        "[{0}] Current setup: {1} ({2}/{3})\n[{4}] Teleport to the setup location\n[{5}] Hold to touch payload",
        [
            input_binding_string(&g.keybind_cycle),
            value_in_array(&g.setup_name, &g.i),
            add(&g.i, 1),
            g.setup_count.get(),
            input_binding_string(&g.keybind_teleport),
            input_binding_string(&g.keybind_touch),
        ],
    );
    BasicRule {
        actions: vec![
            readout(
                Icon::Happy,
                "Player Position                                      ",
                update_every_frame(position_of(local_player())),
                0,
            )
            .commented("debug information"),
            readout(
                Icon::Eye,
                "Player Facing Direction                   ",
                update_every_frame(facing_direction_of(local_player())),
                1,
            ),
            create_hud_text(
                local_player(),
                null(),
                null(),
                custom_string("•", []),
                HudPosition::Left,
                2,
                null(),
                null(),
                custom_color(0, 0, 0, 0),
                HudReeval::Visibility,
                SpecVisibility::Never,
            ),
            readout(
                Icon::Flag,
                "Payload Position                                   ",
                &g.payload_position,
                3,
            ),
            readout(
                Icon::Bolt,
                "Payload Progress                                ",
                &g.payload_progress,
                4,
            ),
            create_progress_bar_hud_text(
                local_player(),
                &g.timer,
                instructions,
                HudPosition::Right,
                -1,
                &g.bar_color,
                grey(),
                ProgressHudReeval::VisibilityValuesAndColor,
                SpecVisibility::Never,
            )
            .commented("script instructions"),
        ],
        ..BasicRule::new("HUD Display", Event::OngoingGlobal)
    }
}

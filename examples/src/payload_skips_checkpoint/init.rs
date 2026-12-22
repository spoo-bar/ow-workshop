//! Gives every variable its starting value and reads the keybind settings.

use ow_workshop::actions::set_global_variable;
use ow_workshop::data::{Button, Color};
use ow_workshop::values::{
    array, button, color, current_map, empty_array, value_in_array, workshop_setting_combo,
};
use ow_workshop::{BasicRule, Event, Rule, Value};

use super::PayloadSkipsCheckpointGlobals;

/// The buttons a keybind setting can pick, in `BUTTON_ARRAY` order.
const BUTTONS: [(Button, &str); 6] = [
    (Button::Interact, "INTERACT"),
    (Button::Reload, "RELOAD"),
    (Button::Melee, "MELEE"),
    (Button::Ultimate, "ULTIMATE"),
    (Button::Jump, "JUMP"),
    (Button::Crouch, "CROUCH"),
];

pub fn rules(g: &PayloadSkipsCheckpointGlobals) -> Vec<Box<dyn Rule + '_>> {
    vec![Box::new(init(g))]
}

/// The button chosen in the `Keybinds` setting `name`.
fn keybind(g: &PayloadSkipsCheckpointGlobals, name: &str, default: i32, sort_order: i32) -> Value {
    value_in_array(
        &g.button_array,
        workshop_setting_combo(
            "Keybinds",
            name,
            default,
            BUTTONS.map(|(_, label)| label),
            sort_order,
        ),
    )
}

fn init(g: &PayloadSkipsCheckpointGlobals) -> BasicRule {
    BasicRule {
        actions: vec![
            set_global_variable(&g.button_array, array(BUTTONS.map(|(b, _)| button(b))))
                .commented("user chosen keybinds"),
            set_global_variable(&g.keybind_cycle, keybind(g, "Cycle Through Setups", 1, 0)),
            set_global_variable(&g.keybind_teleport, keybind(g, "Teleport to Setup", 0, 1)),
            set_global_variable(&g.keybind_touch, keybind(g, "Touch Payload", 2, 2)),
            set_global_variable(&g.roll_back_time, 10)
                .commented("the amount of time it takes for the payload to roll backward"),
            set_global_variable(&g.setup_name, empty_array())
                .commented("contains setup coordinates for each map"),
            set_global_variable(&g.setup_pos, empty_array()),
            set_global_variable(&g.setup_rot, empty_array()),
            set_global_variable(&g.setup_count, 0),
            set_global_variable(&g.i, 0).commented("the currently selected setup"),
            set_global_variable(&g.timer, 0).commented("used on HUD"),
            set_global_variable(&g.bar_color, color(Color::Rose)),
            set_global_variable(&g.map, current_map())
                .commented("store the current map to fire setup rules"),
        ],
        ..BasicRule::new("Init Global Variables", Event::OngoingGlobal)
    }
}

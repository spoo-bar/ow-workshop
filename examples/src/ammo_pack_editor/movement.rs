//! Makes the players useful as editing cameras: no weapon, and Mercy gets
//! noclip, speed control, grid snapping and a jump across the mirror.

use ow_workshop::actions::{
    disable_movement_collision_with_environment, disallow_button,
    enable_movement_collision_with_environment, set_facing, set_move_speed, set_ultimate_charge,
    teleport,
};
use ow_workshop::data::{Button, Comms, Hero, Relativity, Rounding};
use ow_workshop::values::{
    button, direction_from_angles, divide, event_player, facing_direction_of, has_spawned,
    horizontal_angle_from_direction, is_button_held, is_communicating, is_on_ground,
    is_using_ultimate, multiply, position_of, round_to_integer, ultimate_charge_percent, vector,
    x_component_of, y_component_of, z_component_of,
};
use ow_workshop::{Action, BasicRule, CompareOp, Condition, Event, Rule};

use super::AmmoPackEditorGlobals;
use super::mirror::mirrored;

pub fn rules(g: &AmmoPackEditorGlobals) -> Vec<Box<dyn Rule>> {
    let noclip = || is_using_ultimate(event_player());
    let boost = || is_button_held(event_player(), button(Button::Ability1));
    let crouch = || is_button_held(event_player(), button(Button::Crouch));
    let speed = |percent: i32| set_move_speed(event_player(), percent);
    vec![
        Box::new(disable_weapon()),
        Box::new(mercy(
            "Enable Noclip",
            [noclip().is_true()],
            disable_movement_collision_with_environment(event_player(), true),
        )),
        Box::new(mercy(
            "Disable Noclip",
            [noclip().is_false()],
            enable_movement_collision_with_environment(event_player()),
        )),
        Box::new(mercy(
            "Enable Speed Boost",
            [boost().is_true()],
            speed(1000),
        )),
        Box::new(mercy(
            "Disable Speed Boost",
            [boost().is_false()],
            speed(100),
        )),
        Box::new(mercy(
            "Enable Precise Movement",
            [is_on_ground(event_player()).is_true(), crouch().is_true()],
            speed(5),
        )),
        Box::new(mercy(
            "Disable Precise Movement",
            [crouch().is_false()],
            speed(100),
        )),
        Box::new(snap_to_grid()),
        Box::new(restore_ultimate()),
        Box::new(teleport_across_mirror(g)),
    ]
}

fn spawned() -> Condition {
    has_spawned(event_player()).is_true()
}

fn each_mercy() -> Event {
    Event::each_player().hero(Hero::Mercy)
}

/// A one-action rule for each spawned Mercy meeting `conditions`.
fn mercy<const N: usize>(name: &str, conditions: [Condition; N], action: Action) -> BasicRule {
    let mut all = vec![spawned()];
    all.extend(conditions);
    BasicRule {
        conditions: all,
        actions: vec![action],
        ..BasicRule::new(name, each_mercy())
    }
}

fn disable_weapon() -> BasicRule {
    BasicRule {
        conditions: vec![spawned()],
        actions: [Button::PrimaryFire, Button::SecondaryFire]
            .map(|b| disallow_button(event_player(), button(b)))
            .into(),
        ..BasicRule::new("Disable Weapon", Event::each_player())
    }
}

fn snap_to_grid() -> BasicRule {
    let position = || position_of(event_player());
    let whole = |value| round_to_integer(value, Rounding::RoundToNearest);
    let angle = horizontal_angle_from_direction(facing_direction_of(event_player()));
    BasicRule {
        conditions: vec![
            spawned(),
            is_on_ground(event_player()).is_true(),
            is_button_held(event_player(), button(Button::Crouch)).is_true(),
            is_button_held(event_player(), button(Button::Melee)).is_true(),
        ],
        actions: vec![
            teleport(
                event_player(),
                vector(
                    whole(x_component_of(position())),
                    y_component_of(position()),
                    whole(z_component_of(position())),
                ),
            ),
            set_facing(
                event_player(),
                direction_from_angles(multiply(whole(divide(angle, 5)), 5), 0),
                Relativity::ToWorld,
            ),
        ],
        ..BasicRule::new("Snap Position and Facing to Grid", each_mercy())
    }
}

fn restore_ultimate() -> BasicRule {
    BasicRule {
        conditions: vec![
            spawned(),
            ultimate_charge_percent(event_player()).is(CompareOp::Lt, 100),
        ],
        actions: vec![set_ultimate_charge(event_player(), 100)],
        ..BasicRule::new("Restore Ultimate", Event::each_player())
    }
}

fn teleport_across_mirror(g: &AmmoPackEditorGlobals) -> BasicRule {
    BasicRule {
        conditions: vec![is_communicating(event_player(), Comms::Hello).is_true()],
        actions: vec![teleport(
            event_player(),
            mirrored(g, position_of(event_player())),
        )],
        ..BasicRule::new("Teleport to Other Side of Mirror", each_mercy())
    }
}

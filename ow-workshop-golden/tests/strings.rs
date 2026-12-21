//! Long `Custom String`s and Workshop Settings, checked against the reference scripts.

use ow_workshop::actions::{create_hud_text, create_progress_bar_hud_text};
use ow_workshop::data::{Color, HudPosition, HudReeval, ProgressHudReeval, SpecVisibility};
use ow_workshop::values::*;
use ow_workshop::{Action, Global, PlayerVar, Value};
use ow_workshop_golden::{normalize, reference_file};

const OVERCHESS: &str = include_str!("../../examples/samples/overchess.owmod");

fn global(name: &'static str) -> Global {
    Global {
        name,
        index: 0,
        pinned: false,
        debug: None,
    }
}

fn mine(name: &'static str) -> Value {
    PlayerVar {
        name,
        index: 0,
        pinned: false,
        debug: None,
    }
    .of(event_player())
}

/// Asserts that `reference`, normalized, has a line equal to `action`.
fn assert_has_line(reference: &str, action: &Action) {
    let expected = normalize(&action.to_string());
    let expected = expected.trim();
    assert!(
        normalize(reference)
            .lines()
            .any(|line| line.trim() == expected),
        "missing:\n{expected}"
    );
}

/// The `n`th "Show purchased heroes" HUD line, each label written as one string with five arguments.
fn purchased_line(n: i32) -> Action {
    let item = |var| {
        if n == 0 {
            first_of(mine(var))
        } else {
            value_in_array(mine(var), n)
        }
    };
    let grail = || global("__holygrail__").get();
    let star = |level: i32| {
        if_then_else(
            item("purchasedLevels").ge(level),
            Value::string("{0}txc00000000008e02>", [grail()]),
            Value::string("", []),
        )
    };
    let label = |suffix: &str, extra: Option<Value>| {
        let mut args = vec![item("purchased"), grail(), star(2), star(3)];
        args.extend(extra);
        Value::string(
            format!("{{0}} {{1}}txc00000000008e02>{{2}}{{3}}{suffix}"),
            args,
        )
    };
    create_hud_text(
        if_then_else(count_of(mine("purchased")).gt(n), event_player(), null()),
        null(),
        null(),
        if_then_else(
            and(mine("isSeller"), item("sellSlots").lt(0)),
            label(" sold", None),
            if_then_else(
                Value::from(n).lt(mine("placedCount")),
                label(" placed at {4}", Some(item("placedPositions"))),
                label(" bought", None),
            ),
        ),
        HudPosition::Right,
        n + 1,
        Color::White,
        Color::White,
        Color::White,
        HudReeval::VisibilitySortOrderAndString,
        SpecVisibility::Default,
    )
}

#[test]
fn overchess_purchased_heroes_lines() {
    for n in 0..5 {
        assert_has_line(OVERCHESS, &purchased_line(n));
    }
}

/// The setup HUD from Payload Skips Checkpoint, written as one string with six arguments.
fn payload_setup_text() -> Action {
    let g = |name| global(name).get();
    create_progress_bar_hud_text(
        local_player(),
        g("timer"),
        Value::string(
            "[{0}] Current setup: {1} ({2}/{3})\n[{4}] Teleport to the setup location\n[{5}] Hold to touch payload",
            [
                input_binding_string(g("KEYBIND_CYCLE")),
                value_in_array(g("setupName"), g("i")),
                add(g("i"), 1),
                g("setupCount"),
                input_binding_string(g("KEYBIND_TELEPORT")),
                input_binding_string(g("KEYBIND_TOUCH")),
            ],
        ),
        HudPosition::Right,
        -1,
        g("barColor"),
        custom_color(200, 200, 200, 255),
        ProgressHudReeval::VisibilityValuesAndColor,
        SpecVisibility::Never,
    )
}

#[test]
fn payload_skips_checkpoint_nested_string() {
    let Some(reference) = reference_file("Payload Skips Checkpoint/PayloadSkipsCheckpoint.txt")
    else {
        return;
    };
    assert_has_line(&reference, &payload_setup_text());
}

#[test]
fn fall_damage_spread_setting() {
    let Some(reference) = reference_file("Fall Damage/FallDamage.txt") else {
        return;
    };
    let action = Action::SetGlobal {
        var: global("RANDOM_SPREAD_PERCENTAGE"),
        value: workshop_setting_integer(
            "Gameplay Settings",
            "Fall Damage Random Spread (Percentage)",
            0,
            0,
            100,
            1,
        ),
    };
    assert_has_line(&reference, &action);
}

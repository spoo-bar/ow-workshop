//! `Custom String` formatting, string values and Workshop Settings.

use ow_workshop::data::{Button, Hero, Icon};
use ow_workshop::values::*;
use ow_workshop::{Global, Value};

fn global(name: &'static str) -> Value {
    Global {
        name,
        index: 0,
        pinned: false,
        debug: None,
    }
    .get()
}

fn assert_text(cases: Vec<(Value, &str)>) {
    for (value, text) in cases {
        assert_eq!(value.to_string(), text);
    }
}

#[test]
fn up_to_three_arguments_are_written_as_given() {
    assert_text(vec![
        (Value::string("", []), "Custom String(\"\")"),
        (
            Value::string("{0}", [global("a")]),
            "Custom String(\"{0}\", Global.a)",
        ),
        (
            Value::string("{1} {0} {2}", [global("a"), global("b"), global("c")]),
            "Custom String(\"{1} {0} {2}\", Global.a, Global.b, Global.c)",
        ),
    ]);
}

#[test]
fn four_arguments_nest_in_the_last_slot() {
    let value = Value::string(
        "{0}{1}{2}{3}",
        [global("a"), global("b"), global("c"), global("d")],
    );
    assert_eq!(
        value.to_string(),
        "Custom String(\"{0}{1}{2}\", Global.a, Global.b, Custom String(\"{0}{1}\", Global.c, Global.d))"
    );
}

#[test]
fn a_repeated_placeholder_counts_once() {
    let value = Value::string(
        "{0} {1} {0} {2} {3}",
        [global("a"), global("b"), global("c"), global("d")],
    );
    assert_eq!(
        value.to_string(),
        "Custom String(\"{0} {1} {0} {2}\", Global.a, Global.b, Custom String(\"{0} {1}\", Global.c, Global.d))"
    );
}

#[test]
fn unused_arguments_are_dropped_when_nesting() {
    let value = Value::string(
        "{0} and {3}",
        [global("a"), global("b"), global("c"), global("d")],
    );
    assert_eq!(
        value.to_string(),
        "Custom String(\"{0} and {1}\", Global.a, Global.d)"
    );
}

#[test]
fn other_braces_are_text() {
    let value = Value::string(
        "{x} {0} {9} {1}{2}{3}",
        [global("a"), global("b"), global("c"), global("d")],
    );
    assert_eq!(
        value.to_string(),
        "Custom String(\"{x} {0} {9} {1}{2}\", Global.a, Global.b, Custom String(\"{0}{1}\", Global.c, Global.d))"
    );
}

/// The three-level string from Payload Skips Checkpoint, without its `Null` padding.
#[test]
fn payload_skips_checkpoint_setup_text() {
    let value = Value::string(
        "[{0}] Current setup: {1} ({2}/{3})\n[{4}] Teleport to the setup location\n[{5}] Hold to touch payload",
        [
            input_binding_string(global("KEYBIND_CYCLE")),
            value_in_array(global("setupName"), global("i")),
            add(global("i"), 1),
            global("setupCount"),
            input_binding_string(global("KEYBIND_TELEPORT")),
            input_binding_string(global("KEYBIND_TOUCH")),
        ],
    );
    assert_eq!(
        value.to_string(),
        r#"Custom String("[{0}] Current setup: {1} ({2}", Input Binding String(Global.KEYBIND_CYCLE), Value In Array(Global.setupName, Global.i), Custom String("{0}/{1})\n[{2}", Add(Global.i, 1), Global.setupCount, Custom String("{0}] Teleport to the setup location\n[{1}] Hold to touch payload", Input Binding String(Global.KEYBIND_TELEPORT), Input Binding String(Global.KEYBIND_TOUCH))))"#
    );
}

#[test]
fn escapes_quotes_and_newlines() {
    assert_text(vec![
        (
            Value::string("say \"hi\"\nbye", []),
            r#"Custom String("say \"hi\"\nbye")"#,
        ),
        (Value::string("a\\b", []), r#"Custom String("a\\b")"#),
    ]);
}

#[test]
fn unicode_passes_through() {
    for text in [
        "\u{2003}wide",
        "soft\u{00AD}hyphen",
        "〼",
        "ࡀ",
        "txc00000000008e02>",
    ] {
        assert_eq!(
            Value::string(text, []).to_string(),
            format!("Custom String(\"{text}\")")
        );
    }
}

#[test]
fn string_values() {
    assert_text(vec![
        (icon_string(Icon::Happy), "Icon String(Happy)"),
        (hero_icon_string(Hero::Ana), "Hero Icon String(Hero(Ana))"),
        (
            ability_icon_string(Hero::Ana, Button::Ability1),
            "Ability Icon String(Hero(Ana), Button(Ability 1))",
        ),
        (
            input_binding_string(Button::Interact),
            "Input Binding String(Button(Interact))",
        ),
        (
            string_split(global("s"), Value::string(",", [])),
            "String Split(Global.s, Custom String(\",\"))",
        ),
        (
            string_replace(global("s"), Value::string("a", []), Value::string("b", [])),
            "String Replace(Global.s, Custom String(\"a\"), Custom String(\"b\"))",
        ),
        (
            string_slice(global("s"), 0, 3),
            "String Slice(Global.s, 0, 3)",
        ),
    ]);
}

#[test]
fn workshop_settings() {
    assert_text(vec![
        (
            workshop_setting_integer(
                "Gameplay Settings",
                "Fall Damage Random Spread (Percentage)",
                0,
                0,
                100,
                1,
            ),
            "Workshop Setting Integer(Custom String(\"Gameplay Settings\"), Custom String(\"Fall Damage Random Spread (Percentage)\"), 0, 0, 100, 1)",
        ),
        (
            workshop_setting_toggle("Technical Settings", "Show Debug Information", false, 1),
            "Workshop Setting Toggle(Custom String(\"Technical Settings\"), Custom String(\"Show Debug Information\"), False, 1)",
        ),
        (
            workshop_setting_real("Gameplay", "Speed", 1.5, 0, 10, 2),
            "Workshop Setting Real(Custom String(\"Gameplay\"), Custom String(\"Speed\"), 1.5, 0, 10, 2)",
        ),
        (
            workshop_setting_combo(
                "Keybinds",
                "Cycle Through Setups",
                1,
                ["INTERACT", "RELOAD"],
                0,
            ),
            "Workshop Setting Combo(Custom String(\"Keybinds\"), Custom String(\"Cycle Through Setups\"), 1, Array(Custom String(\"INTERACT\"), Custom String(\"RELOAD\")), 0)",
        ),
        (
            workshop_setting_hero("Heroes", "Starting Hero", Hero::Ana, 0),
            "Workshop Setting Hero(Custom String(\"Heroes\"), Custom String(\"Starting Hero\"), Ana, 0)",
        ),
    ]);
}

//! The Ammo Pack Editor port matches the reference script, read from
//! `OW_REFERENCE_DIR`, and keeps its unused pack layouts in debug builds.

use examples::ammo_pack_editor::AmmoPackEditor;
use ow_workshop::{Profile, script};
use ow_workshop_golden::{assert_same_script, reference_file};

#[test]
fn matches_the_reference() {
    let Some(reference) = reference_file("Limited Ammo/UTIL_AmmoPackEditor.txt") else {
        return;
    };
    assert_same_script(&script(&AmmoPackEditor, Profile::Release), &reference);
}

#[test]
fn debug_keeps_the_disabled_rules() {
    let debug = script(&AmmoPackEditor, Profile::Debug);
    for name in ["MANUAL LOAD", "Hanaoka", "Hollywood"] {
        assert!(
            debug.contains(&format!("disabled rule (\"AMMO PACKS: {name}\") {{")),
            "{name}"
        );
    }
}

//! The Payload Skips Checkpoint port matches the reference script, read from
//! `OW_REFERENCE_DIR`, and keeps its testing rules in debug builds.

use examples::payload_skips_checkpoint::PayloadSkipsCheckpoint;
use ow_workshop::{Profile, script};
use ow_workshop_golden::{assert_same_script, reference_file};

#[test]
fn matches_the_reference() {
    let Some(reference) = reference_file("Payload Skips Checkpoint/PayloadSkipsCheckpoint.txt")
    else {
        return;
    };
    assert_same_script(
        &script(&PayloadSkipsCheckpoint, Profile::Release),
        &reference,
    );
}

#[test]
fn debug_keeps_the_disabled_rules() {
    let debug = script(&PayloadSkipsCheckpoint, Profile::Debug);
    for name in ["Testing: Nudge Forward", "Testing: Nudge Backward"] {
        assert!(
            debug.contains(&format!("disabled rule (\"{name}\") {{")),
            "{name}"
        );
    }
}

#[test]
fn keeps_the_soft_hyphen_in_the_rule_name() {
    let release = script(&PayloadSkipsCheckpoint, Profile::Release);
    assert!(release.contains("rule (\"SETUP: B\u{AD}lizzard World\") {"));
}

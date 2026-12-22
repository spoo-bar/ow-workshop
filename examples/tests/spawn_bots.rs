//! The Spawn Bots port matches the reference script, read from `OW_REFERENCE_DIR`.

use examples::spawn_bots::SpawnBots;
use ow_workshop::{Profile, script};
use ow_workshop_golden::{assert_same_script, reference_file};

#[test]
fn matches_the_reference() {
    let Some(reference) = reference_file("Spawn Bots 2.0/SpawnBots2.0.txt") else {
        return;
    };
    assert_same_script(&script(&SpawnBots, Profile::Release), &reference);
}

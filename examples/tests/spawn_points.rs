//! The Spawn Points port matches the reference script, read from `OW_REFERENCE_DIR`.

use examples::spawn_points::SpawnPoints;
use ow_workshop::{Profile, script};
use ow_workshop_golden::{assert_same_script, reference_file};

#[test]
fn matches_the_reference() {
    let Some(reference) = reference_file("Spawn Points/SpawnPoints.txt") else {
        return;
    };
    assert_same_script(&script(&SpawnPoints, Profile::Release), &reference);
}

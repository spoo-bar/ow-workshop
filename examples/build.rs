//! Writes every example mod to `target/<profile>/<name>.owmod`.

#[path = "src/ammo_pack_editor/mod.rs"]
mod ammo_pack_editor;
#[path = "src/hello/mod.rs"]
mod hello;
#[path = "src/payload_skips_checkpoint/mod.rs"]
mod payload_skips_checkpoint;
#[path = "src/settings_only/mod.rs"]
mod settings_only;
#[path = "src/spawn_bots/mod.rs"]
mod spawn_bots;
#[path = "src/spawn_points/mod.rs"]
mod spawn_points;

fn main() {
    ow_workshop::build::emit_as::<ammo_pack_editor::AmmoPackEditor>("ammo_pack_editor");
    ow_workshop::build::emit_as::<hello::Hello>("hello");
    ow_workshop::build::emit_as::<payload_skips_checkpoint::PayloadSkipsCheckpoint>(
        "payload_skips_checkpoint",
    );
    ow_workshop::build::emit_as::<settings_only::SettingsOnly>("settings_only");
    ow_workshop::build::emit_as::<spawn_bots::SpawnBots>("spawn_bots");
    ow_workshop::build::emit_as::<spawn_points::SpawnPoints>("spawn_points");
}

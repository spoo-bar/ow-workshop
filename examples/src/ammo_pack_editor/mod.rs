//! A port of Marblr's "Ammo Pack Editor" utility: place ammo packs on a map,
//! optionally mirrored across a plane, and export their positions to the
//! inspector log for the Limited Ammo mode.

mod export;
mod hud;
mod init;
mod layouts;
mod mirror;
mod movement;
mod packs;

use ow_workshop::{
    Extension, Global, Globals, Hero, Lobby, Mode, Rule, Subroutine, Value, Workshop,
};

#[derive(Globals)]
pub struct AmmoPackEditorGlobals {
    /// The positions to load when the match starts.
    #[var(name = "C_AMMO_PACKS")]
    pub initial_packs: Global,
    #[var(name = "allowPackEditing")]
    pub allow_editing: Global,
    #[var(name = "isMirrorMode")]
    pub is_mirror_mode: Global,
    pub i: Global,
    /// The position of the pack being created.
    pub v: Global,
    /// A point on the mirror plane.
    pub p: Global,
    /// The normal of the mirror plane.
    pub n: Global,
    pub v_mirror: Global,
    pub vectors: Global,
    pub effects: Global,
    #[var(name = "hudTexts")]
    pub hud_texts: Global,
    #[var(name = "worldTexts")]
    pub world_texts: Global,
    pub vectors_mirror: Global,
    pub effects_mirror: Global,
    #[var(name = "hudTexts_mirror")]
    pub hud_texts_mirror: Global,
    #[var(name = "worldTexts_mirror")]
    pub world_texts_mirror: Global,
    #[var(name = "selectedIndex")]
    pub selected_index: Global,
    #[var(name = "exportTimer")]
    pub export_timer: Global,
}

/// Creates a pack at `v`, unless it is a duplicate or over the limit.
const CREATE_PACK: &str = "tryCreateNewPack";
/// Creates the mirrored pack at `v_mirror`.
const CREATE_MIRRORED_PACK: &str = "tryCreateNewMirroredPack";

/// Wide padding that keeps the left and right HUD columns apart.
fn padding() -> Value {
    Value::string("\u{2003}".repeat(170), [])
}

#[derive(Default)]
pub struct AmmoPackEditor;

impl Workshop for AmmoPackEditor {
    const NAME: &'static str = "Ammo Pack Editor";
    const DESCRIPTION: &'static str = "Tool allowing the user to place ammo packs in a map and export their positions for use in the Limited Ammo mode.\n\nCode: HGTEH\nLast updated: 2025-01-30";

    type Globals = AmmoPackEditorGlobals;
    type Players = ();

    fn lobby() -> Lobby {
        Lobby::new()
            .set("Max Team 1 Players", 5)
            .set("Max Team 2 Players", 5)
    }

    fn modes() -> Vec<Mode> {
        vec![
            Mode::new("Team Deathmatch").enabled_maps(["Workshop Island"]),
            Mode::new("General").set("Hero Limit", "Off"),
        ]
    }

    fn heroes() -> Vec<Hero> {
        vec![
            Hero::general()
                .set("Spawn With Ultimate Ready", "On")
                .enabled_heroes(["Mercy"]),
        ]
    }

    fn extensions() -> Vec<Extension> {
        vec![Extension::PlayMoreEffects]
    }

    fn subroutines<'a>(
        &'a self,
        g: &'a AmmoPackEditorGlobals,
        _p: &'a (),
    ) -> Vec<Box<dyn Subroutine + 'a>> {
        packs::subroutines(g)
    }

    fn rules<'a>(&'a self, g: &'a AmmoPackEditorGlobals, _p: &'a ()) -> Vec<Box<dyn Rule + 'a>> {
        let mut rules = init::rules(g);
        rules.extend(hud::rules(g));
        rules.extend(packs::rules(g));
        rules.extend(mirror::rules(g));
        rules.extend(export::rules(g));
        rules.extend(movement::rules(g));
        rules.extend(layouts::rules(g));
        rules
    }
}

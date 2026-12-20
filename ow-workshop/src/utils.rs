//! Rules and settings that many mods reuse.
//!
//! Compiled only with the `utils` cargo feature.
//!
//! # Writing a shareable rule
//!
//! A rule here is used by mods that know nothing of each other, so:
//!
//! - It never names a [`Workshop`](crate::Workshop) or its `Globals` and
//!   `Players` types. It implements [`Rule`] on its own type.
//! - A rule without variables is a unit struct, such as
//!   [`DisableDamageAndHealing`].
//! - A rule that needs a variable holds the handle as a field, borrowed from
//!   the mod's variables, such as [`TextureSetup`]. The mod declares the
//!   variable and passes it in:
//!
//! ```ignore
//! fn rules<'a>(&'a self, g: &'a G, _: &'a P) -> Vec<Box<dyn Rule + 'a>> {
//!     vec![Box::new(utils::TextureSetup { holygrail: &g.__holygrail__ })]
//! }
//! ```
//!
//! - A settings fragment implements [`HeroSettings`] (or the lobby and mode
//!   equivalents) on a unit struct, such as [`UnlimitedFlight`].

use crate::actions::{
    create_dummy_bot, destroy_all_dummy_bots, set_ability_1_enabled, set_ability_2_enabled,
    set_ultimate_ability_enabled, start_forcing_dummy_bot_name,
};
use crate::data::Team;
use crate::values::{
    all_heroes, empty_array, first_of, if_then_else, last_created_entity, number_of_slots,
    string_replace, string_slice, string_split,
};
use crate::{
    Action, ActionId, Condition, Event, Global, HeroEntry, HeroSettings, Rule, SettingValue, Value,
    ValueId, WorkshopDebug,
};

/// Players deal and take no damage and no healing.
pub struct DisableDamageAndHealing;

impl WorkshopDebug for DisableDamageAndHealing {}

impl Rule for DisableDamageAndHealing {
    fn name(&self) -> String {
        "Disable damage and healing".to_owned()
    }

    fn events(&self) -> Vec<Event> {
        vec![Event::each_player()]
    }

    fn conditions(&self) -> Vec<Condition> {
        vec![Value::call(ValueId::HasSpawned, [Value::event_player()]).is_true()]
    }

    fn actions(&self) -> Vec<Action> {
        [
            ActionId::SetDamageDealt,
            ActionId::SetDamageReceived,
            ActionId::SetHealingDealt,
            ActionId::SetHealingReceived,
        ]
        .into_iter()
        .map(|id| Action::call(id, [Value::event_player(), 0.into()]))
        .collect()
    }
}

/// Players cannot use their abilities or ultimate.
///
/// The abilities are disabled again every quarter second, so a respawn or
/// hero swap does not turn them back on.
pub struct DisableAbilities;

impl WorkshopDebug for DisableAbilities {}

impl Rule for DisableAbilities {
    fn name(&self) -> String {
        "Disable abilities".to_owned()
    }

    fn events(&self) -> Vec<Event> {
        vec![Event::each_player()]
    }

    fn actions(&self) -> Vec<Action> {
        let me = Value::event_player;
        vec![Action::repeat_while(
            true.into(),
            [
                set_ability_1_enabled(me(), false),
                set_ability_2_enabled(me(), false),
                set_ultimate_ability_enabled(me(), false),
                Action::wait(0.25),
            ],
        )]
    }
}

/// Fills `holygrail` with the characters behind the `<tx>` and `<fg>`
/// text tags, which need a dummy bot to obtain.
///
/// See <https://workshop.codes/wiki/articles/tx-reference-sheet>.
pub struct TextureSetup<'a> {
    /// The global that receives the characters.
    pub holygrail: &'a Global,
}

impl WorkshopDebug for TextureSetup<'_> {}

impl Rule for TextureSetup<'_> {
    fn name(&self) -> String {
        // The soft hyphens keep the game from reading `<tx>` and `<fg>` as tags.
        "OverPy <\u{ad}tx> / <\u{ad}fg> setup code".to_owned()
    }

    fn events(&self) -> Vec<Event> {
        vec![Event::OngoingGlobal]
    }

    fn actions(&self) -> Vec<Action> {
        let pad = "_".repeat(126);
        let marker = || Value::string(format!("{pad}\u{303c}"), []);
        let bot_name = || first_of(last_created_entity());
        let team = if_then_else(
            number_of_slots(Team::One),
            Team::One,
            if_then_else(number_of_slots(Team::Two), Team::Two, true),
        );
        vec![
            create_dummy_bot(all_heroes(), team, false, Value::null(), Value::null())
                .commented("By Zezombye"),
            start_forcing_dummy_bot_name(last_created_entity(), marker())
                .commented("More info: https://workshop.codes/wiki/articles/tx-reference-sheet"),
            self.holygrail.set(string_split(bot_name(), empty_array())),
            start_forcing_dummy_bot_name(
                last_created_entity(),
                Value::string(format!("{pad}\u{840}"), []),
            ),
            self.holygrail.set(string_slice(
                string_replace(marker(), self.holygrail, bot_name()),
                126,
                true,
            )),
            destroy_all_dummy_bots(),
        ]
    }
}

/// Jetpack Cat's Frenetic Flight never runs out of fuel.
///
/// ```ignore
/// Hero::general().with(utils::UnlimitedFlight)
/// ```
pub struct UnlimitedFlight;

impl HeroSettings for UnlimitedFlight {
    fn entries(&self) -> Vec<HeroEntry> {
        vec![HeroEntry::of(
            "Jetpack Cat",
            "Frenetic Flight Unlimited Fuel",
            SettingValue::on_off(true),
        )]
    }
}

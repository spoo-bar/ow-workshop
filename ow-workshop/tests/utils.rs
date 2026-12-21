//! The shared rules and settings in `ow_workshop::utils` print the text of the
//! Overchess sample.
#![cfg(feature = "utils")]

use ow_workshop::{Global, Globals, Hero, Lobby, Mode, Profile, Rule, Workshop, script, utils};

#[derive(Globals)]
struct G {
    #[var(index = 127)]
    __holygrail__: Global,
}

/// A mod made only of the shared items.
struct Shared;

impl Workshop for Shared {
    const NAME: &'static str = "Shared";
    const DESCRIPTION: &'static str = "";
    type Globals = G;
    type Players = ();

    fn lobby() -> Lobby {
        Lobby::new()
    }
    fn modes() -> Vec<Mode> {
        Vec::new()
    }
    fn heroes() -> Vec<Hero> {
        vec![Hero::general().with(utils::UnlimitedFlight)]
    }
    fn rules<'a>(&'a self, g: &'a G, (): &'a ()) -> Vec<Box<dyn Rule + 'a>> {
        vec![
            Box::new(utils::TextureSetup {
                holygrail: &g.__holygrail__,
            }),
            Box::new(utils::DisableDamageAndHealing),
            Box::new(utils::DisableAbilities),
        ]
    }
}

fn overchess() -> String {
    let path = format!(
        "{}/../examples/samples/overchess.owmod",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(path).unwrap()
}

/// The `rule ("name") { ... }` block named `name` in `text`.
fn rule_block<'t>(text: &'t str, name: &str) -> &'t str {
    let start = text
        .find(&format!("rule (\"{name}\") {{\n"))
        .unwrap_or_else(|| panic!("no rule {name:?}"));
    let end = text[start..].find("\n}\n").expect("rule end") + start + "\n}\n".len();
    &text[start..end]
}

/// Debug keeps the sample's comment lines, release drops them.
fn assert_rule_matches_sample(name: &str) {
    let sample = overchess();
    let expected = rule_block(&sample, name);
    let debug = script(&Shared, Profile::Debug);
    assert_eq!(rule_block(&debug, name), expected);
    let uncommented: String = expected
        .split_inclusive('\n')
        .filter(|line| !line.trim_start().starts_with('"'))
        .collect();
    let release = script(&Shared, Profile::Release);
    assert_eq!(rule_block(&release, name), uncommented);
}

#[test]
fn disable_damage_and_healing_matches_the_sample() {
    assert_rule_matches_sample("Disable damage and healing");
}

#[test]
fn disable_abilities_matches_the_sample() {
    assert_rule_matches_sample("Disable abilities");
}

#[test]
fn texture_setup_matches_the_sample() {
    assert_rule_matches_sample("OverPy <\u{ad}tx> / <\u{ad}fg> setup code");
}

#[test]
fn texture_setup_writes_the_global_it_is_given() {
    let other = Global {
        name: "tags",
        index: 3,
        pinned: false,
        debug: None,
    };
    let rule = utils::TextureSetup { holygrail: &other };
    let text: Vec<String> = rule.actions().iter().map(ToString::to_string).collect();
    assert!(text[2].starts_with("Set Global Variable(tags, "));
    assert!(text[4].contains(", Global.tags, "));
}

#[test]
fn unlimited_flight_emits_the_heroes_block() {
    let got = script(&Shared, Profile::Release);
    let heroes = "\theroes
\t{
\t\tGeneral
\t\t{
\t\t\tJetpack Cat
\t\t\t{
\t\t\t\tFrenetic Flight Unlimited Fuel: On
\t\t\t}
\t\t}
\t}
";
    assert!(got.contains(heroes), "{got}");
    assert!(overchess().contains(heroes));
}
